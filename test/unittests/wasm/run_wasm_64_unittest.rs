// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-64-unittest.cc

use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_02f6_d02f6, __Cr_unique_ptr_13a2_a13a2, __Cr_unique_ptr_24b4_224b4, __Cr_unique_ptr_24df_024df,
    __Cr_unique_ptr_2738_02738, __Cr_unique_ptr_2943_02943, __Cr_unique_ptr_29db_729db, __Cr_unique_ptr_318b_f318b,
    __Cr_unique_ptr_3252_93252, __Cr_unique_ptr_3555_fbd50bb732f13555, __Cr_unique_ptr_3585_63585,
    __Cr_unique_ptr_4cbc_94cbc, __Cr_unique_ptr_5736_35736, __Cr_unique_ptr_5c09_e5c09, __Cr_unique_ptr_5c65_85c65,
    __Cr_unique_ptr_5c91_55c91, __Cr_unique_ptr_5fc6_35fc6, __Cr_unique_ptr_7e10_d7e10, __Cr_unique_ptr_81ab_581ab,
    __Cr_unique_ptr_81d9_b81d9, __Cr_unique_ptr_82a1_182a1, __Cr_unique_ptr_837e_2837e, __Cr_unique_ptr_8462_78462,
    __Cr_unique_ptr_8fc3_b8fc3, __Cr_unique_ptr_98e5_c98e5, __Cr_unique_ptr_ba94_9ba94, __Cr_unique_ptr_cf9d_ecf9d,
    __Cr_unique_ptr_d5e6_3d5e6, __Cr_unique_ptr_e72c_ee72c, __Cr_unique_ptr_eb17_8eb17, __Cr_unique_ptr_fc9e_9fc9e,
    make_unique_T_712, unique_ptr_0254, unique_ptr_03bc, unique_ptr_041f, unique_ptr_06e1, unique_ptr_083a,
    unique_ptr_084e, unique_ptr_0b1b, unique_ptr_0d98, unique_ptr_1093, unique_ptr_131b, unique_ptr_168f,
    unique_ptr_1d7c, unique_ptr_1ea9, unique_ptr_2142, unique_ptr_214b, unique_ptr_2230, unique_ptr_22cf,
    unique_ptr_243d, unique_ptr_2618, unique_ptr_26da, unique_ptr_278c, unique_ptr_2ab2, unique_ptr_2c9b,
    unique_ptr_2d69, unique_ptr_2eec, unique_ptr_3261, unique_ptr_32e9, unique_ptr_36f0, unique_ptr_3978,
    unique_ptr_3aff, unique_ptr_3e4d, unique_ptr_3fc8, unique_ptr_3fda, unique_ptr_4068, unique_ptr_42ba,
    unique_ptr_4304, unique_ptr_4342, unique_ptr_43c8, unique_ptr_4706, unique_ptr_4958, unique_ptr_4ecf,
    unique_ptr_4eee, unique_ptr_4f2b, unique_ptr_522c, unique_ptr_5247, unique_ptr_54f1, unique_ptr_5917,
    unique_ptr_59be, unique_ptr_5a95, unique_ptr_60de, unique_ptr_6286, unique_ptr_62a2, unique_ptr_638e,
    unique_ptr_6410, unique_ptr_65a6, unique_ptr_6602, unique_ptr_664b, unique_ptr_6883, unique_ptr_6936,
    unique_ptr_6bf7, unique_ptr_6e01, unique_ptr_700a, unique_ptr_714d, unique_ptr_7204, unique_ptr_73c0,
    unique_ptr_77d0, unique_ptr_781e, unique_ptr_783c, unique_ptr_7a80, unique_ptr_7da0, unique_ptr_813e,
    unique_ptr_83ed, unique_ptr_841d, unique_ptr_85f0, unique_ptr_896c, unique_ptr_8a36, unique_ptr_8d97,
    unique_ptr_8dfe, unique_ptr_8e1f, unique_ptr_8ee6, unique_ptr_8f2b, unique_ptr_8ff0, unique_ptr_9237,
    unique_ptr_92fa, unique_ptr_93a2, unique_ptr_9430, unique_ptr_9476, unique_ptr_96d1, unique_ptr_97bc,
    unique_ptr_98e4, unique_ptr_9ab0, unique_ptr_9b55, unique_ptr_9b7c, unique_ptr_9bbd, unique_ptr_9f56,
    unique_ptr_a0c4, unique_ptr_a413, unique_ptr_a7c5, unique_ptr_a7f8, unique_ptr_a956, unique_ptr_a9e7,
    unique_ptr_aa34, unique_ptr_aaa6, unique_ptr_ad8b, unique_ptr_b2cd, unique_ptr_b2d8, unique_ptr_b3da,
    unique_ptr_b5bb, unique_ptr_b860, unique_ptr_ba05, unique_ptr_bc3d, unique_ptr_bec4, unique_ptr_bfb5,
    unique_ptr_c235, unique_ptr_c699, unique_ptr_cb1f, unique_ptr_ce27, unique_ptr_cf3a, unique_ptr_d42e,
    unique_ptr_d599, unique_ptr_d7f9, unique_ptr_d8ee, unique_ptr_dab0, unique_ptr_dc47, unique_ptr_dd06,
    unique_ptr_ddc4, unique_ptr_de3c, unique_ptr_de88, unique_ptr_e20e, unique_ptr_e2db, unique_ptr_e315,
    unique_ptr_e70a, unique_ptr_e843, unique_ptr_ea7d, unique_ptr_ec2a, unique_ptr_ecbd, unique_ptr_ed08,
    unique_ptr_eee2, unique_ptr_efac, unique_ptr_f44a, unique_ptr_f473, unique_ptr_f7c8, unique_ptr_fbb4,
    unique_ptr_fc0c, unique_ptr_fcf7, unique_ptr_fe37, unique_ptr_ff39,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::opaque::SharedFlagTag;
