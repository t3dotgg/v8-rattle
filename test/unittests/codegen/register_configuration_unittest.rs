// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/register-configuration-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_01da, unique_ptr_e8cb};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::globals::aliasing_kind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RegisterConfigurationUnitTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub const kFloat32: MachineRepresentation = machine_representation::kFloat32;

pub const kFloat64: MachineRepresentation = machine_representation::kFloat64;

pub const kSimd128: MachineRepresentation = machine_representation::kSimd128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTest_vtable {
    pub destroy: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub delete: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub SetUp: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub TearDown: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub TestBody: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub Setup: unsafe fn(*mut RegisterConfigurationUnitTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegisterConfigurationUnitTest_VTABLE: rt::Const<(rt::VTable<RegisterConfigurationUnitTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegisterConfigurationUnitTest_vtable {
            destroy: RegisterConfigurationUnitTest::dtor,
            delete: |p0| unsafe {
                RegisterConfigurationUnitTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RegisterConfigurationUnitTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegisterConfigurationUnitTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTest_BasicProperties_Test {
    pub base: RegisterConfigurationUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTest_BasicProperties_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterConfigurationUnitTest_BasicProperties_Test),
    pub delete: unsafe fn(*mut RegisterConfigurationUnitTest_BasicProperties_Test),
    pub SetUp: unsafe fn(*mut RegisterConfigurationUnitTest_BasicProperties_Test),
    pub TearDown: unsafe fn(*mut RegisterConfigurationUnitTest_BasicProperties_Test),
    pub TestBody: unsafe fn(*mut RegisterConfigurationUnitTest_BasicProperties_Test),
    pub Setup:
        unsafe fn(*mut RegisterConfigurationUnitTest_BasicProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegisterConfigurationUnitTest_BasicProperties_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterConfigurationUnitTest_BasicProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterConfigurationUnitTest_BasicProperties_Test_vtable {
        destroy: RegisterConfigurationUnitTest_BasicProperties_Test::dtor,
        delete: |p0| unsafe {
            RegisterConfigurationUnitTest_BasicProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterConfigurationUnitTest_BasicProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegisterConfigurationUnitTest_BasicProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterConfigurationUnitTest::ctor(this as *mut RegisterConfigurationUnitTest);
        (*this).base.base.vptr =
            &raw const RegisterConfigurationUnitTest_BasicProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumGeneralRegs: i32 = 3;
        let kNumDoubleRegs: i32 = 4;
        let kNumAllocatableGeneralRegs: i32 = 2;
        let kNumAllocatableDoubleRegs: i32 = 2;
        let mut general_codes: [i32; 2] = [1, 2];
        let mut double_codes: [i32; 2] = [2, 3];
        rt::local!(test, RegisterConfiguration);
        RegisterConfiguration::ctor(
            test,
            aliasing_kind::kOverlap,
            kNumGeneralRegs,
            kNumDoubleRegs,
            0,
            0,
            kNumAllocatableGeneralRegs,
            kNumAllocatableDoubleRegs,
            0,
            0,
            &raw mut general_codes as *const i32,
            &raw mut double_codes as *const i32,
            std::ptr::null::<i32>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_general_registers()".as_ptr(),
                c"kNumGeneralRegs".as_ptr(),
                &RegisterConfiguration::num_general_registers(test),
                &raw const kNumGeneralRegs,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_double_registers()".as_ptr(),
                c"kNumDoubleRegs".as_ptr(),
                &RegisterConfiguration::num_double_registers(test),
                &raw const kNumDoubleRegs,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_allocatable_general_registers()".as_ptr(),
                c"kNumAllocatableGeneralRegs".as_ptr(),
                &RegisterConfiguration::num_allocatable_general_registers(test),
                &raw const kNumAllocatableGeneralRegs,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_allocatable_double_registers()".as_ptr(),
                c"kNumAllocatableDoubleRegs".as_ptr(),
                &RegisterConfiguration::num_allocatable_double_registers(test),
                &raw const kNumAllocatableDoubleRegs,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_allocatable_float_registers()".as_ptr(),
                c"kNumAllocatableDoubleRegs".as_ptr(),
                &RegisterConfiguration::num_allocatable_float_registers(test),
                &raw const kNumAllocatableDoubleRegs,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_allocatable_simd128_registers()".as_ptr(),
                c"kNumAllocatableDoubleRegs".as_ptr(),
                &RegisterConfiguration::num_allocatable_simd128_registers(test),
                &raw const kNumAllocatableDoubleRegs,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_allocatable_simd256_registers()".as_ptr(),
                c"kNumAllocatableDoubleRegs".as_ptr(),
                &RegisterConfiguration::num_allocatable_simd256_registers(test),
                &raw const kNumAllocatableDoubleRegs,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.allocatable_general_codes_mask()".as_ptr(),
                c"(1 << general_codes[0]) | (1 << general_codes[1])".as_ptr(),
                &RegisterConfiguration::allocatable_general_codes_mask(test),
                &(1i32.wrapping_shl(general_codes[0] as u32) | 1i32.wrapping_shl(general_codes[1] as u32)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableGeneralCode(0)".as_ptr(),
                c"general_codes[0]".as_ptr(),
                &RegisterConfiguration::GetAllocatableGeneralCode(test, 0),
                &raw const general_codes[0],
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableGeneralCode(1)".as_ptr(),
                c"general_codes[1]".as_ptr(),
                &RegisterConfiguration::GetAllocatableGeneralCode(test, 1),
                &raw const general_codes[1],
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.allocatable_double_codes_mask()".as_ptr(),
                c"(1 << double_codes[0]) | (1 << double_codes[1])".as_ptr(),
                &RegisterConfiguration::allocatable_double_codes_mask(test),
                &(1i32.wrapping_shl(double_codes[0] as u32) | 1i32.wrapping_shl(double_codes[1] as u32)),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableFloatCode(0)".as_ptr(),
                c"double_codes[0]".as_ptr(),
                &RegisterConfiguration::GetAllocatableFloatCode(test, 0),
                &raw const double_codes[0],
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableDoubleCode(0)".as_ptr(),
                c"double_codes[0]".as_ptr(),
                &RegisterConfiguration::GetAllocatableDoubleCode(test, 0),
                &raw const double_codes[0],
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableSimd128Code(0)".as_ptr(),
                c"double_codes[0]".as_ptr(),
                &RegisterConfiguration::GetAllocatableSimd128Code(test, 0),
                &raw const double_codes[0],
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableFloatCode(1)".as_ptr(),
                c"double_codes[1]".as_ptr(),
                &RegisterConfiguration::GetAllocatableFloatCode(test, 1),
                &raw const double_codes[1],
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableDoubleCode(1)".as_ptr(),
                c"double_codes[1]".as_ptr(),
                &RegisterConfiguration::GetAllocatableDoubleCode(test, 1),
                &raw const double_codes[1],
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableSimd128Code(1)".as_ptr(),
                c"double_codes[1]".as_ptr(),
                &RegisterConfiguration::GetAllocatableSimd128Code(test, 1),
                &raw const double_codes[1],
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static RegisterConfigurationUnitTest_BasicProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterConfigurationUnitTest_BasicProperties_Test_test_info_() {
    *RegisterConfigurationUnitTest_BasicProperties_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterConfigurationUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            GetTypeId_RegisterConfigurationUnitTest(),
            SuiteApiResolver::<RegisterConfigurationUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<RegisterConfigurationUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_01da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterConfigurationUnitTest_BasicProperties_Test>>(
                    TestFactoryImpl::<RegisterConfigurationUnitTest_BasicProperties_Test>::internal_new_2b05e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterConfigurationUnitTest_BasicProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RegisterConfigurationUnitTest::dtor(this as *mut RegisterConfigurationUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTest_CombineAliasing_Test {
    pub base: RegisterConfigurationUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTest_CombineAliasing_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterConfigurationUnitTest_CombineAliasing_Test),
    pub delete: unsafe fn(*mut RegisterConfigurationUnitTest_CombineAliasing_Test),
    pub SetUp: unsafe fn(*mut RegisterConfigurationUnitTest_CombineAliasing_Test),
    pub TearDown: unsafe fn(*mut RegisterConfigurationUnitTest_CombineAliasing_Test),
    pub TestBody: unsafe fn(*mut RegisterConfigurationUnitTest_CombineAliasing_Test),
    pub Setup:
        unsafe fn(*mut RegisterConfigurationUnitTest_CombineAliasing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegisterConfigurationUnitTest_CombineAliasing_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterConfigurationUnitTest_CombineAliasing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterConfigurationUnitTest_CombineAliasing_Test_vtable {
        destroy: RegisterConfigurationUnitTest_CombineAliasing_Test::dtor,
        delete: |p0| unsafe {
            RegisterConfigurationUnitTest_CombineAliasing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterConfigurationUnitTest_CombineAliasing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegisterConfigurationUnitTest_CombineAliasing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterConfigurationUnitTest::ctor(this as *mut RegisterConfigurationUnitTest);
        (*this).base.base.vptr =
            &raw const RegisterConfigurationUnitTest_CombineAliasing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumGeneralRegs: i32 = 3;
        let kNumDoubleRegs: i32 = 4;
        let kNumAllocatableGeneralRegs: i32 = 2;
        let kNumAllocatableDoubleRegs: i32 = 3;
        let mut general_codes: [i32; 2] = [1, 2];
        let mut double_codes: [i32; 3] = [2, 3, 16]; // reg 16 should not alias registers 32, 33.
        rt::local!(test, RegisterConfiguration);
        RegisterConfiguration::ctor(
            test,
            aliasing_kind::kCombine,
            kNumGeneralRegs,
            kNumDoubleRegs,
            0,
            0,
            kNumAllocatableGeneralRegs,
            kNumAllocatableDoubleRegs,
            0,
            0,
            &raw mut general_codes as *const i32,
            &raw mut double_codes as *const i32,
            std::ptr::null::<i32>(),
        );
        // There are 3 allocatable double regs, but only 2 can alias float regs.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_allocatable_float_registers()".as_ptr(),
                c"4".as_ptr(),
                &RegisterConfiguration::num_allocatable_float_registers(test),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Test that float registers combine in pairs to form double registers.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableFloatCode(0)".as_ptr(),
                c"double_codes[0] * 2".as_ptr(),
                &RegisterConfiguration::GetAllocatableFloatCode(test, 0),
                &double_codes[0].wrapping_mul(2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableFloatCode(1)".as_ptr(),
                c"double_codes[0] * 2 + 1".as_ptr(),
                &RegisterConfiguration::GetAllocatableFloatCode(test, 1),
                &double_codes[0].wrapping_mul(2).wrapping_add(1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableFloatCode(2)".as_ptr(),
                c"double_codes[1] * 2".as_ptr(),
                &RegisterConfiguration::GetAllocatableFloatCode(test, 2),
                &double_codes[1].wrapping_mul(2),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableFloatCode(3)".as_ptr(),
                c"double_codes[1] * 2 + 1".as_ptr(),
                &RegisterConfiguration::GetAllocatableFloatCode(test, 3),
                &double_codes[1].wrapping_mul(2).wrapping_add(1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // There are 3 allocatable double regs, but only 2 pair to form 1 SIMD reg.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.num_allocatable_simd128_registers()".as_ptr(),
                c"1".as_ptr(),
                &RegisterConfiguration::num_allocatable_simd128_registers(test),
                &1,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Test that even-odd pairs of double regs combine to form a SIMD reg.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAllocatableSimd128Code(0)".as_ptr(),
                c"double_codes[0] / 2".as_ptr(),
                &RegisterConfiguration::GetAllocatableSimd128Code(test, 0),
                &(double_codes[0] / 2),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        // Registers alias themselves.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 0, kFloat32, 0,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 0, kFloat32, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 0, kFloat64, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 0, kFloat64, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 0, kSimd128, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 0, kSimd128, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        // Registers don't alias other registers of the same size.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 1, kFloat32, 0,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 1, kFloat32, 0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 1, kFloat64, 0,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 1, kFloat64, 0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 1, kSimd128, 0,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 1, kSimd128, 0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        // Float registers combine in pairs to alias a double with index / 2, and
        // in 4's to alias a simd128 with index / 4.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 0, kFloat64, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, basic_string<i8>);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 0, kFloat64, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 1, kFloat64, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        100,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 1, kFloat64, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 0, kSimd128, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        101,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 0, kSimd128, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 1, kSimd128, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_61, basic_string<i8>);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_61.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 1, kSimd128, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_61.live()
                        }),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 2, kSimd128, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_65, basic_string<i8>);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_65.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 2, kSimd128, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_65.live()
                        }),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 3, kSimd128, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_69, basic_string<i8>);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_69.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 3, kSimd128, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_69.live()
                        }),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 0, kFloat32, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_73, basic_string<i8>);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_73.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 0, kFloat32, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_73.live()
                        }),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 0, kFloat32, 1,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_77, basic_string<i8>);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_77.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 0, kFloat32, 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_77.live()
                        }),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 0, kFloat32, 0,
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 0, kFloat32, 0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 0, kFloat32, 1,
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_85, basic_string<i8>);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_85.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 0, kFloat32, 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_85.live()
                        }),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 0, kFloat32, 2,
                )),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_89, basic_string<i8>);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_89.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 0, kFloat32, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_89.live()
                        }),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 0, kFloat32, 3,
                )),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_93, basic_string<i8>);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_93.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 0, kFloat32, 3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_93.live()
                        }),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 0, kFloat64, 1,
                )),
                expected_result: false,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_97, basic_string<i8>);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_97.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 0, kFloat64, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_97.live()
                        }),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 1, kFloat64, 1,
                )),
                expected_result: false,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_98, Message);
                    rt::temp!(t_101, basic_string<i8>);
                    rt::temp!(t_100, AssertHelper);
                    Message::ctor(t_98.p());
                    let a_99 = t_98.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        113,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_101.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 1, kFloat64, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_101.live()
                        }),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 0, kSimd128, 1,
                )),
                expected_result: false,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_102, Message);
                    rt::temp!(t_105, basic_string<i8>);
                    rt::temp!(t_104, AssertHelper);
                    Message::ctor(t_102.p());
                    let a_103 = t_102.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_104.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_105.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 0, kSimd128, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_105.live()
                        }),
                    );
                    AssertHelper::op_assign(t_104.live(), a_103);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat32, 1, kSimd128, 1,
                )),
                expected_result: false,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_109, basic_string<i8>);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_109.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat32, 1, kSimd128, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_109.live()
                        }),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 0, kSimd128, 1,
                )),
                expected_result: false,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_113, basic_string<i8>);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_113.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 0, kSimd128, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_113.live()
                        }),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 1, kSimd128, 1,
                )),
                expected_result: false,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_114, Message);
                    rt::temp!(t_117, basic_string<i8>);
                    rt::temp!(t_116, AssertHelper);
                    Message::ctor(t_114.p());
                    let a_115 = t_114.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_116.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_117.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 1, kSimd128, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_117.live()
                        }),
                    );
                    AssertHelper::op_assign(t_116.live(), a_115);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 0, kFloat32, 1,
                )),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_121, basic_string<i8>);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_121.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 0, kFloat32, 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_121.live()
                        }),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 1, kFloat32, 2,
                )),
                expected_result: true,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_122, Message);
                    rt::temp!(t_125, basic_string<i8>);
                    rt::temp!(t_124, AssertHelper);
                    Message::ctor(t_122.p());
                    let a_123 = t_122.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_124.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_125.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 1, kFloat32, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_125.live()
                        }),
                    );
                    AssertHelper::op_assign(t_124.live(), a_123);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 1, kFloat32, 3,
                )),
                expected_result: true,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_126, Message);
                    rt::temp!(t_129, basic_string<i8>);
                    rt::temp!(t_128, AssertHelper);
                    Message::ctor(t_126.p());
                    let a_127 = t_126.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_128.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_129.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 1, kFloat32, 3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_129.live()
                        }),
                    );
                    AssertHelper::op_assign(t_128.live(), a_127);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 2, kFloat32, 4,
                )),
                expected_result: true,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_130, Message);
                    rt::temp!(t_133, basic_string<i8>);
                    rt::temp!(t_132, AssertHelper);
                    Message::ctor(t_130.p());
                    let a_131 = t_130.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_132.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_133.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 2, kFloat32, 4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_133.live()
                        }),
                    );
                    AssertHelper::op_assign(t_132.live(), a_131);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kFloat64, 2, kFloat32, 5,
                )),
                expected_result: true,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_134, Message);
                    rt::temp!(t_137, basic_string<i8>);
                    rt::temp!(t_136, AssertHelper);
                    Message::ctor(t_134.p());
                    let a_135 = t_134.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_136.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_137.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kFloat64, 2, kFloat32, 5)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_137.live()
                        }),
                    );
                    AssertHelper::op_assign(t_136.live(), a_135);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 0, kFloat64, 1,
                )),
                expected_result: true,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_138, Message);
                    rt::temp!(t_141, basic_string<i8>);
                    rt::temp!(t_140, AssertHelper);
                    Message::ctor(t_138.p());
                    let a_139 = t_138.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_140.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_141.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 0, kFloat64, 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_141.live()
                        }),
                    );
                    AssertHelper::op_assign(t_140.live(), a_139);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 1, kFloat64, 2,
                )),
                expected_result: true,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_142, Message);
                    rt::temp!(t_145, basic_string<i8>);
                    rt::temp!(t_144, AssertHelper);
                    Message::ctor(t_142.p());
                    let a_143 = t_142.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_144.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_145.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 1, kFloat64, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_145.live()
                        }),
                    );
                    AssertHelper::op_assign(t_144.live(), a_143);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 1, kFloat64, 3,
                )),
                expected_result: true,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_146, Message);
                    rt::temp!(t_149, basic_string<i8>);
                    rt::temp!(t_148, AssertHelper);
                    Message::ctor(t_146.p());
                    let a_147 = t_146.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_148.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_149.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 1, kFloat64, 3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_149.live()
                        }),
                    );
                    AssertHelper::op_assign(t_148.live(), a_147);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 2, kFloat64, 4,
                )),
                expected_result: true,
            };
            let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_150, Message);
                    rt::temp!(t_153, basic_string<i8>);
                    rt::temp!(t_152, AssertHelper);
                    Message::ctor(t_150.p());
                    let a_151 = t_150.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_152.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_153.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 2, kFloat64, 4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_153.live()
                        }),
                    );
                    AssertHelper::op_assign(t_152.live(), a_151);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RegisterConfiguration::AreAliases(
                    test, kSimd128, 2, kFloat64, 5,
                )),
                expected_result: true,
            };
            let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_154, Message);
                    rt::temp!(t_157, basic_string<i8>);
                    rt::temp!(t_156, AssertHelper);
                    Message::ctor(t_154.p());
                    let a_155 = t_154.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_157.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.AreAliases(kSimd128, 2, kFloat64, 5)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_157.live()
                        }),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        let mut alias_base_index: i32 = -1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat32, 0, kFloat32, &alias_base_index)".as_ptr(),
                c"1".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat32, 0, kFloat32, &raw mut alias_base_index),
                &1,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_158, Message);
                    rt::temp!(t_160, AssertHelper);
                    Message::ctor(t_158.p());
                    let a_159 = t_158.live() as *const Message;
                    AssertHelper::ctor(
                        t_160.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_160.live(), a_159);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"0".as_ptr(),
                &raw const alias_base_index,
                &0,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_161, Message);
                    rt::temp!(t_163, AssertHelper);
                    Message::ctor(t_161.p());
                    let a_162 = t_161.live() as *const Message;
                    AssertHelper::ctor(
                        t_163.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_163.live(), a_162);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat64, 1, kFloat64, &alias_base_index)".as_ptr(),
                c"1".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat64, 1, kFloat64, &raw mut alias_base_index),
                &1,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_164, Message);
                    rt::temp!(t_166, AssertHelper);
                    Message::ctor(t_164.p());
                    let a_165 = t_164.live() as *const Message;
                    AssertHelper::ctor(
                        t_166.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_166.live(), a_165);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"1".as_ptr(),
                &raw const alias_base_index,
                &1,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_167, Message);
                    rt::temp!(t_169, AssertHelper);
                    Message::ctor(t_167.p());
                    let a_168 = t_167.live() as *const Message;
                    AssertHelper::ctor(
                        t_169.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_169.live(), a_168);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat32, 0, kFloat64, &alias_base_index)".as_ptr(),
                c"1".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat32, 0, kFloat64, &raw mut alias_base_index),
                &1,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_170, Message);
                    rt::temp!(t_172, AssertHelper);
                    Message::ctor(t_170.p());
                    let a_171 = t_170.live() as *const Message;
                    AssertHelper::ctor(
                        t_172.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_172.live(), a_171);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"0".as_ptr(),
                &raw const alias_base_index,
                &0,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_173, Message);
                    rt::temp!(t_175, AssertHelper);
                    Message::ctor(t_173.p());
                    let a_174 = t_173.live() as *const Message;
                    AssertHelper::ctor(
                        t_175.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_175.live(), a_174);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat32, 1, kFloat64, &alias_base_index)".as_ptr(),
                c"1".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat32, 1, kFloat64, &raw mut alias_base_index),
                &1,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_176, Message);
                    rt::temp!(t_178, AssertHelper);
                    Message::ctor(t_176.p());
                    let a_177 = t_176.live() as *const Message;
                    AssertHelper::ctor(
                        t_178.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_178.live(), a_177);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat32, 2, kFloat64, &alias_base_index)".as_ptr(),
                c"1".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat32, 2, kFloat64, &raw mut alias_base_index),
                &1,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_179, Message);
                    rt::temp!(t_181, AssertHelper);
                    Message::ctor(t_179.p());
                    let a_180 = t_179.live() as *const Message;
                    AssertHelper::ctor(
                        t_181.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_181.live(), a_180);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"1".as_ptr(),
                &raw const alias_base_index,
                &1,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_182, Message);
                    rt::temp!(t_184, AssertHelper);
                    Message::ctor(t_182.p());
                    let a_183 = t_182.live() as *const Message;
                    AssertHelper::ctor(
                        t_184.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_184.live(), a_183);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat32, 3, kFloat64, &alias_base_index)".as_ptr(),
                c"1".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat32, 3, kFloat64, &raw mut alias_base_index),
                &1,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_185, Message);
                    rt::temp!(t_187, AssertHelper);
                    Message::ctor(t_185.p());
                    let a_186 = t_185.live() as *const Message;
                    AssertHelper::ctor(
                        t_187.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_187.live(), a_186);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"1".as_ptr(),
                &raw const alias_base_index,
                &1,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_188, Message);
                    rt::temp!(t_190, AssertHelper);
                    Message::ctor(t_188.p());
                    let a_189 = t_188.live() as *const Message;
                    AssertHelper::ctor(
                        t_190.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_190.live(), a_189);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat64, 0, kFloat32, &alias_base_index)".as_ptr(),
                c"2".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat64, 0, kFloat32, &raw mut alias_base_index),
                &2,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_191, Message);
                    rt::temp!(t_193, AssertHelper);
                    Message::ctor(t_191.p());
                    let a_192 = t_191.live() as *const Message;
                    AssertHelper::ctor(
                        t_193.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_193.live(), a_192);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"0".as_ptr(),
                &raw const alias_base_index,
                &0,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_194, Message);
                    rt::temp!(t_196, AssertHelper);
                    Message::ctor(t_194.p());
                    let a_195 = t_194.live() as *const Message;
                    AssertHelper::ctor(
                        t_196.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_196.live(), a_195);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat64, 1, kFloat32, &alias_base_index)".as_ptr(),
                c"2".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat64, 1, kFloat32, &raw mut alias_base_index),
                &2,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_197, Message);
                    rt::temp!(t_199, AssertHelper);
                    Message::ctor(t_197.p());
                    let a_198 = t_197.live() as *const Message;
                    AssertHelper::ctor(
                        t_199.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_199.live(), a_198);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"2".as_ptr(),
                &raw const alias_base_index,
                &2,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_200, Message);
                    rt::temp!(t_202, AssertHelper);
                    Message::ctor(t_200.p());
                    let a_201 = t_200.live() as *const Message;
                    AssertHelper::ctor(
                        t_202.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_202.live(), a_201);
                }
            }
        }
        // Non-allocatable codes still alias.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat64, 2, kFloat32, &alias_base_index)".as_ptr(),
                c"2".as_ptr(),
                &RegisterConfiguration::GetAliases(test, kFloat64, 2, kFloat32, &raw mut alias_base_index),
                &2,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_203, Message);
                    rt::temp!(t_205, AssertHelper);
                    Message::ctor(t_203.p());
                    let a_204 = t_203.live() as *const Message;
                    AssertHelper::ctor(
                        t_205.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_205.live(), a_204);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"alias_base_index".as_ptr(),
                c"4".as_ptr(),
                &raw const alias_base_index,
                &4,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_206, Message);
                    rt::temp!(t_208, AssertHelper);
                    Message::ctor(t_206.p());
                    let a_207 = t_206.live() as *const Message;
                    AssertHelper::ctor(
                        t_208.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_208.live(), a_207);
                }
            }
        }
        // High numbered double and simd regs don't alias nonexistent float registers.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat64, RegisterConfiguration::kMaxFPRegisters / 2, kFloat32, &alias_base_index)"
                    .as_ptr(),
                c"0".as_ptr(),
                &RegisterConfiguration::GetAliases(
                    test,
                    kFloat64,
                    RegisterConfiguration::kMaxFPRegisters / 2,
                    kFloat32,
                    &raw mut alias_base_index,
                ),
                &0,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_209, Message);
                    rt::temp!(t_211, AssertHelper);
                    Message::ctor(t_209.p());
                    let a_210 = t_209.live() as *const Message;
                    AssertHelper::ctor(
                        t_211.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_211.live(), a_210);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"test.GetAliases(kFloat64, RegisterConfiguration::kMaxFPRegisters / 2 + 1, kFloat32, &alias_base_index)".as_ptr(), c"0".as_ptr(), &RegisterConfiguration::GetAliases(test, kFloat64, RegisterConfiguration::kMaxFPRegisters / 2 + 1, kFloat32, &raw mut alias_base_index), &0);
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_212, Message);
                    rt::temp!(t_214, AssertHelper);
                    Message::ctor(t_212.p());
                    let a_213 = t_212.live() as *const Message;
                    AssertHelper::ctor(
                        t_214.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_214.live(), a_213);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"test.GetAliases(kFloat64, RegisterConfiguration::kMaxFPRegisters - 1, kFloat32, &alias_base_index)"
                    .as_ptr(),
                c"0".as_ptr(),
                &RegisterConfiguration::GetAliases(
                    test,
                    kFloat64,
                    RegisterConfiguration::kMaxFPRegisters - 1,
                    kFloat32,
                    &raw mut alias_base_index,
                ),
                &0,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_215, Message);
                    rt::temp!(t_217, AssertHelper);
                    Message::ctor(t_215.p());
                    let a_216 = t_215.live() as *const Message;
                    AssertHelper::ctor(
                        t_217.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_217.live(), a_216);
                }
            }
        }
    }
}

pub static RegisterConfigurationUnitTest_CombineAliasing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterConfigurationUnitTest_CombineAliasing_Test_test_info_() {
    *RegisterConfigurationUnitTest_CombineAliasing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e8cb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterConfigurationUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineAliasing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    61,
                );
                t_2.live()
            },
            GetTypeId_RegisterConfigurationUnitTest(),
            SuiteApiResolver::<RegisterConfigurationUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<RegisterConfigurationUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/register-configuration-unittest.cc".as_ptr(),
                61,
            ),
            unique_ptr_e8cb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterConfigurationUnitTest_CombineAliasing_Test>>(
                    TestFactoryImpl::<RegisterConfigurationUnitTest_CombineAliasing_Test>::internal_new_9000c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterConfigurationUnitTest_CombineAliasing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RegisterConfigurationUnitTest::dtor(this as *mut RegisterConfigurationUnitTest);
    }
}
