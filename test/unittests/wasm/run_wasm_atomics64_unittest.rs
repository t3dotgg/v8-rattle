// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-atomics64-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0893_50893, __Cr_unique_ptr_0b4b_00b4b, __Cr_unique_ptr_3928_53928, __Cr_unique_ptr_4622_34622,
    __Cr_unique_ptr_4c5b_64c5b, __Cr_unique_ptr_4ea9_24ea9, __Cr_unique_ptr_610c_e610c,
    __Cr_unique_ptr_6409_36dbe0bee1886409, __Cr_unique_ptr_66f0_466f0, __Cr_unique_ptr_728c_1728c,
    __Cr_unique_ptr_7471_87471, __Cr_unique_ptr_7f46_87f46, __Cr_unique_ptr_92d9_192d9, __Cr_unique_ptr_9964_79964,
    __Cr_unique_ptr_9ae5_e9ae5, __Cr_unique_ptr_9b21_49b21, __Cr_unique_ptr_a1b3_5a1b3, __Cr_unique_ptr_ad17_ead17,
    __Cr_unique_ptr_b504_ab504, __Cr_unique_ptr_c166_5c166, __Cr_unique_ptr_ca8d_7ca8d, __Cr_unique_ptr_cf93_7cf93,
    __Cr_unique_ptr_d5a9_0d5a9, __Cr_unique_ptr_d98c_7d98c, __Cr_unique_ptr_e01e_de01e, __Cr_unique_ptr_e259_0e259,
    __Cr_unique_ptr_e412_8e412, __Cr_unique_ptr_f51f_bf51f, __Cr_unique_ptr_f997_6f997, __Cr_unique_ptr_fcb2_4fcb2,
    make_unique_T_712, unique_ptr_0074, unique_ptr_0253, unique_ptr_04c8, unique_ptr_054a, unique_ptr_07bf,
    unique_ptr_09dc, unique_ptr_0c7f, unique_ptr_0edf, unique_ptr_0ef8, unique_ptr_1254, unique_ptr_1492,
    unique_ptr_1820, unique_ptr_18d9, unique_ptr_19e5, unique_ptr_1ba2, unique_ptr_1e4c, unique_ptr_1e57,
    unique_ptr_1ea4, unique_ptr_2080, unique_ptr_2225, unique_ptr_2256, unique_ptr_24c5, unique_ptr_254d,
    unique_ptr_26a6, unique_ptr_26c5, unique_ptr_2820, unique_ptr_2940, unique_ptr_2bb4, unique_ptr_2bfc,
    unique_ptr_31a7, unique_ptr_3284, unique_ptr_3394, unique_ptr_3430, unique_ptr_3615, unique_ptr_38f1,
    unique_ptr_3ca2, unique_ptr_3e15, unique_ptr_3f22, unique_ptr_4680, unique_ptr_4fcb, unique_ptr_4fe7,
    unique_ptr_5107, unique_ptr_5201, unique_ptr_521c, unique_ptr_5570, unique_ptr_56b3, unique_ptr_582e,
    unique_ptr_58c7, unique_ptr_59a8, unique_ptr_5a91, unique_ptr_5e0a, unique_ptr_606d, unique_ptr_612f,
    unique_ptr_62ba, unique_ptr_649d, unique_ptr_67ed, unique_ptr_6a0b, unique_ptr_6bd9, unique_ptr_6c24,
    unique_ptr_6f90, unique_ptr_7293, unique_ptr_76d0, unique_ptr_7910, unique_ptr_7a8b, unique_ptr_7b9f,
    unique_ptr_7bd8, unique_ptr_7d51, unique_ptr_7e42, unique_ptr_7f8a, unique_ptr_7ff1, unique_ptr_8061,
    unique_ptr_82d5, unique_ptr_8bcd, unique_ptr_8e37, unique_ptr_8ee0, unique_ptr_8fe1, unique_ptr_90ce,
    unique_ptr_92ae, unique_ptr_9377, unique_ptr_95e4, unique_ptr_9710, unique_ptr_9728, unique_ptr_9991,
    unique_ptr_99d9, unique_ptr_9b70, unique_ptr_9d9a, unique_ptr_9e06, unique_ptr_9e2d, unique_ptr_a02e,
    unique_ptr_a097, unique_ptr_a1c3, unique_ptr_a26e, unique_ptr_a54b, unique_ptr_a664, unique_ptr_a6de,
    unique_ptr_a97c, unique_ptr_abc6, unique_ptr_acb8, unique_ptr_acdd, unique_ptr_ad06, unique_ptr_aeab,
    unique_ptr_b278, unique_ptr_b6bc, unique_ptr_b7e9, unique_ptr_b873, unique_ptr_ba43, unique_ptr_bb18,
    unique_ptr_c1da, unique_ptr_c98e, unique_ptr_cc0d, unique_ptr_ce03, unique_ptr_cebc, unique_ptr_cf8b,
    unique_ptr_d2eb, unique_ptr_d8e0, unique_ptr_dcdc, unique_ptr_dced, unique_ptr_dfb2, unique_ptr_e057,
    unique_ptr_e096, unique_ptr_e0a4, unique_ptr_e3f7, unique_ptr_e4e7, unique_ptr_e690, unique_ptr_e6ea,
    unique_ptr_e6f1, unique_ptr_e8b5, unique_ptr_e964, unique_ptr_ea5f, unique_ptr_ec3a, unique_ptr_ec89,
    unique_ptr_ed2d, unique_ptr_f0e1, unique_ptr_f186, unique_ptr_f36b, unique_ptr_f48c, unique_ptr_f4fa,
    unique_ptr_f9b9, unique_ptr_f9f2, unique_ptr_fd85, unique_ptr_fde1, unique_ptr_fe1f, unique_ptr_ff0d,
    unique_ptr_ffed,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    CmpEQImpl_u16, CmpEQImpl_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_eb435, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::codegen::machine_type::{ElementSizeLog2Of, MachineRepresentation, MachineType, machine_representation};