use crate::src::base::bits::{RotateLeft64, RotateRight64, SignedMulHigh64, UnsignedMulHigh64};
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::macros::{base_bit_cast_T_144_2b5b3, base_bit_cast_T_144_78137};
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_isize_f32, IsValueInRangeForNumericType_isize_f64,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_256_c0fd9;
use crate::src::codegen::machine_type::{MachineType, machine_representation, machine_semantic};
use crate::src::codegen::signature::{Signature, SignatureBuilder_FunctionSig_ValueType};
use crate::src::copies::base::logging::{CmpEQImpl_i32_isize, CmpEQImpl_isize_i32, CmpEQImpl_isize_isize};
use crate::src::copies::base::overflowing_math::{
    AddWithWraparound_isize, MulWithWraparound_isize, ShlWithWraparound_isize, SubWithWraparound_isize,
};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::wasm::value_type::{ValueType, kWasmFuncRef, kWasmI32, kWasmI64, kWasmVoid};
use crate::src::wasm::wasm_constants::{kVoidCode, kWasmPageSize};
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kExprBlock, kExprBr, kExprBrIf, kExprCallFunction, kExprCallIndirect, kExprDrop, kExprEnd,
    kExprF32SConvertI64, kExprF32UConvertI64, kExprF64Const, kExprF64ReinterpretI64, kExprF64SConvertI64,
    kExprF64UConvertI64, kExprGlobalGet, kExprGlobalSet, kExprI32Const, kExprI32ConvertI64, kExprI32Sub, kExprI64Add,
    kExprI64And, kExprI64Clz, kExprI64Const, kExprI64Ctz, kExprI64DivS, kExprI64DivU, kExprI64Eq, kExprI64Eqz,
    kExprI64GeS, kExprI64GeU, kExprI64GtS, kExprI64GtU, kExprI64Ior, kExprI64LeS, kExprI64LeU, kExprI64LoadMem,
    kExprI64LoadMem16S, kExprI64LoadMem32S, kExprI64LoadMem8S, kExprI64LtS, kExprI64LtU, kExprI64Mul, kExprI64MulWideS,
    kExprI64MulWideU, kExprI64Ne, kExprI64Popcnt, kExprI64ReinterpretF64, kExprI64RemS, kExprI64RemU, kExprI64Rol,
    kExprI64Ror, kExprI64SConvertF32, kExprI64SConvertF64, kExprI64SConvertI32, kExprI64SConvertSatF32,
    kExprI64SConvertSatF64, kExprI64Shl, kExprI64ShrS, kExprI64ShrU, kExprI64StoreMem, kExprI64StoreMem16,
    kExprI64StoreMem32, kExprI64StoreMem8, kExprI64Sub, kExprI64UConvertF32, kExprI64UConvertF64, kExprI64UConvertI32,
    kExprI64UConvertSatF32, kExprI64UConvertSatF64, kExprI64Xor, kExprIf, kExprLocalGet, kExprLocalSet, kExprLoop,
    kExprReturn, kNumericPrefix,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::value_helper::{FloatCompareWrapper, ValueHelper};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_i32_i32_isize, CommonWasmRunner_i32_isize_isize, CommonWasmRunner_isize_isize_isize,
    CommonWasmRunner_isize_isize_isize_isize, CommonWasmRunner_isize_isize_isize_isize_isize,
    CommonWasmRunner_usize_usize_usize, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier, wasm_CommonWasmRunner_43501, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i32_u8;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_90ae, CmpEQImpl_e87b, CmpEQImpl_i64_isize};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_i32_i32_isize, WasmRunner_i32_isize_isize, WasmRunner_isize_isize_isize,
    WasmRunner_isize_isize_isize_isize, WasmRunner_isize_isize_isize_isize_isize, WasmRunner_usize_usize_usize,
    wasm_WasmRunner_2f23b, wasm_WasmRunner_97b6d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Const_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Const_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Const_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Const_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Const_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Const_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Const_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Const_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Const_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Const_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Const(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Const_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Const_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Const_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fcf7);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_fcf7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Const_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Const_Test>::internal_new_0eaa3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64Const_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Const_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Const_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Const_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Const_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Const_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Const_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Const_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Const_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Const_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Const_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Const(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Const_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Const_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Const_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_841d);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_841d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Const_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Const_Test>::internal_new_0b031(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64Const_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Const(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<isize>);
    wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
    let _r = rt::guard(r);
    let kExpectedValue: isize = 0x1122334455667788;
    // return(kExpectedValue)
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                ((kExpectedValue & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((kExpectedValue >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((kExpectedValue >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((kExpectedValue >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((kExpectedValue >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((kExpectedValue >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((kExpectedValue >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((kExpectedValue >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                ((kExpectedValue >> 56) & ((1i32 << 7) - 1) as isize) as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let _cmp = CmpEQImpl_isize_isize(
        kExpectedValue,
        wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
    );
    rt::check!(_cmp, V8_Fatal, c"kExpectedValue == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Const_many_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_many_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_many_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_many_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_many_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_many_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Const_many_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Const_many_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Const_many_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Const_many_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Const_many_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Const_many(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Const_many_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d7c);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64Const_many".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_1d7c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Const_many_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Const_many_Test>::internal_new_52a95(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64Const_many_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Const_many_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_many_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_many_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_many_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_many_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_many_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Const_many_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Const_many_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Const_many_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Const_many_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Const_many_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Const_many(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Const_many_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf3a);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64Const_many".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_cf3a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Const_many_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Const_many_Test>::internal_new_4af27(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64Const_many_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Const_many(execution_tier: TestExecutionTier) {
    let mut cntr: i32 = 0;
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        rt::local!(r, wasm_WasmRunner_2f23b<isize>);
        wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
        let _r = rt::guard(r);
        let kExpectedValue = ((i as isize) << 32) | cntr as isize;
        // return(kExpectedValue)
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI64Const as u8,
                    ((kExpectedValue & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((kExpectedValue >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((kExpectedValue >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                ] as *const [u8; 11] as *const u8,
                __size_: 11,
            },
        );
        let _cmp = CmpEQImpl_isize_isize(
            kExpectedValue,
            wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
        );
        rt::check!(_cmp, V8_Fatal, c"kExpectedValue == r.Call()");
        cntr = cntr.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Return_I64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Return_I64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Return_I64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Return_I64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Return_I64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Return_I64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Return_I64_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Return_I64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Return_I64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Return_I64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Return_I64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Return_I64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Return_I64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Return_I64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Return_I64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Return_I64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Return_I64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_Return_I64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Return_I64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Return_I64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6883);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Return_I64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_6883::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Return_I64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_Return_I64_Test>::internal_new_db062(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Return_I64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Return_I64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Return_I64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Return_I64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Return_I64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Return_I64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Return_I64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Return_I64_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Return_I64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Return_I64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Return_I64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Return_I64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Return_I64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Return_I64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Return_I64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Return_I64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Return_I64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Return_I64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_Return_I64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Return_I64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Return_I64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_700a);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Return_I64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_700a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Return_I64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_Return_I64_Test>::internal_new_173c1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Return_I64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Return_I64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
    wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprReturn as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = CmpEQImpl_isize_isize(
            i,
            wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                i,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"i == r.Call(i)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Add_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Add_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Add_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Add_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Add_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Add_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Add_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Add_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Add_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Add_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Add_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Add_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Add_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Add(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Add_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Add_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6936);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Add".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        55,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    55,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    55,
                ),
                unique_ptr_6936::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Add_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Add_Test>::internal_new_0dea6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Add_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Add_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Add_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Add_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Add_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Add_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Add_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Add_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Add_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Add_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Add_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Add_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Add_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Add(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Add_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Add_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a956);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Add".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        55,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    55,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    55,
                ),
                unique_ptr_a956::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Add_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Add_Test>::internal_new_f2378(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Add(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Add as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                AddWithWraparound_isize(i, j),
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"base::AddWithWraparound(i, j) == r.Call(i, j)");
        }
    }
}

/// The i64 add and subtract regression tests need a 64-bit value with a non-zero
/// upper half. This upper half was clobbering eax, leading to the function
/// returning 1 rather than 0.
pub const kHasBit33On: isize = 0x100000000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress5800_Add(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b860);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Regress5800_Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_b860::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test>::internal_new_44587(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Regress5800_Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress5800_Add(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9237);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Regress5800_Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_9237::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test>::internal_new_c7503(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Regress5800_Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Regress5800_Add(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                kVoidCode,
                kExprI64Const as u8,
                ((0isize & ((1 << 7) - 1)) | 0x80) as u8,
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
                ((kHasBit33On & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kHasBit33On >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Add as u8,
                kExprI64Eqz as u8,
                kExprBrIf as u8,
                0u8,
                kExprI32Const as u8,
                ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 42] as *const u8,
            __size_: 42,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Sub_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Sub_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Sub_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Sub(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Sub_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Sub_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8dfe);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Sub".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        79,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    79,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    79,
                ),
                unique_ptr_8dfe::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Sub_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Sub_Test>::internal_new_8112a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Sub_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Sub_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Sub_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Sub(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Sub_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Sub_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6e01);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Sub".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        79,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    79,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    79,
                ),
                unique_ptr_6e01::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Sub_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Sub_Test>::internal_new_890f8(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Sub(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Sub as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                SubWithWraparound_isize(i, j),
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"base::SubWithWraparound(i, j) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress5800_Sub(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f44a);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Regress5800_Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_f44a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test>::internal_new_f7e28(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Regress5800_Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress5800_Sub(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4342);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Regress5800_Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_4342::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test>::internal_new_0b21c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Regress5800_Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Regress5800_Sub(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                kVoidCode,
                kExprI64Const as u8,
                ((0isize & ((1 << 7) - 1)) | 0x80) as u8,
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
                ((kHasBit33On & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kHasBit33On >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kHasBit33On >> 63) & ((1 << 7) - 1)) as u8,
                kExprI64Sub as u8,
                kExprI64Eqz as u8,
                kExprBrIf as u8,
                0u8,
                kExprI32Const as u8,
                ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 42] as *const u8,
            __size_: 42,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AddUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7204);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64AddUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_7204::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test>::internal_new_71f2d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64AddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64AddUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_638e);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64AddUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_638e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test>::internal_new_1b9eb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64AddUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64AddUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Add as u8, kExprI32ConvertI64 as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                AddWithWraparound_isize(i, j) as i32,
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int32_t>(base::AddWithWraparound(i, j)) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SubUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa34);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SubUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            unique_ptr_aa34::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test>::internal_new_dc3e7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64SubUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SubUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98e4);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SubUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            unique_ptr_98e4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test>::internal_new_17a7f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64SubUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SubUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Sub as u8, kExprI32ConvertI64 as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                SubWithWraparound_isize(i, j) as i32,
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int32_t>(base::SubWithWraparound(i, j)) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64MulUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fbb4);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64MulUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_fbb4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test>::internal_new_3a59b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64MulUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64MulUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_13a2_a13a2);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64MulUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            __Cr_unique_ptr_13a2_a13a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test>::internal_new_0a583(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64MulUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64MulUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Mul as u8, kExprI32ConvertI64 as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                MulWithWraparound_isize(i, j) as i32,
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int32_t>(base::MulWithWraparound(i, j)) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64MulWideS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec2a);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64MulWideS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_ec2a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test>::internal_new_5833d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64MulWideS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64MulWideS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ecbd);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64MulWideS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_ecbd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test>::internal_new_c99a0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64MulWideS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64MulWideS(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_wide_arithmetic, true);
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    let global =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmI64.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kNumericPrefix as u8,
                kExprI64MulWideS as u8,
                kExprGlobalSet as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected_low = MulWithWraparound_isize(i, j);
            let expected_high = SignedMulHigh64(i, j);
            let actual_low = CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                r as *mut CommonWasmRunner_isize_isize_isize,
                i,
                j,
            );
            let actual_high = WasmValue::to_i64(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                global,
            ));
            let _cmp = CmpEQImpl_isize_isize(expected_low, actual_low);
            rt::check!(_cmp, V8_Fatal, c"expected_low == actual_low");
            let _cmp = CmpEQImpl_isize_isize(expected_high, actual_high);
            rt::check!(_cmp, V8_Fatal, c"expected_high == actual_high");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64MulWideU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3252_93252);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64MulWideU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            __Cr_unique_ptr_3252_93252::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test>::internal_new_1c07a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64MulWideU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64MulWideU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_97bc);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64MulWideU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_97bc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test>::internal_new_0a04f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64MulWideU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64MulWideU(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_wide_arithmetic, true);
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    let global =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmI64.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kNumericPrefix as u8,
                kExprI64MulWideU as u8,
                kExprGlobalSet as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected_low = i.wrapping_mul(j) as isize;
            let expected_high = UnsignedMulHigh64(i, j) as isize;
            let actual_low = CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                r as *mut CommonWasmRunner_isize_isize_isize,
                i as isize,
                j as isize,
            );
            let actual_high = WasmValue::to_i64(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                global,
            ));
            let _cmp = CmpEQImpl_isize_isize(expected_low, actual_low);
            rt::check!(_cmp, V8_Fatal, c"expected_low == actual_low");
            let _cmp = CmpEQImpl_isize_isize(expected_high, actual_high);
            rt::check!(_cmp, V8_Fatal, c"expected_high == actual_high");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShlUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_96d1);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64ShlUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_96d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test>::internal_new_1b12d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64ShlUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShlUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_54f1);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64ShlUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_54f1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test>::internal_new_f2f31(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64ShlUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64ShlUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Shl as u8, kExprI32ConvertI64 as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = ShlWithWraparound_isize(i, j) as i32;
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expected,
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShrUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9476);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64ShrUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            unique_ptr_9476::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test>::internal_new_9ff50(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64ShrUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShrUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0c4);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64ShrUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            unique_ptr_a0c4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test>::internal_new_0f9d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64ShrUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64ShrUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64ShrU as u8, kExprI32ConvertI64 as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = i.wrapping_shr((j & 0x3F) as u32) as i32;
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expected,
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i as isize,
                    j as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SarUseOnlyLowWord(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5736_35736);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SarUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            __Cr_unique_ptr_5736_35736::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test>::internal_new_92ae8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64SarUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SarUseOnlyLowWord(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3fc8);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SarUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_3fc8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test>::internal_new_71195(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64SarUseOnlyLowWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SarUseOnlyLowWord(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64ShrS as u8, kExprI32ConvertI64 as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = i.wrapping_shr((j & 0x3F) as u32) as i32;
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expected,
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64DivS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64DivS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64DivS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64DivS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64DivS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64DivS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64DivS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64DivS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64DivS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bec4);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64DivS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        213,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    213,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    213,
                ),
                unique_ptr_bec4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64DivS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64DivS_Test>::internal_new_cb006(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64DivS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64DivS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64DivS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64DivS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64DivS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64DivS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64DivS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64DivS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64DivS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64DivS_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6286);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64DivS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                213,
            ),
            unique_ptr_6286::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64DivS_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64DivS_Test>::internal_new_2f959(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64DivS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64DivS(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64DivS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                let _cmp = CmpEQImpl_usize_usize(
                    0xDEADBEEFDEADBEEF,
                    base_bit_cast_T_144_2b5b3::<isize, usize>(
                        &CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                            r as *mut CommonWasmRunner_isize_isize_isize,
                            i,
                            j,
                        ),
                    ) & 0xFFFFFFFFFFFFFFFF,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else if j == -1 && i == isize::MIN {
                let _cmp = CmpEQImpl_usize_usize(
                    0xDEADBEEFDEADBEEF,
                    base_bit_cast_T_144_2b5b3::<isize, usize>(
                        &CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                            r as *mut CommonWasmRunner_isize_isize_isize,
                            i,
                            j,
                        ),
                    ) & 0xFFFFFFFFFFFFFFFF,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                let _cmp = CmpEQImpl_isize_isize(
                    rt::div(i, j),
                    CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                        r as *mut CommonWasmRunner_isize_isize_isize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"i / j == r.Call(i, j)");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivS_Trap(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8fc3_b8fc3);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64DivS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            __Cr_unique_ptr_8fc3_b8fc3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test>::internal_new_a02c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64DivS_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivS_Trap(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4cbc_94cbc);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64DivS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            __Cr_unique_ptr_4cbc_94cbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test>::internal_new_4b95d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64DivS_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64DivS_Trap(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64DivS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let _cmp = CmpEQImpl_i32_isize(
        0,
        CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            0,
            100,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(int64_t{0}, int64_t{100})");
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            100,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{100}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            -1001,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{-1001}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            isize::MIN,
            -1,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<int64_t>::min(), int64_t{-1}))) & 0xFFFFFFFFFFFFFFFF");
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            isize::MIN,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<int64_t>::min(), int64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivS_Byzero_Const(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_22cf);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64DivS_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_22cf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test>::internal_new_60afb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64DivS_Byzero_Const_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivS_Byzero_Const(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_783c);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64DivS_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_783c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test>::internal_new_237ff(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64DivS_Byzero_Const_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64DivS_Byzero_Const(execution_tier: TestExecutionTier) {
    for denom in -2..8i8 {
        rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
        wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    denom as u8 & ((1i32 << 7) - 1) as u8,
                    kExprI64DivS as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        for val in -7..8isize {
            if denom == 0 {
                let _cmp = CmpEQImpl_usize_usize(
                    0xDEADBEEFDEADBEEF,
                    base_bit_cast_T_144_2b5b3::<isize, usize>(
                        &wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                            val,
                        ),
                    ) & 0xFFFFFFFFFFFFFFFF,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(val))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                let _cmp = CmpEQImpl_isize_isize(
                    rt::div(val, denom as isize),
                    wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                        r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                        val,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"val / denom == r.Call(val)");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64DivU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64DivU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64DivU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64DivU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64DivU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64DivU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64DivU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64DivU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64DivU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_cf9d_ecf9d);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64DivU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        253,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    253,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    253,
                ),
                __Cr_unique_ptr_cf9d_ecf9d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64DivU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64DivU_Test>::internal_new_b5bed(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64DivU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64DivU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64DivU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64DivU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64DivU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64DivU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64DivU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64DivU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64DivU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64DivU_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ddc4);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64DivU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                253,
            ),
            unique_ptr_ddc4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64DivU_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64DivU_Test>::internal_new_1d4ff(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64DivU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64DivU(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64DivU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                let _cmp = CmpEQImpl_usize_usize(
                    0xDEADBEEFDEADBEEF,
                    base_bit_cast_T_144_78137::<usize>(
                        &CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                            r as *mut CommonWasmRunner_usize_usize_usize,
                            i,
                            j,
                        ),
                    ) & 0xFFFFFFFFFFFFFFFF,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                let _cmp = CmpEQImpl_usize_usize(
                    rt::div(i, j),
                    CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                        r as *mut CommonWasmRunner_usize_usize_usize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"i / j == r.Call(i, j)");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivU_Trap(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7f8);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64DivU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_a7f8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test>::internal_new_1fd17(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64DivU_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivU_Trap(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_084e);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64DivU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_084e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test>::internal_new_f107e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64DivU_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64DivU_Trap(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64DivU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let _cmp = CmpEQImpl_i32_usize(
        0,
        CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            0,
            100,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(uint64_t{0}, uint64_t{100})");
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            100,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{100}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            1001,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{1001}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            usize::MAX,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<uint64_t>::max(), uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivU_Byzero_Const(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4706);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64DivU_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            unique_ptr_4706::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test>::internal_new_f45a5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64DivU_Byzero_Const_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64DivU_Byzero_Const(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff39);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64DivU_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            unique_ptr_ff39::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test>::internal_new_4b6d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64DivU_Byzero_Const_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64DivU_Byzero_Const(execution_tier: TestExecutionTier) {
    for denom in 0xFFFFFFFFFFFFFFFE..8usize {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, usize>);
        wasm_WasmRunner_97b6d::<usize, usize>::wasm_ctor_TestExecutionTier_91_9f8b9(r, execution_tier);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (denom & ((1i32 << 7) - 1) as usize) as u8,
                    kExprI64DivU as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        for val in 0xFFFFFFFFFFFFFFF0..8usize {
            if denom == 0 {
                let _cmp = CmpEQImpl_usize_usize(
                    0xDEADBEEFDEADBEEF,
                    base_bit_cast_T_144_78137::<usize>(
                        &wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                            r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                            val,
                        ),
                    ) & 0xFFFFFFFFFFFFFFFF,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(val))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                let _cmp = CmpEQImpl_usize_usize(
                    rt::div(val, denom),
                    wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_Call_usize_32561(
                        r as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
                        val,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"val / denom == r.Call(val)");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64RemS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64RemS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64RemS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64RemS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64RemS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64RemS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64RemS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64RemS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64RemS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bfb5);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64RemS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        291,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    291,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    291,
                ),
                unique_ptr_bfb5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64RemS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64RemS_Test>::internal_new_471e5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64RemS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64RemS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64RemS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64RemS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64RemS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64RemS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64RemS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64RemS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64RemS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64RemS_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_318b_f318b);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64RemS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                291,
            ),
            __Cr_unique_ptr_318b_f318b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64RemS_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64RemS_Test>::internal_new_e8c4b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64RemS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64RemS(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64RemS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                let _cmp = CmpEQImpl_usize_usize(
                    0xDEADBEEFDEADBEEF,
                    base_bit_cast_T_144_2b5b3::<isize, usize>(
                        &CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                            r as *mut CommonWasmRunner_isize_isize_isize,
                            i,
                            j,
                        ),
                    ) & 0xFFFFFFFFFFFFFFFF,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else if j == -1 {
                let _cmp = CmpEQImpl_i32_isize(
                    0,
                    CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                        r as *mut CommonWasmRunner_isize_isize_isize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"0 == r.Call(i, j)");
            } else {
                let _cmp = CmpEQImpl_isize_isize(
                    rt::rem(i, j),
                    CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                        r as *mut CommonWasmRunner_isize_isize_isize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"i % j == r.Call(i, j)");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemS_Trap(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2230);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64RemS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            unique_ptr_2230::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test>::internal_new_931b5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64RemS_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemS_Trap(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad8b);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64RemS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            unique_ptr_ad8b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test>::internal_new_80d2e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64RemS_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64RemS_Trap(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64RemS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let _cmp = CmpEQImpl_i32_isize(
        33,
        CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            133,
            100,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == r.Call(int64_t{133}, int64_t{100})");
    let _cmp = CmpEQImpl_i32_isize(
        0,
        CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            isize::MIN,
            -1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(std::numeric_limits<int64_t>::min(), int64_t{-1})");
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            100,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{100}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            -1001,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{-1001}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
            r as *mut CommonWasmRunner_isize_isize_isize,
            isize::MIN,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<int64_t>::min(), int64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64RemU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64RemU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64RemU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64RemU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64RemU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64RemU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64RemU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64RemU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64RemU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bc3d);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64RemU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    317,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    317,
                ),
                unique_ptr_bc3d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64RemU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64RemU_Test>::internal_new_a8b0f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64RemU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64RemU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64RemU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64RemU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64RemU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64RemU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64RemU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64RemU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64RemU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64RemU_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ab0);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64RemU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_9ab0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64RemU_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64RemU_Test>::internal_new_44748(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64RemU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64RemU(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64RemU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                let _cmp = CmpEQImpl_usize_usize(
                    0xDEADBEEFDEADBEEF,
                    base_bit_cast_T_144_78137::<usize>(
                        &CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                            r as *mut CommonWasmRunner_usize_usize_usize,
                            i,
                            j,
                        ),
                    ) & 0xFFFFFFFFFFFFFFFF,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                let _cmp = CmpEQImpl_usize_usize(
                    rt::rem(i, j),
                    CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                        r as *mut CommonWasmRunner_usize_usize_usize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"i % j == r.Call(i, j)");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemU_Trap(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e72c_ee72c);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64RemU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            __Cr_unique_ptr_e72c_ee72c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test>::internal_new_7243d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64RemU_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64RemU_Trap(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_36f0);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64RemU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            unique_ptr_36f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test>::internal_new_99c95(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64RemU_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64RemU_Trap(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_usize_usize_usize);
    WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64RemU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let _cmp = CmpEQImpl_i32_usize(
        17,
        CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            217,
            100,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"17 == r.Call(uint64_t{217}, uint64_t{100})");
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            100,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{100}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            1001,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{1001}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_78137::<usize>(&CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
            r as *mut CommonWasmRunner_usize_usize_usize,
            usize::MAX,
            0,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<uint64_t>::max(), uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64And_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64And_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64And_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64And_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64And_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64And_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64And_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64And_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64And_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64And_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64And_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64And_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64And_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64And_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64And_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64And_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64And(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64And_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64And_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64And_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8d97);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64And".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        340,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    340,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    340,
                ),
                unique_ptr_8d97::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64And_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64And_Test>::internal_new_86844(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64And_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64And_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64And_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64And_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64And_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64And_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64And_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64And_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64And_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64And_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64And_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64And_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64And_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64And_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64And_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64And_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64And_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64And(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64And_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64And_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64And_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_26da);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64And".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        340,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    340,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    340,
                ),
                unique_ptr_26da::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64And_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64And_Test>::internal_new_ac6ed(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64And_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64And(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64And as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i & j,
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"(i) & (j) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ior_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ior_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ior_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ior_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ior_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ior_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ior_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ior_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ior_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Ior_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Ior_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Ior_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Ior_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Ior_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Ior_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Ior_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ior(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ior_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Ior_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Ior_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_62a2);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Ior".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    348,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    348,
                ),
                unique_ptr_62a2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Ior_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Ior_Test>::internal_new_c2228(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Ior_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ior_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ior_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ior_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ior_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ior_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ior_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ior_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ior_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ior_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Ior_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Ior_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Ior_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Ior_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Ior_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Ior_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Ior_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ior(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ior_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Ior_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Ior_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_83ed);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Ior".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    348,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    348,
                ),
                unique_ptr_83ed::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Ior_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Ior_Test>::internal_new_6f06e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Ior_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Ior(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Ior as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i | j,
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"(i) | (j) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Xor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Xor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Xor_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Xor_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Xor_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Xor_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Xor_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Xor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Xor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Xor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Xor_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Xor_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Xor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Xor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Xor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Xor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Xor(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Xor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Xor_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Xor_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8ee6);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Xor".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        356,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    356,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    356,
                ),
                unique_ptr_8ee6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Xor_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Xor_Test>::internal_new_f1c96(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Xor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Xor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Xor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Xor_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Xor_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Xor_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Xor_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Xor_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Xor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Xor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Xor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Xor_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Xor_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Xor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Xor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Xor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Xor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Xor(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Xor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Xor_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Xor_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_dc47);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Xor".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        356,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    356,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    356,
                ),
                unique_ptr_dc47::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Xor_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Xor_Test>::internal_new_f11a5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Xor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Xor(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Xor as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i ^ j,
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"(i) ^ (j) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Shl_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Shl_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Shl_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Shl_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Shl_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Shl_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Shl_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Shl_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Shl_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Shl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Shl_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Shl_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Shl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Shl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Shl_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Shl_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Shl(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Shl_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Shl_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Shl_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_81d9_b81d9);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Shl".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        364,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    364,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    364,
                ),
                __Cr_unique_ptr_81d9_b81d9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Shl_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Shl_Test>::internal_new_b0dcd(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Shl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Shl_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Shl_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Shl_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Shl_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Shl_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Shl_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Shl_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Shl_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Shl_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Shl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Shl_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Shl_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Shl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Shl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Shl_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Shl_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Shl(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Shl_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Shl_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Shl_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_de3c);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Shl".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        364,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    364,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    364,
                ),
                unique_ptr_de3c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Shl_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Shl_Test>::internal_new_1c9b5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Shl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Shl(execution_tier: TestExecutionTier) {
    {
        rt::local!(r, WasmRunner_usize_usize_usize);
        WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Shl as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
        let range_1 = ValueHelper::uint64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                let expected = i.wrapping_shl((j & 0x3F) as u32);
                let _cmp = CmpEQImpl_usize_usize(
                    expected,
                    CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                        r as *mut CommonWasmRunner_usize_usize_usize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
            }
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_2 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (0isize & ((1 << 7) - 1)) as u8,
                    kExprI64Shl as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_3 = ValueHelper::uint64_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i << 0 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_3 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (32isize & ((1 << 7) - 1)) as u8,
                    kExprI64Shl as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_4 = ValueHelper::uint64_vector();
        for i in rt::values(range_4.begin(), range_4.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i << 32,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i << 32 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_4 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (20isize & ((1 << 7) - 1)) as u8,
                    kExprI64Shl as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_5 = ValueHelper::uint64_vector();
        for i in rt::values(range_5.begin(), range_5.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i << 20,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i << 20 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_5 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (40isize & ((1 << 7) - 1)) as u8,
                    kExprI64Shl as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_6 = ValueHelper::uint64_vector();
        for i in rt::values(range_6.begin(), range_6.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i << 40,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i << 40 == r.Call(i)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShrU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64ShrU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64ShrU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64ShrU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64ShrU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShrU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64ShrU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ce27);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64ShrU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        398,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    398,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    398,
                ),
                unique_ptr_ce27::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64ShrU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64ShrU_Test>::internal_new_b5660(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64ShrU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShrU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64ShrU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64ShrU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64ShrU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64ShrU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShrU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64ShrU_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06e1);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64ShrU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                398,
            ),
            unique_ptr_06e1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64ShrU_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64ShrU_Test>::internal_new_20daa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64ShrU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64ShrU(execution_tier: TestExecutionTier) {
    {
        rt::local!(r, WasmRunner_usize_usize_usize);
        WasmRunner_usize_usize_usize::wasm_ctor_TestExecutionTier_91_20771(r, execution_tier);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64ShrU as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
        let range_1 = ValueHelper::uint64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                let expected = i.wrapping_shr((j & 0x3F) as u32);
                let _cmp = CmpEQImpl_usize_usize(
                    expected,
                    CommonWasmRunner_usize_usize_usize::wasm_Call_usize_usize_02fe9(
                        r as *mut CommonWasmRunner_usize_usize_usize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
            }
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_2 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (0isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrU as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_3 = ValueHelper::uint64_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 0 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_3 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (32isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrU as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_4 = ValueHelper::uint64_vector();
        for i in rt::values(range_4.begin(), range_4.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i >> 32,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 32 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_4 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (20isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrU as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_5 = ValueHelper::uint64_vector();
        for i in rt::values(range_5.begin(), range_5.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i >> 20,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 20 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<usize, isize>);
        wasm_WasmRunner_97b6d::<usize, isize>::wasm_ctor_TestExecutionTier_91_baa15(r, execution_tier);
        let _r_5 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (40isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrU as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_6 = ValueHelper::uint64_vector();
        for i in rt::values(range_6.begin(), range_6.end()) {
            let _cmp = CmpEQImpl_usize_usize(
                i >> 40,
                wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_Call_isize_773f5(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
                    i as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 40 == r.Call(i)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShrS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ShrS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64ShrS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64ShrS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64ShrS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64ShrS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShrS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64ShrS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_dab0);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64ShrS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        432,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    432,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    432,
                ),
                unique_ptr_dab0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64ShrS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64ShrS_Test>::internal_new_d67c1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64ShrS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShrS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ShrS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64ShrS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64ShrS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64ShrS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64ShrS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ShrS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64ShrS_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3fda);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64ShrS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_3fda::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64ShrS_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64ShrS_Test>::internal_new_953c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64ShrS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64ShrS(execution_tier: TestExecutionTier) {
    {
        rt::local!(r, WasmRunner_isize_isize_isize);
        WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64ShrS as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
        let range_1 = ValueHelper::int64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                let expected = i.wrapping_shr((j & 0x3F) as u32);
                let _cmp = CmpEQImpl_isize_isize(
                    expected,
                    CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                        r as *mut CommonWasmRunner_isize_isize_isize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
            }
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
        wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
        let _r_2 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (0isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrS as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_3 = ValueHelper::int64_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i,
                wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 0 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
        wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
        let _r_3 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (32isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrS as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_4 = ValueHelper::int64_vector();
        for i in rt::values(range_4.begin(), range_4.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i >> 32,
                wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 32 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
        wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
        let _r_4 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (20isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrS as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_5 = ValueHelper::int64_vector();
        for i in rt::values(range_5.begin(), range_5.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i >> 20,
                wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 20 == r.Call(i)");
        }
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
        wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
        let _r_5 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI64Const as u8,
                    (40isize & ((1 << 7) - 1)) as u8,
                    kExprI64ShrS as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let range_6 = ValueHelper::int64_vector();
        for i in rt::values(range_6.begin(), range_6.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i >> 40,
                wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >> 40 == r.Call(i)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Eq_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Eq_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eq_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eq_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eq_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eq_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eq_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eq_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Eq_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Eq_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Eq_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Eq_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Eq_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Eq_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Eq_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Eq_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Eq(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Eq_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Eq_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Eq_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_82a1_182a1);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Eq".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        466,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    466,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    466,
                ),
                __Cr_unique_ptr_82a1_182a1::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Eq_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Eq_Test>::internal_new_5cc2a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Eq_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Eq_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Eq_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eq_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eq_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eq_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eq_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eq_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eq_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Eq_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Eq_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Eq_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Eq_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Eq_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Eq_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Eq_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Eq_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Eq(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Eq_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Eq_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Eq_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_81ab_581ab);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Eq".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        466,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    466,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    466,
                ),
                __Cr_unique_ptr_81ab_581ab::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Eq_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Eq_Test>::internal_new_96962(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Eq_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Eq(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Eq as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i == j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ne_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ne_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ne_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ne_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ne_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ne_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ne_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ne_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ne_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Ne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Ne_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Ne_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Ne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Ne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Ne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Ne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ne(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ne_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Ne_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Ne_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5a95);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Ne".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        474,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    474,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    474,
                ),
                unique_ptr_5a95::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Ne_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Ne_Test>::internal_new_4ef70(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Ne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ne_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ne_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ne_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ne_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ne_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ne_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ne_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ne_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ne_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Ne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Ne_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Ne_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Ne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Ne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Ne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Ne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ne(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ne_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Ne_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Ne_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2ab2);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Ne".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        474,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    474,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    474,
                ),
                unique_ptr_2ab2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Ne_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Ne_Test>::internal_new_7ce0e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Ne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Ne(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Ne as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i != j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i != j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LtS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LtS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64LtS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64LtS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64LtS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64LtS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64LtS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64LtS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64LtS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64LtS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LtS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64LtS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64LtS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64LtS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3261);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64LtS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    482,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    482,
                ),
                unique_ptr_3261::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64LtS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64LtS_Test>::internal_new_43be4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64LtS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LtS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LtS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64LtS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64LtS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64LtS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64LtS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64LtS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64LtS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64LtS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64LtS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LtS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64LtS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64LtS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64LtS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_781e);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64LtS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    482,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    482,
                ),
                unique_ptr_781e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64LtS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64LtS_Test>::internal_new_bc12f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64LtS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64LtS(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64LtS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i < j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i < j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LeS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LeS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64LeS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64LeS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64LeS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64LeS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64LeS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64LeS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64LeS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64LeS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LeS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64LeS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64LeS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64LeS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9b55);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64LeS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        490,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    490,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    490,
                ),
                unique_ptr_9b55::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64LeS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64LeS_Test>::internal_new_81df2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64LeS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LeS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LeS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64LeS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64LeS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64LeS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64LeS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64LeS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64LeS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64LeS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64LeS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LeS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64LeS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64LeS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64LeS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9bbd);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64LeS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        490,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    490,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    490,
                ),
                unique_ptr_9bbd::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64LeS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64LeS_Test>::internal_new_a15a6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64LeS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64LeS(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64LeS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i <= j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i <= j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LtU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LtU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LtU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64LtU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64LtU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64LtU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64LtU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64LtU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64LtU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64LtU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64LtU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LtU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64LtU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64LtU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64LtU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_43c8);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64LtU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        498,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    498,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    498,
                ),
                unique_ptr_43c8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64LtU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64LtU_Test>::internal_new_81924(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64LtU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LtU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LtU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LtU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64LtU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64LtU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64LtU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64LtU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64LtU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64LtU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64LtU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64LtU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LtU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64LtU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64LtU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64LtU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4958);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64LtU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        498,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    498,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    498,
                ),
                unique_ptr_4958::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64LtU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64LtU_Test>::internal_new_baef0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64LtU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64LtU(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64LtU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i < j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i as isize,
                    j as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i < j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LeU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64LeU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64LeU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64LeU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64LeU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64LeU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64LeU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64LeU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64LeU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64LeU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64LeU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LeU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64LeU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64LeU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64LeU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_92fa);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64LeU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        506,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    506,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    506,
                ),
                unique_ptr_92fa::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64LeU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64LeU_Test>::internal_new_3d6a3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64LeU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LeU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64LeU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64LeU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64LeU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64LeU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64LeU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64LeU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64LeU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64LeU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64LeU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64LeU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64LeU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64LeU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64LeU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64LeU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0b1b);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64LeU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        506,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    506,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    506,
                ),
                unique_ptr_0b1b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64LeU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64LeU_Test>::internal_new_a2843(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64LeU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64LeU(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64LeU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i <= j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i as isize,
                    j as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i <= j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GtS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GtS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64GtS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64GtS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64GtS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64GtS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64GtS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64GtS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64GtS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64GtS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GtS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64GtS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64GtS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64GtS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3e4d);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64GtS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        514,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    514,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    514,
                ),
                unique_ptr_3e4d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64GtS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64GtS_Test>::internal_new_0fe90(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64GtS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GtS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GtS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64GtS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64GtS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64GtS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64GtS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64GtS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64GtS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64GtS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64GtS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GtS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64GtS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64GtS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64GtS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fc0c);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64GtS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        514,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    514,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    514,
                ),
                unique_ptr_fc0c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64GtS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64GtS_Test>::internal_new_81c99(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64GtS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64GtS(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64GtS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i > j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i > j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GeS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GeS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64GeS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64GeS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64GeS_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64GeS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64GeS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64GeS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64GeS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64GeS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GeS(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64GeS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64GeS_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64GeS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2d69);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64GeS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        522,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    522,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    522,
                ),
                unique_ptr_2d69::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64GeS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64GeS_Test>::internal_new_2ef7c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64GeS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GeS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GeS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeS_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeS_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeS_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeS_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeS_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64GeS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64GeS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64GeS_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64GeS_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64GeS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64GeS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64GeS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64GeS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GeS(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64GeS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64GeS_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64GeS_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4eee);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64GeS".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        522,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    522,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    522,
                ),
                unique_ptr_4eee::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64GeS_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64GeS_Test>::internal_new_f0bd7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64GeS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64GeS(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64GeS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i >= j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >= j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GtU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GtU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GtU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64GtU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64GtU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64GtU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64GtU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64GtU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64GtU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64GtU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64GtU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GtU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64GtU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64GtU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64GtU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8a36);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64GtU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    530,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    530,
                ),
                unique_ptr_8a36::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64GtU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64GtU_Test>::internal_new_46afc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64GtU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GtU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GtU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GtU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64GtU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64GtU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64GtU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64GtU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64GtU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64GtU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64GtU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64GtU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GtU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64GtU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64GtU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64GtU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_664b);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64GtU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    530,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    530,
                ),
                unique_ptr_664b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64GtU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64GtU_Test>::internal_new_afb18(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64GtU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64GtU(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64GtU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i > j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i as isize,
                    j as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i > j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GeU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64GeU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64GeU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64GeU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64GeU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64GeU_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64GeU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64GeU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64GeU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64GeU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64GeU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GeU(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64GeU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64GeU_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64GeU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_cb1f);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64GeU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        538,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    538,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    538,
                ),
                unique_ptr_cb1f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64GeU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64GeU_Test>::internal_new_dc84b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64GeU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GeU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64GeU_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeU_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeU_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeU_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeU_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeU_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64GeU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64GeU_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64GeU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64GeU_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64GeU_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64GeU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64GeU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64GeU_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64GeU_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64GeU(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64GeU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64GeU_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64GeU_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e843);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64GeU".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        538,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    538,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    538,
                ),
                unique_ptr_e843::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64GeU_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64GeU_Test>::internal_new_1bbc5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64GeU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64GeU(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64GeU as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                if i >= j { 1 } else { 0 },
                CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                    r as *mut CommonWasmRunner_i32_isize_isize,
                    i as isize,
                    j as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i >= j ? 1 : 0 == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32ConvertI64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0254);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32ConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            unique_ptr_0254::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test>::internal_new_4e2a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I32ConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32ConvertI64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f2b);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32ConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            unique_ptr_8f2b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test>::internal_new_0ff63(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I32ConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32ConvertI64(execution_tier: TestExecutionTier) {
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI64Const as u8,
                    ((i & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((i >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    kExprI32ConvertI64 as u8,
                ] as *const [u8; 12] as *const u8,
                __size_: 12,
            },
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            i as i32,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int32_t>(i) == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertI32(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2142);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    554,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            unique_ptr_2142::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test>::internal_new_92f9f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64SConvertI32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertI32(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c65_85c65);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    554,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            __Cr_unique_ptr_5c65_85c65::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test>::internal_new_256db(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64SConvertI32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SConvertI32(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, i32>);
    wasm_WasmRunner_97b6d::<isize, i32>::wasm_ctor_TestExecutionTier_91_ac979(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64SConvertI32 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::int32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = CmpEQImpl_isize_isize(
            i as isize,
            wasm_CommonWasmRunner_ed68f::<isize, i32>::wasm_Call_i32_465ec(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, i32>,
                i,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == r.Call(i)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertI32(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93a2);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64UConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            unique_ptr_93a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test>::internal_new_bc6e1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64UConvertI32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertI32(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e1f);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64UConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            unique_ptr_8e1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test>::internal_new_1af45(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64UConvertI32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64UConvertI32(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, u32>);
    wasm_WasmRunner_97b6d::<isize, u32>::wasm_ctor_TestExecutionTier_91_13e37(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64UConvertI32 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::uint32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = CmpEQImpl_isize_isize(
            i as isize,
            wasm_CommonWasmRunner_ed68f::<isize, u32>::wasm_Call_u32_a2032(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, u32>,
                i,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == r.Call(i)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Popcnt(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_083a);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    566,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            unique_ptr_083a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test>::internal_new_d2d28(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64Popcnt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Popcnt(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2943_02943);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    566,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            __Cr_unique_ptr_2943_02943::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test>::internal_new_1d989(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64Popcnt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Popcnt(execution_tier: TestExecutionTier) {
    let mut values: [RunWasm_I64Popcnt_Struct; 5] = [
        RunWasm_I64Popcnt_Struct { expected: 64, input: 0xFFFFFFFFFFFFFFFF },
        RunWasm_I64Popcnt_Struct { expected: 0, input: 0 },
        RunWasm_I64Popcnt_Struct { expected: 2, input: 0x0000080000008000 },
        RunWasm_I64Popcnt_Struct { expected: 26, input: 0x1123456782345678 },
        RunWasm_I64Popcnt_Struct { expected: 38, input: 0xFFEDCBA09EDCBA09 },
    ];
    rt::local!(r, wasm_WasmRunner_97b6d<isize, usize>);
    wasm_WasmRunner_97b6d::<isize, usize>::wasm_ctor_TestExecutionTier_91_cf1d6(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64Popcnt as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let mut i: usize = 0;
    while i < rt::len(&raw const values) {
        let _cmp = CmpEQImpl_isize_isize(
            (*(&raw mut values as *mut RunWasm_I64Popcnt_Struct).add(i)).expected,
            wasm_CommonWasmRunner_ed68f::<isize, usize>::wasm_Call_usize_11661(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, usize>,
                (*(&raw mut values as *mut RunWasm_I64Popcnt_Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"values[i].expected == r.Call(values[i].input)");
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_I64Popcnt_Struct {
    pub expected: isize,
    pub input: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32SConvertI64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_168f);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F32SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    583,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            unique_ptr_168f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test>::internal_new_2ea7c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_F32SConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32SConvertI64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e20e);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    583,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            unique_ptr_e20e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test>::internal_new_4f8aa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_F32SConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F32SConvertI64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<f32, isize>);
    wasm_WasmRunner_97b6d::<f32, isize>::wasm_ctor_TestExecutionTier_91_927aa(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprF32SConvertI64 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = CmpEQImpl_90ae(
            FloatCompareWrapper::<f32>::new(i as f32),
            FloatCompareWrapper::<f32>::new(wasm_CommonWasmRunner_ed68f::<f32, isize>::wasm_Call_isize_9a0f9(
                r as *mut wasm_CommonWasmRunner_ed68f<f32, isize>,
                i,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"FloatWrapper(static_cast<float>(i)) == FloatWrapper(r.Call(i))");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32UConvertI64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_98e5_c98e5);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F32UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            __Cr_unique_ptr_98e5_c98e5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test>::internal_new_e97d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_F32UConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32UConvertI64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e70a);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            unique_ptr_e70a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test>::internal_new_fe3bb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_F32UConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F32UConvertI64(execution_tier: TestExecutionTier) {
    let mut values: [RunWasm_F32UConvertI64_Struct; 78] = [
        RunWasm_F32UConvertI64_Struct { input: 0, expected: 0 },
        RunWasm_F32UConvertI64_Struct { input: 1, expected: 0x3F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFFFF, expected: 0x4F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0x1B09788B, expected: 0x4DD84BC4 },
        RunWasm_F32UConvertI64_Struct { input: 0x4C5FCE8, expected: 0x4C98BF9D },
        RunWasm_F32UConvertI64_Struct { input: 0xCC0DE5BF, expected: 0x4F4C0DE6 },
        RunWasm_F32UConvertI64_Struct { input: 2, expected: 0x40000000 },
        RunWasm_F32UConvertI64_Struct { input: 3, expected: 0x40400000 },
        RunWasm_F32UConvertI64_Struct { input: 4, expected: 0x40800000 },
        RunWasm_F32UConvertI64_Struct { input: 5, expected: 0x40A00000 },
        RunWasm_F32UConvertI64_Struct { input: 8, expected: 0x41000000 },
        RunWasm_F32UConvertI64_Struct { input: 9, expected: 0x41100000 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFFFFFFFFFFFF, expected: 0x5F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFFFFFFFFFFFE, expected: 0x5F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFFFFFFFFFFFD, expected: 0x5F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0, expected: 0 },
        RunWasm_F32UConvertI64_Struct { input: 0x100000000, expected: 0x4F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFFFF00000000, expected: 0x5F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0x1B09788B00000000, expected: 0x5DD84BC4 },
        RunWasm_F32UConvertI64_Struct { input: 0x4C5FCE800000000, expected: 0x5C98BF9D },
        RunWasm_F32UConvertI64_Struct { input: 0xCC0DE5BF00000000, expected: 0x5F4C0DE6 },
        RunWasm_F32UConvertI64_Struct { input: 0x200000000, expected: 0x50000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x300000000, expected: 0x50400000 },
        RunWasm_F32UConvertI64_Struct { input: 0x400000000, expected: 0x50800000 },
        RunWasm_F32UConvertI64_Struct { input: 0x500000000, expected: 0x50A00000 },
        RunWasm_F32UConvertI64_Struct { input: 0x800000000, expected: 0x51000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x900000000, expected: 0x51100000 },
        RunWasm_F32UConvertI64_Struct { input: 0x273A798E187937A3, expected: 0x5E1CE9E6 },
        RunWasm_F32UConvertI64_Struct { input: 0xECE3AF835495A16B, expected: 0x5F6CE3B0 },
        RunWasm_F32UConvertI64_Struct { input: 0xB668ECC11223344, expected: 0x5D3668ED },
        RunWasm_F32UConvertI64_Struct { input: 0x9E, expected: 0x431E0000 },
        RunWasm_F32UConvertI64_Struct { input: 0x43, expected: 0x42860000 },
        RunWasm_F32UConvertI64_Struct { input: 0xAF73, expected: 0x472F7300 },
        RunWasm_F32UConvertI64_Struct { input: 0x116B, expected: 0x458B5800 },
        RunWasm_F32UConvertI64_Struct { input: 0x658ECC, expected: 0x4ACB1D98 },
        RunWasm_F32UConvertI64_Struct { input: 0x2B3B4C, expected: 0x4A2CED30 },
        RunWasm_F32UConvertI64_Struct { input: 0x88776655, expected: 0x4F087766 },
        RunWasm_F32UConvertI64_Struct { input: 0x70000000, expected: 0x4EE00000 },
        RunWasm_F32UConvertI64_Struct { input: 0x7200000, expected: 0x4CE40000 },
        RunWasm_F32UConvertI64_Struct { input: 0x7FFFFFFF, expected: 0x4F000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x56123761, expected: 0x4EAC246F },
        RunWasm_F32UConvertI64_Struct { input: 0x7FFFFF00, expected: 0x4EFFFFFE },
        RunWasm_F32UConvertI64_Struct { input: 0x761C4761EEEEEEEE, expected: 0x5EEC388F },
        RunWasm_F32UConvertI64_Struct { input: 0x80000000EEEEEEEE, expected: 0x5F000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x88888888DDDDDDDD, expected: 0x5F088889 },
        RunWasm_F32UConvertI64_Struct { input: 0xA0000000DDDDDDDD, expected: 0x5F200000 },
        RunWasm_F32UConvertI64_Struct { input: 0xDDDDDDDDAAAAAAAA, expected: 0x5F5DDDDE },
        RunWasm_F32UConvertI64_Struct { input: 0xE0000000AAAAAAAA, expected: 0x5F600000 },
        RunWasm_F32UConvertI64_Struct { input: 0xEEEEEEEEEEEEEEEE, expected: 0x5F6EEEEF },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFFFDEEEEEEEE, expected: 0x5F800000 },
        RunWasm_F32UConvertI64_Struct { input: 0xF0000000DDDDDDDD, expected: 0x5F700000 },
        RunWasm_F32UConvertI64_Struct { input: 0x7FFFFFDDDDDDDD, expected: 0x5B000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x3FFFFFAAAAAAAA, expected: 0x5A7FFFFF },
        RunWasm_F32UConvertI64_Struct { input: 0x1FFFFFAAAAAAAA, expected: 0x59FFFFFD },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFF, expected: 0x497FFFF0 },
        RunWasm_F32UConvertI64_Struct { input: 0x7FFFF, expected: 0x48FFFFE0 },
        RunWasm_F32UConvertI64_Struct { input: 0x3FFFF, expected: 0x487FFFC0 },
        RunWasm_F32UConvertI64_Struct { input: 0x1FFFF, expected: 0x47FFFF80 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFF, expected: 0x477FFF00 },
        RunWasm_F32UConvertI64_Struct { input: 0x7FFF, expected: 0x46FFFE00 },
        RunWasm_F32UConvertI64_Struct { input: 0x3FFF, expected: 0x467FFC00 },
        RunWasm_F32UConvertI64_Struct { input: 0x1FFF, expected: 0x45FFF800 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFF, expected: 0x457FF000 },
        RunWasm_F32UConvertI64_Struct { input: 0x7FF, expected: 0x44FFE000 },
        RunWasm_F32UConvertI64_Struct { input: 0x3FF, expected: 0x447FC000 },
        RunWasm_F32UConvertI64_Struct { input: 0x1FF, expected: 0x43FF8000 },
        RunWasm_F32UConvertI64_Struct { input: 0x3FFFFFFFFFFF, expected: 0x56800000 },
        RunWasm_F32UConvertI64_Struct { input: 0x1FFFFFFFFFFF, expected: 0x56000000 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFFFFFFF, expected: 0x55800000 },
        RunWasm_F32UConvertI64_Struct { input: 0x7FFFFFFFFFF, expected: 0x55000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x3FFFFFFFFFF, expected: 0x54800000 },
        RunWasm_F32UConvertI64_Struct { input: 0x1FFFFFFFFFF, expected: 0x54000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x8000008000000000, expected: 0x5F000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x8000008000000001, expected: 0x5F000001 },
        RunWasm_F32UConvertI64_Struct { input: 0x8000000000000400, expected: 0x5F000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x8000000000000401, expected: 0x5F000000 },
        RunWasm_F32UConvertI64_Struct { input: 0x20000020000001, expected: 0x5a000001 },
        RunWasm_F32UConvertI64_Struct { input: 0xFFFFFe8000000001, expected: 0x5f7FFFFF },
    ];
    rt::local!(r, wasm_WasmRunner_97b6d<f32, usize>);
    wasm_WasmRunner_97b6d::<f32, usize>::wasm_ctor_TestExecutionTier_91_9a463(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprF32UConvertI64 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let mut i: usize = 0;
    while i < rt::len(&raw const values) {
        let _cmp = CmpEQImpl_f32_f32(
            base_bit_cast_T_144_2b5b3::<u32, f32>(
                &raw const (*(&raw mut values as *mut RunWasm_F32UConvertI64_Struct).add(i)).expected,
            ),
            wasm_CommonWasmRunner_ed68f::<f32, usize>::wasm_Call_usize_7ecab(
                r as *mut wasm_CommonWasmRunner_ed68f<f32, usize>,
                (*(&raw mut values as *mut RunWasm_F32UConvertI64_Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"base::bit_cast<float>(values[i].expected) == r.Call(values[i].input)");
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F32UConvertI64_Struct {
    pub input: usize,
    pub expected: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64SConvertI64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ecf);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F64SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    679,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            unique_ptr_4ecf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test>::internal_new_02887(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_F64SConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64SConvertI64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_041f);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    679,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            unique_ptr_041f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test>::internal_new_d5a85(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_F64SConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F64SConvertI64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<f64, isize>);
    wasm_WasmRunner_97b6d::<f64, isize>::wasm_ctor_TestExecutionTier_91_38060(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprF64SConvertI64 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = CmpEQImpl_e87b(
            FloatCompareWrapper::<f64>::new(i as f64),
            FloatCompareWrapper::<f64>::new(wasm_CommonWasmRunner_ed68f::<f64, isize>::wasm_Call_isize_ae6d2(
                r as *mut wasm_CommonWasmRunner_ed68f<f64, isize>,
                i,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(static_cast<double>(i)) == DoubleWrapper(r.Call(i))");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64UConvertI64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eee2);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F64UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            unique_ptr_eee2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test>::internal_new_40919(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_F64UConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64UConvertI64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea7d);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            unique_ptr_ea7d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test>::internal_new_71808(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_F64UConvertI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F64UConvertI64(execution_tier: TestExecutionTier) {
    let mut values: [RunWasm_F64UConvertI64_Struct; 75] = [
        RunWasm_F64UConvertI64_Struct { input: 0, expected: 0 },
        RunWasm_F64UConvertI64_Struct { input: 1, expected: 0x3FF0000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFFFFF, expected: 0x41EFFFFFFFE00000 },
        RunWasm_F64UConvertI64_Struct { input: 0x1B09788B, expected: 0x41BB09788B000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x4C5FCE8, expected: 0x419317F3A0000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xCC0DE5BF, expected: 0x41E981BCB7E00000 },
        RunWasm_F64UConvertI64_Struct { input: 2, expected: 0x4000000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 3, expected: 0x4008000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 4, expected: 0x4010000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 5, expected: 0x4014000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 8, expected: 0x4020000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 9, expected: 0x4022000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFFFFFFFFFFFFF, expected: 0x43F0000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFFFFFFFFFFFFE, expected: 0x43F0000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFFFFFFFFFFFFD, expected: 0x43F0000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x100000000, expected: 0x41F0000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFFFFF00000000, expected: 0x43EFFFFFFFE00000 },
        RunWasm_F64UConvertI64_Struct { input: 0x1B09788B00000000, expected: 0x43BB09788B000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x4C5FCE800000000, expected: 0x439317F3A0000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xCC0DE5BF00000000, expected: 0x43E981BCB7E00000 },
        RunWasm_F64UConvertI64_Struct { input: 0x200000000, expected: 0x4200000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x300000000, expected: 0x4208000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x400000000, expected: 0x4210000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x500000000, expected: 0x4214000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x800000000, expected: 0x4220000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x900000000, expected: 0x4222000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x273A798E187937A3, expected: 0x43C39D3CC70C3C9C },
        RunWasm_F64UConvertI64_Struct { input: 0xECE3AF835495A16B, expected: 0x43ED9C75F06A92B4 },
        RunWasm_F64UConvertI64_Struct { input: 0xB668ECC11223344, expected: 0x43A6CD1D98224467 },
        RunWasm_F64UConvertI64_Struct { input: 0x9E, expected: 0x4063C00000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x43, expected: 0x4050C00000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xAF73, expected: 0x40E5EE6000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x116B, expected: 0x40B16B0000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x658ECC, expected: 0x415963B300000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x2B3B4C, expected: 0x41459DA600000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x88776655, expected: 0x41E10EECCAA00000 },
        RunWasm_F64UConvertI64_Struct { input: 0x70000000, expected: 0x41DC000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x7200000, expected: 0x419C800000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x7FFFFFFF, expected: 0x41DFFFFFFFC00000 },
        RunWasm_F64UConvertI64_Struct { input: 0x56123761, expected: 0x41D5848DD8400000 },
        RunWasm_F64UConvertI64_Struct { input: 0x7FFFFF00, expected: 0x41DFFFFFC0000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x761C4761EEEEEEEE, expected: 0x43DD8711D87BBBBC },
        RunWasm_F64UConvertI64_Struct { input: 0x80000000EEEEEEEE, expected: 0x43E00000001DDDDE },
        RunWasm_F64UConvertI64_Struct { input: 0x88888888DDDDDDDD, expected: 0x43E11111111BBBBC },
        RunWasm_F64UConvertI64_Struct { input: 0xA0000000DDDDDDDD, expected: 0x43E40000001BBBBC },
        RunWasm_F64UConvertI64_Struct { input: 0xDDDDDDDDAAAAAAAA, expected: 0x43EBBBBBBBB55555 },
        RunWasm_F64UConvertI64_Struct { input: 0xE0000000AAAAAAAA, expected: 0x43EC000000155555 },
        RunWasm_F64UConvertI64_Struct { input: 0xEEEEEEEEEEEEEEEE, expected: 0x43EDDDDDDDDDDDDE },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFFFFDEEEEEEEE, expected: 0x43EFFFFFFFBDDDDE },
        RunWasm_F64UConvertI64_Struct { input: 0xF0000000DDDDDDDD, expected: 0x43EE0000001BBBBC },
        RunWasm_F64UConvertI64_Struct { input: 0x7FFFFFDDDDDDDD, expected: 0x435FFFFFF7777777 },
        RunWasm_F64UConvertI64_Struct { input: 0x3FFFFFAAAAAAAA, expected: 0x434FFFFFD5555555 },
        RunWasm_F64UConvertI64_Struct { input: 0x1FFFFFAAAAAAAA, expected: 0x433FFFFFAAAAAAAA },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFF, expected: 0x412FFFFE00000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x7FFFF, expected: 0x411FFFFC00000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x3FFFF, expected: 0x410FFFF800000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x1FFFF, expected: 0x40FFFFF000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFF, expected: 0x40EFFFE000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x7FFF, expected: 0x40DFFFC000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x3FFF, expected: 0x40CFFF8000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x1FFF, expected: 0x40BFFF0000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFF, expected: 0x40AFFE0000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x7FF, expected: 0x409FFC0000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x3FF, expected: 0x408FF80000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x1FF, expected: 0x407FF00000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x3FFFFFFFFFFF, expected: 0x42CFFFFFFFFFFF80 },
        RunWasm_F64UConvertI64_Struct { input: 0x1FFFFFFFFFFF, expected: 0x42BFFFFFFFFFFF00 },
        RunWasm_F64UConvertI64_Struct { input: 0xFFFFFFFFFFF, expected: 0x42AFFFFFFFFFFE00 },
        RunWasm_F64UConvertI64_Struct { input: 0x7FFFFFFFFFF, expected: 0x429FFFFFFFFFFC00 },
        RunWasm_F64UConvertI64_Struct { input: 0x3FFFFFFFFFF, expected: 0x428FFFFFFFFFF800 },
        RunWasm_F64UConvertI64_Struct { input: 0x1FFFFFFFFFF, expected: 0x427FFFFFFFFFF000 },
        RunWasm_F64UConvertI64_Struct { input: 0x8000008000000000, expected: 0x43E0000010000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x8000008000000001, expected: 0x43E0000010000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x8000000000000400, expected: 0x43E0000000000000 },
        RunWasm_F64UConvertI64_Struct { input: 0x8000000000000401, expected: 0x43E0000000000001 },
    ];
    rt::local!(r, wasm_WasmRunner_97b6d<f64, usize>);
    wasm_WasmRunner_97b6d::<f64, usize>::wasm_ctor_TestExecutionTier_91_c95e3(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprF64UConvertI64 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let mut i: usize = 0;
    while i < rt::len(&raw const values) {
        let _cmp = CmpEQImpl_f64_f64(
            base_bit_cast_T_144_2b5b3::<usize, f64>(
                &raw const (*(&raw mut values as *mut RunWasm_F64UConvertI64_Struct).add(i)).expected,
            ),
            wasm_CommonWasmRunner_ed68f::<f64, usize>::wasm_Call_usize_62bbe(
                r as *mut wasm_CommonWasmRunner_ed68f<f64, usize>,
                (*(&raw mut values as *mut RunWasm_F64UConvertI64_Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"base::bit_cast<double>(values[i].expected) == r.Call(values[i].input)");
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F64UConvertI64_Struct {
    pub input: usize,
    pub expected: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertF32(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6602);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    772,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            unique_ptr_6602::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test>::internal_new_b68d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64SConvertF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertF32(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f56);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    772,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            unique_ptr_9f56::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test>::internal_new_86e9a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64SConvertF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SConvertF32(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, f32>);
    wasm_WasmRunner_97b6d::<isize, f32>::wasm_ctor_TestExecutionTier_91_641d5(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64SConvertF32 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        if IsValueInRangeForNumericType_isize_f32(i) {
            let _cmp = CmpEQImpl_isize_isize(
                rt::f32_to_isize(i),
                wasm_CommonWasmRunner_ed68f::<isize, f32>::wasm_Call_f32_8b987(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, f32>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == r.Call(i)");
        } else {
            let _cmp = CmpEQImpl_usize_usize(
                0xDEADBEEFDEADBEEF,
                base_bit_cast_T_144_2b5b3::<isize, usize>(
                    &wasm_CommonWasmRunner_ed68f::<isize, f32>::wasm_Call_f32_8b987(
                        r as *mut wasm_CommonWasmRunner_ed68f<isize, f32>,
                        i,
                    ),
                ) & 0xFFFFFFFFFFFFFFFF,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertSatF32(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d42e);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    785,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            unique_ptr_d42e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test>::internal_new_0269d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64SConvertSatF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertSatF32(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c91_55c91);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    785,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            __Cr_unique_ptr_5c91_55c91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test>::internal_new_7ace1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64SConvertSatF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SConvertSatF32(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, f32>);
    wasm_WasmRunner_97b6d::<isize, f32>::wasm_ctor_TestExecutionTier_91_641d5(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kNumericPrefix as u8, kExprI64SConvertSatF32 as u8] as *const [u8; 4]
                as *const u8,
            __size_: 4,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected: isize = if IsValueInRangeForNumericType_isize_f32(i) {
            rt::f32_to_isize(i)
        } else if isnan(i) {
            0
        } else if (i as f64) < 0.0 {
            isize::MIN
        } else {
            isize::MAX
        };
        let found = wasm_CommonWasmRunner_ed68f::<isize, f32>::wasm_Call_f32_8b987(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, f32>,
            i,
        );
        let _cmp = CmpEQImpl_isize_isize(expected, found);
        rt::check!(_cmp, V8_Fatal, c"expected == found");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertF64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba05);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            unique_ptr_ba05::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test>::internal_new_148db(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64SConvertF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertF64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fc9e_9fc9e);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            __Cr_unique_ptr_fc9e_9fc9e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test>::internal_new_88152(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64SConvertF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SConvertF64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, f64>);
    wasm_WasmRunner_97b6d::<isize, f64>::wasm_ctor_TestExecutionTier_91_16780(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64SConvertF64 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        if IsValueInRangeForNumericType_isize_f64(i) {
            let _cmp = CmpEQImpl_isize_isize(
                rt::f64_to_isize(i),
                wasm_CommonWasmRunner_ed68f::<isize, f64>::wasm_Call_f64_d7ffd(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, f64>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == r.Call(i)");
        } else {
            let _cmp = CmpEQImpl_usize_usize(
                0xDEADBEEFDEADBEEF,
                base_bit_cast_T_144_2b5b3::<isize, usize>(
                    &wasm_CommonWasmRunner_ed68f::<isize, f64>::wasm_Call_f64_d7ffd(
                        r as *mut wasm_CommonWasmRunner_ed68f<isize, f64>,
                        i,
                    ),
                ) & 0xFFFFFFFFFFFFFFFF,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertSatF64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d98);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            unique_ptr_0d98::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test>::internal_new_84827(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64SConvertSatF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SConvertSatF64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f473);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            unique_ptr_f473::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test>::internal_new_2feac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64SConvertSatF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SConvertSatF64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, f64>);
    wasm_WasmRunner_97b6d::<isize, f64>::wasm_ctor_TestExecutionTier_91_16780(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kNumericPrefix as u8, kExprI64SConvertSatF64 as u8] as *const [u8; 4]
                as *const u8,
            __size_: 4,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected: isize = if IsValueInRangeForNumericType_isize_f64(i) {
            rt::f64_to_isize(i)
        } else if isnan_f64(i) {
            0
        } else if i < 0.0 {
            isize::MIN
        } else {
            isize::MAX
        };
        let found = wasm_CommonWasmRunner_ed68f::<isize, f64>::wasm_Call_f64_d7ffd(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, f64>,
            i,
        );
        let _cmp = CmpEQImpl_isize_isize(expected, found);
        rt::check!(_cmp, V8_Fatal, c"expected == found");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertF32(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8462_78462);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64UConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    836,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            __Cr_unique_ptr_8462_78462::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test>::internal_new_fb441(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64UConvertF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertF32(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_03bc);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64UConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    836,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            unique_ptr_03bc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test>::internal_new_7cfa6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64UConvertF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64UConvertF32(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, f32>);
    wasm_WasmRunner_97b6d::<usize, f32>::wasm_ctor_TestExecutionTier_91_3fc62(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64UConvertF32 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        if i < usize::MAX as f32 && i > -1.0 {
            let _cmp = CmpEQImpl_usize_usize(
                rt::f32_to_usize(i),
                wasm_CommonWasmRunner_ed68f::<usize, f32>::wasm_Call_f32_1e5bb(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, f32>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<uint64_t>(i) == r.Call(i)");
        } else {
            let _cmp = CmpEQImpl_usize_usize(
                0xDEADBEEFDEADBEEF,
                base_bit_cast_T_144_78137::<usize>(&wasm_CommonWasmRunner_ed68f::<usize, f32>::wasm_Call_f32_1e5bb(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, f32>,
                    i,
                )) & 0xFFFFFFFFFFFFFFFF,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertSatF32(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_278c);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64UConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    850,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            unique_ptr_278c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test>::internal_new_f2cc5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64UConvertSatF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertSatF32(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7da0);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64UConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    850,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            unique_ptr_7da0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test>::internal_new_e8e6e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64UConvertSatF32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64UConvertSatF32(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, f32>);
    wasm_WasmRunner_97b6d::<isize, f32>::wasm_ctor_TestExecutionTier_91_641d5(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kNumericPrefix as u8, kExprI64UConvertSatF32 as u8] as *const [u8; 4]
                as *const u8,
            __size_: 4,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected: usize = if i < usize::MAX as f32 && i > -1.0 {
            rt::f32_to_usize(i)
        } else if isnan(i) {
            0
        } else if (i as f64) < 0.0 {
            usize::MIN
        } else {
            usize::MAX
        };
        let found = wasm_CommonWasmRunner_ed68f::<isize, f32>::wasm_Call_f32_8b987(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, f32>,
            i,
        ) as usize;
        let _cmp = CmpEQImpl_usize_usize(expected, found);
        rt::check!(_cmp, V8_Fatal, c"expected == found");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertF64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_214b);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64UConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_214b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test>::internal_new_f36d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64UConvertF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertF64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a413);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64UConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_a413::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test>::internal_new_0fe37(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64UConvertF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64UConvertF64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<usize, f64>);
    wasm_WasmRunner_97b6d::<usize, f64>::wasm_ctor_TestExecutionTier_91_36a0d(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64UConvertF64 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        if i < usize::MAX as f32 as f64 && i > -1.0 {
            let _cmp = CmpEQImpl_usize_usize(
                rt::f64_to_usize(i),
                wasm_CommonWasmRunner_ed68f::<usize, f64>::wasm_Call_f64_aec31(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, f64>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<uint64_t>(i) == r.Call(i)");
        } else {
            let _cmp = CmpEQImpl_usize_usize(
                0xDEADBEEFDEADBEEF,
                base_bit_cast_T_144_78137::<usize>(&wasm_CommonWasmRunner_ed68f::<usize, f64>::wasm_Call_f64_aec31(
                    r as *mut wasm_CommonWasmRunner_ed68f<usize, f64>,
                    i,
                )) & 0xFFFFFFFFFFFFFFFF,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertSatF64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c9b);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64UConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    884,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            unique_ptr_2c9b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test>::internal_new_b3431(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64UConvertSatF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64UConvertSatF64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b2cd);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64UConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    884,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            unique_ptr_b2cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test>::internal_new_f282d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64UConvertSatF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64UConvertSatF64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, f64>);
    wasm_WasmRunner_97b6d::<isize, f64>::wasm_ctor_TestExecutionTier_91_16780(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kNumericPrefix as u8, kExprI64UConvertSatF64 as u8] as *const [u8; 4]
                as *const u8,
            __size_: 4,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected: isize = if i < usize::MAX as f32 as f64 && i > -1.0 {
            rt::f64_to_usize(i) as isize
        } else if isnan_f64(i) {
            0
        } else if i < 0.0 {
            usize::MIN as isize
        } else {
            usize::MAX as isize
        };
        let found = wasm_CommonWasmRunner_ed68f::<isize, f64>::wasm_Call_f64_d7ffd(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, f64>,
            i,
        );
        let _cmp = CmpEQImpl_isize_isize(expected, found);
        rt::check!(_cmp, V8_Fatal, c"expected == found");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallI64Parameter(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd06);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CallI64Parameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    904,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            unique_ptr_dd06::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test>::internal_new_dcfb7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_CallI64Parameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallI64Parameter(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4068);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CallI64Parameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    904,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            unique_ptr_4068::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test>::internal_new_736d2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_CallI64Parameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_CallI64Parameter(execution_tier: TestExecutionTier) {
    rt::local!(param_types, [ValueType; 20]);
    rt::construct_array(param_types as *mut ValueType, rt::len(param_types), |e_1| *e_1 = ValueType::new());
    for i in 0..20i32 {
        *(param_types as *mut ValueType).offset(i as isize) = kWasmI64.to_ValueType();
    }
    (*param_types)[3] = kWasmI32.to_ValueType();
    (*param_types)[4] = kWasmI32.to_ValueType();
    let sig = Signature::<ValueType>::new(1, 19, param_types as *const ValueType);
    for i in 0..19i32 {
        if i == 2 || i == 3 {
            continue;
        }
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
        let _r = rt::guard(r);
        // Build the target function.
        let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            t,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, i as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Build the calling function.
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI64Const as u8,
                    ((0xBCD12340000000Bisize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Bisize >> 56) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((0xBCD12340000000Cisize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Cisize >> 56) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (0xDi32 & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((0xBCD12340000000Eisize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Eisize >> 56) & ((1 << 7) - 1)) as u8,
                    kExprI32ConvertI64 as u8,
                    kExprI64Const as u8,
                    ((0xBCD12340000000Fisize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Fisize >> 56) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693424isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693424isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693423isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693423isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693422isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693422isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693421isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693421isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693420isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693420isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693419isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693419isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693418isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693418isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693417isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693417isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693416isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693416isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693415isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693415isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693414isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693414isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693413isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693413isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693412isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693412isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    ((-4841049366661693411isize & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693411isize >> 63) & ((1 << 7) - 1)) as u8,
                    kExprCallFunction as u8,
                    WasmFunctionCompiler::function_index(t) as u8,
                    kExprI32ConvertI64 as u8,
                ] as *const [u8; 200] as *const u8,
                __size_: 200,
            },
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            i.wrapping_add(0xB),
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"i + 0xB == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_CallI64Return_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Return_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Return_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Return_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Return_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Return_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_CallI64Return_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_CallI64Return_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_CallI64Return_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_CallI64Return_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_CallI64Return_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallI64Return(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_CallI64Return_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efac);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CallI64Return".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    935,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            unique_ptr_efac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_CallI64Return_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_CallI64Return_Test>::internal_new_22b86(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_CallI64Return_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_CallI64Return_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Return_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Return_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Return_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Return_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Return_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_CallI64Return_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_CallI64Return_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_CallI64Return_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_CallI64Return_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_CallI64Return_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallI64Return(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_CallI64Return_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_42ba);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CallI64Return".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    935,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            unique_ptr_42ba::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_CallI64Return_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_CallI64Return_Test>::internal_new_2dbcb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_CallI64Return_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_CallI64Return(execution_tier: TestExecutionTier) {
    let mut return_types = rt::room!([ValueType; 3]); // TODO(rossberg): support more in the future
    rt::construct_array(&raw mut return_types as *mut ValueType, rt::len(&raw const return_types), |e_1| {
        *e_1 = ValueType::new()
    });
    for i in 0..3i32 {
        *(&raw mut return_types as *mut ValueType).offset(i as isize) = kWasmI64.to_ValueType();
    }
    return_types[1] = kWasmI32.to_ValueType();
    let sig = Signature::<ValueType>::new(2, 1, &raw mut return_types as *const ValueType);
    rt::local!(r, wasm_WasmRunner_2f23b<isize>);
    wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
    let _r = rt::guard(r);
    // Build the target function.
    let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        t,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprI32Const as u8,
                ((7i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    // Build the first calling function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                ((0xBCD12340000000Bisize & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0xBCD12340000000Bisize >> 63) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                WasmFunctionCompiler::function_index(t) as u8,
                kExprDrop as u8,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let _cmp = CmpEQImpl_isize_isize(
        0xBCD12340000000B,
        wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
    );
    rt::check!(_cmp, V8_Fatal, c"0xBCD12340000000B == r.Call()");
}

pub unsafe fn TestI64Binop(execution_tier: TestExecutionTier, opcode: WasmOpcode, expected: isize, a: isize, b: isize) {
    {
        rt::local!(r, wasm_WasmRunner_2f23b<isize>);
        wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
        let _r = rt::guard(r);
        // return K op K
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI64Const as u8,
                    ((a & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((a >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    kExprI64Const as u8,
                    ((b & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((b >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    opcode as u8,
                ] as *const [u8; 23] as *const u8,
                __size_: 23,
            },
        );
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
    {
        rt::local!(r, WasmRunner_isize_isize_isize);
        WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
        let _r_2 = rt::guard(r);
        // return a op b
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, opcode as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                r as *mut CommonWasmRunner_isize_isize_isize,
                a,
                b,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call(a, b)");
    }
}

pub unsafe fn TestI64Cmp(execution_tier: TestExecutionTier, opcode: WasmOpcode, expected: isize, a: isize, b: isize) {
    {
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
        let _r = rt::guard(r);
        // return K op K
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI64Const as u8,
                    ((a & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((a >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    kExprI64Const as u8,
                    ((b & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((b >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    opcode as u8,
                ] as *const [u8; 23] as *const u8,
                __size_: 23,
            },
        );
        let _cmp = CmpEQImpl_isize_i32(
            expected,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
    {
        rt::local!(r, WasmRunner_i32_isize_isize);
        WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
        let _r_2 = rt::guard(r);
        // return a op b
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, opcode as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
        let _cmp = CmpEQImpl_isize_i32(
            expected,
            CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                r as *mut CommonWasmRunner_i32_isize_isize,
                a,
                b,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call(a, b)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Binops_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Binops_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Binops_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Binops_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Binops_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Binops_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Binops_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Binops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Binops_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Binops_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Binops_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Binops_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Binops_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Binops_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Binops_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Binops_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Binops(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Binops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Binops_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Binops_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_837e_2837e);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64Binops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    985,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            __Cr_unique_ptr_837e_2837e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Binops_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Binops_Test>::internal_new_5bb8a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64Binops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Binops_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Binops_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Binops_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Binops_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Binops_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Binops_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Binops_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Binops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Binops_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Binops_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Binops_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Binops_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Binops_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Binops_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Binops_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Binops_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Binops(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Binops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Binops_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Binops_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2eec);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64Binops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    985,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            unique_ptr_2eec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Binops_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Binops_Test>::internal_new_27f97(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64Binops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Binops(execution_tier: TestExecutionTier) {
    TestI64Binop(execution_tier, kExprI64Add, -5586332274295447011, 0x501B72EBABC26847, 0x625DE9793D8F79D6);
    TestI64Binop(execution_tier, kExprI64Sub, 9001903251710731490, -986316599575183314, 0x7562B6F711991B4C);
    TestI64Binop(execution_tier, kExprI64Mul, -4569547818546064176, 0x231A263C2CBC6451, -1525508720358972464);
    TestI64Binop(execution_tier, kExprI64Mul, -25963122347507043, 0x4DA1FA47C9352B73, -7926755145103166033);
    TestI64Binop(execution_tier, kExprI64Mul, 7640290486138131960, 0x185731ABE8EEA47C, 0x714EC59F1380D4C2);
    TestI64Binop(execution_tier, kExprI64DivS, -91517, -7804429147629005152, 0x00004D8F68863948);
    TestI64Binop(execution_tier, kExprI64DivU, 149016, -2208110547748911094, 0x0000631BFA72DB8B);
    TestI64Binop(execution_tier, kExprI64RemS, -664128064149968, -7315898699049040238, 0x0003E0B6B3BE7609);
    TestI64Binop(execution_tier, kExprI64RemU, 1742040017332765, 0x0CE84708C6258C81, 0x000A6FDE82016697);
    TestI64Binop(execution_tier, kExprI64And, 2531040582801836054, -5826113009450989034, 0x33B290A91A10D997);
    TestI64Binop(execution_tier, kExprI64Ior, 8556201506536114940, 0x169D9BE7BD3F0A5C, 0x66BCA28D77AF40E8);
    TestI64Binop(execution_tier, kExprI64Xor, -4605655183785456377, -5266360917648570952, 0x76FF4DA6C80688BF);
    TestI64Binop(execution_tier, kExprI64Shl, -7240704056088331264, -1203092301735358466, 9);
    TestI64Binop(execution_tier, kExprI64ShrU, 12500673744059159, -5646054159792972524, 10);
    TestI64Binop(execution_tier, kExprI64ShrS, 1725103446999874, 0x3107C791461A112B, 11);
    TestI64Binop(execution_tier, kExprI64Ror, -8960135652432576946, 0x73418D1717E4E83A, 12);
    TestI64Binop(execution_tier, kExprI64Ror, 7617662827409989779, -1441319216776843978, 13);
    TestI64Binop(execution_tier, kExprI64Rol, -2097714064174346012, 0x43938B8DB0B0F230, 14);
    TestI64Binop(execution_tier, kExprI64Rol, 8728493013947314237, -2271236689587527267, 15);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Compare_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Compare_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Compare_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Compare_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Compare_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Compare_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Compare_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Compare_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Compare_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Compare_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Compare_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Compare_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Compare_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Compare_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Compare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Compare_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Compare(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Compare_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Compare_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Compare_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2738_02738);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64Compare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1026,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            __Cr_unique_ptr_2738_02738::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Compare_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Compare_Test>::internal_new_047c2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64Compare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Compare_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Compare_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Compare_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Compare_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Compare_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Compare_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Compare_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Compare_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Compare_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Compare_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Compare_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Compare_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Compare_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Compare_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Compare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Compare_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Compare(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Compare_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Compare_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Compare_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe37);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64Compare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1026,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            unique_ptr_fe37::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Compare_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Compare_Test>::internal_new_4f89b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64Compare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Compare(execution_tier: TestExecutionTier) {
    TestI64Cmp(execution_tier, kExprI64Eq, 0, -5109939632699579152, 0x04D700B2536019A3);
    TestI64Cmp(execution_tier, kExprI64Ne, 1, -4396926475165209380, 0x52A3328F780C97A3);
    TestI64Cmp(execution_tier, kExprI64LtS, 0, 0x673636E6306B0578, 0x028EC9ECA78F7227);
    TestI64Cmp(execution_tier, kExprI64LeS, 1, -5885619698505703174, 0x7C1D21DA3DFD0CCF);
    TestI64Cmp(execution_tier, kExprI64LtU, 0, 0x7D52166381EC1CE0, 0x59F4A6A9E78CD3D8);
    TestI64Cmp(execution_tier, kExprI64LeU, 1, -2011250616713699104, -298384174782224964);
    TestI64Cmp(execution_tier, kExprI64GtS, 0, -7131169017243095423, -3105854438484871647);
    TestI64Cmp(execution_tier, kExprI64GeS, 1, 0x78DA3B2F73264E0F, 0x6FE5E2A67C501CBE);
    TestI64Cmp(execution_tier, kExprI64GtU, 0, -8112932891755840087, -3032440141855288942);
    TestI64Cmp(execution_tier, kExprI64GeU, 0, 0x0886A0C58C7AA224, 0x5DDBE5A81FD7EE47);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Clz_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Clz_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Clz_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Clz_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Clz_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Clz_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Clz_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Clz_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Clz_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Clz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Clz_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Clz_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Clz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Clz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Clz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Clz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Clz(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Clz_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Clz_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Clz_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_714d);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Clz".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1049,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1049,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1049,
                ),
                unique_ptr_714d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Clz_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Clz_Test>::internal_new_6b473(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Clz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Clz_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Clz_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Clz_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Clz_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Clz_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Clz_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Clz_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Clz_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Clz_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Clz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Clz_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Clz_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Clz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Clz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Clz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Clz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Clz(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Clz_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Clz_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Clz_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1ea9);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Clz".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1049,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1049,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1049,
                ),
                unique_ptr_1ea9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Clz_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Clz_Test>::internal_new_454a5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Clz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Clz(execution_tier: TestExecutionTier) {
    let mut values: [RunWasm_I64Clz_Struct; 65] = [
        RunWasm_I64Clz_Struct { expected: 0, input: 0x8000100000000000 },
        RunWasm_I64Clz_Struct { expected: 1, input: 0x4000050000000000 },
        RunWasm_I64Clz_Struct { expected: 2, input: 0x2000030000000000 },
        RunWasm_I64Clz_Struct { expected: 3, input: 0x1000000300000000 },
        RunWasm_I64Clz_Struct { expected: 4, input: 0x0805000000000000 },
        RunWasm_I64Clz_Struct { expected: 5, input: 0x0400600000000000 },
        RunWasm_I64Clz_Struct { expected: 6, input: 0x0200000000000000 },
        RunWasm_I64Clz_Struct { expected: 7, input: 0x010000A000000000 },
        RunWasm_I64Clz_Struct { expected: 8, input: 0x00800C0000000000 },
        RunWasm_I64Clz_Struct { expected: 9, input: 0x0040000000000000 },
        RunWasm_I64Clz_Struct { expected: 10, input: 0x0020000D00000000 },
        RunWasm_I64Clz_Struct { expected: 11, input: 0x00100F0000000000 },
        RunWasm_I64Clz_Struct { expected: 12, input: 0x0008000000000000 },
        RunWasm_I64Clz_Struct { expected: 13, input: 0x0004100000000000 },
        RunWasm_I64Clz_Struct { expected: 14, input: 0x0002002000000000 },
        RunWasm_I64Clz_Struct { expected: 15, input: 0x0001030000000000 },
        RunWasm_I64Clz_Struct { expected: 16, input: 0x0000804000000000 },
        RunWasm_I64Clz_Struct { expected: 17, input: 0x0000400500000000 },
        RunWasm_I64Clz_Struct { expected: 18, input: 0x0000205000000000 },
        RunWasm_I64Clz_Struct { expected: 19, input: 0x0000170000000000 },
        RunWasm_I64Clz_Struct { expected: 20, input: 0x0000087000000000 },
        RunWasm_I64Clz_Struct { expected: 21, input: 0x0000040500000000 },
        RunWasm_I64Clz_Struct { expected: 22, input: 0x0000020300000000 },
        RunWasm_I64Clz_Struct { expected: 23, input: 0x0000010100000000 },
        RunWasm_I64Clz_Struct { expected: 24, input: 0x0000008900000000 },
        RunWasm_I64Clz_Struct { expected: 25, input: 0x0000004100000000 },
        RunWasm_I64Clz_Struct { expected: 26, input: 0x0000002200000000 },
        RunWasm_I64Clz_Struct { expected: 27, input: 0x0000001300000000 },
        RunWasm_I64Clz_Struct { expected: 28, input: 0x0000000800000000 },
        RunWasm_I64Clz_Struct { expected: 29, input: 0x0000000400000000 },
        RunWasm_I64Clz_Struct { expected: 30, input: 0x0000000200000000 },
        RunWasm_I64Clz_Struct { expected: 31, input: 0x0000000100000000 },
        RunWasm_I64Clz_Struct { expected: 32, input: 0x0000000080001000 },
        RunWasm_I64Clz_Struct { expected: 33, input: 0x0000000040000500 },
        RunWasm_I64Clz_Struct { expected: 34, input: 0x0000000020000300 },
        RunWasm_I64Clz_Struct { expected: 35, input: 0x0000000010000003 },
        RunWasm_I64Clz_Struct { expected: 36, input: 0x0000000008050000 },
        RunWasm_I64Clz_Struct { expected: 37, input: 0x0000000004006000 },
        RunWasm_I64Clz_Struct { expected: 38, input: 0x0000000002000000 },
        RunWasm_I64Clz_Struct { expected: 39, input: 0x00000000010000A0 },
        RunWasm_I64Clz_Struct { expected: 40, input: 0x0000000000800C00 },
        RunWasm_I64Clz_Struct { expected: 41, input: 0x0000000000400000 },
        RunWasm_I64Clz_Struct { expected: 42, input: 0x000000000020000D },
        RunWasm_I64Clz_Struct { expected: 43, input: 0x0000000000100F00 },
        RunWasm_I64Clz_Struct { expected: 44, input: 0x0000000000080000 },
        RunWasm_I64Clz_Struct { expected: 45, input: 0x0000000000041000 },
        RunWasm_I64Clz_Struct { expected: 46, input: 0x0000000000020020 },
        RunWasm_I64Clz_Struct { expected: 47, input: 0x0000000000010300 },
        RunWasm_I64Clz_Struct { expected: 48, input: 0x0000000000008040 },
        RunWasm_I64Clz_Struct { expected: 49, input: 0x0000000000004005 },
        RunWasm_I64Clz_Struct { expected: 50, input: 0x0000000000002050 },
        RunWasm_I64Clz_Struct { expected: 51, input: 0x0000000000001700 },
        RunWasm_I64Clz_Struct { expected: 52, input: 0x0000000000000870 },
        RunWasm_I64Clz_Struct { expected: 53, input: 0x0000000000000405 },
        RunWasm_I64Clz_Struct { expected: 54, input: 0x0000000000000203 },
        RunWasm_I64Clz_Struct { expected: 55, input: 0x0000000000000101 },
        RunWasm_I64Clz_Struct { expected: 56, input: 0x0000000000000089 },
        RunWasm_I64Clz_Struct { expected: 57, input: 0x0000000000000041 },
        RunWasm_I64Clz_Struct { expected: 58, input: 0x0000000000000022 },
        RunWasm_I64Clz_Struct { expected: 59, input: 0x0000000000000013 },
        RunWasm_I64Clz_Struct { expected: 60, input: 8 },
        RunWasm_I64Clz_Struct { expected: 61, input: 4 },
        RunWasm_I64Clz_Struct { expected: 62, input: 2 },
        RunWasm_I64Clz_Struct { expected: 63, input: 1 },
        RunWasm_I64Clz_Struct { expected: 64, input: 0 },
    ];
    rt::local!(r, wasm_WasmRunner_97b6d<isize, usize>);
    wasm_WasmRunner_97b6d::<isize, usize>::wasm_ctor_TestExecutionTier_91_cf1d6(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64Clz as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let mut i: usize = 0;
    while i < rt::len(&raw const values) {
        let _cmp = CmpEQImpl_isize_isize(
            (*(&raw mut values as *mut RunWasm_I64Clz_Struct).add(i)).expected,
            wasm_CommonWasmRunner_ed68f::<isize, usize>::wasm_Call_usize_11661(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, usize>,
                (*(&raw mut values as *mut RunWasm_I64Clz_Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"values[i].expected == r.Call(values[i].input)");
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_I64Clz_Struct {
    pub expected: isize,
    pub input: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ctz_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ctz_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ctz_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ctz_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ctz_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ctz_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ctz_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Ctz_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Ctz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Ctz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Ctz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ctz(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Ctz_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9430);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Ctz".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1094,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1094,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1094,
                ),
                unique_ptr_9430::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Ctz_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Ctz_Test>::internal_new_66b87(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Ctz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ctz_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ctz_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ctz_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ctz_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ctz_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ctz_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ctz_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Ctz_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Ctz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Ctz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Ctz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ctz(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Ctz_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_de88);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Ctz".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1094,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1094,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1094,
                ),
                unique_ptr_de88::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Ctz_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Ctz_Test>::internal_new_41ac4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Ctz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Ctz(execution_tier: TestExecutionTier) {
    let mut values: [RunWasm_I64Ctz_Struct; 65] = [
        RunWasm_I64Ctz_Struct { expected: 64, input: 0 },
        RunWasm_I64Ctz_Struct { expected: 63, input: 0x8000000000000000 },
        RunWasm_I64Ctz_Struct { expected: 62, input: 0x4000000000000000 },
        RunWasm_I64Ctz_Struct { expected: 61, input: 0x2000000000000000 },
        RunWasm_I64Ctz_Struct { expected: 60, input: 0x1000000000000000 },
        RunWasm_I64Ctz_Struct { expected: 59, input: 0xA800000000000000 },
        RunWasm_I64Ctz_Struct { expected: 58, input: 0xF400000000000000 },
        RunWasm_I64Ctz_Struct { expected: 57, input: 0x6200000000000000 },
        RunWasm_I64Ctz_Struct { expected: 56, input: 0x9100000000000000 },
        RunWasm_I64Ctz_Struct { expected: 55, input: 0xCD80000000000000 },
        RunWasm_I64Ctz_Struct { expected: 54, input: 0x0940000000000000 },
        RunWasm_I64Ctz_Struct { expected: 53, input: 0xAF20000000000000 },
        RunWasm_I64Ctz_Struct { expected: 52, input: 0xAC10000000000000 },
        RunWasm_I64Ctz_Struct { expected: 51, input: 0xE0B8000000000000 },
        RunWasm_I64Ctz_Struct { expected: 50, input: 0x9CE4000000000000 },
        RunWasm_I64Ctz_Struct { expected: 49, input: 0xC792000000000000 },
        RunWasm_I64Ctz_Struct { expected: 48, input: 0xB8F1000000000000 },
        RunWasm_I64Ctz_Struct { expected: 47, input: 0x3B9F800000000000 },
        RunWasm_I64Ctz_Struct { expected: 46, input: 0xDB4C400000000000 },
        RunWasm_I64Ctz_Struct { expected: 45, input: 0xE9A3200000000000 },
        RunWasm_I64Ctz_Struct { expected: 44, input: 0xFCA6100000000000 },
        RunWasm_I64Ctz_Struct { expected: 43, input: 0x6C8A780000000000 },
        RunWasm_I64Ctz_Struct { expected: 42, input: 0x8CE5A40000000000 },
        RunWasm_I64Ctz_Struct { expected: 41, input: 0xCB7D020000000000 },
        RunWasm_I64Ctz_Struct { expected: 40, input: 0xCB4DC10000000000 },
        RunWasm_I64Ctz_Struct { expected: 39, input: 0xDFBEC58000000000 },
        RunWasm_I64Ctz_Struct { expected: 38, input: 0x27A9DB4000000000 },
        RunWasm_I64Ctz_Struct { expected: 37, input: 0xDE3BCB2000000000 },
        RunWasm_I64Ctz_Struct { expected: 36, input: 0xD7E8A61000000000 },
        RunWasm_I64Ctz_Struct { expected: 35, input: 0x9AFDBC8800000000 },
        RunWasm_I64Ctz_Struct { expected: 34, input: 0x9AFDBC8400000000 },
        RunWasm_I64Ctz_Struct { expected: 33, input: 0x9AFDBC8200000000 },
        RunWasm_I64Ctz_Struct { expected: 32, input: 0x9AFDBC8100000000 },
        RunWasm_I64Ctz_Struct { expected: 31, input: 0x0000000080000000 },
        RunWasm_I64Ctz_Struct { expected: 30, input: 0x0000000040000000 },
        RunWasm_I64Ctz_Struct { expected: 29, input: 0x0000000020000000 },
        RunWasm_I64Ctz_Struct { expected: 28, input: 0x0000000010000000 },
        RunWasm_I64Ctz_Struct { expected: 27, input: 0x00000000A8000000 },
        RunWasm_I64Ctz_Struct { expected: 26, input: 0x00000000F4000000 },
        RunWasm_I64Ctz_Struct { expected: 25, input: 0x0000000062000000 },
        RunWasm_I64Ctz_Struct { expected: 24, input: 0x0000000091000000 },
        RunWasm_I64Ctz_Struct { expected: 23, input: 0x00000000CD800000 },
        RunWasm_I64Ctz_Struct { expected: 22, input: 0x0000000009400000 },
        RunWasm_I64Ctz_Struct { expected: 21, input: 0x00000000AF200000 },
        RunWasm_I64Ctz_Struct { expected: 20, input: 0x00000000AC100000 },
        RunWasm_I64Ctz_Struct { expected: 19, input: 0x00000000E0B80000 },
        RunWasm_I64Ctz_Struct { expected: 18, input: 0x000000009CE40000 },
        RunWasm_I64Ctz_Struct { expected: 17, input: 0x00000000C7920000 },
        RunWasm_I64Ctz_Struct { expected: 16, input: 0x00000000B8F10000 },
        RunWasm_I64Ctz_Struct { expected: 15, input: 0x000000003B9F8000 },
        RunWasm_I64Ctz_Struct { expected: 14, input: 0x00000000DB4C4000 },
        RunWasm_I64Ctz_Struct { expected: 13, input: 0x00000000E9A32000 },
        RunWasm_I64Ctz_Struct { expected: 12, input: 0x00000000FCA61000 },
        RunWasm_I64Ctz_Struct { expected: 11, input: 0x000000006C8A7800 },
        RunWasm_I64Ctz_Struct { expected: 10, input: 0x000000008CE5A400 },
        RunWasm_I64Ctz_Struct { expected: 9, input: 0x00000000CB7D0200 },
        RunWasm_I64Ctz_Struct { expected: 8, input: 0x00000000CB4DC100 },
        RunWasm_I64Ctz_Struct { expected: 7, input: 0x00000000DFBEC580 },
        RunWasm_I64Ctz_Struct { expected: 6, input: 0x0000000027A9DB40 },
        RunWasm_I64Ctz_Struct { expected: 5, input: 0x00000000DE3BCB20 },
        RunWasm_I64Ctz_Struct { expected: 4, input: 0x00000000D7E8A610 },
        RunWasm_I64Ctz_Struct { expected: 3, input: 0x000000009AFDBC88 },
        RunWasm_I64Ctz_Struct { expected: 2, input: 0x000000009AFDBC84 },
        RunWasm_I64Ctz_Struct { expected: 1, input: 0x000000009AFDBC82 },
        RunWasm_I64Ctz_Struct { expected: 0, input: 0x000000009AFDBC81 },
    ];
    rt::local!(r, wasm_WasmRunner_97b6d<isize, usize>);
    wasm_WasmRunner_97b6d::<isize, usize>::wasm_ctor_TestExecutionTier_91_cf1d6(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64Ctz as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let mut i: usize = 0;
    while i < rt::len(&raw const values) {
        let _cmp = CmpEQImpl_isize_isize(
            (*(&raw mut values as *mut RunWasm_I64Ctz_Struct).add(i)).expected,
            wasm_CommonWasmRunner_ed68f::<isize, usize>::wasm_Call_usize_11661(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, usize>,
                (*(&raw mut values as *mut RunWasm_I64Ctz_Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"values[i].expected == r.Call(values[i].input)");
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_I64Ctz_Struct {
    pub expected: isize,
    pub input: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Popcnt2(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_522c);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64Popcnt2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1139,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            unique_ptr_522c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test>::internal_new_3797c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64Popcnt2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Popcnt2(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c235);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64Popcnt2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1139,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            unique_ptr_c235::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test>::internal_new_f2af6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64Popcnt2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Popcnt2(execution_tier: TestExecutionTier) {
    let mut values: [RunWasm_I64Popcnt2_Struct; 5] = [
        RunWasm_I64Popcnt2_Struct { expected: 64, input: 0xFFFFFFFFFFFFFFFF },
        RunWasm_I64Popcnt2_Struct { expected: 0, input: 0 },
        RunWasm_I64Popcnt2_Struct { expected: 2, input: 0x0000080000008000 },
        RunWasm_I64Popcnt2_Struct { expected: 26, input: 0x1123456782345678 },
        RunWasm_I64Popcnt2_Struct { expected: 38, input: 0xFFEDCBA09EDCBA09 },
    ];
    rt::local!(r, wasm_WasmRunner_97b6d<isize, usize>);
    wasm_WasmRunner_97b6d::<isize, usize>::wasm_ctor_TestExecutionTier_91_cf1d6(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64Popcnt as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let mut i: usize = 0;
    while i < rt::len(&raw const values) {
        let _cmp = CmpEQImpl_isize_isize(
            (*(&raw mut values as *mut RunWasm_I64Popcnt2_Struct).add(i)).expected,
            wasm_CommonWasmRunner_ed68f::<isize, usize>::wasm_Call_usize_11661(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, usize>,
                (*(&raw mut values as *mut RunWasm_I64Popcnt2_Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"values[i].expected == r.Call(values[i].input)");
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_I64Popcnt2_Struct {
    pub expected: isize,
    pub input: usize,
}

/// Test the WasmRunner with an Int64 return value and different numbers of
/// Int64 parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
        RunWasm_I64WasmRunner(test_execution_tier::kLiftoff);
    }
}

pub static RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4304);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64WasmRunner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            unique_ptr_4304::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test>::internal_new_af5e3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64WasmRunner_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
        RunWasm_I64WasmRunner(test_execution_tier::kTurbofan);
    }
}

pub static RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3585_63585);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64WasmRunner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            __Cr_unique_ptr_3585_63585::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test>::internal_new_c5512(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64WasmRunner_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64WasmRunner(execution_tier: TestExecutionTier) {
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        rt::local!(r, wasm_WasmRunner_2f23b<isize>);
        wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI64Const as u8,
                    ((i & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((i >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                ] as *const [u8; 11] as *const u8,
                __size_: 11,
            },
        );
        let _cmp = CmpEQImpl_isize_isize(
            i,
            wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
        );
        rt::check!(_cmp, V8_Fatal, c"i == r.Call()");
    }
    {
        rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
        wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
        let _r_2 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> { __begin_: &[kExprLocalGet as u8, 0] as *const [u8; 2] as *const u8, __size_: 2 },
        );
        let range_2 = ValueHelper::int64_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                i,
                wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                    i,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == r.Call(i)");
        }
    }
    {
        rt::local!(r, WasmRunner_isize_isize_isize);
        WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
        let _r_3 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Xor as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
        let range_3 = ValueHelper::int64_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let range_4 = ValueHelper::int64_vector();
            for j in rt::values(range_4.begin(), range_4.end()) {
                let _cmp = CmpEQImpl_isize_isize(
                    i ^ j,
                    CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                        r as *mut CommonWasmRunner_isize_isize_isize,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"i ^ j == r.Call(i, j)");
            }
        }
    }
    {
        rt::local!(r, WasmRunner_isize_isize_isize_isize);
        WasmRunner_isize_isize_isize_isize::wasm_ctor_TestExecutionTier_91_077cb(r, execution_tier);
        let _r_4 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprLocalGet as u8,
                    1,
                    kExprLocalGet as u8,
                    2,
                    kExprI64Xor as u8,
                    kExprI64Xor as u8,
                ] as *const [u8; 8] as *const u8,
                __size_: 8,
            },
        );
        let range_5 = ValueHelper::int64_vector();
        for i in rt::values(range_5.begin(), range_5.end()) {
            let range_6 = ValueHelper::int64_vector();
            for j in rt::values(range_6.begin(), range_6.end()) {
                let _cmp = CmpEQImpl_isize_isize(
                    i ^ j ^ j,
                    CommonWasmRunner_isize_isize_isize_isize::Call_isize(
                        r as *mut CommonWasmRunner_isize_isize_isize_isize,
                        i,
                        j,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"i ^ j ^ j == r.Call(i, j, j)");
                let _cmp = CmpEQImpl_isize_isize(
                    j ^ i ^ j,
                    CommonWasmRunner_isize_isize_isize_isize::Call_isize(
                        r as *mut CommonWasmRunner_isize_isize_isize_isize,
                        j,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"j ^ i ^ j == r.Call(j, i, j)");
                let _cmp = CmpEQImpl_isize_isize(
                    j ^ j ^ i,
                    CommonWasmRunner_isize_isize_isize_isize::Call_isize(
                        r as *mut CommonWasmRunner_isize_isize_isize_isize,
                        j,
                        j,
                        i,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"j ^ j ^ i == r.Call(j, j, i)");
            }
        }
    }
    {
        rt::local!(r, WasmRunner_isize_isize_isize_isize_isize);
        WasmRunner_isize_isize_isize_isize_isize::wasm_ctor_TestExecutionTier_91_98f49(r, execution_tier);
        let _r_5 = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprLocalGet as u8,
                    1,
                    kExprLocalGet as u8,
                    2,
                    kExprLocalGet as u8,
                    3,
                    kExprI64Xor as u8,
                    kExprI64Xor as u8,
                    kExprI64Xor as u8,
                ] as *const [u8; 11] as *const u8,
                __size_: 11,
            },
        );
        let range_7 = ValueHelper::int64_vector();
        for i in rt::values(range_7.begin(), range_7.end()) {
            let range_8 = ValueHelper::int64_vector();
            for j in rt::values(range_8.begin(), range_8.end()) {
                let _cmp = CmpEQImpl_isize_isize(
                    i ^ j ^ j ^ j,
                    CommonWasmRunner_isize_isize_isize_isize_isize::Call_isize(
                        r as *mut CommonWasmRunner_isize_isize_isize_isize_isize,
                        i,
                        j,
                        j,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"i ^ j ^ j ^ j == r.Call(i, j, j, j)");
                let _cmp = CmpEQImpl_isize_isize(
                    j ^ i ^ j ^ j,
                    CommonWasmRunner_isize_isize_isize_isize_isize::Call_isize(
                        r as *mut CommonWasmRunner_isize_isize_isize_isize_isize,
                        j,
                        i,
                        j,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"j ^ i ^ j ^ j == r.Call(j, i, j, j)");
                let _cmp = CmpEQImpl_isize_isize(
                    j ^ j ^ i ^ j,
                    CommonWasmRunner_isize_isize_isize_isize_isize::Call_isize(
                        r as *mut CommonWasmRunner_isize_isize_isize_isize_isize,
                        j,
                        j,
                        i,
                        j,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"j ^ j ^ i ^ j == r.Call(j, j, i, j)");
                let _cmp = CmpEQImpl_isize_isize(
                    j ^ j ^ j ^ i,
                    CommonWasmRunner_isize_isize_isize_isize_isize::Call_isize(
                        r as *mut CommonWasmRunner_isize_isize_isize_isize_isize,
                        j,
                        j,
                        j,
                        i,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"j ^ j ^ j ^ i == r.Call(j, j, j, i)");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Call_Int64Sub(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e315);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Call_Int64Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1205,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            unique_ptr_e315::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test>::internal_new_d1011(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Call_Int64Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Call_Int64Sub(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6410);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Call_Int64Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1205,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            unique_ptr_6410::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test>::internal_new_d765f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Call_Int64Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Call_Int64Sub(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    // Build the target function.
    let sigs = rt::room!(TestSignatures);
    let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::l_ll(), std::ptr::null::<i8>());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        t,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Sub as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    // Build the caller function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprCallFunction as u8,
                WasmFunctionCompiler::function_index(t) as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = CmpEQImpl_isize_isize(
                SubWithWraparound_isize(i, j),
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i,
                    j,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"base::SubWithWraparound(i, j) == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_LoadStoreI64_sx(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_02f6_d02f6);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_LoadStoreI64_sx".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1223,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            __Cr_unique_ptr_02f6_d02f6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test>::internal_new_933b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_LoadStoreI64_sx_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_LoadStoreI64_sx(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7c5);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_LoadStoreI64_sx".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1223,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            unique_ptr_a7c5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test>::internal_new_52c32(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_LoadStoreI64_sx_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_LoadStoreI64_sx(execution_tier: TestExecutionTier) {
    let mut loads: [u8; 4] =
        [kExprI64LoadMem8S as u8, kExprI64LoadMem16S as u8, kExprI64LoadMem32S as u8, kExprI64LoadMem as u8];
    let mut m: usize = 0;
    while m < rt::len(&raw const loads) {
        {
            rt::local!(r, wasm_WasmRunner_2f23b<isize>);
            wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems_u8(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmPageSize as u32,
                address_type::kI32,
            );
            let mut code: [u8; 15] = [
                kExprI32Const as u8,
                /* -- */ 8,
                kExprI32Const as u8,
                /* -- */ 0,
                /* -- */ *(&raw mut loads as *mut u8).add(m),
                /* -- */ 0,
                /* -- */ 0,
                /* -- */ kExprI64StoreMem as u8,
                /* -- */ 0,
                /* -- */ 0,
                kExprI32Const as u8,
                /* -- */ 0,
                /* -- */ *(&raw mut loads as *mut u8).add(m),
                /* -- */ 0,
                /* -- */ 0,
            ];
            WasmRunnerBase::Build_u8_ptr(
                r as *mut WasmRunnerBase,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            );
            // Try a bunch of different negative values.
            let mut i: i32 = -1;
            while i >= -128 {
                let size: i32 = 1i32.wrapping_shl(m as u32);
                TestingModuleBuilder::BlankMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
                *memory.offset(size.wrapping_sub(1) as isize) = i as u8; // set the high order byte.
                let expected = (i as usize).wrapping_shl(size.wrapping_sub(1).wrapping_mul(8) as u32) as isize;
                let _cmp = CmpEQImpl_isize_isize(
                    expected,
                    wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
                let _cmp = base_CmpEQImpl_T_T_424_16181(
                    i as u8,
                    *memory.offset(8i32.wrapping_add(size).wrapping_sub(1) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"static_cast<uint8_t>(i) == memory[8 + size - 1]");
                for j in size..8 {
                    let _cmp = CmpEQImpl_i32_u8(255, *memory.offset(8i32.wrapping_add(j) as isize));
                    rt::check!(_cmp, V8_Fatal, c"255 == memory[8 + j]");
                }
                i = i.wrapping_sub(11);
            }
        }
        m = m.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ReinterpretF64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5917);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1266,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            unique_ptr_5917::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test>::internal_new_a86b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64ReinterpretF64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f2b);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1266,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            unique_ptr_4f2b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test>::internal_new_0e56c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64ReinterpretF64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<isize>);
    wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Float64(), false) as u8,
                0,
                0,
                kExprI64ReinterpretF64 as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let range_1 = ValueHelper::int32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = MulWithWraparound_isize(i as isize, 0x300010001);
        TestingModuleBuilder::WriteMemory::<isize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_SignallingNanSurvivesI64ReinterpretF64(test_execution_tier::kLiftoff);
    }
}

pub static RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_24df_024df);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1282,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            __Cr_unique_ptr_24df_024df::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test>,
                >(TestFactoryImpl::<
                    RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test,
                >::internal_new_1795a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_SignallingNanSurvivesI64ReinterpretF64(test_execution_tier::kTurbofan);
    }
}

pub static RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c09_e5c09);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1282,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            __Cr_unique_ptr_5c09_e5c09::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test>,
                >(TestFactoryImpl::<
                    RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test,
                >::internal_new_ab80f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_SignallingNanSurvivesI64ReinterpretF64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<isize>);
    wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprF64Const as u8, 0, 0, 0, 0, 0, 0, 0xF4, 0x7F, kExprI64ReinterpretF64 as u8]
                as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    // This is a signalling nan.
    let _cmp = CmpEQImpl_isize_isize(
        0x7FF4000000000000,
        wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x7FF4000000000000 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64ReinterpretI64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ff0);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F64ReinterpretI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1291,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            unique_ptr_8ff0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test>::internal_new_a9b9e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_F64ReinterpretI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64ReinterpretI64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7c8);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64ReinterpretI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1291,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            unique_ptr_f7c8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test>::internal_new_300e3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_F64ReinterpretI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F64ReinterpretI64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
    wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0,
                kExprF64ReinterpretI64 as u8,
                LoadStoreOpcodeOf(MachineType::Float64(), true) as u8,
                0,
                0,
                kExprLocalGet as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let range_1 = ValueHelper::int32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let expected = MulWithWraparound_isize(i as isize, 0x300010001);
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                expected,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.Call(expected)");
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            TestingModuleBuilder::ReadMemory::<isize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadMemory<int64_t>(&memory[0])");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_LoadMemI64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73c0);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_LoadMemI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1308,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            unique_ptr_73c0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test>::internal_new_27cbd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_LoadMemI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_LoadMemI64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d5e6_3d5e6);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_LoadMemI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1308,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            __Cr_unique_ptr_d5e6_3d5e6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test>::internal_new_3579b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_LoadMemI64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_LoadMemI64(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<isize>);
    wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
        address_type::kI32,
    );
    TestingModuleBuilder::RandomizeMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 1111);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int64(), false) as u8,
                0,
                0,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    TestingModuleBuilder::WriteMemory::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        0x1ABBCCDD00112233,
    );
    let _cmp = CmpEQImpl_i64_isize(
        0x1ABBCCDD00112233,
        wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x1ABBCCDD00112233LL == r.Call()");
    TestingModuleBuilder::WriteMemory::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        0x33AABBCCDD001122,
    );
    let _cmp = CmpEQImpl_i64_isize(
        0x33AABBCCDD001122,
        wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
    );
    rt::check!(_cmp, V8_Fatal, c"0x33AABBCCDD001122LL == r.Call()");
    TestingModuleBuilder::WriteMemory::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        77777777,
    );
    let _cmp = CmpEQImpl_i32_isize(
        77777777,
        wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
    );
    rt::check!(_cmp, V8_Fatal, c"77777777 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_LoadMemI64_alignment(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a80);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_LoadMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1326,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            unique_ptr_7a80::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test>::internal_new_e82f1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_LoadMemI64_alignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_LoadMemI64_alignment(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7f9);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_LoadMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1326,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            unique_ptr_d7f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test>::internal_new_6979f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_LoadMemI64_alignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_LoadMemI64_alignment(execution_tier: TestExecutionTier) {
    let mut alignment: u8 = 0;
    while alignment <= 3 {
        {
            rt::local!(r, wasm_WasmRunner_2f23b<isize>);
            wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                (kWasmPageSize / size_of::<isize>()) as u32,
                address_type::kI32,
            );
            TestingModuleBuilder::RandomizeMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 1111);
            WasmRunnerBase::Build_initializer_list_const_u8(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        LoadStoreOpcodeOf(MachineType::Int64(), false) as u8,
                        alignment,
                        0,
                    ] as *const [u8; 5] as *const u8,
                    __size_: 5,
                },
            );
            TestingModuleBuilder::WriteMemory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                0x1ABBCCDD00112233,
            );
            let _cmp = CmpEQImpl_i64_isize(
                0x1ABBCCDD00112233,
                wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
            );
            rt::check!(_cmp, V8_Fatal, c"0x1ABBCCDD00112233LL == r.Call()");
            TestingModuleBuilder::WriteMemory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                0x33AABBCCDD001122,
            );
            let _cmp = CmpEQImpl_i64_isize(
                0x33AABBCCDD001122,
                wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
            );
            rt::check!(_cmp, V8_Fatal, c"0x33AABBCCDD001122LL == r.Call()");
            TestingModuleBuilder::WriteMemory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                77777777,
            );
            let _cmp = CmpEQImpl_i32_isize(
                77777777,
                wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
            );
            rt::check!(_cmp, V8_Fatal, c"77777777 == r.Call()");
        }
        alignment = alignment.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemI64_Sum(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3978);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemI64_Sum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            unique_ptr_3978::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test>::internal_new_1dd7b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_MemI64_Sum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemI64_Sum(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d599);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemI64_Sum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            unique_ptr_d599::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test>::internal_new_0b3d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_MemI64_Sum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemI64_Sum(execution_tier: TestExecutionTier) {
    let kNumElems: i32 = 20;
    rt::local!(r, wasm_WasmRunner_97b6d<usize, i32>);
    wasm_WasmRunner_97b6d::<usize, i32>::wasm_ctor_TestExecutionTier_91_8a577(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let kSum = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmI64.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLoop as u8,
                kVoidCode,
                kExprLocalGet as u8,
                0u8,
                kExprIf as u8,
                kVoidCode,
                kExprBlock as u8,
                kVoidCode,
                kExprLocalGet as u8,
                kSum,
                kExprLocalGet as u8,
                0u8,
                LoadStoreOpcodeOf(MachineType::Int64(), false) as u8,
                0u8,
                0u8,
                kExprI64Add as u8,
                kExprLocalSet as u8,
                kSum,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (8i32 & ((1 << 7) - 1)) as u8,
                kExprI32Sub as u8,
                kExprLocalSet as u8,
                0u8,
                kExprEnd as u8,
                kExprBr as u8,
                1u8,
                kExprEnd as u8,
                kExprEnd as u8,
                kExprLocalGet as u8,
                1u8,
            ] as *const [u8; 32] as *const u8,
            __size_: 32,
        },
    );
    // Run 4 trials.
    for i in 0..3i32 {
        TestingModuleBuilder::RandomizeMemory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            i.wrapping_mul(33) as u32,
        );
        let mut expected: usize = 0;
        let mut j = kNumElems.wrapping_sub(1) as usize;
        while j > 0 {
            expected = expected.wrapping_add(TestingModuleBuilder::ReadMemory::<usize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(j),
            ));
            j = j.wrapping_sub(1);
        }
        let result = wasm_CommonWasmRunner_ed68f::<usize, i32>::wasm_Call_i32_cc7e2(
            r as *mut wasm_CommonWasmRunner_ed68f<usize, i32>,
            8i32.wrapping_mul(kNumElems.wrapping_sub(1)),
        );
        let _cmp = CmpEQImpl_usize_usize(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_StoreMemI64_alignment(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7e10_d7e10);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_StoreMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1377,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            __Cr_unique_ptr_7e10_d7e10::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test>::internal_new_002fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_StoreMemI64_alignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_StoreMemI64_alignment(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_896c);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_StoreMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1377,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            unique_ptr_896c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test>::internal_new_3ef6d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_StoreMemI64_alignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_StoreMemI64_alignment(execution_tier: TestExecutionTier) {
    let kWritten: isize = 0x12345678ABCD0011;
    let mut i: u8 = 0;
    while i <= 3 {
        {
            rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
            wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                (kWasmPageSize / size_of::<isize>()) as u32,
                address_type::kI32,
            );
            WasmRunnerBase::Build_initializer_list_const_u8(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        kExprLocalGet as u8,
                        0,
                        LoadStoreOpcodeOf(MachineType::Int64(), true) as u8,
                        i,
                        0,
                        kExprLocalGet as u8,
                        0,
                    ] as *const [u8; 9] as *const u8,
                    __size_: 9,
                },
            );
            TestingModuleBuilder::RandomizeMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 1111);
            TestingModuleBuilder::WriteMemory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                0,
            );
            let _cmp = CmpEQImpl_isize_isize(
                kWritten,
                wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
                    r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
                    kWritten,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"kWritten == r.Call(kWritten)");
            let _cmp = CmpEQImpl_isize_isize(
                kWritten,
                TestingModuleBuilder::ReadMemory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"kWritten == r.builder().ReadMemory(&memory[0])");
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Global_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Global_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Global_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Global_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Global_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Global_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Global_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Global_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Global_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Global_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Global_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Global_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Global_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Global_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Global_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Global_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Global(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Global_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Global_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Global_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b7c);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64Global".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1395,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            unique_ptr_9b7c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Global_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Global_Test>::internal_new_68afe(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_I64Global_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Global_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Global_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Global_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Global_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Global_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Global_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Global_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Global_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Global_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Global_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Global_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Global_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Global_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Global_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Global_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Global_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Global(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Global_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Global_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Global_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_29db_729db);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64Global".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1395,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            __Cr_unique_ptr_29db_729db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Global_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Global_Test>::internal_new_51bbb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_I64Global_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Global(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    let global =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmI64.to_ValueType());
    // global = global + p0
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprGlobalGet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kExprI64SConvertI32 as u8,
                kExprI64And as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), global, {
        rt::local!(v_1, WasmValue);
        WasmValue::ctor_isize(v_1, -1);
        *v_1
    });
    let mut i: i32 = 9;
    while i < 444444 {
        let global_val = WasmValue::to_i64(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            global,
        ));
        let expected = global_val & i as isize;
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            i,
        );
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            WasmValue::to_i64(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                global,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == r.builder().ReadGlobal(*global).to_i64()");
        i = i.wrapping_add(111111);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Eqz_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eqz_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eqz_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eqz_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eqz_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eqz_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Eqz_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Eqz_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Eqz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Eqz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Eqz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Eqz(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Eqz_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_24b4_224b4);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Eqz".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1414,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1414,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1414,
                ),
                __Cr_unique_ptr_24b4_224b4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Eqz_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Eqz_Test>::internal_new_a4c06(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Eqz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Eqz_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eqz_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eqz_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eqz_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eqz_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eqz_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Eqz_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Eqz_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Eqz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Eqz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Eqz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Eqz(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Eqz_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2618);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Eqz".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1414,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1414,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1414,
                ),
                unique_ptr_2618::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Eqz_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Eqz_Test>::internal_new_3293d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Eqz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Eqz(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, isize>);
    wasm_WasmRunner_97b6d::<i32, isize>::wasm_ctor_TestExecutionTier_91_634b6(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64Eqz as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let result: i32 = if i == 0 { 1 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            result,
            wasm_CommonWasmRunner_ed68f::<i32, isize>::wasm_Call_isize_0e6ca(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, isize>,
                i,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"result == r.Call(i)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ror_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Ror_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ror_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ror_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ror_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ror_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ror_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Ror_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ror_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Ror_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Ror_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Ror_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Ror_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Ror_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Ror_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Ror_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ror(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Ror_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Ror_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Ror_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_60de);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Ror".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1424,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1424,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1424,
                ),
                unique_ptr_60de::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Ror_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Ror_Test>::internal_new_b7a83(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Ror_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ror_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Ror_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ror_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ror_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ror_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ror_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ror_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Ror_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ror_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Ror_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Ror_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Ror_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Ror_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Ror_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Ror_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Ror_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Ror(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Ror_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Ror_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Ror_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_eb17_8eb17);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Ror".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1424,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1424,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1424,
                ),
                __Cr_unique_ptr_eb17_8eb17::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Ror_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Ror_Test>::internal_new_efcb8(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Ror_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Ror(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Ror as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = RotateRight64(i, j & 0x3F) as isize;
            let _cmp = CmpEQImpl_isize_isize(
                expected,
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i as isize,
                    j as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Rol_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_I64Rol_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Rol_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Rol_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Rol_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Rol_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Rol_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_I64Rol_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_I64Rol_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_I64Rol_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_I64Rol_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_I64Rol_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_I64Rol_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_I64Rol_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_I64Rol_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_I64Rol_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Rol(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_I64Rol_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_I64Rol_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_I64Rol_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ed08);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_I64Rol".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1436,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1436,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1436,
                ),
                unique_ptr_ed08::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_I64Rol_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_I64Rol_Test>::internal_new_d5057(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmLiftoff_I64Rol_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Rol_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_I64Rol_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Rol_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Rol_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Rol_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Rol_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Rol_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_I64Rol_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_I64Rol_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_I64Rol_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_I64Rol_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_I64Rol_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_I64Rol_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_I64Rol_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_I64Rol_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_I64Rol_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64Rol(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_I64Rol_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_I64Rol_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_I64Rol_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a9e7);
            string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_I64Rol".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1436,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1436,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                    1436,
                ),
                unique_ptr_a9e7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_I64Rol_Test>>(
                        TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_I64Rol_Test>::internal_new_46ed6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasm64Test_RunWasmTurbofan_I64Rol_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64Rol(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_isize_isize_isize);
    WasmRunner_isize_isize_isize::wasm_ctor_TestExecutionTier_91_7b859(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Rol as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let range_1 = ValueHelper::uint64_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = RotateLeft64(i, j & 0x3F) as isize;
            let _cmp = CmpEQImpl_isize_isize(
                expected,
                CommonWasmRunner_isize_isize_isize::wasm_Call_isize_isize_1c39d(
                    r as *mut CommonWasmRunner_isize_isize_isize,
                    i as isize,
                    j as isize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == r.Call(i, j)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_StoreMem_offset_oob_i64(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5fc6_35fc6);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_StoreMem_offset_oob_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1448,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            __Cr_unique_ptr_5fc6_35fc6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test>,
                >(TestFactoryImpl::<
                    RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test,
                >::internal_new_e8861());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_StoreMem_offset_oob_i64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_StoreMem_offset_oob_i64(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59be);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_StoreMem_offset_oob_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1448,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            unique_ptr_59be::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test>,
                >(TestFactoryImpl::<
                    RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test,
                >::internal_new_442b9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_StoreMem_offset_oob_i64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_StoreMem_offset_oob_i64(execution_tier: TestExecutionTier) {
    let num_bytes = kWasmPageSize;
    let mut m: usize = 0;
    while m < rt::len(RunWasm_StoreMem_offset_oob_i64_machineTypes.p()) {
        {
            rt::local!(r, wasm_WasmRunner_97b6d<i32, u32>);
            wasm_WasmRunner_97b6d::<i32, u32>::wasm_ctor_TestExecutionTier_91_f329e(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems_u8(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                num_bytes as u32,
                address_type::kI32,
            );
            TestingModuleBuilder::RandomizeMemory(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1119i32.wrapping_add(m as i32) as u32,
            );
            WasmRunnerBase::Build_initializer_list_const_u8(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprLocalGet as u8,
                        0,
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        LoadStoreOpcodeOf(
                            *(RunWasm_StoreMem_offset_oob_i64_machineTypes.p() as *const MachineType).add(m),
                            false,
                        ) as u8,
                        0,
                        0,
                        LoadStoreOpcodeOf(
                            *(RunWasm_StoreMem_offset_oob_i64_machineTypes.p() as *const MachineType).add(m),
                            true,
                        ) as u8,
                        0,
                        8,
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 12] as *const u8,
                    __size_: 12,
                },
            );
            let memsize = (*(RunWasm_StoreMem_offset_oob_i64_machineTypes.p() as *const MachineType).add(m)).MemSize();
            let boundary = (kWasmPageSize - 8).wrapping_sub(memsize as usize) as u32;
            // in bounds.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                wasm_CommonWasmRunner_ed68f::<i32, u32>::wasm_Call_u32_dbcb7(
                    r as *mut wasm_CommonWasmRunner_ed68f<i32, u32>,
                    boundary,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == r.Call(boundary)");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                rt::memcmp(
                    memory.add(0) as *const rt::c_void,
                    memory.offset(8u32.wrapping_add(boundary) as isize) as *const rt::c_void,
                    memsize as usize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == memcmp(&memory[0], &memory[8 + boundary], memsize)");
            for offset in boundary.wrapping_add(1)..boundary.wrapping_add(19) {
                // out of bounds.
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    0xDEADBEEF,
                    base_bit_cast_T_144_2b5b3::<i32, u32>(
                        &wasm_CommonWasmRunner_ed68f::<i32, u32>::wasm_Call_u32_dbcb7(
                            r as *mut wasm_CommonWasmRunner_ed68f<i32, u32>,
                            offset,
                        ),
                    ) & 0xFFFFFFFF,
                );
                rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(offset))) & 0xFFFFFFFF");
            }
        }
        m = m.wrapping_add(1);
    }
}

pub static RunWasm_StoreMem_offset_oob_i64_machineTypes: rt::Const<[MachineType; 10]> = rt::Const::new([
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Store_i64_narrowed(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5247);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Store_i64_narrowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1477,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            unique_ptr_5247::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test>::internal_new_1452e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Store_i64_narrowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Store_i64_narrowed(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c699);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Store_i64_narrowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1477,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            unique_ptr_c699::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test>::internal_new_4705a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Store_i64_narrowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Store_i64_narrowed(execution_tier: TestExecutionTier) {
    let mut stored_size_in_bytes: i32 = 0;
    for opcode in rt::values_in(RunWasm_Store_i64_narrowed_kOpcodes.p()) {
        stored_size_in_bytes = stored_size_in_bytes.wrapping_mul(2).max(1);
        let kBytes: i32 = 24;
        let mut expected_memory: [u8; 24] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        rt::local!(r, WasmRunner_i32_i32_isize);
        WasmRunner_i32_i32_isize::wasm_ctor_TestExecutionTier_91_38a93(r, execution_tier);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems_u8(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmPageSize as u32,
            address_type::kI32,
        );
        let kPattern: usize = 0x0123456789abcdef;
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    /* index */ kExprLocalGet as u8,
                    0,
                    /* value */ kExprLocalGet as u8,
                    1,
                    opcode,
                    0,
                    /* store */ 0,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 9] as *const u8,
                __size_: 9,
            },
        ); // return value
        let mut i: i32 = 0;
        while i <= kBytes.wrapping_sub(stored_size_in_bytes) {
            let pattern = RotateLeft64(kPattern, (i % 64) as usize);
            CommonWasmRunner_i32_i32_isize::Call_i32_isize(
                r as *mut CommonWasmRunner_i32_i32_isize,
                i,
                pattern as isize,
            );
            for b in 0..stored_size_in_bytes {
                *(&raw mut expected_memory as *mut u8).offset(i.wrapping_add(b) as isize) =
                    pattern.wrapping_shr(b.wrapping_mul(8) as u32) as u8;
            }
            for w in 0..kBytes {
                let _cmp = base_CmpEQImpl_T_T_424_16181(
                    *(&raw mut expected_memory as *mut u8).offset(w as isize),
                    *memory.offset(w as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_memory[w] == memory[w]");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunWasm_Store_i64_narrowed_kOpcodes: rt::Const<[u8; 4]> = rt::Const::new([
    kExprI64StoreMem8 as u8,
    kExprI64StoreMem16 as u8,
    kExprI64StoreMem32 as u8,
    kExprI64StoreMem as u8,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_UnalignedInt64Load(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d8ee);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_UnalignedInt64Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1507,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            unique_ptr_d8ee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test>::internal_new_bd039(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_UnalignedInt64Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_UnalignedInt64Load(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_243d);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_UnalignedInt64Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1507,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            unique_ptr_243d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test>::internal_new_6b445(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_UnalignedInt64Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_UnalignedInt64Load(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<usize>);
    wasm_WasmRunner_2f23b::<usize>::wasm_ctor_TestExecutionTier_91_b232c(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int64(), false) as u8,
                3,
                0,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(r as *mut wasm_CommonWasmRunner_43501<usize>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_UnalignedInt64Store(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_65a6);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_UnalignedInt64Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1514,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            unique_ptr_65a6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test>::internal_new_c3acf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_UnalignedInt64Store_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_UnalignedInt64Store(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_813e);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_UnalignedInt64Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1514,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            unique_ptr_813e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test>::internal_new_4042a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_UnalignedInt64Store_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_UnalignedInt64Store(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kExprI64Const as u8,
                (1isize & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int64(), true) as u8,
                3,
                0,
                kExprI32Const as u8,
                (12i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 9] as *const u8,
            __size_: 9,
        },
    );
    wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
}

pub unsafe fn CompileCallIndirectMany(tier: TestExecutionTier, param: ValueType) {
    // Make sure we don't run out of registers when compiling indirect calls
    // with many many parameters.
    let sigs = rt::room!(TestSignatures);
    for num_params in 0..40u8 {
        rt::local!(r, wasm_WasmRunner_2f23b<()>);
        wasm_WasmRunner_2f23b::<()>::wasm_ctor_TestExecutionTier_91_e370e(r, tier);
        let _r = rt::guard(r);
        let sig = TestSignatures::many(
            WasmRunnerBase::zone(r as *mut WasmRunnerBase),
            kWasmVoid.base.to_ValueType(),
            param,
            num_params as i32,
        );
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), sig);
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), sig);
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            std::ptr::null::<u16>(),
            0,
            kWasmFuncRef.base.to_ValueType(),
        );
        let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, sig, std::ptr::null::<i8>());
        let mut code = vector_JsType::new();
        let _code = rt::guard(&raw mut code);
        for p in 0..num_params {
            let mut buf: [u8; 2] = [kExprLocalGet as u8, p];
            for __i in 0..size_of::<[u8; 2]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
            }
        }
        {
            let mut buf_2: [u8; 2] = [kExprI32Const as u8, 0];
            for __i in 0..size_of::<[u8; 2]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf_2 as *mut u8).add(__i));
            }
        }
        {
            let mut buf_3: [u8; 3] = [kExprCallIndirect as u8, 1, 0];
            for __i in 0..size_of::<[u8; 3]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf_3 as *mut u8).add(__i));
            }
        }
        WasmFunctionCompiler::Build(t, base_VectorOf_T_256_c0fd9::<u8>(&raw mut code).to_Vector_const_u8_u8());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_Compile_Wasm_CallIndirect_Many_i64(test_execution_tier::kLiftoff);
    }
}

pub static RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ba94_9ba94);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            __Cr_unique_ptr_ba94_9ba94::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test>,
                >(TestFactoryImpl::<
                    RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test,
                >::internal_new_e78fe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test),
    pub Setup: unsafe fn(
        *mut RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasm_Compile_Wasm_CallIndirect_Many_i64(test_execution_tier::kTurbofan);
    }
}

pub static RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3555_fbd50bb732f13555);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1548,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            __Cr_unique_ptr_3555_fbd50bb732f13555::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test>,
                >(TestFactoryImpl::<
                    RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test,
                >::internal_new_39d3e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Compile_Wasm_CallIndirect_Many_i64(execution_tier: TestExecutionTier) {
    CompileCallIndirectMany(execution_tier, kWasmI64.to_ValueType());
}

pub unsafe fn Run_WasmMixedCall_N(execution_tier: TestExecutionTier, start: i32) {
    let kExpected: i32 = 6333;
    let kElemSize: i32 = 8;
    let num_params = (rt::len(Run_WasmMixedCall_N_mixed.p()) as i32).wrapping_sub(start);
    for which in 0..num_params {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"Run_WasmMixedCall_N".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
        let _r = rt::guard(r);
        TestingModuleBuilder::AddMemory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmPageSize as u32,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            address_type::kI32,
            __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
        );
        let memtypes = (Run_WasmMixedCall_N_mixed.p() as *mut MachineType).offset(start as isize);
        let result = *memtypes.offset(which as isize);
        // =========================================================================
        // Build the selector function.
        // =========================================================================
        let mut b = SignatureBuilder_FunctionSig_ValueType::new(zone, 1, num_params as usize);
        SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut b, ValueType::For(result));
        for i in 0..num_params {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut b, ValueType::For(*memtypes.offset(i as isize)));
        }
        let f = WasmRunnerBase::NewFunction(
            r as *mut WasmRunnerBase,
            SignatureBuilder_FunctionSig_ValueType::Get(&raw const b),
            std::ptr::null::<i8>(),
        );
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            f,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, which as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // =========================================================================
        // Build the calling function.
        // =========================================================================
        let mut code = vector_JsType::new();
        let _code = rt::guard(&raw mut code);
        // Load the arguments.
        for i in 0..num_params {
            let offset = i.wrapping_add(1).wrapping_mul(kElemSize);
            let mut buf: [u8; 6] = [
                kExprI32Const as u8,
                ((offset & ((1 << 7) - 1)) | 0x80) as u8,
                ((offset >> 7) & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(*memtypes.offset(i as isize), false) as u8,
                0,
                0,
            ];
            for __i in 0..size_of::<[u8; 6]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
            }
        }
        // Call the selector function.
        {
            let mut buf_2: [u8; 2] = [kExprCallFunction as u8, WasmFunctionCompiler::function_index(f) as u8];
            for __i in 0..size_of::<[u8; 2]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf_2 as *mut u8).add(__i));
            }
        }
        // Store the result in a local.
        let local_index = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, ValueType::For(result));
        {
            let mut buf_3: [u8; 2] = [kExprLocalSet as u8, local_index];
            for __i in 0..size_of::<[u8; 2]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf_3 as *mut u8).add(__i));
            }
        }
        // Store the result in memory.
        {
            let mut buf_4: [u8; 7] = [
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                local_index,
                LoadStoreOpcodeOf(result, true) as u8,
                0,
                0,
            ];
            for __i in 0..size_of::<[u8; 7]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf_4 as *mut u8).add(__i));
            }
        }
        // Return the expected value.
        {
            let mut buf_5: [u8; 3] = [
                kExprI32Const as u8,
                ((kExpected & ((1 << 7) - 1)) | 0x80) as u8,
                ((kExpected >> 7) & ((1 << 7) - 1)) as u8,
            ];
            for __i in 0..size_of::<[u8; 3]>() {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut code, *(&raw mut buf_5 as *mut u8).add(__i));
            }
        }
        WasmRunnerBase::Build_u8_ptr(
            r as *mut WasmRunnerBase,
            vector_JsType::op_index(&raw mut code, 0),
            vector_JsType::op_index(&raw mut code, 0).add(vector_JsType::size(&raw const code)),
        );
        // Run the code.
        for _ in 0..10i32 {
            TestingModuleBuilder::RandomizeMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 88);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                kExpected,
                wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
            );
            rt::check!(_cmp, V8_Fatal, c"kExpected == r.Call()");
            let size = result.MemSize() as i32;
            for i in 0..size {
                let base = which.wrapping_add(1).wrapping_mul(kElemSize);
                let expected = TestingModuleBuilder::raw_mem_at_u8(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    base.wrapping_add(i),
                );
                let actual = TestingModuleBuilder::raw_mem_at_u8(WasmRunnerBase::builder(r as *mut WasmRunnerBase), i);
                let _cmp = base_CmpEQImpl_T_T_424_16181(expected, actual);
                rt::check!(_cmp, V8_Fatal, c"expected == actual");
            }
        }
    }
}

pub static Run_WasmMixedCall_N_mixed: rt::Global<[MachineType; 14]> = rt::Global::new([
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_0(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_131b);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MixedCall_i64_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1626,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            unique_ptr_131b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test>::internal_new_c3db6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_0(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77d0);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MixedCall_i64_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1626,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            unique_ptr_77d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test>::internal_new_5ad48(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MixedCall_i64_0(execution_tier: TestExecutionTier) { Run_WasmMixedCall_N(execution_tier, 0); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_1(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5bb);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MixedCall_i64_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1627,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            unique_ptr_b5bb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test>::internal_new_07486(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_1(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6bf7);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MixedCall_i64_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1627,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            unique_ptr_6bf7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test>::internal_new_41fed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MixedCall_i64_1(execution_tier: TestExecutionTier) { Run_WasmMixedCall_N(execution_tier, 1); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_2(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aaa6);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MixedCall_i64_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1628,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            unique_ptr_aaa6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test>::internal_new_d7bc4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_2(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32e9);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MixedCall_i64_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1628,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            unique_ptr_32e9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test>::internal_new_24d83(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MixedCall_i64_2(execution_tier: TestExecutionTier) { Run_WasmMixedCall_N(execution_tier, 2); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_3(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1093);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MixedCall_i64_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1629,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            unique_ptr_1093::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test>::internal_new_a3388(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_MixedCall_i64_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MixedCall_i64_3(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b2d8);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MixedCall_i64_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1629,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            unique_ptr_b2d8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test>::internal_new_fcf2f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_MixedCall_i64_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MixedCall_i64_3(execution_tier: TestExecutionTier) { Run_WasmMixedCall_N(execution_tier, 3); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regress5874_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regress5874_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5874_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5874_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5874_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5874_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5874_Test),
    pub Setup: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regress5874_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Regress5874_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Regress5874_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Regress5874_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Regress5874_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Regress5874_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Regress5874_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Regress5874_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Regress5874_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress5874(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_Regress5874_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Regress5874_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Regress5874_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e2db);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Regress5874".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1631,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            unique_ptr_e2db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Regress5874_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_Regress5874_Test>::internal_new_c7d81(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Regress5874_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regress5874_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regress5874_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5874_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5874_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5874_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5874_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5874_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regress5874_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Regress5874_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Regress5874_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Regress5874_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Regress5874_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Regress5874_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Regress5874_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Regress5874_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Regress5874_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regress5874(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_Regress5874_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Regress5874_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Regress5874_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3aff);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Regress5874".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1631,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            unique_ptr_3aff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Regress5874_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_Regress5874_Test>::internal_new_a50b7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Regress5874_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Regress5874(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (kWasmPageSize / size_of::<isize>()) as u32,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                /* -- */ 0,
                /* -- */ kExprI32ConvertI64 as u8,
                kExprI64Const as u8,
                /* -- */ 0,
                kExprI64StoreMem as u8,
                3,
                /* -- */ 0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    ); // --
    wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regression_6858_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regression_6858_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regression_6858_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regression_6858_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regression_6858_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regression_6858_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmLiftoff_Regression_6858_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_vtable {
        destroy: RunWasm64Test_RunWasmLiftoff_Regression_6858_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmLiftoff_Regression_6858_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmLiftoff_Regression_6858_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmLiftoff_Regression_6858_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regression_6858(test_execution_tier::kLiftoff); }
}

pub static RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_test_info_() {
    *RunWasm64Test_RunWasmLiftoff_Regression_6858_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b3da);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Regression_6858".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1644,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            unique_ptr_b3da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmLiftoff_Regression_6858_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmLiftoff_Regression_6858_Test>::internal_new_ef905(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmLiftoff_Regression_6858_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regression_6858_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regression_6858_Test),
    pub delete: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regression_6858_Test),
    pub SetUp: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regression_6858_Test),
    pub TearDown: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regression_6858_Test),
    pub TestBody: unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regression_6858_Test),
    pub Setup:
        unsafe fn(*mut RunWasm64Test_RunWasmTurbofan_Regression_6858_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_vtable {
        destroy: RunWasm64Test_RunWasmTurbofan_Regression_6858_Test::dtor,
        delete: |p0| unsafe {
            RunWasm64Test_RunWasmTurbofan_Regression_6858_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasm64Test_RunWasmTurbofan_Regression_6858_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasm64Test_RunWasmTurbofan_Regression_6858_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Regression_6858(test_execution_tier::kTurbofan); }
}

pub static RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_test_info_() {
    *RunWasm64Test_RunWasmTurbofan_Regression_6858_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_85f0);
        string::ctor_0(t_1.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Regression_6858".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1644,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            unique_ptr_85f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasm64Test_RunWasmTurbofan_Regression_6858_Test>>(
                    TestFactoryImpl::<RunWasm64Test_RunWasmTurbofan_Regression_6858_Test>::internal_new_ad828(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasm64Test_RunWasmTurbofan_Regression_6858_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Regression_6858(execution_tier: TestExecutionTier) {
    // WasmRunner with 5 params and returns, which is the maximum.
    rt::local!(r, WasmRunner_isize_isize_isize_isize_isize);
    WasmRunner_isize_isize_isize_isize_isize::wasm_ctor_TestExecutionTier_91_98f49(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64DivS as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    let dividend: isize = 15;
    let divisor: isize = 0;
    let filler: isize = 34;
    let _cmp = CmpEQImpl_usize_usize(
        0xDEADBEEFDEADBEEF,
        base_bit_cast_T_144_2b5b3::<isize, usize>(&CommonWasmRunner_isize_isize_isize_isize_isize::Call_isize(
            r as *mut CommonWasmRunner_isize_isize_isize_isize_isize,
            dividend,
            divisor,
            filler,
            filler,
        )) & 0xFFFFFFFFFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(dividend, divisor, filler, filler))) & 0xFFFFFFFFFFFFFFFF");
}
