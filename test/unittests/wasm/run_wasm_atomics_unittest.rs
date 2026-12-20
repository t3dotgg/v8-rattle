// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-atomics-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_22c7_42a433524fd322c7, __Cr_unique_ptr_2ccc_b2ccc, __Cr_unique_ptr_47dc_f47dc,
    __Cr_unique_ptr_5c2e_45c2e, __Cr_unique_ptr_6787_26787, __Cr_unique_ptr_6f06_16f06, __Cr_unique_ptr_796b_3796b,
    __Cr_unique_ptr_7ab4_77ab4, __Cr_unique_ptr_8026_a8026, __Cr_unique_ptr_9032_a9032, __Cr_unique_ptr_9255_79255,
    __Cr_unique_ptr_92a2_c92a2, __Cr_unique_ptr_9a20_29a20, __Cr_unique_ptr_9f00_79f00, __Cr_unique_ptr_a53d_8a53d,
    __Cr_unique_ptr_b1e6_6b1e6, __Cr_unique_ptr_c341_0c341, __Cr_unique_ptr_dc5f_9f95e876cefddc5f,
    __Cr_unique_ptr_e038_6e038, __Cr_unique_ptr_ec92_1ec92, make_unique_T_712, unique_ptr_07ee, unique_ptr_0bd4,
    unique_ptr_0ec0, unique_ptr_0ef3, unique_ptr_142b, unique_ptr_1729, unique_ptr_192d, unique_ptr_1ad2,
    unique_ptr_1dd8, unique_ptr_1f62, unique_ptr_2108, unique_ptr_2111, unique_ptr_2133, unique_ptr_2197,
    unique_ptr_2361, unique_ptr_23e8, unique_ptr_256c, unique_ptr_28da, unique_ptr_2be3, unique_ptr_2fec,
    unique_ptr_31a5, unique_ptr_322a, unique_ptr_3241, unique_ptr_32a8, unique_ptr_339c, unique_ptr_343d,
    unique_ptr_3468, unique_ptr_3d11, unique_ptr_3f7a, unique_ptr_4217, unique_ptr_4532, unique_ptr_4581,
    unique_ptr_485e, unique_ptr_48a0, unique_ptr_4916, unique_ptr_4b63, unique_ptr_4bea, unique_ptr_4ccc,
    unique_ptr_4ff8, unique_ptr_5155, unique_ptr_551a, unique_ptr_5cfb, unique_ptr_606e, unique_ptr_6263,
    unique_ptr_63d6, unique_ptr_6492, unique_ptr_6be1, unique_ptr_6bf4, unique_ptr_6c87, unique_ptr_6e63,
    unique_ptr_6fa7, unique_ptr_70d9, unique_ptr_7558, unique_ptr_7612, unique_ptr_76b1, unique_ptr_7ded,
    unique_ptr_7fa9, unique_ptr_81d8, unique_ptr_84ba, unique_ptr_8683, unique_ptr_89a8, unique_ptr_8e0c,
    unique_ptr_8e38, unique_ptr_8f7b, unique_ptr_956f, unique_ptr_966d, unique_ptr_9aa8, unique_ptr_9dc2,
    unique_ptr_9dc5, unique_ptr_a1b4, unique_ptr_a6bf, unique_ptr_a86b, unique_ptr_ab3c, unique_ptr_acaa,
    unique_ptr_b9a1, unique_ptr_be8e, unique_ptr_c095, unique_ptr_c21d, unique_ptr_c7f9, unique_ptr_d3bb,
    unique_ptr_d5ff, unique_ptr_d64d, unique_ptr_d691, unique_ptr_d812, unique_ptr_d895, unique_ptr_da06,
    unique_ptr_dc75, unique_ptr_e53e, unique_ptr_e7f1, unique_ptr_e8f2, unique_ptr_ee7b, unique_ptr_ef6d,
    unique_ptr_ef6f, unique_ptr_f9c9, unique_ptr_faac, unique_ptr_fb9a, unique_ptr_fdd6, unique_ptr_fe28,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    CmpEQImpl_u16, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_T_424_eb435, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::macros::base_bit_cast_T_144_78137;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{ElementSizeLog2Of, MachineType, machine_representation};
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kAtomicPrefix, kExprAtomicFence, kExprDrop, kExprI32And, kExprI32AtomicAdd, kExprI32AtomicAdd16U,
    kExprI32AtomicAdd8U, kExprI32AtomicAnd, kExprI32AtomicAnd16U, kExprI32AtomicAnd8U, kExprI32AtomicCompareExchange,
    kExprI32AtomicCompareExchange16U, kExprI32AtomicCompareExchange8U, kExprI32AtomicExchange,
    kExprI32AtomicExchange16U, kExprI32AtomicExchange8U, kExprI32AtomicLoad, kExprI32AtomicLoad16U,
    kExprI32AtomicLoad8U, kExprI32AtomicOr, kExprI32AtomicOr16U, kExprI32AtomicOr8U, kExprI32AtomicStore,
    kExprI32AtomicStore16U, kExprI32AtomicStore8U, kExprI32AtomicSub, kExprI32AtomicSub16U, kExprI32AtomicSub8U,
    kExprI32AtomicXor, kExprI32AtomicXor16U, kExprI32AtomicXor8U, kExprI32Const, kExprI32Eqz, kExprI64AtomicAdd,
    kExprI64AtomicAnd, kExprI64AtomicCompareExchange, kExprI64AtomicExchange, kExprI64AtomicLoad, kExprI64AtomicOr,
    kExprI64AtomicStore, kExprI64AtomicSub, kExprI64AtomicXor, kExprI64Const, kExprI64Eqz, kExprLocalGet,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_u32_u32_u32, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier,
    wasm_CommonWasmRunner_43501, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_u8_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_atomics_utils::{
    Add_u16, Add_u32, Add_u8, Add_usize, And_u16, And_u32, And_u8, And_usize, CompareExchange_u16, CompareExchange_u32,
    CompareExchange_u8, Exchange_u16, Exchange_u32, Exchange_u8, Exchange_usize, Or_u16, Or_u32, Or_u8, Or_usize,
    Sub_u16, Sub_u32, Sub_u8, Sub_usize, Xor_u16, Xor_u32, Xor_u8, Xor_usize,
};
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_u32_u32_u32, wasm_WasmRunner_2f23b, wasm_WasmRunner_97b6d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn RunU32BinOp(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u32, u32) -> u32>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                initial,
                wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(
                    r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(j)");
            let expected: u32 = rt::known(expected_op)(i, j);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                expected,
                TestingModuleBuilder::ReadMemory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

pub unsafe fn RunU32BinOp_Const(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u32, u32) -> u32>,
) {
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        rt::local!(r, wasm_WasmRunner_2f23b<u32>);
        wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            (kWasmPageSize / size_of::<u32>()) as u32,
            address_type::kI32,
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Const as u8,
                    ((i & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                    (((i as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((i as i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kAtomicPrefix as u8,
                    wasm_op as u8,
                    ElementSizeLog2Of(machine_representation::kWord32) as u8,
                    0,
                ] as *const [u8; 12] as *const u8,
                __size_: 12,
            },
        );
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::WriteMemory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                initial,
                wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call()");
            let expected: u32 = rt::known(expected_op)(j, i);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                expected,
                TestingModuleBuilder::ReadMemory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAdd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_4b63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test>::internal_new_5f6cd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAnd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7558);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_7558::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test>::internal_new_0fe47(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_81d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_81d8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test>::internal_new_a57cf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicOr(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_32a8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test>::internal_new_e1815(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicSub(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_70d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_70d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test>::internal_new_fa431(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicXor(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5cfb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_5cfb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test>::internal_new_57437(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAdd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2133);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_2133::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test>::internal_new_512bb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAnd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_256c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_256c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test>::internal_new_ddff8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0bd4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_0bd4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test,
                >::internal_new_2a62b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicOr(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc75);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_dc75::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test>::internal_new_3a26d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicSub(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef6d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_ef6d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test>::internal_new_01bc3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicXor(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2be3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_2be3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test>::internal_new_a1728(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicAdd(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI32AtomicAdd, Some(Add_u32));
    RunU32BinOp_Const(execution_tier, kExprI32AtomicAdd, Some(Add_u32));
}

pub unsafe fn RunWasm_I32AtomicAnd(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI32AtomicAnd, Some(And_u32));
    RunU32BinOp_Const(execution_tier, kExprI32AtomicAnd, Some(And_u32));
}

pub unsafe fn RunWasm_I32AtomicExchange(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI32AtomicExchange, Some(Exchange_u32));
    RunU32BinOp_Const(execution_tier, kExprI32AtomicExchange, Some(Exchange_u32));
}

pub unsafe fn RunWasm_I32AtomicOr(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI32AtomicOr, Some(Or_u32));
    RunU32BinOp_Const(execution_tier, kExprI32AtomicOr, Some(Or_u32));
}

pub unsafe fn RunWasm_I32AtomicSub(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI32AtomicSub, Some(Sub_u32));
    RunU32BinOp_Const(execution_tier, kExprI32AtomicSub, Some(Sub_u32));
}

pub unsafe fn RunWasm_I32AtomicXor(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI32AtomicXor, Some(Xor_u32));
    RunU32BinOp_Const(execution_tier, kExprI32AtomicXor, Some(Xor_u32));
}

pub unsafe fn RunU16BinOp(
    tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u16>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let range_1 = ValueHelper::uint16_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_u16(
                initial,
                wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(
                    r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
                    j as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(j)");
            let expected: u16 = rt::known(expected_op)(i, j);
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                expected,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

pub unsafe fn RunU16BinOp_Const(
    tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    let range_1 = ValueHelper::uint16_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        rt::local!(r, wasm_WasmRunner_2f23b<u32>);
        wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, tier);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            (kWasmPageSize / size_of::<u16>()) as u32,
            address_type::kI32,
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Const as u8,
                    (i as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((i as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((i as i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kAtomicPrefix as u8,
                    wasm_op as u8,
                    ElementSizeLog2Of(machine_representation::kWord16) as u8,
                    0,
                ] as *const [u8; 12] as *const u8,
                __size_: 12,
            },
        );
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_u16(
                initial,
                wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call()");
            let expected: u16 = rt::known(expected_op)(j, i);
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                expected,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAdd16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9dc5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicAdd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_9dc5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test>::internal_new_1c388(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAnd16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ec0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicAnd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_0ec0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test>::internal_new_d84fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicExchange16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_606e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_606e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test,
                >::internal_new_6564b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicOr16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicOr16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_1f62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test>::internal_new_70f22(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicSub16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fdd6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicSub16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_fdd6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test>::internal_new_45e75(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicXor16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ad2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicXor16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_1ad2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test>::internal_new_0519a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAdd16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_92a2_c92a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicAdd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            __Cr_unique_ptr_92a2_c92a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test>::internal_new_06df1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAnd16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_48a0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicAnd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_48a0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test>::internal_new_37a33(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicExchange16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1729);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_1729::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test,
                >::internal_new_6248c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicOr16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e8f2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicOr16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_e8f2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test>::internal_new_dcc37(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicSub16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3468);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicSub16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_3468::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test>::internal_new_18d0b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicXor16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicXor16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_63d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test>::internal_new_617ba(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicAdd16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI32AtomicAdd16U, Some(Add_u16));
    RunU16BinOp_Const(execution_tier, kExprI32AtomicAdd16U, Some(Add_u16));
}

pub unsafe fn RunWasm_I32AtomicAnd16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI32AtomicAnd16U, Some(And_u16));
    RunU16BinOp_Const(execution_tier, kExprI32AtomicAnd16U, Some(And_u16));
}

pub unsafe fn RunWasm_I32AtomicExchange16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI32AtomicExchange16U, Some(Exchange_u16));
    RunU16BinOp_Const(execution_tier, kExprI32AtomicExchange16U, Some(Exchange_u16));
}

pub unsafe fn RunWasm_I32AtomicOr16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI32AtomicOr16U, Some(Or_u16));
    RunU16BinOp_Const(execution_tier, kExprI32AtomicOr16U, Some(Or_u16));
}

pub unsafe fn RunWasm_I32AtomicSub16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI32AtomicSub16U, Some(Sub_u16));
    RunU16BinOp_Const(execution_tier, kExprI32AtomicSub16U, Some(Sub_u16));
}

pub unsafe fn RunWasm_I32AtomicXor16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI32AtomicXor16U, Some(Xor_u16));
    RunU16BinOp_Const(execution_tier, kExprI32AtomicXor16U, Some(Xor_u16));
}

pub unsafe fn RunU8BinOp(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let range_1 = ValueHelper::uint8_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_u8_u32(
                initial,
                wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(
                    r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
                    j as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(j)");
            let expected: u8 = rt::known(expected_op)(i, j);
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                expected,
                TestingModuleBuilder::ReadMemory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

pub unsafe fn RunU8BinOp_Const(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    let range_1 = ValueHelper::uint8_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        rt::local!(r, wasm_WasmRunner_2f23b<u32>);
        wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems_u8(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmPageSize as u32,
            address_type::kI32,
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Const as u8,
                    (i & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((i as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((i as i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kAtomicPrefix as u8,
                    wasm_op as u8,
                    ElementSizeLog2Of(machine_representation::kWord8) as u8,
                    0,
                ] as *const [u8; 12] as *const u8,
                __size_: 12,
            },
        );
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::WriteMemory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_u8_u32(
                initial,
                wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call()");
            let expected: u8 = rt::known(expected_op)(j, i);
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                expected,
                TestingModuleBuilder::ReadMemory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAdd8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f7b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicAdd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_8f7b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test>::internal_new_93a09(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAnd8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9c9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicAnd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_f9c9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test>::internal_new_9403b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicExchange8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d812);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_d812::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test,
                >::internal_new_4b772());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicOr8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3241);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_3241::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test>::internal_new_988e2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicOr8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicSub8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicSub8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_fb9a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test>::internal_new_78935(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicSub8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicXor8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8683);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicXor8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_8683::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test>::internal_new_fd98d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicXor8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAdd8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicAdd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_6e63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test>::internal_new_7eacf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicAnd8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6492);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicAnd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_6492::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test>::internal_new_9aa27(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicExchange8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be8e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_be8e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test,
                >::internal_new_83e6a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicOr8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_d5ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test>::internal_new_0db4b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicOr8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicSub8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d64d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicSub8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_d64d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test>::internal_new_a6340(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicSub8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicXor8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_23e8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicXor8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_23e8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test>::internal_new_aa10e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicXor8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicAdd8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI32AtomicAdd8U, Some(Add_u8));
    RunU8BinOp_Const(execution_tier, kExprI32AtomicAdd8U, Some(Add_u8));
}

pub unsafe fn RunWasm_I32AtomicAnd8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI32AtomicAnd8U, Some(And_u8));
    RunU8BinOp_Const(execution_tier, kExprI32AtomicAnd8U, Some(And_u8));
}

pub unsafe fn RunWasm_I32AtomicExchange8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI32AtomicExchange8U, Some(Exchange_u8));
    RunU8BinOp_Const(execution_tier, kExprI32AtomicExchange8U, Some(Exchange_u8));
}

pub unsafe fn RunWasm_I32AtomicOr8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI32AtomicOr8U, Some(Or_u8));
    RunU8BinOp_Const(execution_tier, kExprI32AtomicOr8U, Some(Or_u8));
}

pub unsafe fn RunWasm_I32AtomicSub8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI32AtomicSub8U, Some(Sub_u8));
    RunU8BinOp_Const(execution_tier, kExprI32AtomicSub8U, Some(Sub_u8));
}

pub unsafe fn RunWasm_I32AtomicXor8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI32AtomicXor8U, Some(Xor_u8));
    RunU8BinOp_Const(execution_tier, kExprI32AtomicXor8U, Some(Xor_u8));
}