use crate::src::copies::base::logging::CmpEQImpl_u16_usize;
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kAtomicPrefix, kExprDrop, kExprI32Const, kExprI32ConvertI64, kExprI64AtomicAdd, kExprI64AtomicAdd16U,
    kExprI64AtomicAdd32U, kExprI64AtomicAdd8U, kExprI64AtomicAnd, kExprI64AtomicAnd16U, kExprI64AtomicAnd32U,
    kExprI64AtomicAnd8U, kExprI64AtomicCompareExchange, kExprI64AtomicCompareExchange16U,
    kExprI64AtomicCompareExchange32U, kExprI64AtomicCompareExchange8U, kExprI64AtomicExchange,
    kExprI64AtomicExchange16U, kExprI64AtomicExchange32U, kExprI64AtomicExchange8U, kExprI64AtomicLoad,
    kExprI64AtomicLoad16U, kExprI64AtomicLoad32U, kExprI64AtomicLoad8U, kExprI64AtomicOr, kExprI64AtomicOr16U,
    kExprI64AtomicOr32U, kExprI64AtomicOr8U, kExprI64AtomicStore, kExprI64AtomicStore16U, kExprI64AtomicStore32U,
    kExprI64AtomicStore8U, kExprI64AtomicSub, kExprI64AtomicSub16U, kExprI64AtomicSub32U, kExprI64AtomicSub8U,
    kExprI64AtomicXor, kExprI64AtomicXor16U, kExprI64AtomicXor32U, kExprI64AtomicXor8U, kExprI64Const, kExprI64Eq,
    kExprI64Eqz, kExprI64Ror, kExprLocalGet,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_u32_usize_usize, CommonWasmRunner_usize_usize_usize, TestExecutionTier, TestingModuleBuilder,
    WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_43501, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_u8_u32, CmpEQImpl_u8_usize};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_atomics_utils::{
    Add_u16, Add_u32, Add_u8, Add_usize, And_u16, And_u32, And_u8, And_usize, CompareExchange_u16, CompareExchange_u32,
    CompareExchange_u8, CompareExchange_usize, Exchange_u16, Exchange_u32, Exchange_u8, Exchange_usize, Or_u16, Or_u32,
    Or_u8, Or_usize, Sub_u16, Sub_u32, Sub_u8, Sub_usize, Xor_u16, Xor_u32, Xor_u8, Xor_usize,
};
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_u32_usize_usize, WasmRunner_usize_usize_usize, wasm_WasmRunner_2f23b,
    wasm_WasmRunner_97b6d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d8e0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_d8e0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test>::internal_new_de3df(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6f1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_e6f1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test>::internal_new_42c46(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_acdd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_acdd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test,
                >::internal_new_b2a43());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test),
    pub Setup:
        unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c24);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_6c24::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test>::internal_new_85fb4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c7f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_0c7f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test>::internal_new_a29ae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7471_87471);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            __Cr_unique_ptr_7471_87471::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test>::internal_new_21a13(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76d0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_76d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test>::internal_new_9a1ab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e259_0e259);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            __Cr_unique_ptr_e259_0e259::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test>::internal_new_81b55(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ef8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_0ef8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test,
                >::internal_new_96935());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f186);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_f186::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test>::internal_new_f799c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a8b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_7a8b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test>::internal_new_c988b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_92ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_92ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test>::internal_new_cfa74(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAdd(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicAdd, Some(Add_usize));
}

pub unsafe fn RunWasm_I64AtomicAnd(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicAnd, Some(And_usize));
}

pub unsafe fn RunWasm_I64AtomicExchange(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicExchange, Some(Exchange_usize));
}

pub unsafe fn RunWasm_I64AtomicOr(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicOr, Some(Or_usize));
}

pub unsafe fn RunWasm_I64AtomicSub(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicSub, Some(Sub_usize));
}

pub unsafe fn RunWasm_I64AtomicXor(execution_tier: TestExecutionTier) {
    RunU64BinOp(execution_tier, kExprI64AtomicXor, Some(Xor_usize));
}

pub unsafe fn RunU32BinOp(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u32, u32) -> u32>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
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
            let _cmp = CmpEQImpl_usize(
                initial,
                wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                    j as usize,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bb4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAdd32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_2bb4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test>::internal_new_e5596(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ffed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAnd32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_ffed::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test>::internal_new_78b31(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07bf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicExchange32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_07bf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test,
                >::internal_new_3c966());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7d51);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicOr32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_7d51::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test>::internal_new_2702b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5107);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicSub32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_5107::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test>::internal_new_0d54e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8fe1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicXor32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_8fe1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test>::internal_new_5e246(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7f46_87f46);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAdd32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            __Cr_unique_ptr_7f46_87f46::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test,
                >::internal_new_03d66());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b873);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAnd32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_b873::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test,
                >::internal_new_430a4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ea4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicExchange32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_1ea4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test,
                >::internal_new_5343d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0253);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicOr32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_0253::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test>::internal_new_732e8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ad17_ead17);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicSub32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            __Cr_unique_ptr_ad17_ead17::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test,
                >::internal_new_be07f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc0d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicXor32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_cc0d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test,
                >::internal_new_12f63());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAdd32U(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI64AtomicAdd32U, Some(Add_u32));
}

pub unsafe fn RunWasm_I64AtomicAnd32U(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI64AtomicAnd32U, Some(And_u32));
}

pub unsafe fn RunWasm_I64AtomicExchange32U(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI64AtomicExchange32U, Some(Exchange_u32));
}

pub unsafe fn RunWasm_I64AtomicOr32U(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI64AtomicOr32U, Some(Or_u32));
}

pub unsafe fn RunWasm_I64AtomicSub32U(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI64AtomicSub32U, Some(Sub_u32));
}

pub unsafe fn RunWasm_I64AtomicXor32U(execution_tier: TestExecutionTier) {
    RunU32BinOp(execution_tier, kExprI64AtomicXor32U, Some(Xor_u32));
}

pub unsafe fn RunU16BinOp(
    tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, tier);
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
            let _cmp = CmpEQImpl_u16_usize(
                initial,
                wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                    j as usize,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_18d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAdd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_18d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test>::internal_new_c4198(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAnd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_c1da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test>::internal_new_a11d2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e42);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_7e42::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test,
                >::internal_new_03a5b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2080);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicOr16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_2080::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test>::internal_new_7dd94(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3284);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicSub16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_3284::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test>::internal_new_9e902(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a02e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicXor16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_a02e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test>::internal_new_d5650(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2225);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAdd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_2225::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test,
                >::internal_new_a2030());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4ea9_24ea9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAnd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            __Cr_unique_ptr_4ea9_24ea9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test,
                >::internal_new_1ddbf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9728);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_9728::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test,
                >::internal_new_d4677());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b278);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicOr16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_b278::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test>::internal_new_72746(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e964);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicSub16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_e964::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test,
                >::internal_new_13001());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dcdc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicXor16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_dcdc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test,
                >::internal_new_0bf02());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAdd16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI64AtomicAdd16U, Some(Add_u16));
}

