// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsops-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::handles::handles::DirectHandle_Object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_026e_712_7026e, __Cr_make_unique_34d0_712_234d0, __Cr_make_unique_50ac_712_250ac,
    __Cr_make_unique_689c_712_f689c, __Cr_make_unique_728e_712_b728e, __Cr_make_unique_7cb3_712_27cb3,
    __Cr_make_unique_8f3e_712_28f3e, __Cr_unique_ptr_4ef2_c4ef2, __Cr_unique_ptr_6246_d6246,
    __Cr_unique_ptr_d1a8_8d1a8, __Cr_unique_ptr_d973_cd973, make_unique_0a02, make_unique_0bab, make_unique_17d8,
    make_unique_1883, make_unique_1eec, make_unique_22a0, make_unique_247b, make_unique_2ae6, make_unique_356c,
    make_unique_3812, make_unique_434f, make_unique_4554, make_unique_4dce, make_unique_54b1, make_unique_552d,
    make_unique_5742, make_unique_6e36, make_unique_714d, make_unique_7351, make_unique_91b4, make_unique_9bd5,
    make_unique_9cb8, make_unique_a1d7, make_unique_b859, make_unique_c3f6, make_unique_cdf1, make_unique_ce47,
    make_unique_d8b8, make_unique_deda, make_unique_e4ef, make_unique_e53a, make_unique_eb00, make_unique_eba2,
    make_unique_eda2, make_unique_ee66, make_unique_f37d, make_unique_f598, unique_ptr_0450, unique_ptr_1d29,
    unique_ptr_37da, unique_ptr_3c55, unique_ptr_3e8a, unique_ptr_41a5, unique_ptr_4de9, unique_ptr_50ca,
    unique_ptr_57e8, unique_ptr_5e1d, unique_ptr_62c5, unique_ptr_6d88, unique_ptr_724b, unique_ptr_732c,
    unique_ptr_7468, unique_ptr_777a, unique_ptr_8510, unique_ptr_8751, unique_ptr_8d30, unique_ptr_9103,
    unique_ptr_9891, unique_ptr_9cb4, unique_ptr_a5e2, unique_ptr_b128, unique_ptr_b5f5, unique_ptr_bd7c,
    unique_ptr_c086, unique_ptr_c327, unique_ptr_c4e2, unique_ptr_cc32, unique_ptr_ddc5, unique_ptr_dfd4,
    unique_ptr_e095, unique_ptr_e1ab, unique_ptr_e484, unique_ptr_ed85, unique_ptr_f361, unique_ptr_f3be,
    unique_ptr_f59a, unique_ptr_ffbb,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopAdd_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopAdd_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopAdd_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopAdd_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopAdd_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopAdd_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopAdd_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopAdd_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopAdd_Test_vtable {
            destroy: RunJSOpsTest_BinopAdd_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopAdd_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopAdd_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_BinopAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a + b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 3.0, 1.0, 2.0);
        FunctionTester::CheckCall_f64(&raw mut T, -11.0, -2.0, -9.0);
        FunctionTester::CheckCall_f64(&raw mut T, -11.0, -1.5, -9.5);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"AB".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"A".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"A11".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"A".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 11.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"12B".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 12.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"38".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"31".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3[object Object]".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopAdd_Test_test_info_() {
    *RunJSOpsTest_BinopAdd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfd4);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_dfd4::release({
                *t_4.p() = make_unique_2ae6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopSubtract_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopSubtract_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopSubtract_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopSubtract_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopSubtract_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopSubtract_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopSubtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopSubtract_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopSubtract_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopSubtract_Test_vtable {
            destroy: RunJSOpsTest_BinopSubtract_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopSubtract_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopSubtract_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopSubtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopSubtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a - b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 3.0, 4.0, 1.0);
        FunctionTester::CheckCall_f64(&raw mut T, 3.0, 4.5, 1.5);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, -9.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"0".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 9.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, -9.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 0.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"9".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"2".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopSubtract_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopSubtract_Test_test_info_() {
    *RunJSOpsTest_BinopSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e484);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_e484::release({
                *t_4.p() = make_unique_f37d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopMultiply_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopMultiply_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopMultiply_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopMultiply_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopMultiply_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopMultiply_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopMultiply_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopMultiply_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopMultiply_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopMultiply_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopMultiply_Test_vtable {
            destroy: RunJSOpsTest_BinopMultiply_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopMultiply_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopMultiply_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopMultiply_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopMultiply_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a * b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 6.0, 3.0, 2.0);
        FunctionTester::CheckCall_f64(&raw mut T, 4.5, 2.0, 2.25);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 6.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.5)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"2.25".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 6.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"2".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 3.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopMultiply_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopMultiply_Test_test_info_() {
    *RunJSOpsTest_BinopMultiply_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1ab);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                43,
            ),
            unique_ptr_e1ab::release({
                *t_4.p() = make_unique_356c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopMultiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopDivide_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopDivide_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopDivide_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopDivide_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopDivide_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopDivide_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopDivide_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopDivide_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopDivide_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopDivide_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopDivide_Test_vtable {
            destroy: RunJSOpsTest_BinopDivide_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopDivide_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopDivide_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopDivide_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopDivide_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a / b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 2.0, 8.0, 4.0);
        FunctionTester::CheckCall_f64(&raw mut T, 2.1, 8.4, 4.0);
        FunctionTester::CheckCall_f64(&raw mut T, f64::INFINITY, 8.0, 0.0);
        FunctionTester::CheckCall_f64(&raw mut T, -f64::INFINITY, -8.0, 0.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            FunctionTester::infinity(&raw mut T),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 8.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"0".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            FunctionTester::minus_infinity(&raw mut T),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"-8".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 0.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.5)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"2".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.5)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([2])".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopDivide_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopDivide_Test_test_info_() {
    *RunJSOpsTest_BinopDivide_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f361);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_f361::release({
                *t_4.p() = make_unique_54b1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopDivide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopModulus_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopModulus_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopModulus_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopModulus_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopModulus_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopModulus_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopModulus_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopModulus_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopModulus_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopModulus_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopModulus_Test_vtable {
            destroy: RunJSOpsTest_BinopModulus_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopModulus_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopModulus_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopModulus_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopModulus_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a % b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 3.0, 8.0, 5.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 3.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 5.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 3.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 8.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"5".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"2".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([2])".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"3".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopModulus_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopModulus_Test_test_info_() {
    *RunJSOpsTest_BinopModulus_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e095);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_e095::release({
                *t_4.p() = __Cr_make_unique_50ac_712_250ac();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopModulus_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopShiftLeft_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopShiftLeft_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopShiftLeft_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopShiftLeft_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopShiftLeft_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopShiftLeft_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopShiftLeft_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopShiftLeft_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopShiftLeft_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopShiftLeft_Test_vtable {
            destroy: RunJSOpsTest_BinopShiftLeft_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopShiftLeft_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopShiftLeft_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopShiftLeft_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopShiftLeft_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a << b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 4.0, 2.0, 1.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"2".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"1".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopShiftLeft_Test_test_info_() {
    *RunJSOpsTest_BinopShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4ef2_c4ef2);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                83,
            ),
            __Cr_unique_ptr_4ef2_c4ef2::release({
                *t_4.p() = __Cr_make_unique_7cb3_712_27cb3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopShiftRight_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopShiftRight_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopShiftRight_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopShiftRight_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopShiftRight_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopShiftRight_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopShiftRight_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopShiftRight_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopShiftRight_Test_VTABLE: rt::Const<
    (rt::VTable<RunJSOpsTest_BinopShiftRight_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BinopShiftRight_Test_vtable {
        destroy: RunJSOpsTest_BinopShiftRight_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BinopShiftRight_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BinopShiftRight_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BinopShiftRight_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopShiftRight_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a >> b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 4.0, 8.0, 1.0);
        FunctionTester::CheckCall_f64(&raw mut T, -4.0, -8.0, 1.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 8.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"1".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopShiftRight_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopShiftRight_Test_test_info_() {
    *RunJSOpsTest_BinopShiftRight_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e8a);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_3e8a::release({
                *t_4.p() = make_unique_4dce();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopShiftRight_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopShiftRightLogical_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopShiftRightLogical_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopShiftRightLogical_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopShiftRightLogical_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopShiftRightLogical_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopShiftRightLogical_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopShiftRightLogical_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopShiftRightLogical_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopShiftRightLogical_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_BinopShiftRightLogical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BinopShiftRightLogical_Test_vtable {
        destroy: RunJSOpsTest_BinopShiftRightLogical_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BinopShiftRightLogical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BinopShiftRightLogical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BinopShiftRightLogical_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopShiftRightLogical_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a >>> b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 4.0, 8.0, 1.0);
        FunctionTester::CheckCall_f64(&raw mut T, 2147483644.0, -8.0, 1.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 8.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"1".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopShiftRightLogical_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopShiftRightLogical_Test_test_info_() {
    *RunJSOpsTest_BinopShiftRightLogical_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_41a5);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_41a5::release({
                *t_4.p() = make_unique_eb00();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopShiftRightLogical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopAnd_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopAnd_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopAnd_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopAnd_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopAnd_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopAnd_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopAnd_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopAnd_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopAnd_Test_vtable {
            destroy: RunJSOpsTest_BinopAnd_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopAnd_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopAnd_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_BinopAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a & b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 7.0, 7.0, 15.0);
        FunctionTester::CheckCall_f64(&raw mut T, 7.0, 15.0, 7.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"15".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 15.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopAnd_Test_test_info_() {
    *RunJSOpsTest_BinopAnd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57e8);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_57e8::release({
                *t_4.p() = make_unique_9cb8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopOr_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopOr_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopOr_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopOr_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopOr_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopOr_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopOr_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopOr_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopOr_Test_vtable {
            destroy: RunJSOpsTest_BinopOr_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopOr_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopOr_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_BinopOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a | b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 6.0, 4.0, 2.0);
        FunctionTester::CheckCall_f64(&raw mut T, 6.0, 2.0, 4.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 6.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"2".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 6.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"4".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopOr_Test_test_info_() {
    *RunJSOpsTest_BinopOr_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9cb4);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                118,
            ),
            unique_ptr_9cb4::release({
                *t_4.p() = make_unique_ce47();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopXor_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopXor_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopXor_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopXor_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopXor_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopXor_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopXor_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopXor_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopXor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopXor_Test_vtable {
            destroy: RunJSOpsTest_BinopXor_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopXor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopXor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_BinopXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a ^ b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 7.0, 15.0, 8.0);
        FunctionTester::CheckCall_f64(&raw mut T, 7.0, 8.0, 15.0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 15.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 8.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"15".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopXor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopXor_Test_test_info_() {
    *RunJSOpsTest_BinopXor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e1d);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_5e1d::release({
                *t_4.p() = make_unique_247b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopStrictEqual_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopStrictEqual_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopStrictEqual_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopStrictEqual_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopStrictEqual_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopStrictEqual_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopStrictEqual_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopStrictEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopStrictEqual_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_BinopStrictEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BinopStrictEqual_Test_vtable {
        destroy: RunJSOpsTest_BinopStrictEqual_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BinopStrictEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BinopStrictEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BinopStrictEqual_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopStrictEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a === b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckTrue_f64(&raw mut T, 7.0, 7.0);
        FunctionTester::CheckFalse_f64(&raw mut T, 7.0, 8.0);
        FunctionTester::CheckTrue_f64(&raw mut T, 7.1, 7.1);
        FunctionTester::CheckFalse_f64(&raw mut T, 7.1, 8.1);
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
        );
        v8_TestWithIsolate::TryRunJS(
            this as *mut v8_TestWithIsolate,
            c"var o = { desc : 'I am a singleton' }".as_ptr(),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopStrictEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopStrictEqual_Test_test_info_() {
    *RunJSOpsTest_BinopStrictEqual_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8510);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopStrictEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_8510::release({
                *t_4.p() = make_unique_91b4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopStrictEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopEqual_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopEqual_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopEqual_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopEqual_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopEqual_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopEqual_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopEqual_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopEqual_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopEqual_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopEqual_Test_vtable {
            destroy: RunJSOpsTest_BinopEqual_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopEqual_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopEqual_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopEqual_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_BinopEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a == b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckTrue_f64(&raw mut T, 7.0, 7.0);
        FunctionTester::CheckFalse_f64(&raw mut T, 7.0, 8.0);
        FunctionTester::CheckTrue_f64(&raw mut T, 7.1, 7.1);
        FunctionTester::CheckFalse_f64(&raw mut T, 7.1, 8.1);
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        v8_TestWithIsolate::TryRunJS(
            this as *mut v8_TestWithIsolate,
            c"var o = { desc : 'I am a singleton' }".as_ptr(),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopEqual_Test_test_info_() {
    *RunJSOpsTest_BinopEqual_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c327);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_c327::release({
                *t_4.p() = make_unique_7351();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopNotEqual_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopNotEqual_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopNotEqual_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopNotEqual_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopNotEqual_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopNotEqual_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopNotEqual_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopNotEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopNotEqual_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopNotEqual_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopNotEqual_Test_vtable {
            destroy: RunJSOpsTest_BinopNotEqual_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopNotEqual_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopNotEqual_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopNotEqual_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopNotEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a != b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckFalse_f64(&raw mut T, 7.0, 7.0);
        FunctionTester::CheckTrue_f64(&raw mut T, 7.0, 8.0);
        FunctionTester::CheckFalse_f64(&raw mut T, 7.1, 7.1);
        FunctionTester::CheckTrue_f64(&raw mut T, 7.1, 8.1);
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        v8_TestWithIsolate::TryRunJS(
            this as *mut v8_TestWithIsolate,
            c"var o = { desc : 'I am a singleton' }".as_ptr(),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1])".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopNotEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopNotEqual_Test_test_info_() {
    *RunJSOpsTest_BinopNotEqual_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd7c);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopNotEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                172,
            ),
            unique_ptr_bd7c::release({
                *t_4.p() = make_unique_5742();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopNotEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopLessThan_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopLessThan_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopLessThan_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopLessThan_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopLessThan_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopLessThan_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopLessThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopLessThan_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopLessThan_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopLessThan_Test_vtable {
            destroy: RunJSOpsTest_BinopLessThan_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopLessThan_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopLessThan_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopLessThan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a < b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckTrue_f64(&raw mut T, 7.0, 8.0);
        FunctionTester::CheckFalse_f64(&raw mut T, 8.0, 7.0);
        FunctionTester::CheckTrue_f64(&raw mut T, -8.1, -8.0);
        FunctionTester::CheckFalse_f64(&raw mut T, -8.0, -8.1);
        FunctionTester::CheckFalse_f64(&raw mut T, 0.111, 0.111);
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"6.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8.1".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopLessThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopLessThan_Test_test_info_() {
    *RunJSOpsTest_BinopLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a5e2);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                189,
            ),
            unique_ptr_a5e2::release({
                *t_4.p() = make_unique_0bab();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopLessThanOrEqual_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopLessThanOrEqual_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopLessThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_BinopLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BinopLessThanOrEqual_Test_vtable {
        destroy: RunJSOpsTest_BinopLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BinopLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BinopLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BinopLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopLessThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a <= b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckTrue_f64(&raw mut T, 7.0, 8.0);
        FunctionTester::CheckFalse_f64(&raw mut T, 8.0, 7.0);
        FunctionTester::CheckTrue_f64(&raw mut T, -8.1, -8.0);
        FunctionTester::CheckFalse_f64(&raw mut T, -8.0, -8.1);
        FunctionTester::CheckTrue_f64(&raw mut T, 0.111, 0.111);
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"6.1".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8.1".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopLessThanOrEqual_Test_test_info_() {
    *RunJSOpsTest_BinopLessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d29);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    204,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                204,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                204,
            ),
            unique_ptr_1d29::release({
                *t_4.p() = make_unique_deda();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopGreaterThan_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopGreaterThan_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopGreaterThan_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopGreaterThan_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopGreaterThan_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopGreaterThan_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopGreaterThan_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopGreaterThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopGreaterThan_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_BinopGreaterThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BinopGreaterThan_Test_vtable {
        destroy: RunJSOpsTest_BinopGreaterThan_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BinopGreaterThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BinopGreaterThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BinopGreaterThan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopGreaterThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a > b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckFalse_f64(&raw mut T, 7.0, 8.0);
        FunctionTester::CheckTrue_f64(&raw mut T, 8.0, 7.0);
        FunctionTester::CheckFalse_f64(&raw mut T, -8.1, -8.0);
        FunctionTester::CheckTrue_f64(&raw mut T, -8.0, -8.1);
        FunctionTester::CheckFalse_f64(&raw mut T, 0.111, 0.111);
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"6.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8.1".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopGreaterThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopGreaterThan_Test_test_info_() {
    *RunJSOpsTest_BinopGreaterThan_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_777a);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopGreaterThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_777a::release({
                *t_4.p() = make_unique_1883();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopGreaterThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopGreaterThanOrEqual_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopGreaterThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopGreaterThanOrEqual_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopGreaterThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopGreaterThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopGreaterThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopGreaterThanOrEqual_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopGreaterThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopGreaterThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_BinopGreaterThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BinopGreaterThanOrEqual_Test_vtable {
        destroy: RunJSOpsTest_BinopGreaterThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BinopGreaterThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BinopGreaterThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BinopGreaterThanOrEqual_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopGreaterThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a >= b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckFalse_f64(&raw mut T, 7.0, 8.0);
        FunctionTester::CheckTrue_f64(&raw mut T, 8.0, 7.0);
        FunctionTester::CheckFalse_f64(&raw mut T, -8.1, -8.0);
        FunctionTester::CheckTrue_f64(&raw mut T, -8.0, -8.1);
        FunctionTester::CheckTrue_f64(&raw mut T, 0.111, 0.111);
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"6.1".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7.1".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.1)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"8.1".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopGreaterThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopGreaterThanOrEqual_Test_test_info_() {
    *RunJSOpsTest_BinopGreaterThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f59a);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopGreaterThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_f59a::release({
                *t_4.p() = __Cr_make_unique_8f3e_712_28f3e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopGreaterThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopIn_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopIn_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopIn_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopIn_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopIn_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopIn_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopIn_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopIn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopIn_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BinopIn_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BinopIn_Test_vtable {
            destroy: RunJSOpsTest_BinopIn_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BinopIn_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BinopIn_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BinopIn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_BinopIn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a in b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"y".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:42})".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 123.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:65})".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([1,2,3])".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopIn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopIn_Test_test_info_() {
    *RunJSOpsTest_BinopIn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d1a8_8d1a8);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                249,
            ),
            __Cr_unique_ptr_d1a8_8d1a8::release({
                *t_4.p() = make_unique_ee66();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopIn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopInstanceOf_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BinopInstanceOf_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BinopInstanceOf_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BinopInstanceOf_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BinopInstanceOf_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BinopInstanceOf_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BinopInstanceOf_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BinopInstanceOf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BinopInstanceOf_Test_VTABLE: rt::Const<
    (rt::VTable<RunJSOpsTest_BinopInstanceOf_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BinopInstanceOf_Test_vtable {
        destroy: RunJSOpsTest_BinopInstanceOf_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BinopInstanceOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BinopInstanceOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BinopInstanceOf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BinopInstanceOf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a instanceof b; })".as_ptr(),
            0,
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(new Number(23))".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"Number".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(new Number(23))".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"String".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(new String('a'))".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"Number".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(new String('b'))".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"String".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"Number".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"abc".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"String".as_ptr())),
        );
        v8_TestWithIsolate::TryRunJS(
            this as *mut v8_TestWithIsolate,
            c"var bound = (function() {}).bind(undefined)".as_ptr(),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(new bound())".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"bound".as_ptr())),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(new bound())".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"Object".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(new bound())".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"Number".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BinopInstanceOf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BinopInstanceOf_Test_test_info_() {
    *RunJSOpsTest_BinopInstanceOf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ffbb);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinopInstanceOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_ffbb::release({
                *t_4.p() = make_unique_4554();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BinopInstanceOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_UnopNot_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_UnopNot_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_UnopNot_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_UnopNot_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_UnopNot_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_UnopNot_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_UnopNot_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_UnopNot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_UnopNot_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_UnopNot_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_UnopNot_Test_vtable {
            destroy: RunJSOpsTest_UnopNot_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_UnopNot_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_UnopNot_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_UnopNot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_UnopNot_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { return !a; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::true_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::false_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::false_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::true_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::true_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 0.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::false_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 123.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::false_value(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::true_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::true_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_UnopNot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_UnopNot_Test_test_info_() {
    *RunJSOpsTest_UnopNot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8751);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnopNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                274,
            ),
            unique_ptr_8751::release({
                *t_4.p() = make_unique_714d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_UnopNot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_UnopCountPost_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_UnopCountPost_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_UnopCountPost_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_UnopCountPost_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_UnopCountPost_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_UnopCountPost_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_UnopCountPost_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_UnopCountPost_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_UnopCountPost_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_UnopCountPost_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_UnopCountPost_Test_vtable {
            destroy: RunJSOpsTest_UnopCountPost_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_UnopCountPost_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_UnopCountPost_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_UnopCountPost_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_UnopCountPost_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { return a++; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 0.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 0.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.3)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.3)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 123.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 123.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_Object(FunctionTester::true_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 0.0)),
            DirectHandle_Object::new_Object(FunctionTester::false_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_UnopCountPost_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_UnopCountPost_Test_test_info_() {
    *RunJSOpsTest_UnopCountPost_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50ca);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnopCountPost".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    286,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                286,
            ),
            unique_ptr_50ca::release({
                *t_4.p() = make_unique_f598();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_UnopCountPost_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_UnopCountPre_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_UnopCountPre_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_UnopCountPre_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_UnopCountPre_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_UnopCountPre_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_UnopCountPre_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_UnopCountPre_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_UnopCountPre_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_UnopCountPre_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_UnopCountPre_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_UnopCountPre_Test_vtable {
            destroy: RunJSOpsTest_UnopCountPre_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_UnopCountPre_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_UnopCountPre_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_UnopCountPre_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_UnopCountPre_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { return ++a; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 0.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 3.3)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.3)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 124.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 123.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 8.0)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"7".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
            DirectHandle_Object::new_Object(FunctionTester::true_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
            DirectHandle_Object::new_Object(FunctionTester::false_value(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::nan(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_UnopCountPre_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_UnopCountPre_Test_test_info_() {
    *RunJSOpsTest_UnopCountPre_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5f5);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnopCountPre".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                300,
            ),
            unique_ptr_b5f5::release({
                *t_4.p() = make_unique_eda2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_UnopCountPre_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyNamedLoad_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyNamedLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_PropertyNamedLoad_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_PropertyNamedLoad_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_PropertyNamedLoad_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_PropertyNamedLoad_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_PropertyNamedLoad_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_PropertyNamedLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_PropertyNamedLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_PropertyNamedLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_PropertyNamedLoad_Test_vtable {
        destroy: RunJSOpsTest_PropertyNamedLoad_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_PropertyNamedLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_PropertyNamedLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_PropertyNamedLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_PropertyNamedLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a.x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({y:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_PropertyNamedLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_PropertyNamedLoad_Test_test_info_() {
    *RunJSOpsTest_PropertyNamedLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d88);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyNamedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    314,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                314,
            ),
            unique_ptr_6d88::release({
                *t_4.p() = make_unique_552d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_PropertyNamedLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyKeyedLoad_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyKeyedLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_PropertyKeyedLoad_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_PropertyKeyedLoad_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_PropertyKeyedLoad_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_PropertyKeyedLoad_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_PropertyKeyedLoad_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_PropertyKeyedLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_PropertyKeyedLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_PropertyKeyedLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_PropertyKeyedLoad_Test_vtable {
        destroy: RunJSOpsTest_PropertyKeyedLoad_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_PropertyKeyedLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_PropertyKeyedLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_PropertyKeyedLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_PropertyKeyedLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { return a[b]; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 42.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([23,42,65])".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"y".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"([23,42,65])".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
        );
    }
}

pub static RunJSOpsTest_PropertyKeyedLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_PropertyKeyedLoad_Test_test_info_() {
    *RunJSOpsTest_PropertyKeyedLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6246_d6246);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyKeyedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                321,
            ),
            __Cr_unique_ptr_6246_d6246::release({
                *t_4.p() = __Cr_make_unique_689c_712_f689c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_PropertyKeyedLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyNamedStore_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyNamedStore_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_PropertyNamedStore_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_PropertyNamedStore_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_PropertyNamedStore_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_PropertyNamedStore_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_PropertyNamedStore_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_PropertyNamedStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_PropertyNamedStore_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_PropertyNamedStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_PropertyNamedStore_Test_vtable {
        destroy: RunJSOpsTest_PropertyNamedStore_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_PropertyNamedStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_PropertyNamedStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_PropertyNamedStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_PropertyNamedStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { a.x = 7; return a.x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_PropertyNamedStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_PropertyNamedStore_Test_test_info_() {
    *RunJSOpsTest_PropertyNamedStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc32);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyNamedStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_cc32::release({
                *t_4.p() = make_unique_22a0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_PropertyNamedStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyKeyedStore_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyKeyedStore_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_PropertyKeyedStore_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_PropertyKeyedStore_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_PropertyKeyedStore_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_PropertyKeyedStore_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_PropertyKeyedStore_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_PropertyKeyedStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_PropertyKeyedStore_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_PropertyKeyedStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_PropertyKeyedStore_Test_vtable {
        destroy: RunJSOpsTest_PropertyKeyedStore_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_PropertyKeyedStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_PropertyKeyedStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_PropertyKeyedStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_PropertyKeyedStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { a[b] = 7; return a.x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 7.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 9.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:9})".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"y".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_PropertyKeyedStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_PropertyKeyedStore_Test_test_info_() {
    *RunJSOpsTest_PropertyKeyedStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed85);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyKeyedStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_ed85::release({
                *t_4.p() = make_unique_434f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_PropertyKeyedStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyNamedDelete_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyNamedDelete_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_PropertyNamedDelete_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_PropertyNamedDelete_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_PropertyNamedDelete_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_PropertyNamedDelete_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_PropertyNamedDelete_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_PropertyNamedDelete_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_PropertyNamedDelete_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_PropertyNamedDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_PropertyNamedDelete_Test_vtable {
        destroy: RunJSOpsTest_PropertyNamedDelete_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_PropertyNamedDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_PropertyNamedDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_PropertyNamedDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_PropertyNamedDelete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { return delete a.x; })".as_ptr(),
            0,
        );
        v8_TestWithIsolate::TryRunJS(
            this as *mut v8_TestWithIsolate,
            c"var o = Object.create({}, { x: { value:23 } });".as_ptr(),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:42})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_PropertyNamedDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_PropertyNamedDelete_Test_test_info_() {
    *RunJSOpsTest_PropertyNamedDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_62c5);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyNamedDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_62c5::release({
                *t_4.p() = make_unique_17d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_PropertyNamedDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyKeyedDelete_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_PropertyKeyedDelete_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_PropertyKeyedDelete_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_PropertyKeyedDelete_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_PropertyKeyedDelete_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_PropertyKeyedDelete_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_PropertyKeyedDelete_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_PropertyKeyedDelete_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_PropertyKeyedDelete_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_PropertyKeyedDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_PropertyKeyedDelete_Test_vtable {
        destroy: RunJSOpsTest_PropertyKeyedDelete_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_PropertyKeyedDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_PropertyKeyedDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_PropertyKeyedDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_PropertyKeyedDelete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a, b) { return delete a[b]; })".as_ptr(),
            0,
        );
        v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"function getX() { return 'x'; }".as_ptr());
        v8_TestWithIsolate::TryRunJS(
            this as *mut v8_TestWithIsolate,
            c"var o = Object.create({}, { x: { value:23 } });".as_ptr(),
        );
        FunctionTester::CheckTrue_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:42})".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
        );
        FunctionTester::CheckFalse_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"(o)".as_ptr())),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({toString:getX})".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_PropertyKeyedDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_PropertyKeyedDelete_Test_test_info_() {
    *RunJSOpsTest_PropertyKeyedDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0450);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyKeyedDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                354,
            ),
            unique_ptr_0450::release({
                *t_4.p() = make_unique_eba2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_PropertyKeyedDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_GlobalLoad_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_GlobalLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_GlobalLoad_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_GlobalLoad_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_GlobalLoad_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_GlobalLoad_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_GlobalLoad_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_GlobalLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_GlobalLoad_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_GlobalLoad_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_GlobalLoad_Test_vtable {
            destroy: RunJSOpsTest_GlobalLoad_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_GlobalLoad_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_GlobalLoad_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_GlobalLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_GlobalLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function() { return g; })".as_ptr(),
            0,
        );
        FunctionTester::CheckThrows_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"var g = 23;".as_ptr());
        FunctionTester::CheckCall(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
        );
    }
}

pub static RunJSOpsTest_GlobalLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_GlobalLoad_Test_test_info_() {
    *RunJSOpsTest_GlobalLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f3be);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                364,
            ),
            unique_ptr_f3be::release({
                *t_4.p() = make_unique_a1d7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_GlobalLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_GlobalStoreStrict_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_GlobalStoreStrict_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_GlobalStoreStrict_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_GlobalStoreStrict_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_GlobalStoreStrict_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_GlobalStoreStrict_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_GlobalStoreStrict_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_GlobalStoreStrict_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_GlobalStoreStrict_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_GlobalStoreStrict_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_GlobalStoreStrict_Test_vtable {
        destroy: RunJSOpsTest_GlobalStoreStrict_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_GlobalStoreStrict_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_GlobalStoreStrict_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_GlobalStoreStrict_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_GlobalStoreStrict_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { 'use strict'; g = a + b; return g; })".as_ptr(),
            0,
        );
        FunctionTester::CheckThrows_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 22.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 11.0)),
        );
        v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"var g = 'a global variable';".as_ptr());
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 33.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 22.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 11.0)),
        );
    }
}

pub static RunJSOpsTest_GlobalStoreStrict_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_GlobalStoreStrict_Test_test_info_() {
    *RunJSOpsTest_GlobalStoreStrict_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9103);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalStoreStrict".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    372,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                372,
            ),
            unique_ptr_9103::release({
                *t_4.p() = make_unique_e4ef();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_GlobalStoreStrict_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ContextLoad_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ContextLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ContextLoad_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ContextLoad_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ContextLoad_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ContextLoad_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ContextLoad_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ContextLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ContextLoad_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_ContextLoad_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_ContextLoad_Test_vtable {
            destroy: RunJSOpsTest_ContextLoad_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_ContextLoad_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_ContextLoad_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_ContextLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ContextLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { (function(){a}); return a + b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 65.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"ab".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"b".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_ContextLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ContextLoad_Test_test_info_() {
    *RunJSOpsTest_ContextLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9891);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_9891::release({
                *t_4.p() = make_unique_cdf1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ContextLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ContextStore_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ContextStore_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ContextStore_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ContextStore_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ContextStore_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ContextStore_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ContextStore_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ContextStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ContextStore_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_ContextStore_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_ContextStore_Test_vtable {
            destroy: RunJSOpsTest_ContextStore_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_ContextStore_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_ContextStore_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_ContextStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ContextStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { (function(){x}); var x = a; return x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_ContextStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ContextStore_Test_test_info_() {
    *RunJSOpsTest_ContextStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8d30);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_8d30::release({
                *t_4.p() = make_unique_0a02();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ContextStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_LookupLoad_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_LookupLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_LookupLoad_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_LookupLoad_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_LookupLoad_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_LookupLoad_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_LookupLoad_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_LookupLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_LookupLoad_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_LookupLoad_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_LookupLoad_Test_vtable {
            destroy: RunJSOpsTest_LookupLoad_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_LookupLoad_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_LookupLoad_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_LookupLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const RunJSOpsTest_LookupLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { with(a) { return x + b; } })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 24.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 32.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23, b:9})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 45.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({__proto__:{x:42}})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 3.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 69.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(
                &raw mut T,
                c"({get x() { return 65; }})".as_ptr(),
            )),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
        );
    }
}

pub static RunJSOpsTest_LookupLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_LookupLoad_Test_test_info_() {
    *RunJSOpsTest_LookupLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c4e2);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    397,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                397,
            ),
            unique_ptr_c4e2::release({
                *t_4.p() = make_unique_9bd5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_LookupLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_LookupStore_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_LookupStore_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_LookupStore_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_LookupStore_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_LookupStore_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_LookupStore_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_LookupStore_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_LookupStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_LookupStore_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_LookupStore_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_LookupStore_Test_vtable {
            destroy: RunJSOpsTest_LookupStore_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_LookupStore_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_LookupStore_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_LookupStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_LookupStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { var x; with(a) { x = b; } return x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({y:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 2.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({b:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 3.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({__proto__:{x:42}})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 4.0)),
        );
    }
}

pub static RunJSOpsTest_LookupStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_LookupStore_Test_test_info_() {
    *RunJSOpsTest_LookupStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_37da);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    409,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                409,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                409,
            ),
            unique_ptr_37da::release({
                *t_4.p() = make_unique_3812();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_LookupStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BlockLoadStore_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BlockLoadStore_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BlockLoadStore_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BlockLoadStore_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BlockLoadStore_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BlockLoadStore_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BlockLoadStore_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BlockLoadStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BlockLoadStore_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_BlockLoadStore_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_BlockLoadStore_Test_vtable {
            destroy: RunJSOpsTest_BlockLoadStore_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_BlockLoadStore_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_BlockLoadStore_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_BlockLoadStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BlockLoadStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { 'use strict'; { let x = a+a; return x; }})".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 46.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"aa".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BlockLoadStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BlockLoadStore_Test_test_info_() {
    *RunJSOpsTest_BlockLoadStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c086);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockLoadStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_c086::release({
                *t_4.p() = make_unique_6e36();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BlockLoadStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BlockLoadStoreNested_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_BlockLoadStoreNested_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_BlockLoadStoreNested_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_BlockLoadStoreNested_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_BlockLoadStoreNested_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_BlockLoadStoreNested_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_BlockLoadStoreNested_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_BlockLoadStoreNested_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_BlockLoadStoreNested_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_BlockLoadStoreNested_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_BlockLoadStoreNested_Test_vtable {
        destroy: RunJSOpsTest_BlockLoadStoreNested_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_BlockLoadStoreNested_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_BlockLoadStoreNested_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_BlockLoadStoreNested_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_BlockLoadStoreNested_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 =
            c"(function(a,b) {'use strict';{ let x = a, y = a;  { let y = b;    return x + y;  }}})".as_ptr();
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(&raw mut T, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), src, 0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 65.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"ab".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"b".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_BlockLoadStoreNested_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_BlockLoadStoreNested_Test_test_info_() {
    *RunJSOpsTest_BlockLoadStoreNested_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_732c);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockLoadStoreNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    428,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                428,
            ),
            unique_ptr_732c::release({
                *t_4.p() = make_unique_d8b8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_BlockLoadStoreNested_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralComputed_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralComputed_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ObjectLiteralComputed_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ObjectLiteralComputed_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ObjectLiteralComputed_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ObjectLiteralComputed_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ObjectLiteralComputed_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ObjectLiteralComputed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ObjectLiteralComputed_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_ObjectLiteralComputed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_ObjectLiteralComputed_Test_vtable {
        destroy: RunJSOpsTest_ObjectLiteralComputed_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_ObjectLiteralComputed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_ObjectLiteralComputed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_ObjectLiteralComputed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ObjectLiteralComputed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { o = { x:a+b }; return o.x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 65.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"ab".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"b".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_ObjectLiteralComputed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ObjectLiteralComputed_Test_test_info_() {
    *RunJSOpsTest_ObjectLiteralComputed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d973_cd973);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectLiteralComputed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                443,
            ),
            __Cr_unique_ptr_d973_cd973::release({
                *t_4.p() = make_unique_b859();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ObjectLiteralComputed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralNonString_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralNonString_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ObjectLiteralNonString_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ObjectLiteralNonString_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ObjectLiteralNonString_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ObjectLiteralNonString_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ObjectLiteralNonString_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ObjectLiteralNonString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ObjectLiteralNonString_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_ObjectLiteralNonString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_ObjectLiteralNonString_Test_vtable {
        destroy: RunJSOpsTest_ObjectLiteralNonString_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_ObjectLiteralNonString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_ObjectLiteralNonString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_ObjectLiteralNonString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ObjectLiteralNonString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { o = { 7:a+b }; return o[7]; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 65.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"ab".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"b".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_ObjectLiteralNonString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ObjectLiteralNonString_Test_test_info_() {
    *RunJSOpsTest_ObjectLiteralNonString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b128);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectLiteralNonString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    451,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                451,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                451,
            ),
            unique_ptr_b128::release({
                *t_4.p() = make_unique_c3f6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ObjectLiteralNonString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralPrototype_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralPrototype_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ObjectLiteralPrototype_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ObjectLiteralPrototype_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ObjectLiteralPrototype_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ObjectLiteralPrototype_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ObjectLiteralPrototype_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ObjectLiteralPrototype_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ObjectLiteralPrototype_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_ObjectLiteralPrototype_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_ObjectLiteralPrototype_Test_vtable {
        destroy: RunJSOpsTest_ObjectLiteralPrototype_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_ObjectLiteralPrototype_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_ObjectLiteralPrototype_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_ObjectLiteralPrototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ObjectLiteralPrototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { o = { __proto__:a }; return o.x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({x:23})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
            DirectHandle_Object::new_JSObject(FunctionTester::NewObject(&raw mut T, c"({y:42})".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_ObjectLiteralPrototype_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ObjectLiteralPrototype_Test_test_info_() {
    *RunJSOpsTest_ObjectLiteralPrototype_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_724b);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectLiteralPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    459,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                459,
            ),
            unique_ptr_724b::release({
                *t_4.p() = __Cr_make_unique_026e_712_7026e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ObjectLiteralPrototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralGetter_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ObjectLiteralGetter_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ObjectLiteralGetter_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ObjectLiteralGetter_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ObjectLiteralGetter_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ObjectLiteralGetter_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ObjectLiteralGetter_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ObjectLiteralGetter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ObjectLiteralGetter_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTest_ObjectLiteralGetter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTest_ObjectLiteralGetter_Test_vtable {
        destroy: RunJSOpsTest_ObjectLiteralGetter_Test::dtor,
        delete: |p0| unsafe {
            RunJSOpsTest_ObjectLiteralGetter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSOpsTest_ObjectLiteralGetter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSOpsTest_ObjectLiteralGetter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ObjectLiteralGetter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { o = { get x() {return a} }; return o.x; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"x".as_ptr())),
            DirectHandle_Object::new_Object(FunctionTester::undefined(&raw mut T)),
        );
    }
}

pub static RunJSOpsTest_ObjectLiteralGetter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ObjectLiteralGetter_Test_test_info_() {
    *RunJSOpsTest_ObjectLiteralGetter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7468);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectLiteralGetter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    467,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                467,
            ),
            unique_ptr_7468::release({
                *t_4.p() = make_unique_1eec();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ObjectLiteralGetter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ArrayLiteral_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ArrayLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ArrayLiteral_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ArrayLiteral_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ArrayLiteral_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ArrayLiteral_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ArrayLiteral_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ArrayLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ArrayLiteral_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_ArrayLiteral_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_ArrayLiteral_Test_vtable {
            destroy: RunJSOpsTest_ArrayLiteral_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_ArrayLiteral_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_ArrayLiteral_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_ArrayLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ArrayLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a,b) { o = [1, a + b, 3]; return o[1]; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 65.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"ab".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"b".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_ArrayLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ArrayLiteral_Test_test_info_() {
    *RunJSOpsTest_ArrayLiteral_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4de9);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    475,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                475,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                475,
            ),
            unique_ptr_4de9::release({
                *t_4.p() = __Cr_make_unique_728e_712_b728e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ArrayLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_RegExpLiteral_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_RegExpLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_RegExpLiteral_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_RegExpLiteral_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_RegExpLiteral_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_RegExpLiteral_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_RegExpLiteral_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_RegExpLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_RegExpLiteral_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_RegExpLiteral_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_RegExpLiteral_Test_vtable {
            destroy: RunJSOpsTest_RegExpLiteral_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_RegExpLiteral_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_RegExpLiteral_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_RegExpLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_RegExpLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { o = /b/; return o.test(a); })".as_ptr(),
            0,
        );
        FunctionTester::CheckTrue(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"abc".as_ptr())),
        );
        FunctionTester::CheckFalse(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"xyz".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_RegExpLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_RegExpLiteral_Test_test_info_() {
    *RunJSOpsTest_RegExpLiteral_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c55);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegExpLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    483,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                483,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                483,
            ),
            unique_ptr_3c55::release({
                *t_4.p() = make_unique_e53a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_RegExpLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ClassLiteral_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTest_ClassLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSOpsTest_ClassLiteral_Test),
    pub delete: unsafe fn(*mut RunJSOpsTest_ClassLiteral_Test),
    pub SetUp: unsafe fn(*mut RunJSOpsTest_ClassLiteral_Test),
    pub TearDown: unsafe fn(*mut RunJSOpsTest_ClassLiteral_Test),
    pub TestBody: unsafe fn(*mut RunJSOpsTest_ClassLiteral_Test),
    pub Setup: unsafe fn(*mut RunJSOpsTest_ClassLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSOpsTest_ClassLiteral_Test_VTABLE: rt::Const<(rt::VTable<RunJSOpsTest_ClassLiteral_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTest_ClassLiteral_Test_vtable {
            destroy: RunJSOpsTest_ClassLiteral_Test::dtor,
            delete: |p0| unsafe {
                RunJSOpsTest_ClassLiteral_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSOpsTest_ClassLiteral_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSOpsTest_ClassLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSOpsTest_ClassLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  class C {    x() { return a; }    static y() { return b; }    get z() { return 0; }    constructor() {}  }  return new C().x() + C.y();})".as_ptr();
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(&raw mut T, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), src, 0);
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 65.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 23.0)),
            DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            &raw mut T,
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"ab".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"a".as_ptr())),
            DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut T, c"b".as_ptr())),
        );
    }
}

pub static RunJSOpsTest_ClassLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSOpsTest_ClassLiteral_Test_test_info_() {
    *RunJSOpsTest_ClassLiteral_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ddc5);
        string::ctor_0(t_1.p(), c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClassLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_ddc5::release({
                *t_4.p() = __Cr_make_unique_34d0_712_234d0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTest_ClassLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}