pub unsafe fn RunU64BinOp(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(usize, usize) -> usize>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<usize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_usize_usize(
                initial,
                wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(j)");
            let expected: usize = rt::known(expected_op)(i, j);
            let _cmp = CmpEQImpl_usize_usize(
                expected,
                TestingModuleBuilder::ReadMemory::<usize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

pub unsafe fn RunU64BinOp_Const(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(usize, usize) -> usize>,
) {
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        rt::local!(r, wasm_WasmRunner_2f23b<usize>);
        wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            (kWasmPageSize / size_of::<usize>()) as u32,
            address_type::kI32,
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprI64Const as u8,
                    ((i & ((1i32 << 7) - 1) as usize) | 0x80) as u8,
                    (((i as isize >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i as isize >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i as isize >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i as isize >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i as isize >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i as isize >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i as isize >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i as isize >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((i as isize >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    kAtomicPrefix as u8,
                    wasm_op as u8,
                    ElementSizeLog2Of(machine_representation::kWord64) as u8,
                    0u8,
                ] as *const [u8; 17] as *const u8,
                __size_: 17,
            },
        );
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::WriteMemory::<usize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_usize_usize(
                initial,
                wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(r as *mut wasm_CommonWasmRunner_43501<usize>),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call()");
            let expected: usize = rt::known(expected_op)(j, i);
            let _cmp = CmpEQImpl_usize_usize(
                expected,
                TestingModuleBuilder::ReadMemory::<usize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4581);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_4581::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test>::internal_new_35fa0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_22c7_42a433524fd322c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            __Cr_unique_ptr_22c7_42a433524fd322c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test>::internal_new_c8572(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84ba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_84ba::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test>::internal_new_08250(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_485e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_485e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test>::internal_new_f1a8c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_faac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_faac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test>::internal_new_75fcc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b1e6_6b1e6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            __Cr_unique_ptr_b1e6_6b1e6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test>::internal_new_d4191(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4532);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_4532::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test>::internal_new_32fc6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_89a8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test>::internal_new_3823f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a6bf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_a6bf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test,
                >::internal_new_1af48());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4916);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_4916::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test>::internal_new_4a8a6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_966d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_966d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test>>(TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test>::internal_new_a2ea37382fc1cd58());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2197);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_2197::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test>::internal_new_ec917(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAdd(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicAdd, Some(Add_usize));
    RunU64BinOp_Const(execution_tier, kExprI64AtomicAdd, Some(Add_usize));
}

pub unsafe fn RunWasm_I64AtomicAnd(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicAnd, Some(And_usize));
    RunU64BinOp_Const(execution_tier, kExprI64AtomicAnd, Some(And_usize));
}

pub unsafe fn RunWasm_I64AtomicExchange(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicExchange, Some(Exchange_usize));
    RunU64BinOp_Const(execution_tier, kExprI64AtomicExchange, Some(Exchange_usize));
}

pub unsafe fn RunWasm_I64AtomicOr(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicOr, Some(Or_usize));
    RunU64BinOp_Const(execution_tier, kExprI64AtomicOr, Some(Or_usize));
}

pub unsafe fn RunWasm_I64AtomicSub(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicSub, Some(Sub_usize));
    RunU64BinOp_Const(execution_tier, kExprI64AtomicSub, Some(Sub_usize));
}

pub unsafe fn RunWasm_I64AtomicXor(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicXor, Some(Xor_usize));
    RunU64BinOp_Const(execution_tier, kExprI64AtomicXor, Some(Xor_usize));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9032_a9032);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            __Cr_unique_ptr_9032_a9032::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test,
                >::internal_new_5d88b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            unique_ptr_c7f9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test,
                >::internal_new_673f9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicCompareExchange(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32);
    WasmRunner_u32_u32_u32::wasm_ctor_TestExecutionTier_91_c98ad(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kAtomicPrefix as u8,
                kExprI32AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                initial,
                CommonWasmRunner_u32_u32_u32::wasm_Call_u32_u32_9e937(r as *mut CommonWasmRunner_u32_u32_u32, i, j),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(i, j)");
            let expected = CompareExchange_u32(initial, i, j);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                expected,
                TestingModuleBuilder::ReadMemory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_142b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_142b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test,
                >::internal_new_28030());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dd8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_1dd8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test,
                >::internal_new_8f592());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicCompareExchange16U(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32);
    WasmRunner_u32_u32_u32::wasm_ctor_TestExecutionTier_91_c98ad(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u16>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kAtomicPrefix as u8,
                kExprI32AtomicCompareExchange16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let range_1 = ValueHelper::uint16_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_u16(
                initial,
                CommonWasmRunner_u32_u32_u32::wasm_Call_u32_u32_9e937(
                    r as *mut CommonWasmRunner_u32_u32_u32,
                    i as u32,
                    j as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(i, j)");
            let expected = CompareExchange_u16(initial, i, j);
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                expected,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8026_a8026);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            __Cr_unique_ptr_8026_a8026::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test,
                >::internal_new_5ebf9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_322a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            unique_ptr_322a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test,
                >::internal_new_7651e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicCompareExchange8U(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32);
    WasmRunner_u32_u32_u32::wasm_ctor_TestExecutionTier_91_c98ad(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kAtomicPrefix as u8,
                kExprI32AtomicCompareExchange8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let range_1 = ValueHelper::uint8_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_u8_u32(
                initial,
                CommonWasmRunner_u32_u32_u32::wasm_Call_u32_u32_9e937(
                    r as *mut CommonWasmRunner_u32_u32_u32,
                    i as u32,
                    j as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(i, j)");
            let expected = CompareExchange_u8(initial, i, j);
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                expected,
                TestingModuleBuilder::ReadMemory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange_fail(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9f00_79f00);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange_fail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            __Cr_unique_ptr_9f00_79f00::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test,
                >::internal_new_a31bb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_fail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange_fail(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dc5f_9f95e876cefddc5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange_fail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            __Cr_unique_ptr_dc5f_9f95e876cefddc5f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test,
                >::internal_new_6a21b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_fail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicCompareExchange_fail(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32);
    WasmRunner_u32_u32_u32::wasm_ctor_TestExecutionTier_91_c98ad(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kAtomicPrefix as u8,
                kExprI32AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    // The original value at the memory location.
    let old_val: u32 = 4;
    // The value we use as the expected value for the compare-exchange so that it
    // fails.
    let expected: u32 = 6;
    // The new value for the compare-exchange.
    let new_val: u32 = 5;
    TestingModuleBuilder::WriteMemory::<u32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0), old_val);
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        old_val,
        CommonWasmRunner_u32_u32_u32::wasm_Call_u32_u32_9e937(
            r as *mut CommonWasmRunner_u32_u32_u32,
            expected,
            new_val,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"old_val == r.Call(expected, new_val)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee7b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            unique_ptr_ee7b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test>::internal_new_6572e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2108);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            unique_ptr_2108::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test>::internal_new_61ad1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicLoad(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        TestingModuleBuilder::WriteMemory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            expected,
            wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e0c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            unique_ptr_8e0c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test>::internal_new_9dff3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7fa9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            unique_ptr_7fa9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test>::internal_new_e51e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicLoad16U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u16>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicLoad16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::uint16_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = CmpEQImpl_u16(
            expected,
            wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7612);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_7612::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test>::internal_new_76c2e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe28);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_fe28::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test>::internal_new_b11e1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicLoad8U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicLoad8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::uint8_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        TestingModuleBuilder::WriteMemory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = CmpEQImpl_u8_u32(
            expected,
            wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreLoad(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicStoreLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_ab3c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test,
                >::internal_new_97b1d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreLoad(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicStoreLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_07ee::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test,
                >::internal_new_ef2b8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicStoreLoad(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                kExprI32AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            expected,
            wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(
                r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
                i,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i)");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            expected,
            TestingModuleBuilder::ReadMemory::<u32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreLoad16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7f1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicStoreLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            unique_ptr_e7f1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test,
                >::internal_new_44106());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreLoad16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d11);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicStoreLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            unique_ptr_3d11::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test,
                >::internal_new_c5fe8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicStoreLoad16U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u16>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                kExprI32AtomicStore16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicLoad16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let range_1 = ValueHelper::uint16_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        let _cmp = CmpEQImpl_u16(
            expected,
            wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(
                r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
                i as u32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i)");
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            expected,
            TestingModuleBuilder::ReadMemory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreLoad8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ccc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicStoreLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_4ccc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test,
                >::internal_new_9f19d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreLoad8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5155);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicStoreLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_5155::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test,
                >::internal_new_aebf5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicStoreLoad8U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                kExprI32AtomicStore8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicLoad8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let range_1 = ValueHelper::uint8_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        let _cmp = CmpEQImpl_u8_u32(
            expected,
            wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(
                r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
                i as u32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i)");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            i,
            TestingModuleBuilder::ReadMemory::<u8>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, V8_Fatal, c"i == r.builder().ReadMemory(&memory[0])");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreParameter(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicStoreParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_8e38::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test,
                >::internal_new_d058a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStoreParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStoreParameter(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicStoreParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_da06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test,
                >::internal_new_ff401());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStoreParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicStoreParameter(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                kExprI32AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalGet as u8,
                0,
                kAtomicPrefix as u8,
                kExprI32AtomicAdd as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        10,
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
            10,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"10 == r.Call(10)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        20,
        TestingModuleBuilder::ReadMemory::<u32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"20 == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicFence(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e038_6e038);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_AtomicFence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            __Cr_unique_ptr_e038_6e038::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test>::internal_new_60cd9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicFence_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicFence(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ccc_b2ccc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_AtomicFence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            __Cr_unique_ptr_2ccc_b2ccc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test>::internal_new_51920(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicFence_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AtomicFence(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    // Note that this test specifically doesn't use a shared memory, as the fence
    // instruction does not target a particular linear memory. It may occur in
    // modules which declare no memory, or a non-shared memory, without causing a
    // validation error.

    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kAtomicPrefix as u8,
                kExprAtomicFence as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicStoreNoConsideredEffectful(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a1b4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_AtomicStoreNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    415,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            unique_ptr_a1b4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test,
                >::internal_new_29571());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicStoreNoConsideredEffectful(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_AtomicStoreNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    415,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            unique_ptr_2fec::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test,
                >::internal_new_f9100());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AtomicStoreNoConsideredEffectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {TrappingLoad}.
    rt::local!(scope_wasm_enforce_bounds_checks0, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_enforce_bounds_checks0,
        &raw mut (*v8_flags.p()).wasm_enforce_bounds_checks,
        true,
    );
    let _scope_wasm_enforce_bounds_checks0 = rt::guard(scope_wasm_enforce_bounds_checks0);
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<i32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                LoadStoreOpcodeOf(MachineType::Int64(), false) as u8,
                0,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                20 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprI64Eqz as u8,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        1,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
}

pub unsafe fn RunNoEffectTest(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    // Use {Load} instead of {TrappingLoad}.
    rt::local!(scope_wasm_enforce_bounds_checks1, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_enforce_bounds_checks1,
        &raw mut (*v8_flags.p()).wasm_enforce_bounds_checks,
        true,
    );
    let _scope_wasm_enforce_bounds_checks1 = rt::guard(scope_wasm_enforce_bounds_checks1);
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<i32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                LoadStoreOpcodeOf(MachineType::Int64(), false) as u8,
                0,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                20 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprDrop as u8,
                kExprI64Eqz as u8,
            ] as *const [u8; 15] as *const u8,
            __size_: 15,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        1,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicAddNoConsideredEffectful(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9a20_29a20);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_AtomicAddNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            __Cr_unique_ptr_9a20_29a20::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test,
                >::internal_new_2e18a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicAddNoConsideredEffectful(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_31a5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_AtomicAddNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            unique_ptr_31a5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test,
                >::internal_new_35cfd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AtomicAddNoConsideredEffectful(execution_tier: TestExecutionTier) {
    RunNoEffectTest(execution_tier, kExprI32AtomicAdd);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicExchangeNoConsideredEffectful(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_796b_3796b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_AtomicExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            __Cr_unique_ptr_796b_3796b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test,
                >::internal_new_5dea9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicExchangeNoConsideredEffectful(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a53d_8a53d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_AtomicExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            __Cr_unique_ptr_a53d_8a53d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test,
                >::internal_new_f45da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AtomicExchangeNoConsideredEffectful(execution_tier: TestExecutionTier) {
    RunNoEffectTest(execution_tier, kExprI32AtomicExchange);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicCompareExchangeNoConsideredEffectful(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ec92_1ec92);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            __Cr_unique_ptr_ec92_1ec92::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test,
                >::internal_new_2c700());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicCompareExchangeNoConsideredEffectful(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ded);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_7ded::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test,
                >::internal_new_7d859());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AtomicCompareExchangeNoConsideredEffectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {TrappingLoad}.
    rt::local!(scope_wasm_enforce_bounds_checks2, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_enforce_bounds_checks2,
        &raw mut (*v8_flags.p()).wasm_enforce_bounds_checks,
        true,
    );
    let _scope_wasm_enforce_bounds_checks2 = rt::guard(scope_wasm_enforce_bounds_checks2);
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<i32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                30 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0u8,
                kExprDrop as u8,
                kExprI32Eqz as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        1,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad_trap(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    464,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            unique_ptr_b9a1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test,
                >::internal_new_84316());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad_trap(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_343d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    464,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            unique_ptr_343d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test,
                >::internal_new_b20f1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicLoad_trap(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI32AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(
            r as *mut wasm_CommonWasmRunner_43501<u32>,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad_trap(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f7a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    473,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            unique_ptr_3f7a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test,
                >::internal_new_e4d45());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad_trap(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c21d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    473,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            unique_ptr_c21d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test,
                >::internal_new_d53de());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicLoad_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoad_trap(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(
            r as *mut wasm_CommonWasmRunner_43501<usize>,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStore_trap(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_551a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    482,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            unique_ptr_551a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test,
                >::internal_new_2b4a5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicStore_trap(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c2e_45c2e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    482,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            __Cr_unique_ptr_5c2e_45c2e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test,
                >::internal_new_fa41c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicStore_trap(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI32AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(
            r as *mut wasm_CommonWasmRunner_43501<u32>,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStore_trap(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9dc2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    493,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            unique_ptr_9dc2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test,
                >::internal_new_417b1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStore_trap(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4217);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    493,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            unique_ptr_4217::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test,
                >::internal_new_80d23());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicStore_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicStore_trap(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI64AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(
            r as *mut wasm_CommonWasmRunner_43501<u32>,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad_NotOptOut(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7ab4_77ab4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicLoad_NotOptOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            __Cr_unique_ptr_7ab4_77ab4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test,
                >::internal_new_1fdbb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicLoad_NotOptOut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicLoad_NotOptOut(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c095);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicLoad_NotOptOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            unique_ptr_c095::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test,
                >::internal_new_ef400());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicLoad_NotOptOut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicLoad_NotOptOut(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI32AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32And as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(
            r as *mut wasm_CommonWasmRunner_43501<u32>,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

pub unsafe fn RunU32BinOp_OOB(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(
            r as *mut wasm_CommonWasmRunner_43501<u32>,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicAdd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6787_26787);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            __Cr_unique_ptr_6787_26787::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test>::internal_new_1fdb0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicAnd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6bf4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_6bf4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test>::internal_new_0f5c7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9aa8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_9aa8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test,
                >::internal_new_0cee1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicOr(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d895);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_d895::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test>::internal_new_a9d1d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicSub(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2361);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_2361::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test>::internal_new_40f75(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicXor(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6fa7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_6fa7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test>::internal_new_d5940(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicAdd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a86b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_a86b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test>::internal_new_e166a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicAnd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ef3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_0ef3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test>::internal_new_d0f8b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76b1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_76b1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test,
                >::internal_new_c4120());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicOr(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_47dc_f47dc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            __Cr_unique_ptr_47dc_f47dc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test>::internal_new_66429(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicSub(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_ef6f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test>::internal_new_ac50a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I32AtomicXor(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c87);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_6c87::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test>::internal_new_851db(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I32AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_OOB_I32AtomicAdd(execution_tier: TestExecutionTier) {
    RunU32BinOp_OOB(execution_tier, kExprI32AtomicAdd);
}

pub unsafe fn RunWasm_OOB_I32AtomicAnd(execution_tier: TestExecutionTier) {
    RunU32BinOp_OOB(execution_tier, kExprI32AtomicAnd);
}

pub unsafe fn RunWasm_OOB_I32AtomicExchange(execution_tier: TestExecutionTier) {
    RunU32BinOp_OOB(execution_tier, kExprI32AtomicExchange);
}

pub unsafe fn RunWasm_OOB_I32AtomicOr(execution_tier: TestExecutionTier) {
    RunU32BinOp_OOB(execution_tier, kExprI32AtomicOr);
}

pub unsafe fn RunWasm_OOB_I32AtomicSub(execution_tier: TestExecutionTier) {
    RunU32BinOp_OOB(execution_tier, kExprI32AtomicSub);
}

pub unsafe fn RunWasm_OOB_I32AtomicXor(execution_tier: TestExecutionTier) {
    RunU32BinOp_OOB(execution_tier, kExprI32AtomicXor);
}

pub unsafe fn RunU64BinOp_OOB(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(
            r as *mut wasm_CommonWasmRunner_43501<usize>,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicAdd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9255_79255);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            __Cr_unique_ptr_9255_79255::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test>::internal_new_0eca4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicAnd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_acaa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_acaa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test>::internal_new_aeb72(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_956f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_956f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test,
                >::internal_new_ddf9b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicOr(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_28da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_28da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test>::internal_new_b6a62(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicSub(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_192d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_192d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test>::internal_new_c240b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicXor(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6be1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_OOB_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_6be1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test>::internal_new_36291(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_OOB_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicAdd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c341_0c341);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            __Cr_unique_ptr_c341_0c341::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test>::internal_new_792b1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicAnd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ff8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_4ff8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test>::internal_new_2dc63(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f06_16f06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            __Cr_unique_ptr_6f06_16f06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test,
                >::internal_new_71d68());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicOr(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6263);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_6263::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test>::internal_new_76bdc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicSub(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2111);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_2111::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test>::internal_new_22c74(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_OOB_I64AtomicXor(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3bb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_OOB_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_d3bb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test>::internal_new_5bc1e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_OOB_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_OOB_I64AtomicAdd(execution_tier: TestExecutionTier) {
    RunU64BinOp_OOB(execution_tier, kExprI64AtomicAdd);
}

pub unsafe fn RunWasm_OOB_I64AtomicAnd(execution_tier: TestExecutionTier) {
    RunU64BinOp_OOB(execution_tier, kExprI64AtomicAnd);
}

pub unsafe fn RunWasm_OOB_I64AtomicExchange(execution_tier: TestExecutionTier) {
    RunU64BinOp_OOB(execution_tier, kExprI64AtomicExchange);
}

pub unsafe fn RunWasm_OOB_I64AtomicOr(execution_tier: TestExecutionTier) {
    RunU64BinOp_OOB(execution_tier, kExprI64AtomicOr);
}

pub unsafe fn RunWasm_OOB_I64AtomicSub(execution_tier: TestExecutionTier) {
    RunU64BinOp_OOB(execution_tier, kExprI64AtomicSub);
}

pub unsafe fn RunWasm_OOB_I64AtomicXor(execution_tier: TestExecutionTier) {
    RunU64BinOp_OOB(execution_tier, kExprI64AtomicXor);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange_trap(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d691);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    551,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            unique_ptr_d691::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test,
                >::internal_new_aad13());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I32AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32AtomicCompareExchange_trap(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_339c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    551,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            unique_ptr_339c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test,
                >::internal_new_e0ba1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I32AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32AtomicCompareExchange_trap(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32);
    WasmRunner_u32_u32_u32::wasm_ctor_TestExecutionTier_91_c98ad(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kAtomicPrefix as u8,
                kExprI32AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::WriteMemory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                0xDEADBEEF,
                base_bit_cast_T_144_78137::<u32>(&CommonWasmRunner_u32_u32_u32::wasm_Call_u32_u32_9e937(
                    r as *mut CommonWasmRunner_u32_u32_u32,
                    i,
                    j,
                )) & 0xFFFFFFFF,
            );
            rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(i, j))) & 0xFFFFFFFF");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange_trap(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e53e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            unique_ptr_e53e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test,
                >::internal_new_94814());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmLiftoff_I64AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test),
    pub delete: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_vtable {
        destroy: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange_trap(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_test_info_() {
    *RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            unique_ptr_4bea::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test,
                >::internal_new_fd122());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomicsTest_RunWasmTurbofan_I64AtomicCompareExchange_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange_trap(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (kWasmPageSize as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((kWasmPageSize as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kWasmPageSize as i32 >> 14) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(
            r as *mut wasm_CommonWasmRunner_43501<usize>,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF");
}