pub unsafe fn RunWasm_I64AtomicAnd16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI64AtomicAnd16U, Some(And_u16));
}

pub unsafe fn RunWasm_I64AtomicExchange16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI64AtomicExchange16U, Some(Exchange_u16));
}

pub unsafe fn RunWasm_I64AtomicOr16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI64AtomicOr16U, Some(Or_u16));
}

pub unsafe fn RunWasm_I64AtomicSub16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI64AtomicSub16U, Some(Sub_u16));
}

pub unsafe fn RunWasm_I64AtomicXor16U(execution_tier: TestExecutionTier) {
    RunU16BinOp(execution_tier, kExprI64AtomicXor16U, Some(Xor_u16));
}

pub unsafe fn RunU8BinOp(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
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
            let _cmp = CmpEQImpl_u8_usize(
                initial,
                wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                    j as usize,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7293);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAdd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_7293::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test>::internal_new_26956(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a664);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAnd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_a664::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test>::internal_new_f5fc6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e4c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_1e4c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test,
                >::internal_new_7ad39());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a97c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_a97c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test>::internal_new_bd22d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOr8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1820);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicSub8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_1820::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test>::internal_new_2eba8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3928_53928);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicXor8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            __Cr_unique_ptr_3928_53928::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test>::internal_new_7ecde(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXor8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAdd8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a1b3_5a1b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAdd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            __Cr_unique_ptr_a1b3_5a1b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test>::internal_new_c0636(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAdd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAnd8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e057);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAnd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_e057::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test>::internal_new_721e2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAnd8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchange8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_fd85::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test,
                >::internal_new_30a5f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOr8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e01e_de01e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            __Cr_unique_ptr_e01e_de01e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test>::internal_new_53b49(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOr8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5570);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicSub8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_5570::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test>::internal_new_8b561(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXor8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cebc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicXor8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_cebc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test>::internal_new_7cfd2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXor8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAdd8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI64AtomicAdd8U, Some(Add_u8));
}

pub unsafe fn RunWasm_I64AtomicAnd8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI64AtomicAnd8U, Some(And_u8));
}

pub unsafe fn RunWasm_I64AtomicExchange8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI64AtomicExchange8U, Some(Exchange_u8));
}

pub unsafe fn RunWasm_I64AtomicOr8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI64AtomicOr8U, Some(Or_u8));
}

pub unsafe fn RunWasm_I64AtomicSub8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI64AtomicSub8U, Some(Sub_u8));
}

