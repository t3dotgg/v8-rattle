// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/register-configuration-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrRegisterConfigurationUnitTestBasicPropertiesTest,
    UniquePtrRegisterConfigurationUnitTestCombineAliasingTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::globals::AliasingKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_register_configuration_unit_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const FLOAT32: MachineRepresentation = MachineRepresentation::Float32;

pub const FLOAT64: MachineRepresentation = MachineRepresentation::Float64;

pub const SIMD128: MachineRepresentation = MachineRepresentation::Simd128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTest {
    pub base: Test,
}

rt::derives!(RegisterConfigurationUnitTest, base: Test);

impl RegisterConfigurationUnitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGISTER_CONFIGURATION_UNIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTestVtable {
    pub destroy: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub delete: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub set_up: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub tear_down: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub test_body: unsafe fn(*mut RegisterConfigurationUnitTest),
    pub setup: unsafe fn(*mut RegisterConfigurationUnitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGISTER_CONFIGURATION_UNIT_TEST_VTABLE: rt::Const<(rt::VTable<RegisterConfigurationUnitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegisterConfigurationUnitTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTestBasicPropertiesTest {
    pub base: RegisterConfigurationUnitTest,
}

rt::derives!(RegisterConfigurationUnitTestBasicPropertiesTest, base: RegisterConfigurationUnitTest);

impl RegisterConfigurationUnitTestBasicPropertiesTest {
    pub unsafe fn test_body(&self) {
        let num_general_regs: i32 = 3;
        let num_double_regs: i32 = 4;
        let num_allocatable_general_regs: i32 = 2;
        let num_allocatable_double_regs: i32 = 2;
        let mut general_codes: [i32; 2] = [1, 2];
        let mut double_codes: [i32; 2] = [2, 3];
        rt::local!(
            test = RegisterConfiguration::construct(
                AliasingKind::Overlap,
                num_general_regs,
                num_double_regs,
                0,
                0,
                num_allocatable_general_regs,
                num_allocatable_double_regs,
                0,
                0,
                general_codes.p().cast(),
                double_codes.p().cast(),
                Ptr::null()
            )
        );
        expect_eq!(
            Ptr::to(&mut test.num_general_registers()),
            num_general_regs.p(),
            i32,
            i32,
            c"test.num_general_registers()",
            c"kNumGeneralRegs",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            34
        );
        expect_eq!(
            Ptr::to(&mut test.num_double_registers()),
            num_double_regs.p(),
            i32,
            i32,
            c"test.num_double_registers()",
            c"kNumDoubleRegs",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            35
        );
        expect_eq!(
            Ptr::to(&mut test.num_allocatable_general_registers()),
            num_allocatable_general_regs.p(),
            i32,
            i32,
            c"test.num_allocatable_general_registers()",
            c"kNumAllocatableGeneralRegs",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            37
        );
        expect_eq!(
            Ptr::to(&mut test.num_allocatable_double_registers()),
            num_allocatable_double_regs.p(),
            i32,
            i32,
            c"test.num_allocatable_double_registers()",
            c"kNumAllocatableDoubleRegs",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            38
        );
        expect_eq!(
            Ptr::to(&mut test.num_allocatable_float_registers()),
            num_allocatable_double_regs.p(),
            i32,
            i32,
            c"test.num_allocatable_float_registers()",
            c"kNumAllocatableDoubleRegs",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            39
        );
        expect_eq!(
            Ptr::to(&mut test.num_allocatable_simd128_registers()),
            num_allocatable_double_regs.p(),
            i32,
            i32,
            c"test.num_allocatable_simd128_registers()",
            c"kNumAllocatableDoubleRegs",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            41
        );
        expect_eq!(
            Ptr::to(&mut test.num_allocatable_simd256_registers()),
            num_allocatable_double_regs.p(),
            i32,
            i32,
            c"test.num_allocatable_simd256_registers()",
            c"kNumAllocatableDoubleRegs",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            44
        );
        expect_eq!(
            Ptr::to(&mut test.allocatable_general_codes_mask()),
            Ptr::to(&mut (1i32.wrapping_shl(general_codes[0] as u32) | 1i32.wrapping_shl(general_codes[1] as u32))),
            i32,
            i32,
            c"test.allocatable_general_codes_mask()",
            c"(1 << general_codes[0]) | (1 << general_codes[1])",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            48
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_general_code(0)),
            general_codes[0].p(),
            i32,
            i32,
            c"test.GetAllocatableGeneralCode(0)",
            c"general_codes[0]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_general_code(1)),
            general_codes[1].p(),
            i32,
            i32,
            c"test.GetAllocatableGeneralCode(1)",
            c"general_codes[1]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut test.allocatable_double_codes_mask()),
            Ptr::to(&mut (1i32.wrapping_shl(double_codes[0] as u32) | 1i32.wrapping_shl(double_codes[1] as u32))),
            i32,
            i32,
            c"test.allocatable_double_codes_mask()",
            c"(1 << double_codes[0]) | (1 << double_codes[1])",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_float_code(0)),
            double_codes[0].p(),
            i32,
            i32,
            c"test.GetAllocatableFloatCode(0)",
            c"double_codes[0]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_double_code(0)),
            double_codes[0].p(),
            i32,
            i32,
            c"test.GetAllocatableDoubleCode(0)",
            c"double_codes[0]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            54
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_simd128_code(0)),
            double_codes[0].p(),
            i32,
            i32,
            c"test.GetAllocatableSimd128Code(0)",
            c"double_codes[0]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            55
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_float_code(1)),
            double_codes[1].p(),
            i32,
            i32,
            c"test.GetAllocatableFloatCode(1)",
            c"double_codes[1]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            56
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_double_code(1)),
            double_codes[1].p(),
            i32,
            i32,
            c"test.GetAllocatableDoubleCode(1)",
            c"double_codes[1]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            57
        );
        expect_eq_2!(
            Ptr::to(&mut test.get_allocatable_simd128_code(1)),
            double_codes[1].p(),
            i32,
            i32,
            c"test.GetAllocatableSimd128Code(1)",
            c"double_codes[1]",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            58
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterConfigurationUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"BasicProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/register-configuration-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 21)).0), get_type_id_register_configuration_unit_test(), SuiteApiResolver::<RegisterConfigurationUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/register-configuration-unittest.cc".p(), 21), SuiteApiResolver::<RegisterConfigurationUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/register-configuration-unittest.cc".p(), 21), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterConfigurationUnitTestBasicPropertiesTest>(TestFactoryImpl::<RegisterConfigurationUnitTestBasicPropertiesTest>::new_register_configuration_unit_test_basic_properties_test())).0).release().cast())
    };
}

impl RegisterConfigurationUnitTestBasicPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterConfigurationUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGISTER_CONFIGURATION_UNIT_TEST_BASIC_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterConfigurationUnitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTestBasicPropertiesTestVtable {
    pub destroy: unsafe fn(*mut RegisterConfigurationUnitTestBasicPropertiesTest),
    pub delete: unsafe fn(*mut RegisterConfigurationUnitTestBasicPropertiesTest),
    pub set_up: unsafe fn(*mut RegisterConfigurationUnitTestBasicPropertiesTest),
    pub tear_down: unsafe fn(*mut RegisterConfigurationUnitTestBasicPropertiesTest),
    pub test_body: unsafe fn(*mut RegisterConfigurationUnitTestBasicPropertiesTest),
    pub setup: unsafe fn(*mut RegisterConfigurationUnitTestBasicPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGISTER_CONFIGURATION_UNIT_TEST_BASIC_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterConfigurationUnitTestBasicPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegisterConfigurationUnitTestBasicPropertiesTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTestCombineAliasingTest {
    pub base: RegisterConfigurationUnitTest,
}

rt::derives!(RegisterConfigurationUnitTestCombineAliasingTest, base: RegisterConfigurationUnitTest);

impl RegisterConfigurationUnitTestCombineAliasingTest {
    pub unsafe fn test_body(&self) {
        let num_general_regs: i32 = 3;
        let num_double_regs: i32 = 4;
        let num_allocatable_general_regs: i32 = 2;
        let num_allocatable_double_regs: i32 = 3;
        let mut general_codes: [i32; 2] = [1, 2];
        let mut double_codes: [i32; 3] = [2, 3, 16]; // reg 16 should not alias registers 32, 33.
        rt::local!(
            test = RegisterConfiguration::construct(
                AliasingKind::Combine,
                num_general_regs,
                num_double_regs,
                0,
                0,
                num_allocatable_general_regs,
                num_allocatable_double_regs,
                0,
                0,
                general_codes.p().cast(),
                double_codes.p().cast(),
                Ptr::null()
            )
        );
        // There are 3 allocatable double regs, but only 2 can alias float regs.
        expect_eq!(
            Ptr::to(&mut test.num_allocatable_float_registers()),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"test.num_allocatable_float_registers()",
            c"4",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            75
        );
        // Test that float registers combine in pairs to form double registers.
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_float_code(0)),
            Ptr::to(&mut double_codes[0].wrapping_mul(2)),
            i32,
            i32,
            c"test.GetAllocatableFloatCode(0)",
            c"double_codes[0] * 2",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            78
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_float_code(1)),
            Ptr::to(&mut double_codes[0].wrapping_mul(2).wrapping_add(1)),
            i32,
            i32,
            c"test.GetAllocatableFloatCode(1)",
            c"double_codes[0] * 2 + 1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            79
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_float_code(2)),
            Ptr::to(&mut double_codes[1].wrapping_mul(2)),
            i32,
            i32,
            c"test.GetAllocatableFloatCode(2)",
            c"double_codes[1] * 2",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            80
        );
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_float_code(3)),
            Ptr::to(&mut double_codes[1].wrapping_mul(2).wrapping_add(1)),
            i32,
            i32,
            c"test.GetAllocatableFloatCode(3)",
            c"double_codes[1] * 2 + 1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            81
        );
        // There are 3 allocatable double regs, but only 2 pair to form 1 SIMD reg.
        expect_eq!(
            Ptr::to(&mut test.num_allocatable_simd128_registers()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"test.num_allocatable_simd128_registers()",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            84
        );
        // Test that even-odd pairs of double regs combine to form a SIMD reg.
        expect_eq!(
            Ptr::to(&mut test.get_allocatable_simd128_code(0)),
            Ptr::to(&mut (double_codes[0] / 2)),
            i32,
            i32,
            c"test.GetAllocatableSimd128Code(0)",
            c"double_codes[0] / 2",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            87
        );
        // Registers alias themselves.
        expect_true!(
            test.are_aliases(FLOAT32, 0, FLOAT32, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 0, kFloat32, 0)",
            90
        );
        expect_true!(
            test.are_aliases(FLOAT64, 0, FLOAT64, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 0, kFloat64, 0)",
            91
        );
        expect_true!(
            test.are_aliases(SIMD128, 0, SIMD128, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 0, kSimd128, 0)",
            92
        );
        // Registers don't alias other registers of the same size.
        expect_false!(
            test.are_aliases(FLOAT32, 1, FLOAT32, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 1, kFloat32, 0)",
            94
        );
        expect_false!(
            test.are_aliases(FLOAT64, 1, FLOAT64, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 1, kFloat64, 0)",
            95
        );
        expect_false!(
            test.are_aliases(SIMD128, 1, SIMD128, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 1, kSimd128, 0)",
            96
        );
        // Float registers combine in pairs to alias a double with index / 2, and
        // in 4's to alias a simd128 with index / 4.
        expect_true!(
            test.are_aliases(FLOAT32, 0, FLOAT64, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 0, kFloat64, 0)",
            99
        );
        expect_true!(
            test.are_aliases(FLOAT32, 1, FLOAT64, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 1, kFloat64, 0)",
            100
        );
        expect_true!(
            test.are_aliases(FLOAT32, 0, SIMD128, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 0, kSimd128, 0)",
            101
        );
        expect_true!(
            test.are_aliases(FLOAT32, 1, SIMD128, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 1, kSimd128, 0)",
            102
        );
        expect_true!(
            test.are_aliases(FLOAT32, 2, SIMD128, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 2, kSimd128, 0)",
            103
        );
        expect_true!(
            test.are_aliases(FLOAT32, 3, SIMD128, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 3, kSimd128, 0)",
            104
        );
        expect_true!(
            test.are_aliases(FLOAT64, 0, FLOAT32, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 0, kFloat32, 0)",
            105
        );
        expect_true!(
            test.are_aliases(FLOAT64, 0, FLOAT32, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 0, kFloat32, 1)",
            106
        );
        expect_true!(
            test.are_aliases(SIMD128, 0, FLOAT32, 0),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 0, kFloat32, 0)",
            107
        );
        expect_true!(
            test.are_aliases(SIMD128, 0, FLOAT32, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 0, kFloat32, 1)",
            108
        );
        expect_true!(
            test.are_aliases(SIMD128, 0, FLOAT32, 2),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 0, kFloat32, 2)",
            109
        );
        expect_true!(
            test.are_aliases(SIMD128, 0, FLOAT32, 3),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 0, kFloat32, 3)",
            110
        );
        expect_false!(
            test.are_aliases(FLOAT32, 0, FLOAT64, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 0, kFloat64, 1)",
            112
        );
        expect_false!(
            test.are_aliases(FLOAT32, 1, FLOAT64, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 1, kFloat64, 1)",
            113
        );
        expect_false!(
            test.are_aliases(FLOAT32, 0, SIMD128, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 0, kSimd128, 1)",
            114
        );
        expect_false!(
            test.are_aliases(FLOAT32, 1, SIMD128, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat32, 1, kSimd128, 1)",
            115
        );
        expect_false!(
            test.are_aliases(FLOAT64, 0, SIMD128, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 0, kSimd128, 1)",
            116
        );
        expect_false!(
            test.are_aliases(FLOAT64, 1, SIMD128, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 1, kSimd128, 1)",
            117
        );
        expect_true!(
            test.are_aliases(FLOAT64, 0, FLOAT32, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 0, kFloat32, 1)",
            119
        );
        expect_true!(
            test.are_aliases(FLOAT64, 1, FLOAT32, 2),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 1, kFloat32, 2)",
            120
        );
        expect_true!(
            test.are_aliases(FLOAT64, 1, FLOAT32, 3),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 1, kFloat32, 3)",
            121
        );
        expect_true!(
            test.are_aliases(FLOAT64, 2, FLOAT32, 4),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 2, kFloat32, 4)",
            122
        );
        expect_true!(
            test.are_aliases(FLOAT64, 2, FLOAT32, 5),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kFloat64, 2, kFloat32, 5)",
            123
        );
        expect_true!(
            test.are_aliases(SIMD128, 0, FLOAT64, 1),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 0, kFloat64, 1)",
            125
        );
        expect_true!(
            test.are_aliases(SIMD128, 1, FLOAT64, 2),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 1, kFloat64, 2)",
            126
        );
        expect_true!(
            test.are_aliases(SIMD128, 1, FLOAT64, 3),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 1, kFloat64, 3)",
            127
        );
        expect_true!(
            test.are_aliases(SIMD128, 2, FLOAT64, 4),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 2, kFloat64, 4)",
            128
        );
        expect_true!(
            test.are_aliases(SIMD128, 2, FLOAT64, 5),
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            c"test.AreAliases(kSimd128, 2, kFloat64, 5)",
            129
        );
        let mut alias_base_index: i32 = -1;
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT32, 0, FLOAT32, alias_base_index.p())),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"test.GetAliases(kFloat32, 0, kFloat32, &alias_base_index)",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            132
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"alias_base_index",
            c"0",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            133
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT64, 1, FLOAT64, alias_base_index.p())),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"test.GetAliases(kFloat64, 1, kFloat64, &alias_base_index)",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            134
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"alias_base_index",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            135
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT32, 0, FLOAT64, alias_base_index.p())),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"test.GetAliases(kFloat32, 0, kFloat64, &alias_base_index)",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            136
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"alias_base_index",
            c"0",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            137
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT32, 1, FLOAT64, alias_base_index.p())),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"test.GetAliases(kFloat32, 1, kFloat64, &alias_base_index)",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            138
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT32, 2, FLOAT64, alias_base_index.p())),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"test.GetAliases(kFloat32, 2, kFloat64, &alias_base_index)",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            139
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"alias_base_index",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            140
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT32, 3, FLOAT64, alias_base_index.p())),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"test.GetAliases(kFloat32, 3, kFloat64, &alias_base_index)",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            141
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"alias_base_index",
            c"1",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            142
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT64, 0, FLOAT32, alias_base_index.p())),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"test.GetAliases(kFloat64, 0, kFloat32, &alias_base_index)",
            c"2",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            143
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"alias_base_index",
            c"0",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            144
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT64, 1, FLOAT32, alias_base_index.p())),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"test.GetAliases(kFloat64, 1, kFloat32, &alias_base_index)",
            c"2",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            145
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"alias_base_index",
            c"2",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            146
        );
        // Non-allocatable codes still alias.
        expect_eq!(
            Ptr::to(&mut test.get_aliases(FLOAT64, 2, FLOAT32, alias_base_index.p())),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"test.GetAliases(kFloat64, 2, kFloat32, &alias_base_index)",
            c"2",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            149
        );
        expect_eq!(
            alias_base_index.p(),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"alias_base_index",
            c"4",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            150
        );
        // High numbered double and simd regs don't alias nonexistent float registers.
        expect_eq!(
            Ptr::to(&mut test.get_aliases(
                FLOAT64,
                RegisterConfiguration::MAX_FP_REGISTERS / 2,
                FLOAT32,
                alias_base_index.p()
            )),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"test.GetAliases(kFloat64, RegisterConfiguration::kMaxFPRegisters / 2, kFloat32, &alias_base_index)",
            c"0",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            155
        );
        expect_eq!(
            Ptr::to(&mut test.get_aliases(
                FLOAT64,
                RegisterConfiguration::MAX_FP_REGISTERS / 2 + 1,
                FLOAT32,
                alias_base_index.p()
            )),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"test.GetAliases(kFloat64, RegisterConfiguration::kMaxFPRegisters / 2 + 1, kFloat32, &alias_base_index)",
            c"0",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            159
        );
        expect_eq_2!(
            Ptr::to(&mut test.get_aliases(
                FLOAT64,
                RegisterConfiguration::MAX_FP_REGISTERS - 1,
                FLOAT32,
                alias_base_index.p()
            )),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"test.GetAliases(kFloat64, RegisterConfiguration::kMaxFPRegisters - 1, kFloat32, &alias_base_index)",
            c"0",
            c"../../test/unittests/codegen/register-configuration-unittest.cc",
            163
        );
    }
}