pub unsafe fn RunWasm_I64AtomicXor8U(execution_tier: TestExecutionTier) {
    RunU8BinOp(execution_tier, kExprI64AtomicXor8U, Some(Xor_u8));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_612f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_612f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test,
                >::internal_new_b9456());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff0d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_ff0d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test,
                >::internal_new_90f4a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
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
                CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                    r as *mut CommonWasmRunner_usize_usize_usize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial == r.Call(i, j)");
            let expected = CompareExchange_usize(initial, i, j);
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9ae5_e9ae5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                147,
            ),
            __Cr_unique_ptr_9ae5_e9ae5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test,
                >::internal_new_364b9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_521c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_521c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test,
                >::internal_new_81719());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange32U(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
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
                kExprI64AtomicCompareExchange32U as u8,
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
            let _cmp = CmpEQImpl_usize(
                initial,
                CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                    r as *mut CommonWasmRunner_usize_usize_usize,
                    i as usize,
                    j as usize,
                ),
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_728c_1728c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                167,
            ),
            __Cr_unique_ptr_728c_1728c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test,
                >::internal_new_a623a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f90);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_6f90::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test,
                >::internal_new_15089());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange16U(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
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
                kExprI64AtomicCompareExchange16U as u8,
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
            let _cmp = CmpEQImpl_u16_usize(
                initial,
                CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                    r as *mut CommonWasmRunner_usize_usize_usize,
                    i as usize,
                    j as usize,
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed2d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                187,
            ),
            unique_ptr_ed2d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test,
                >::internal_new_9cb08());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_649d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                187,
            ),
            unique_ptr_649d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test,
                >::internal_new_d6ffb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange8U(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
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
                kExprI64AtomicCompareExchange8U as u8,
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
            let _cmp = CmpEQImpl_u8_usize(
                initial,
                CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                    r as *mut CommonWasmRunner_usize_usize_usize,
                    i as usize,
                    j as usize,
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange8UPreservesExpected(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_254d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                228,
            ),
            unique_ptr_254d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test,
                >::internal_new_76a56());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange8UPreservesExpected(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                228,
            ),
            unique_ptr_99d9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test,
                >::internal_new_96e9f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange8UPreservesExpected(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<u8>()) as u32,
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
                kExprI64AtomicCompareExchange8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i as u8;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let replacement = j as u8;
            TestingModuleBuilder::WriteMemory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_usize_usize(
                i,
                CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                    r as *mut CommonWasmRunner_usize_usize_usize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == r.Call(i, j)");
            let expected = CompareExchange_u8(initial, i as u8, replacement);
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange16UPreservesExpected(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a26e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_a26e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test,
                >::internal_new_39b81());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub TearDown:
        unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub TestBody:
        unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange16UPreservesExpected(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_test_info_()
{
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f48c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_f48c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test,
                >::internal_new_44bf0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange16UPreservesExpected(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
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
                kExprI64AtomicCompareExchange16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i as u16;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let replacement = j as u16;
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_usize_usize(
                i,
                CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                    r as *mut CommonWasmRunner_usize_usize_usize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == r.Call(i, j)");
            let expected = CompareExchange_u16(initial, i as u16, replacement);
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange32UPreservesExpected(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9f2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                230,
            ),
            unique_ptr_f9f2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test,
                >::internal_new_65b5b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub TearDown:
        unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub TestBody:
        unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange32UPreservesExpected(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_test_info_()
{
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec3a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                230,
            ),
            unique_ptr_ec3a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test,
                >::internal_new_1ce97());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange32UPreservesExpected(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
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
                kExprI64AtomicCompareExchange32U as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let initial = i as u32;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let replacement = j as u32;
            TestingModuleBuilder::WriteMemory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = CmpEQImpl_usize_usize(
                i,
                CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                    r as *mut CommonWasmRunner_usize_usize_usize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == r.Call(i, j)");
            let expected = CompareExchange_u32(initial, i as u32, replacement);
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a54b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            unique_ptr_a54b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test>::internal_new_f3817(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfb2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            unique_ptr_dfb2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test>::internal_new_174f6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoad(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        TestingModuleBuilder::WriteMemory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = CmpEQImpl_usize_usize(
            expected,
            wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(r as *mut wasm_CommonWasmRunner_43501<usize>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_38f1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoad32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_38f1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test,
                >::internal_new_b3e54());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3394);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoad32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_3394::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test,
                >::internal_new_19e33());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoad32U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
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
                kExprI64AtomicLoad32U as u8,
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
        let _cmp = CmpEQImpl_usize(
            expected,
            wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(r as *mut wasm_CommonWasmRunner_43501<usize>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f51f_bf51f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                263,
            ),
            __Cr_unique_ptr_f51f_bf51f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test,
                >::internal_new_c3496());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e8b5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                263,
            ),
            unique_ptr_e8b5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test,
                >::internal_new_b991a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoad16U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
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
                kExprI64AtomicLoad16U as u8,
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
        let _cmp = CmpEQImpl_u16_usize(
            expected,
            wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(r as *mut wasm_CommonWasmRunner_43501<usize>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9377);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    278,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                278,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                278,
            ),
            unique_ptr_9377::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test>::internal_new_b7d37(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoad8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe1f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    278,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                278,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                278,
            ),
            unique_ptr_fe1f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test,
                >::internal_new_44b52());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoad8U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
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
                kExprI64AtomicLoad8U as u8,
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
        let _cmp = CmpEQImpl_u8_usize(
            expected,
            wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(r as *mut wasm_CommonWasmRunner_43501<usize>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf8b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicStoreLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    292,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                292,
            ),
            unique_ptr_cf8b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test,
                >::internal_new_832bb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicStoreLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    292,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                292,
            ),
            unique_ptr_f4fa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test,
                >::internal_new_96021());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicStoreLoad(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI64AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        let _cmp = CmpEQImpl_usize_usize(
            expected,
            wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                i,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i)");
        let _cmp = CmpEQImpl_usize_usize(
            expected,
            TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad32U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ff1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicStoreLoad32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                311,
            ),
            unique_ptr_7ff1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test,
                >::internal_new_3e43a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad32U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d98c_7d98c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicStoreLoad32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                311,
            ),
            __Cr_unique_ptr_d98c_7d98c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test,
                >::internal_new_3202e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicStoreLoad32U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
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
                kExprI64AtomicStore32U as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI64AtomicLoad32U as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        let _cmp = CmpEQImpl_usize(
            expected,
            wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                i as usize,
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad16U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8061);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicStoreLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_8061::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test,
                >::internal_new_e7862());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad16U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a097);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicStoreLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_a097::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test,
                >::internal_new_c6e37());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicStoreLoad16U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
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
                kExprI64AtomicStore16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI64AtomicLoad16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let range_1 = ValueHelper::uint16_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        let _cmp = CmpEQImpl_u16_usize(
            expected,
            wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                i as usize,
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicStoreLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    349,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                349,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                349,
            ),
            unique_ptr_9d9a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test,
                >::internal_new_ecb59());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoad8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95e4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicStoreLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    349,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                349,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                349,
            ),
            unique_ptr_95e4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test,
                >::internal_new_32ed6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicStoreLoad8U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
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
                kExprI64AtomicStore8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI64AtomicLoad8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let range_1 = ValueHelper::uint8_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = i;
        let _cmp = CmpEQImpl_u8_usize(
            expected,
            wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                i as usize,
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

/// Drop tests verify atomic operations are run correctly when the
/// entire 64-bit output is optimized out
pub unsafe fn RunDropTest(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    op: Option<unsafe fn(usize, usize) -> usize>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = CmpEQImpl_usize_usize(
        local,
        wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
            r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"local == r.Call(local)");
    let expected: usize = rt::known(op)(initial, local);
    let _cmp = CmpEQImpl_usize_usize(
        expected,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82d5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAddDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_82d5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test,
                >::internal_new_3c7d4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAndDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6bc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAndDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_b6bc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test,
                >::internal_new_a9668());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAndDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchangeDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1254);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicExchangeDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_1254::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test,
                >::internal_new_9b94c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOrDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fcb2_4fcb2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicOrDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            __Cr_unique_ptr_fcb2_4fcb2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test>>(
                    TestFactoryImpl::<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test>::internal_new_2c973(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicOrDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSubDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cf93_7cf93);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicSubDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            __Cr_unique_ptr_cf93_7cf93::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test,
                >::internal_new_6ec0f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSubDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXorDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4680);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicXorDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_4680::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test,
                >::internal_new_d631e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicXorDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b504_ab504);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAddDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            __Cr_unique_ptr_b504_ab504::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test,
                >::internal_new_f7044());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAndDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_24c5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAndDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_24c5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test,
                >::internal_new_5b8d4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAndDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchangeDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dced);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicExchangeDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_dced::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test,
                >::internal_new_fe05a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicOrDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicOrDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_ec89::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test,
                >::internal_new_e1fa7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicOrDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSubDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b70);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicSubDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_9b70::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test,
                >::internal_new_1a28b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSubDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicXorDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9991);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicXorDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_9991::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test,
                >::internal_new_05735());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicXorDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAddDrop(execution_tier: TestExecutionTier) {
    RunDropTest(execution_tier, kExprI64AtomicAdd, Some(Add_usize));
}

pub unsafe fn RunWasm_I64AtomicAndDrop(execution_tier: TestExecutionTier) {
    RunDropTest(execution_tier, kExprI64AtomicAnd, Some(And_usize));
}

pub unsafe fn RunWasm_I64AtomicExchangeDrop(execution_tier: TestExecutionTier) {
    RunDropTest(execution_tier, kExprI64AtomicExchange, Some(Exchange_usize));
}

pub unsafe fn RunWasm_I64AtomicOrDrop(execution_tier: TestExecutionTier) {
    RunDropTest(execution_tier, kExprI64AtomicOr, Some(Or_usize));
}

pub unsafe fn RunWasm_I64AtomicSubDrop(execution_tier: TestExecutionTier) {
    RunDropTest(execution_tier, kExprI64AtomicSub, Some(Sub_usize));
}

pub unsafe fn RunWasm_I64AtomicXorDrop(execution_tier: TestExecutionTier) {
    RunDropTest(execution_tier, kExprI64AtomicXor, Some(Xor_usize));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub16UDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_19e5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicSub16UDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    394,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                394,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                394,
            ),
            unique_ptr_19e5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test,
                >::internal_new_50012());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicSub16UDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicSub16UDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e37);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicSub16UDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    394,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                394,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                394,
            ),
            unique_ptr_8e37::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test,
                >::internal_new_83415());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicSub16UDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicSub16UDrop(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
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
                kExprI64AtomicSub16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let initial: u16 = 7;
    let local: u16 = 0xffe0;
    TestingModuleBuilder::WriteMemory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0), initial);
    let _cmp = CmpEQImpl_u16_usize(
        local,
        wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
            r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
            local as usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"local == r.Call(local)");
    let expected = Sub_u16(initial, local);
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        expected,
        TestingModuleBuilder::ReadMemory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchangeDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7e9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchangeDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                412,
            ),
            unique_ptr_b7e9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test,
                >::internal_new_a762e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchangeDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6409_36dbe0bee1886409);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchangeDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                412,
            ),
            __Cr_unique_ptr_6409_36dbe0bee1886409::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test,
                >::internal_new_923fe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchangeDrop(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprDrop as u8,
                kExprLocalGet as u8,
                1,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = CmpEQImpl_usize_usize(
        local,
        CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            initial,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"local == r.Call(initial, local)");
    let expected = CompareExchange_usize(initial, initial, local);
    let _cmp = CmpEQImpl_usize_usize(
        expected,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoadDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a0b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicStoreLoadDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    429,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                429,
            ),
            unique_ptr_6a0b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test,
                >::internal_new_e2eaa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicStoreLoadDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicStoreLoadDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4fcb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicStoreLoadDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    429,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                429,
            ),
            unique_ptr_4fcb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test,
                >::internal_new_923a8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicStoreLoadDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicStoreLoadDrop(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                0u8,
                kAtomicPrefix as u8,
                kExprI64AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kAtomicPrefix as u8,
                kExprI64AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprDrop as u8,
                kExprLocalGet as u8,
                1u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    let store_value: usize = 0x1111111111111111;
    let expected: usize = 0xC0DE;
    let _cmp = CmpEQImpl_usize_usize(
        expected,
        CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            store_value,
            expected,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == r.Call(store_value, expected)");
    let _cmp = CmpEQImpl_usize_usize(
        store_value,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"store_value == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddConvertDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fde1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAddConvertDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    447,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                447,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                447,
            ),
            unique_ptr_fde1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test,
                >::internal_new_a98eb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddConvertDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddConvertDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0b4b_00b4b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAddConvertDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    447,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                447,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                447,
            ),
            __Cr_unique_ptr_0b4b_00b4b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test,
                >::internal_new_e401d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddConvertDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAddConvertDrop(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
    wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicAdd as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprI32ConvertI64 as u8,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = CmpEQImpl_usize_usize(
        local,
        wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
            r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"local == r.Call(local)");
    let expected = Add_usize(initial, local);
    let _cmp = CmpEQImpl_usize_usize(
        expected,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoadConvertDrop(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0893_50893);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoadConvertDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                465,
            ),
            __Cr_unique_ptr_0893_50893::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test,
                >::internal_new_c81c5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadConvertDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoadConvertDrop(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a91);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoadConvertDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_5a91::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test,
                >::internal_new_1033b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadConvertDrop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoadConvertDrop(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, usize>);
    wasm_WasmRunner_97b6d::<u32, usize>::wasm_ctor_TestExecutionTier_91_0591d(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let initial: usize = 0x1111222233334444;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        initial as u32,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            initial,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(initial) == r.Call(initial)");
}

/// Convert tests verify atomic operations are run correctly when the
/// upper half of the 64-bit output is optimized out
pub unsafe fn RunConvertTest(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    op: Option<unsafe fn(usize, usize) -> usize>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, usize>);
    wasm_WasmRunner_97b6d::<u32, usize>::wasm_ctor_TestExecutionTier_91_0591d(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 9] as *const u8,
            __size_: 9,
        },
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        initial as u32,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(initial) == r.Call(local)");
    let expected: usize = rt::known(op)(initial, local);
    let _cmp = CmpEQImpl_usize_usize(
        expected,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertAdd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4fe7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConvertAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_4fe7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test,
                >::internal_new_bb1ba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertAnd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0a4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConvertAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_e0a4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test,
                >::internal_new_5c882());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConvertExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_f0e1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test,
                >::internal_new_f483a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertOr(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_58c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConvertOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_58c7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test,
                >::internal_new_82ea1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertSub(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abc6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConvertSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_abc6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test,
                >::internal_new_24cfa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertXor(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e096);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConvertXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_e096::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test,
                >::internal_new_c0fee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertAdd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConvertAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_9e06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test,
                >::internal_new_9e231());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertAnd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f22);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConvertAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_3f22::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test,
                >::internal_new_d997e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConvertExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_ad06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test,
                >::internal_new_eb64b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertOr(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConvertOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_ea5f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test,
                >::internal_new_ab6d0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertSub(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a6de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConvertSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_a6de::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test,
                >::internal_new_b8805());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertXor(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4622_34622);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConvertXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                502,
            ),
            __Cr_unique_ptr_4622_34622::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test,
                >::internal_new_5c210());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicConvertAdd(execution_tier: TestExecutionTier) {
    RunConvertTest(execution_tier, kExprI64AtomicAdd, Some(Add_usize));
}

pub unsafe fn RunWasm_I64AtomicConvertAnd(execution_tier: TestExecutionTier) {
    RunConvertTest(execution_tier, kExprI64AtomicAnd, Some(And_usize));
}

pub unsafe fn RunWasm_I64AtomicConvertExchange(execution_tier: TestExecutionTier) {
    RunConvertTest(execution_tier, kExprI64AtomicExchange, Some(Exchange_usize));
}

pub unsafe fn RunWasm_I64AtomicConvertOr(execution_tier: TestExecutionTier) {
    RunConvertTest(execution_tier, kExprI64AtomicOr, Some(Or_usize));
}