pub static REGISTER_CONFIGURATION_UNIT_TEST_COMBINE_ALIASING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_configuration_unit_test_combine_aliasing_test_test_info() {
    *REGISTER_CONFIGURATION_UNIT_TEST_COMBINE_ALIASING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterConfigurationUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineAliasing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/register-configuration-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 61)).0), get_type_id_register_configuration_unit_test(), SuiteApiResolver::<RegisterConfigurationUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/register-configuration-unittest.cc".p(), 61), SuiteApiResolver::<RegisterConfigurationUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/register-configuration-unittest.cc".p(), 61), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterConfigurationUnitTestCombineAliasingTest>(TestFactoryImpl::<RegisterConfigurationUnitTestCombineAliasingTest>::new_register_configuration_unit_test_combine_aliasing_test())).0).release().cast())
    };
}

impl RegisterConfigurationUnitTestCombineAliasingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterConfigurationUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGISTER_CONFIGURATION_UNIT_TEST_COMBINE_ALIASING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterConfigurationUnitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfigurationUnitTestCombineAliasingTestVtable {
    pub destroy: unsafe fn(*mut RegisterConfigurationUnitTestCombineAliasingTest),
    pub delete: unsafe fn(*mut RegisterConfigurationUnitTestCombineAliasingTest),
    pub set_up: unsafe fn(*mut RegisterConfigurationUnitTestCombineAliasingTest),
    pub tear_down: unsafe fn(*mut RegisterConfigurationUnitTestCombineAliasingTest),
    pub test_body: unsafe fn(*mut RegisterConfigurationUnitTestCombineAliasingTest),
    pub setup: unsafe fn(*mut RegisterConfigurationUnitTestCombineAliasingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGISTER_CONFIGURATION_UNIT_TEST_COMBINE_ALIASING_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterConfigurationUnitTestCombineAliasingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegisterConfigurationUnitTestCombineAliasingTestVtable {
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