pub unsafe fn RunWasm_I64AtomicConvertSub(execution_tier: TestExecutionTier) {
    RunConvertTest(execution_tier, kExprI64AtomicSub, Some(Sub_usize));
}

pub unsafe fn RunWasm_I64AtomicConvertXor(execution_tier: TestExecutionTier) {
    RunConvertTest(execution_tier, kExprI64AtomicXor, Some(Xor_usize));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertCompareExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0074);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConvertCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    505,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                505,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                505,
            ),
            unique_ptr_0074::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test,
                >::internal_new_70a3f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConvertCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConvertCompareExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConvertCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    505,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                505,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                505,
            ),
            unique_ptr_7b9f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test,
                >::internal_new_d9295());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConvertCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicConvertCompareExchange(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_usize_usize);
    WasmRunner_u32_usize_usize::wasm_ctor_TestExecutionTier_91_a46ae(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        initial as u32,
        CommonWasmRunner_u32_usize_usize::wasm_Call_usize_usize_491e8(
            r as *mut CommonWasmRunner_u32_usize_usize,
            initial,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(initial) == r.Call(initial, local)");
    let expected = CompareExchange_usize(initial, initial, local);
    let _cmp = CmpEQImpl_usize_usize(
        expected,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory(&memory[0])");
}

/// The WASM_I64_EQ operation is used here to test that the index node
/// is lowered correctly.
pub unsafe fn RunNonConstIndexTest(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    op: Option<unsafe fn(usize, usize) -> usize>,
    rep: MachineRepresentation,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<u32, usize>);
    wasm_WasmRunner_97b6d::<u32, usize>::wasm_ctor_TestExecutionTier_91_0591d(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Eq as u8,
                kExprLocalGet as u8,
                0u8,
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(rep) as u8,
                0u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 30] as *const u8,
            __size_: 30,
        },
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x5555666677778888;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        initial as u32,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(initial) == r.Call(local)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        rt::known(op)(initial, local) as u32,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0))
            as u32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<uint32_t>(op(initial, local)) == static_cast<uint32_t>(r.builder().ReadMemory(&memory[0]))"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAddNarrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexAddNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_2bfc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test,
                >::internal_new_aae2e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAddNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAndNarrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_054a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexAndNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_054a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test,
                >::internal_new_3446d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAndNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicConstIndexExchangeNarrow(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ee0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_8ee0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test,
                >::internal_new_621db());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexOrNarrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d5a9_0d5a9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexOrNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            __Cr_unique_ptr_d5a9_0d5a9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test,
                >::internal_new_1ca35());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOrNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexSubNarrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4c5b_64c5b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexSubNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            __Cr_unique_ptr_4c5b_64c5b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test,
                >::internal_new_ed8ca());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSubNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexXorNarrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2940);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexXorNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_2940::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test,
                >::internal_new_0b98a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXorNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAddNarrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_62ba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexAddNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_62ba::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test,
                >::internal_new_3da23());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAddNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAndNarrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e412_8e412);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexAndNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            __Cr_unique_ptr_e412_8e412::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test,
                >::internal_new_ac72e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAndNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicConstIndexExchangeNarrow(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2820);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_2820::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test,
                >::internal_new_3726b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexOrNarrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e690);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexOrNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_e690::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test,
                >::internal_new_0b62c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOrNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexSubNarrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce03);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexSubNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_ce03::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test,
                >::internal_new_113b0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSubNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexXorNarrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e3f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexXorNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_e3f7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test,
                >::internal_new_90a34());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXorNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicConstIndexAddNarrow(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicAdd32U, Some(Add_usize), machine_representation::kWord32);
}

pub unsafe fn RunWasm_I64AtomicConstIndexAndNarrow(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicAnd32U, Some(And_usize), machine_representation::kWord32);
}

pub unsafe fn RunWasm_I64AtomicConstIndexExchangeNarrow(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(
        execution_tier,
        kExprI64AtomicExchange32U,
        Some(Exchange_usize),
        machine_representation::kWord32,
    );
}

pub unsafe fn RunWasm_I64AtomicConstIndexOrNarrow(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicOr32U, Some(Or_usize), machine_representation::kWord32);
}

pub unsafe fn RunWasm_I64AtomicConstIndexSubNarrow(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicSub32U, Some(Sub_usize), machine_representation::kWord32);
}

pub unsafe fn RunWasm_I64AtomicConstIndexXorNarrow(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicXor32U, Some(Xor_usize), machine_representation::kWord32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAdd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_582e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_582e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test,
                >::internal_new_b9ab1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAnd(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_92d9_192d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            __Cr_unique_ptr_92d9_192d9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test,
                >::internal_new_bf52c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexExchange(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ba2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_1ba2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test,
                >::internal_new_c4836());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexOr(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7910);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_7910::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test,
                >::internal_new_3ca9b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexSub(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_26a6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test,
                >::internal_new_10f63());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexXor(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_90ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicConstIndexXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_90ce::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test,
                >::internal_new_1be33());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicConstIndexXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAdd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6ea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_e6ea::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test,
                >::internal_new_7ba80());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexAnd(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ca2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_3ca2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test,
                >::internal_new_29b95());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexExchange(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1492);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_1492::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test,
                >::internal_new_5cd9f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexOr(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_56b3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test,
                >::internal_new_4d6c8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexSub(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67ed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_67ed::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test,
                >::internal_new_c6c29());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexSub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicConstIndexXor(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_04c8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicConstIndexXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_04c8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test,
                >::internal_new_3bf84());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicConstIndexXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicConstIndexAdd(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicAdd, Some(Add_usize), machine_representation::kWord64);
}

pub unsafe fn RunWasm_I64AtomicConstIndexAnd(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicAnd, Some(And_usize), machine_representation::kWord64);
}

pub unsafe fn RunWasm_I64AtomicConstIndexExchange(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicExchange, Some(Exchange_usize), machine_representation::kWord64);
}

pub unsafe fn RunWasm_I64AtomicConstIndexOr(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicOr, Some(Or_usize), machine_representation::kWord64);
}

pub unsafe fn RunWasm_I64AtomicConstIndexSub(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicSub, Some(Sub_usize), machine_representation::kWord64);
}

pub unsafe fn RunWasm_I64AtomicConstIndexXor(execution_tier: TestExecutionTier) {
    RunNonConstIndexTest(execution_tier, kExprI64AtomicXor, Some(Xor_usize), machine_representation::kWord64);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicNonConstIndexCompareExchangeNarrow(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba43);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                560,
            ),
            unique_ptr_ba43::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test,
                >::internal_new_f1363());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicNonConstIndexCompareExchangeNarrow(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_606d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                560,
            ),
            unique_ptr_606d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test,
                >::internal_new_7b777());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicNonConstIndexCompareExchangeNarrow(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_usize_usize);
    WasmRunner_u32_usize_usize::wasm_ctor_TestExecutionTier_91_a46ae(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Eq as u8,
                kExprLocalGet as u8,
                0u8,
                kExprLocalGet as u8,
                1u8,
                kAtomicPrefix as u8,
                kExprI64AtomicCompareExchange16U as u8,
                ElementSizeLog2Of(machine_representation::kWord16) as u8,
                0u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 32] as *const u8,
            __size_: 32,
        },
    );
    let initial: usize = 0x4444333322221111;
    let local: usize = 0x9999888877776666;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = CmpEQImpl_u16(
        initial as u16,
        CommonWasmRunner_u32_usize_usize::wasm_Call_usize_usize_491e8(
            r as *mut CommonWasmRunner_u32_usize_usize,
            initial,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint16_t>(initial) == r.Call(initial, local)");
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        CompareExchange_usize(initial, initial, local) as u16,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0))
            as u16,
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint16_t>(CompareExchange(initial, initial, local)) == static_cast<uint16_t>(r.builder().ReadMemory(&memory[0]))");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicNonConstIndexCompareExchange(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_66f0_466f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                577,
            ),
            __Cr_unique_ptr_66f0_466f0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test,
                >::internal_new_faecc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicNonConstIndexCompareExchange(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0edf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_0edf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test,
                >::internal_new_cb5cd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicNonConstIndexCompareExchange(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_usize_usize);
    WasmRunner_u32_usize_usize::wasm_ctor_TestExecutionTier_91_a46ae(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Eq as u8,
                kExprLocalGet as u8,
                0u8,
                kExprLocalGet as u8,
                1u8,
                kAtomicPrefix as u8,
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 32] as *const u8,
            __size_: 32,
        },
    );
    let initial: usize = 4444333322221111;
    let local: usize = 0x9999888877776666;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        initial as u32,
        CommonWasmRunner_u32_usize_usize::wasm_Call_usize_usize_491e8(
            r as *mut CommonWasmRunner_u32_usize_usize,
            initial,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(initial) == r.Call(initial, local)");
    let _cmp = CmpEQImpl_usize_usize(
        CompareExchange_usize(initial, initial, local),
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"CompareExchange(initial, initial, local) == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicNonConstIndexLoad8U(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicNonConstIndexLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_1e57::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test,
                >::internal_new_bb736());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicNonConstIndexLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicNonConstIndexLoad8U(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bd8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicNonConstIndexLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_7bd8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test,
                >::internal_new_cefef());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicNonConstIndexLoad8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicNonConstIndexLoad8U(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Eq as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicLoad8U as u8,
                ElementSizeLog2Of(machine_representation::kWord8) as u8,
                0u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 28] as *const u8,
            __size_: 28,
        },
    );
    let expected: usize = 0xffffeeeeddddcccc;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        expected,
    );
    let _cmp = CmpEQImpl_u8_u32(
        expected as u8,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint8_t>(expected) == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchangeFail(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5201);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchangeFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    608,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                608,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                608,
            ),
            unique_ptr_5201::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test,
                >::internal_new_0e60b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeFail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchangeFail(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9964_79964);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchangeFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    608,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                608,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                608,
            ),
            __Cr_unique_ptr_9964_79964::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test,
                >::internal_new_6e85f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeFail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchangeFail(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    let test: usize = 0x2222222222222222;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = CmpEQImpl_usize_usize(
        initial,
        CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            test,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"initial == r.Call(test, local)");
    // No memory change on failed compare exchange
    let _cmp = CmpEQImpl_usize_usize(
        initial,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"initial == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange32UFail(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c98e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange32UFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    625,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                625,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                625,
            ),
            unique_ptr_c98e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test,
                >::internal_new_1c381());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UFail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicCompareExchange32UFail(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange32UFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    625,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                625,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                625,
            ),
            unique_ptr_f9b9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test,
                >::internal_new_2ffc6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UFail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange32UFail(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                kExprI64AtomicCompareExchange32U as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let initial: usize = 0x1111222233334444;
    let test: usize = 0xffffffff;
    let local: usize = 0xeeeeeeee;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = CmpEQImpl_usize(
        initial as u32,
        CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            test,
            local,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(initial) == r.Call(test, local)");
    // No memory change on failed compare exchange
    let _cmp = CmpEQImpl_usize_usize(
        initial,
        TestingModuleBuilder::ReadMemory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, V8_Fatal, c"initial == r.builder().ReadMemory(&memory[0])");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicStoreNoConsideredEffectful(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7f8a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    641,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                641,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                641,
            ),
            unique_ptr_7f8a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test,
                >::internal_new_63f98());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicStoreNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicStoreNoConsideredEffectful(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e0a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    641,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                641,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                641,
            ),
            unique_ptr_5e0a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test,
                >::internal_new_39b6d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicStoreNoConsideredEffectful_Test {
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
    TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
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
                0u8,
                0u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Const as u8,
                (20 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((20isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((20isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicStore as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI64Eqz as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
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
    TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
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
                0u8,
                0u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Const as u8,
                (20 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((20isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((20isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                wasm_op as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprDrop as u8,
                kExprI64Eqz as u8,
            ] as *const [u8; 24] as *const u8,
            __size_: 24,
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicAddNoConsideredEffectful(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aeab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    667,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                667,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                667,
            ),
            unique_ptr_aeab::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test,
                >::internal_new_11c3f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AtomicAddNoConsideredEffectful(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ca8d_7ca8d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    667,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                667,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                667,
            ),
            __Cr_unique_ptr_ca8d_7ca8d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test,
                >::internal_new_2e976());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicAddNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AtomicAddNoConsideredEffectful(execution_tier: TestExecutionTier) {
    RunNoEffectTest(execution_tier, kExprI64AtomicAdd);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicExchangeNoConsideredEffectful(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    671,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                671,
            ),
            unique_ptr_3e15::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test,
                >::internal_new_af434());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicExchangeNoConsideredEffectful(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bcd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    671,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                671,
            ),
            unique_ptr_8bcd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test,
                >::internal_new_1038d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AtomicExchangeNoConsideredEffectful(execution_tier: TestExecutionTier) {
    RunNoEffectTest(execution_tier, kExprI64AtomicExchange);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicCompareExchangeNoConsideredEffectful(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09dc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    675,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                675,
            ),
            unique_ptr_09dc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test,
                >::internal_new_6ca86());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_AtomicCompareExchangeNoConsideredEffectful(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3430);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    675,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                675,
            ),
            unique_ptr_3430::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test,
                    >,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test,
                >::internal_new_d1c04());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful_Test {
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
    TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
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
                0u8,
                0u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (30 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((30isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((30isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprDrop as u8,
                kExprI64Eqz as u8,
            ] as *const [u8; 35] as *const u8,
            __size_: 35,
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
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoadUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a1c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    689,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                689,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                689,
            ),
            unique_ptr_a1c3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test,
                >::internal_new_adddc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoadUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6bd9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    689,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                689,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                689,
            ),
            unique_ptr_6bd9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test,
                >::internal_new_221e0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoadUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0x90abcdef,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x90abcdef == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoadUseOnlyHighWord(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e2d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    702,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                702,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                702,
            ),
            unique_ptr_9e2d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test,
                >::internal_new_d17a0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicLoadUseOnlyHighWord(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3615);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    702,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                702,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                702,
            ),
            unique_ptr_3615::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test,
                >::internal_new_fbfb8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicLoadUseOnlyHighWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicLoad as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI64Const as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Ror as u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x12345678,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x12345678 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f997_6f997);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAddUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    717,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                717,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                717,
            ),
            __Cr_unique_ptr_f997_6f997::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test,
                >::internal_new_31676());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9710);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAddUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    717,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                717,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                717,
            ),
            unique_ptr_9710::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test,
                >::internal_new_3d809());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAddUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicAdd as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0x90abcdef,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x90abcdef == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddUseOnlyHighWord(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_31a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicAddUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    731,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                731,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                731,
            ),
            unique_ptr_31a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test,
                >::internal_new_8424e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicAddUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicAddUseOnlyHighWord(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicAddUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    731,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                731,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                731,
            ),
            unique_ptr_59a8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test,
                >::internal_new_e06d6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicAddUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicAddUseOnlyHighWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicAdd as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI64Const as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Ror as u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 34] as *const u8,
            __size_: 34,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x12345678,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x12345678 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchangeUseOnlyLowWord(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c166_5c166);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                746,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                746,
            ),
            __Cr_unique_ptr_c166_5c166::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test,
                >::internal_new_e08fd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchangeUseOnlyLowWord(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f36b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                746,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                746,
            ),
            unique_ptr_f36b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test,
                >::internal_new_50330());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchangeUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                ((*memory.add(1) & ((1i32 << 7) - 1) as usize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                ((*memory.add(1) as isize >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 33] as *const u8,
            __size_: 33,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0x90abcdef,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x90abcdef == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchangeUseOnlyHighWord(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d2eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                760,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                760,
            ),
            unique_ptr_d2eb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test,
                >::internal_new_d7a0a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchangeUseOnlyHighWord(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb18);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                760,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                760,
            ),
            unique_ptr_bb18::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test,
                >::internal_new_f9a62());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchangeUseOnlyHighWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                ((*memory.add(1) & ((1i32 << 7) - 1) as usize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((*memory.add(1) as isize >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                ((*memory.add(1) as isize >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicCompareExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI64Const as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Ror as u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 45] as *const u8,
            __size_: 45,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x12345678,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x12345678 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchangeUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e4e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    776,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                776,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                776,
            ),
            unique_ptr_e4e7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test,
                >::internal_new_fdef9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchangeUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_acb8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    776,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                776,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                776,
            ),
            unique_ptr_acb8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test,
                >::internal_new_02e39());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicExchangeUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0x90abcdef,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x90abcdef == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AtomicExchangeUseOnlyHighWord(test_execution_tier::kLiftoff); }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2256);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    790,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                790,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                790,
            ),
            unique_ptr_2256::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test,
                >::internal_new_d8bfa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicExchangeUseOnlyHighWord(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26c5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    790,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                790,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                790,
            ),
            unique_ptr_26c5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test,
                >::internal_new_b264b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicExchangeUseOnlyHighWord(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::WriteMemory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicExchange as u8,
                ElementSizeLog2Of(machine_representation::kWord64) as u8,
                0u8,
                kExprI64Const as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Ror as u8,
                kExprI32ConvertI64 as u8,
            ] as *const [u8; 34] as *const u8,
            __size_: 34,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x12345678,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x12345678 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange32UZeroExtended(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_610c_e610c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    805,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                805,
            ),
            __Cr_unique_ptr_610c_e610c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test,
                >::internal_new_6eb2d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test),
    pub delete: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test),
    pub SetUp: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test),
    pub TearDown: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test),
    pub TestBody: unsafe fn(*mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test),
    pub Setup: unsafe fn(
        *mut RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_vtable {
        destroy: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test::dtor,
        delete: |p0| unsafe {
            RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_I64AtomicCompareExchange32UZeroExtended(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_test_info_() {
    *RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9b21_49b21);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    805,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                805,
            ),
            __Cr_unique_ptr_9b21_49b21::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test>,
                >(TestFactoryImpl::<
                    RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test,
                >::internal_new_18635());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmAtomics64Test_RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AtomicCompareExchange32UZeroExtended(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    *memory.add(1) = 0;
    TestingModuleBuilder::SetMemoryShared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that the high word of the expected value is cleared in the return
    // value.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x1234567800000000isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x1234567800000000isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x1234567800000000isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x1234567800000000isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x1234567800000000isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x1234567800000000isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x1234567800000000isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x1234567800000000isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x1234567800000000isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0isize >> 63) & ((1 << 7) - 1)) as u8,
                kAtomicPrefix as u8,
                kExprI64AtomicCompareExchange32U as u8,
                ElementSizeLog2Of(machine_representation::kWord32) as u8,
                0u8,
                kExprI64Eqz as u8,
            ] as *const [u8; 33] as *const u8,
            __size_: 33,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        1,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
}
