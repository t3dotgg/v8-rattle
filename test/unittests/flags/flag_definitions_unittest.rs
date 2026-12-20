// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/flags/flag-definitions-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4b0b_e4b0b, __Cr_unique_ptr_cf6b_bcf6b, __Cr_unique_ptr_e021_fe021, __Cr_unique_ptr_e397_7e397,
    __Cr_unique_ptr_ebdc_1ebdc, make_unique_T_712, unique_ptr_0475, unique_ptr_0507, unique_ptr_055d, unique_ptr_15f0,
    unique_ptr_17b7, unique_ptr_2128, unique_ptr_4123, unique_ptr_4a12, unique_ptr_54d6, unique_ptr_70dd,
    unique_ptr_72a1, unique_ptr_72f9, unique_ptr_8038, unique_ptr_856e, unique_ptr_DeathTest, unique_ptr_ac8b,
    unique_ptr_ad4f, unique_ptr_b5c8, unique_ptr_becc, unique_ptr_ce70, unique_ptr_ce89, unique_ptr_d2cc,
    unique_ptr_dabc, unique_ptr_e389, unique_ptr_e45d, unique_ptr_e4e4, unique_ptr_f7ba,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_T_424_b3773,
};
use crate::src::common::globals::kDefaultMaxWasmCodeSpaceSizeMb;
use crate::src::flags::flags::{
    FindFlagByName, FindFlagByPointer, FindImplicationFlagByName, FlagList, FlagList_HelpOptions, FlagValue, Flags,
    v8_flags,
};
use crate::src::flags::flags_impl::{Flag, FlagHelpers};
use crate::src::flags::save_flags::SaveFlags;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::tuple::make_tuple_e701;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_FlagValue_i32_ref_i32, CmpEQImpl_f64_FlagValue_f64_ref, CmpEQImpl_i32_FlagValue_i32_ref,
    CmpEQImpl_mutrtcvoid_02e0, CmpEQImpl_mutrtcvoid_Flag_ptr, CmpEQImpl_u32_FlagValue_u32_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::TestWithParam_FlagAndName;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_FlagDefinitionsTest;
use crate::third_party::fuzztest::src::fuzztest::domain_core::AsciiString;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImpl_string_InRangeImpl_i8;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_string_string, GetRegistration, Registration_NoFixture_fn_61b4,
    Registration_NoFixture_fn_fcce,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::Values_FlagAndName_81f8;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_ValueArray_b7f49,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTest),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_vtable {
            destroy: FlagDefinitionsTest::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: FlagDefinitionsTest::SetUp,
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagDefinitionsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { FlagList::EnforceFlagImplications(); }
}

pub unsafe fn TestDefault() {
    rt::check!((*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"v8_flags.testing_bool_flag");
    let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(13, (*v8_flags.p()).testing_int_flag);
    rt::check!(_cmp, V8_Fatal, c"13 == v8_flags.testing_int_flag");
    let _cmp = CmpEQImpl_f64_FlagValue_f64_ref(2.5, (*v8_flags.p()).testing_float_flag);
    rt::check!(_cmp, V8_Fatal, c"2.5 == v8_flags.testing_float_flag");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp((*v8_flags.p()).testing_string_flag.to_i8_ptr(), c"Hello, world!".as_ptr()),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(v8_flags.testing_string_flag, \"Hello, world!\")");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Default_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Default_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Default_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Default_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Default_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Default_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Default_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Default_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Default_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Default_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Default_Test_vtable {
            destroy: FlagDefinitionsTest_Default_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Default_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Default_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Default_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Default_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { TestDefault(); }
}

pub static FlagDefinitionsTest_Default_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Default_Test_test_info_() {
    *FlagDefinitionsTest_Default_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17b7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Default".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_17b7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Default_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Default_Test,
                >::internal_new_19d58(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Default_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags1_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags1_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags1_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags1_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags1_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags1_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags1_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags1_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags1_Test_vtable {
            destroy: FlagDefinitionsTest_Flags1_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { FlagList::PrintHelp(); }
}

pub static FlagDefinitionsTest_Flags1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags1_Test_test_info_() {
    *FlagDefinitionsTest_Flags1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8038);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_8038::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags1_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags1_Test,
                >::internal_new_2594d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags2_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags2_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags2_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags2_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags2_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags2_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags2_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags2_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags2_Test_vtable {
            destroy: FlagDefinitionsTest_Flags2_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut argc: i32 = 8;
        let mut argv: [*const i8; 8] = [
            c"Test2".as_ptr(),
            c"-notesting-bool-flag".as_ptr(),
            c"--notesting-maybe-bool-flag".as_ptr(),
            c"notaflag".as_ptr(),
            c"--testing_int_flag=77".as_ptr(),
            c"-testing_float_flag=.25".as_ptr(),
            c"--testing_string_flag".as_ptr(),
            c"no way!".as_ptr(),
        ];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                false,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), false)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(8, argc);
        rt::check!(_cmp, V8_Fatal, c"8 == argc");
        rt::check!(!(*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"!v8_flags.testing_bool_flag");
        rt::check!(
            (*v8_flags.p()).testing_maybe_bool_flag.value().base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        rt::check!(
            !*__Cr_optional_15d95::<bool>::__Cr_value_35947(&mut (*v8_flags.p()).testing_maybe_bool_flag.value()),
            V8_Fatal,
            c"!v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(77, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"77 == v8_flags.testing_int_flag");
        let _cmp = CmpEQImpl_f64_FlagValue_f64_ref(0.25, (*v8_flags.p()).testing_float_flag);
        rt::check!(_cmp, V8_Fatal, c".25 == v8_flags.testing_float_flag");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp((*v8_flags.p()).testing_string_flag.to_i8_ptr(), c"no way!".as_ptr()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(v8_flags.testing_string_flag, \"no way!\")");
    }
}

pub static FlagDefinitionsTest_Flags2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags2_Test_test_info_() {
    *FlagDefinitionsTest_Flags2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_54d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_54d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags2_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags2_Test,
                >::internal_new_3b933(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags2b_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags2b_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags2b_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags2b_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags2b_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags2b_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags2b_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags2b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags2b_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags2b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags2b_Test_vtable {
            destroy: FlagDefinitionsTest_Flags2b_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags2b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags2b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags2b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags2b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_: *const i8 = c" -notesting-bool-flag notaflag   --testing_int_flag=77 -notesting-maybe-bool-flag   -testing_float_flag=.25  --testing_string_flag   no_way!  ".as_ptr();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FlagList::SetFlagsFromString(str_, rt::strlen(str_)));
        rt::check!(_cmp, V8_Fatal, c"0 == FlagList::SetFlagsFromString(str, strlen(str))");
        rt::check!(!(*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"!v8_flags.testing_bool_flag");
        rt::check!(
            (*v8_flags.p()).testing_maybe_bool_flag.value().base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        rt::check!(
            !*__Cr_optional_15d95::<bool>::__Cr_value_35947(&mut (*v8_flags.p()).testing_maybe_bool_flag.value()),
            V8_Fatal,
            c"!v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(77, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"77 == v8_flags.testing_int_flag");
        let _cmp = CmpEQImpl_f64_FlagValue_f64_ref(0.25, (*v8_flags.p()).testing_float_flag);
        rt::check!(_cmp, V8_Fatal, c".25 == v8_flags.testing_float_flag");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp((*v8_flags.p()).testing_string_flag.to_i8_ptr(), c"no_way!".as_ptr()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(v8_flags.testing_string_flag, \"no_way!\")");
    }
}

pub static FlagDefinitionsTest_Flags2b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags2b_Test_test_info_() {
    *FlagDefinitionsTest_Flags2b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e397_7e397);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                77,
            ),
            __Cr_unique_ptr_e397_7e397::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags2b_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags2b_Test,
                >::internal_new_033e4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags2b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags3_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags3_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags3_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags3_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags3_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags3_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags3_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags3_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags3_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags3_Test_vtable {
            destroy: FlagDefinitionsTest_Flags3_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags3_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags3_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut argc: i32 = 9;
        let mut argv: [*const i8; 9] = [
            c"Test3".as_ptr(),
            c"--testing_bool_flag".as_ptr(),
            c"--testing-maybe-bool-flag".as_ptr(),
            c"notaflag".as_ptr(),
            c"--testing_int_flag".as_ptr(),
            c"-666".as_ptr(),
            c"--testing_float_flag".as_ptr(),
            c"-12E10".as_ptr(),
            c"-testing-string-flag=foo-bar".as_ptr(),
        ];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, argc);
        rt::check!(_cmp, V8_Fatal, c"2 == argc");
        rt::check!((*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"v8_flags.testing_bool_flag");
        rt::check!(
            (*v8_flags.p()).testing_maybe_bool_flag.value().base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        rt::check!(
            *__Cr_optional_15d95::<bool>::__Cr_value_35947(&mut (*v8_flags.p()).testing_maybe_bool_flag.value()),
            V8_Fatal,
            c"v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(-666, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"-666 == v8_flags.testing_int_flag");
        let _cmp = CmpEQImpl_f64_FlagValue_f64_ref(-12E10, (*v8_flags.p()).testing_float_flag);
        rt::check!(_cmp, V8_Fatal, c"-12E10 == v8_flags.testing_float_flag");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp((*v8_flags.p()).testing_string_flag.to_i8_ptr(), c"foo-bar".as_ptr()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(v8_flags.testing_string_flag, \"foo-bar\")");
    }
}

pub static FlagDefinitionsTest_Flags3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags3_Test_test_info_() {
    *FlagDefinitionsTest_Flags3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_4a12::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags3_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags3_Test,
                >::internal_new_7a424(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags3b_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags3b_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags3b_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags3b_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags3b_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags3b_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags3b_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags3b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags3b_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags3b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags3b_Test_vtable {
            destroy: FlagDefinitionsTest_Flags3b_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags3b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags3b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags3b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags3b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_: *const i8 = c"--testing_bool_flag --testing-maybe-bool-flag notaflag --testing_int_flag -666 --testing_float_flag -12E10 -testing-string-flag=foo-bar".as_ptr();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FlagList::SetFlagsFromString(str_, rt::strlen(str_)));
        rt::check!(_cmp, V8_Fatal, c"0 == FlagList::SetFlagsFromString(str, strlen(str))");
        rt::check!((*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"v8_flags.testing_bool_flag");
        rt::check!(
            (*v8_flags.p()).testing_maybe_bool_flag.value().base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        rt::check!(
            *__Cr_optional_15d95::<bool>::__Cr_value_35947(&mut (*v8_flags.p()).testing_maybe_bool_flag.value()),
            V8_Fatal,
            c"v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(-666, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"-666 == v8_flags.testing_int_flag");
        let _cmp = CmpEQImpl_f64_FlagValue_f64_ref(-12E10, (*v8_flags.p()).testing_float_flag);
        rt::check!(_cmp, V8_Fatal, c"-12E10 == v8_flags.testing_float_flag");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp((*v8_flags.p()).testing_string_flag.to_i8_ptr(), c"foo-bar".as_ptr()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(v8_flags.testing_string_flag, \"foo-bar\")");
    }
}

pub static FlagDefinitionsTest_Flags3b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags3b_Test_test_info_() {
    *FlagDefinitionsTest_Flags3b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e389);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags3b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_e389::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags3b_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags3b_Test,
                >::internal_new_5bbcc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags3b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags4_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags4_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags4_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags4_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags4_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags4_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags4_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags4_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags4_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags4_Test_vtable {
            destroy: FlagDefinitionsTest_Flags4_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags4_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags4_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut argc: i32 = 3;
        let mut argv: [*const i8; 3] = [c"Test4".as_ptr(), c"--testing_bool_flag".as_ptr(), c"--foo".as_ptr()];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, argc);
        rt::check!(_cmp, V8_Fatal, c"2 == argc");
        rt::check!(
            !(*v8_flags.p()).testing_maybe_bool_flag.value().base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"!v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
    }
}

pub static FlagDefinitionsTest_Flags4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags4_Test_test_info_() {
    *FlagDefinitionsTest_Flags4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_72a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_72a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags4_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags4_Test,
                >::internal_new_22b24(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags4b_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags4b_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags4b_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags4b_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags4b_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags4b_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags4b_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags4b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags4b_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags4b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags4b_Test_vtable {
            destroy: FlagDefinitionsTest_Flags4b_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags4b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags4b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags4b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags4b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_: *const i8 = c"--testing_bool_flag --foo".as_ptr();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, FlagList::SetFlagsFromString(str_, rt::strlen(str_)));
        rt::check!(_cmp, V8_Fatal, c"2 == FlagList::SetFlagsFromString(str, strlen(str))");
        rt::check!(
            !(*v8_flags.p()).testing_maybe_bool_flag.value().base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"!v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
    }
}

pub static FlagDefinitionsTest_Flags4b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags4b_Test_test_info_() {
    *FlagDefinitionsTest_Flags4b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0475);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags4b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                138,
            ),
            unique_ptr_0475::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags4b_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags4b_Test,
                >::internal_new_3c579(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags4b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags5_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags5_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags5_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags5_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags5_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags5_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags5_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags5_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags5_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags5_Test_vtable {
            destroy: FlagDefinitionsTest_Flags5_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags5_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags5_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut argc: i32 = 2;
        let mut argv: [*const i8; 2] = [c"Test5".as_ptr(), c"--testing_int_flag=\"foobar\"".as_ptr()];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, argc);
        rt::check!(_cmp, V8_Fatal, c"2 == argc");
    }
}

pub static FlagDefinitionsTest_Flags5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags5_Test_test_info_() {
    *FlagDefinitionsTest_Flags5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0507);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_0507::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags5_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags5_Test,
                >::internal_new_9969d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags5b_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags5b_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags5b_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags5b_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags5b_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags5b_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags5b_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags5b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags5b_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags5b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags5b_Test_vtable {
            destroy: FlagDefinitionsTest_Flags5b_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags5b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags5b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags5b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags5b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_: *const i8 = c"                     --testing_int_flag=\"foobar\"".as_ptr();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FlagList::SetFlagsFromString(str_, rt::strlen(str_)));
        rt::check!(_cmp, V8_Fatal, c"1 == FlagList::SetFlagsFromString(str, strlen(str))");
    }
}

pub static FlagDefinitionsTest_Flags5b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags5b_Test_test_info_() {
    *FlagDefinitionsTest_Flags5b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2128);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags5b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                152,
            ),
            unique_ptr_2128::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags5b_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags5b_Test,
                >::internal_new_189ed(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags5b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags6_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags6_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags6_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags6_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags6_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags6_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags6_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags6_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags6_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags6_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags6_Test_vtable {
            destroy: FlagDefinitionsTest_Flags6_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags6_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags6_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut argc: i32 = 4;
        let mut argv: [*const i8; 4] =
            [c"Test5".as_ptr(), c"--testing-int-flag".as_ptr(), c"0".as_ptr(), c"--testing_float_flag".as_ptr()];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, argc);
        rt::check!(_cmp, V8_Fatal, c"2 == argc");
    }
}

pub static FlagDefinitionsTest_Flags6_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags6_Test_test_info_() {
    *FlagDefinitionsTest_Flags6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e4e4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_e4e4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags6_Test>>(TestFactoryImpl::<
                    FlagDefinitionsTest_Flags6_Test,
                >::internal_new_a987e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags6b_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_Flags6b_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_Flags6b_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_Flags6b_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_Flags6b_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_Flags6b_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_Flags6b_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_Flags6b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_Flags6b_Test_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTest_Flags6b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTest_Flags6b_Test_vtable {
            destroy: FlagDefinitionsTest_Flags6b_Test::dtor,
            delete: |p0| unsafe {
                FlagDefinitionsTest_Flags6b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagDefinitionsTest_Flags6b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagDefinitionsTest_Flags6b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_Flags6b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_: *const i8 = c"       --testing-int-flag 0      --testing_float_flag    ".as_ptr();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, FlagList::SetFlagsFromString(str_, rt::strlen(str_)));
        rt::check!(_cmp, V8_Fatal, c"3 == FlagList::SetFlagsFromString(str, strlen(str))");
    }
}

pub static FlagDefinitionsTest_Flags6b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_Flags6b_Test_test_info_() {
    *FlagDefinitionsTest_Flags6b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e45d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Flags6b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                166,
            ),
            unique_ptr_e45d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_Flags6b_Test>>(
                    TestFactoryImpl::<FlagDefinitionsTest_Flags6b_Test>::internal_new_433162ff3a7ddc57(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_Flags6b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_AssignReadOnlyStringFlag_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_AssignReadOnlyStringFlag_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_AssignReadOnlyStringFlag_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_AssignReadOnlyStringFlag_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_AssignReadOnlyStringFlag_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_AssignReadOnlyStringFlag_Test),
    pub Setup:
        unsafe fn(*mut FlagDefinitionsTest_AssignReadOnlyStringFlag_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_vtable {
        destroy: FlagDefinitionsTest_AssignReadOnlyStringFlag_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_AssignReadOnlyStringFlag_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_AssignReadOnlyStringFlag_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_AssignReadOnlyStringFlag_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_: *const i8 = c"--print-opt-code-filter=MEH".as_ptr();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FlagList::SetFlagsFromString(str_, rt::strlen(str_)));
        rt::check!(_cmp, V8_Fatal, c"0 == FlagList::SetFlagsFromString(str, strlen(str))");
    }
}

pub static FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_test_info_() {
    *FlagDefinitionsTest_AssignReadOnlyStringFlag_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_70dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssignReadOnlyStringFlag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                171,
            ),
            unique_ptr_70dd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_AssignReadOnlyStringFlag_Test>>(
                    TestFactoryImpl::<FlagDefinitionsTest_AssignReadOnlyStringFlag_Test>::internal_new_a5254(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_AssignReadOnlyStringFlag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test),
    pub Setup: unsafe fn(
        *mut FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_vtable {
        destroy: FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut argc: i32 = 2;
        let mut argv: [*const i8; 2] = [c"Test".as_ptr(), c"--cpu-profiler-sampling-interval=-100".as_ptr()];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(1000, (*v8_flags.p()).cpu_profiler_sampling_interval.value());
        rt::check!(_cmp, V8_Fatal, c"1000u == v8_flags.cpu_profiler_sampling_interval.value()");
    }
}

pub static FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_test_info_() {
    *FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_72f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectNegativeUnsignedFlagAndKeepDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    176,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                176,
            ),
            unique_ptr_72f9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test>,
                >(TestFactoryImpl::<
                    FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test,
                >::internal_new_c9582());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_RejectNegativeUnsignedFlagAndKeepDefault_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagsRemoveIncomplete_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagsRemoveIncomplete_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_FlagsRemoveIncomplete_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_FlagsRemoveIncomplete_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_FlagsRemoveIncomplete_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_FlagsRemoveIncomplete_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_FlagsRemoveIncomplete_Test),
    pub Setup:
        unsafe fn(*mut FlagDefinitionsTest_FlagsRemoveIncomplete_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_FlagsRemoveIncomplete_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_FlagsRemoveIncomplete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_FlagsRemoveIncomplete_Test_vtable {
        destroy: FlagDefinitionsTest_FlagsRemoveIncomplete_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_FlagsRemoveIncomplete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_FlagsRemoveIncomplete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_FlagsRemoveIncomplete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_FlagsRemoveIncomplete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that processed command line arguments are removed, even
        // if the list of arguments ends unexpectedly.
        let mut argc: i32 = 3;
        let mut argv: [*const i8; 3] =
            [rt::EMPTY.as_ptr(), c"--testing-bool-flag".as_ptr(), c"--expose-gc-as".as_ptr()];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)");
        rt::check!(!argv[1].is_null(), V8_Fatal, c"argv[1]");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, argc);
        rt::check!(_cmp, V8_Fatal, c"2 == argc");
    }
}

pub static FlagDefinitionsTest_FlagsRemoveIncomplete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_FlagsRemoveIncomplete_Test_test_info_() {
    *FlagDefinitionsTest_FlagsRemoveIncomplete_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4b0b_e4b0b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlagsRemoveIncomplete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                184,
            ),
            __Cr_unique_ptr_4b0b_e4b0b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_FlagsRemoveIncomplete_Test>>(
                    TestFactoryImpl::<FlagDefinitionsTest_FlagsRemoveIncomplete_Test>::internal_new_49100(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_FlagsRemoveIncomplete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagsJitlessImplications_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagsJitlessImplications_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_FlagsJitlessImplications_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_FlagsJitlessImplications_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_FlagsJitlessImplications_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_FlagsJitlessImplications_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_FlagsJitlessImplications_Test),
    pub Setup:
        unsafe fn(*mut FlagDefinitionsTest_FlagsJitlessImplications_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_FlagsJitlessImplications_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_FlagsJitlessImplications_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_FlagsJitlessImplications_Test_vtable {
        destroy: FlagDefinitionsTest_FlagsJitlessImplications_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_FlagsJitlessImplications_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_FlagsJitlessImplications_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_FlagsJitlessImplications_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_FlagsJitlessImplications_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).jitless.to_bool() {
            // Double-check implications work as expected. Our implication system is
            // fairly primitive and can break easily depending on the implication
            // definition order in flag-definitions.h.
            rt::check!(!(*v8_flags.p()).turbofan.to_bool(), V8_Fatal, c"!v8_flags.turbofan");
            rt::check!(!(*v8_flags.p()).maglev.to_bool(), V8_Fatal, c"!v8_flags.maglev");
            rt::check!(!(*v8_flags.p()).sparkplug.to_bool(), V8_Fatal, c"!v8_flags.sparkplug");
            rt::check!(!(*v8_flags.p()).wasm_lazy_compilation.to_bool(), V8_Fatal, c"!v8_flags.wasm_lazy_compilation");
        }
    }
}

pub static FlagDefinitionsTest_FlagsJitlessImplications_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_FlagsJitlessImplications_Test_test_info_() {
    *FlagDefinitionsTest_FlagsJitlessImplications_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e021_fe021);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlagsJitlessImplications".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    195,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                195,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                195,
            ),
            __Cr_unique_ptr_e021_fe021::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_FlagsJitlessImplications_Test>>(
                    TestFactoryImpl::<FlagDefinitionsTest_FlagsJitlessImplications_Test>::internal_new_ab3fa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_FlagsJitlessImplications_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test),
    pub Setup: unsafe fn(
        *mut FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_vtable {
        destroy: FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).disable_optimizing_compilers.to_bool() {
            // Double-check implications work as expected. Our implication system is
            // fairly primitive and can break easily depending on the implication
            // definition order in flag-definitions.h.
            rt::check!(!(*v8_flags.p()).turbofan.to_bool(), V8_Fatal, c"!v8_flags.turbofan");
            rt::check!(!(*v8_flags.p()).turboshaft.to_bool(), V8_Fatal, c"!v8_flags.turboshaft");
            rt::check!(!(*v8_flags.p()).maglev.to_bool(), V8_Fatal, c"!v8_flags.maglev");
            rt::check!(!(*v8_flags.p()).wasm_tier_up.to_bool(), V8_Fatal, c"!v8_flags.wasm_tier_up");
            rt::check!(!(*v8_flags.p()).wasm_dynamic_tiering.to_bool(), V8_Fatal, c"!v8_flags.wasm_dynamic_tiering");
        }
    }
}

pub static FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_test_info_() {
    *FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_becc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlagsDisableOptimizingCompilersImplications".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                209,
            ),
            unique_ptr_becc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test>,
                >(TestFactoryImpl::<
                    FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test,
                >::internal_new_7c186());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_FlagsDisableOptimizingCompilersImplications_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FreezeFlags_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FreezeFlags_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_FreezeFlags_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_FreezeFlags_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_FreezeFlags_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_FreezeFlags_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_FreezeFlags_Test),
    pub Setup: unsafe fn(*mut FlagDefinitionsTest_FreezeFlags_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_FreezeFlags_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_FreezeFlags_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_FreezeFlags_Test_vtable {
        destroy: FlagDefinitionsTest_FreezeFlags_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_FreezeFlags_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_FreezeFlags_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_FreezeFlags_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FlagDefinitionsTest_FreezeFlags_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // Before freezing, we can arbitrarily change values.
        // Initial (default) value.
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(13, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"13 == v8_flags.testing_int_flag");
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).testing_int_flag, 27);
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(27, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"27 == v8_flags.testing_int_flag");
        // Get a direct pointer to the flag storage.
        let direct_testing_int_ptr = &raw mut (*v8_flags.p()).testing_int_flag as *mut i32;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(27, *direct_testing_int_ptr);
        rt::check!(_cmp, V8_Fatal, c"27 == *direct_testing_int_ptr");
        *direct_testing_int_ptr = 42;
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(42, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"42 == v8_flags.testing_int_flag");
        // Now freeze flags. Accesses via the API and via the direct pointer should
        // both crash.
        FlagList::FreezeFlags();
        // Accessing via the API fails with a CHECK.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"v8_flags.testing_int_flag.Set(41)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"Check failed: !IsFrozen\\(\\)".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        243,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).testing_int_flag, 41);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        243,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(
                        c"v8_flags.testing_int_flag.Overwrite(41)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_5.p(), c"Check failed: !IsFrozen\\(\\)".as_ptr());
                            t_5.live()
                        },
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        245,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).testing_int_flag, 41);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        245,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
            break;
        }
        // Writing to the memory directly results in a segfault.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_9, Matcher_string_ref);
                    !DeathTest::Create(
                        c"*direct_testing_int_ptr = 41".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_9.p(), rt::EMPTY.as_ptr());
                            t_9.live()
                        },
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        247,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_3 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_3 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                *direct_testing_int_ptr = 41;
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        247,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
            break;
        }
        // We can still read the old value.
        let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(42, (*v8_flags.p()).testing_int_flag);
        rt::check!(_cmp, V8_Fatal, c"42 == v8_flags.testing_int_flag");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, *direct_testing_int_ptr);
        rt::check!(_cmp, V8_Fatal, c"42 == *direct_testing_int_ptr");
    }
}

pub static FlagDefinitionsTest_FreezeFlags_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_FreezeFlags_Test_test_info_() {
    *FlagDefinitionsTest_FreezeFlags_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad4f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreezeFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                224,
            ),
            unique_ptr_ad4f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_FreezeFlags_Test>>(TestFactoryImpl::<
                        FlagDefinitionsTest_FreezeFlags_Test,
                    >::internal_new_0709b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_FreezeFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagAndName {
    pub value: *mut FlagValue<bool>,
    pub name: *const i8,
    pub test_name: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTest {
    pub base: TestWithParam_FlagAndName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTest_vtable {
    pub destroy: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub delete: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub SetUp: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub TearDown: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub TestBody: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub Setup: unsafe fn(*mut ExperimentalFlagImplicationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExperimentalFlagImplicationTest_VTABLE: rt::Const<(
    rt::VTable<ExperimentalFlagImplicationTest_vtable>,
    rt::VTable<WithParamInterface_vtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExperimentalFlagImplicationTest_vtable {
            destroy: ExperimentalFlagImplicationTest::dtor,
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ExperimentalFlagImplicationTest, base.base_WithParamInterface_FlagAndName)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<FlagAndName> {
            destroy: |p0| unsafe {
                ExperimentalFlagImplicationTest::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(ExperimentalFlagImplicationTest, base.base_WithParamInterface_FlagAndName))
                        as *mut ExperimentalFlagImplicationTest,
                )
            },
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(ExperimentalFlagImplicationTest, base.base_WithParamInterface_FlagAndName))
                        as *mut ExperimentalFlagImplicationTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(ExperimentalFlagImplicationTest, base.base_WithParamInterface_FlagAndName))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl ExperimentalFlagImplicationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithParam_FlagAndName::ctor(this as *mut TestWithParam_FlagAndName);
        (*this).base.base_Test.vptr = &raw const ExperimentalFlagImplicationTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_FlagAndName.vptr =
            &raw const ExperimentalFlagImplicationTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithParam_FlagAndName::dtor(this as *mut TestWithParam_FlagAndName); }
}

/// Check that no experimental feature is enabled; this is executed for different
/// {FlagAndName} combinations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test {
    pub base: ExperimentalFlagImplicationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_vtable {
    pub destroy: unsafe fn(*mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test),
    pub delete: unsafe fn(*mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test),
    pub SetUp: unsafe fn(*mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test),
    pub TearDown: unsafe fn(*mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test),
    pub TestBody: unsafe fn(*mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test),
    pub Setup: unsafe fn(
        *mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_VTABLE: rt::Const<(
    rt::VTable<ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_vtable {
            destroy: ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test::dtor,
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test,
            base.base.base_WithParamInterface_FlagAndName
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<FlagAndName> {
            destroy: |p0| unsafe {
                ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test,
                    base.base.base_WithParamInterface_FlagAndName
                ))
                    as *mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test)
            },
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test,
                    base.base.base_WithParamInterface_FlagAndName
                ))
                    as *mut ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test,
                    base.base.base_WithParamInterface_FlagAndName
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        // Check that no experimental feature is enabled; this is executed for different
        // {FlagAndName} combinations.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<ExperimentalFlagImplicationTest, FlagAndName>::AddTestPattern_TestMetaFactoryBase_FlagAndName_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_ExperimentalFlagImplicationTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"ExperimentalFlagImplicationTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 264);
                t_2.live()
            }), c"ExperimentalFlagImplicationTest".as_ptr(), c"TestExperimentalNotEnabled".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, FlagAndName>>()) as *mut TestMetaFactory<Self, FlagAndName>, TestMetaFactory::<Self, FlagAndName>::internal_new_99d9c()) as *mut TestMetaFactoryBase<FlagAndName>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 264);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExperimentalFlagImplicationTest::ctor(this as *mut ExperimentalFlagImplicationTest);
        *(this as *mut *const rt::Table) =
            &raw const ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_WithParamInterface_FlagAndName.vptr =
            &raw const ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_VTABLE.0.1.slots
                as *const rt::Table;
        // Check that no experimental feature is enabled; this is executed for different
        // {FlagAndName} combinations.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        FlagList::EnforceFlagImplications();
        // --experimental should normally be disabled by default. Note that unittests
        // do not normally get executed in variants for experimental features.
        // However, there may be exceptions and also the tests may run locally with
        // experimental flags explicitly set. In such cases, i.e., if experimental was
        // already enabled, this test must take it into account.
        let already_in_experimental = (*v8_flags.p()).experimental.to_bool();
        let FlagAndName { value: flag_value, name: flag_name, .. } =
            *WithParamInterface::<FlagAndName>::testing_GetParam_97cbe();
        let _cmp = CmpEQImpl_bool_bool(flag_value.is_null(), flag_name.is_null());
        rt::check!(_cmp, V8_Fatal, c"flag_value == nullptr == flag_name == nullptr");
        if !flag_name.is_null() {
            let mut argc: i32 = 2;
            let mut argv: [*const i8; 2] = [rt::EMPTY.as_ptr(), flag_name];
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                FlagList::SetFlagsFromCommandLine(
                    &raw mut argc,
                    &raw mut argv as *mut *mut i8,
                    false,
                    FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"0 == FlagList::SetFlagsFromCommandLine( &argc, const_cast<char**>(argv), false)"
            );
            rt::check!((*flag_value).to_bool(), V8_Fatal, c"*flag_value");
        }
        // Always enforce implications before checking if --experimental is set.
        FlagList::EnforceFlagImplications();
        // If experimental was already enabled, we don't expect this to have changed.
        if already_in_experimental {
            if !(*v8_flags.p()).experimental.to_bool() {
                rt::fatal!(V8_Fatal, c"--experimental was enabled and then disabled");
            }
            return;
        }
        if (*v8_flags.p()).experimental.to_bool() {
            if flag_value.is_null() {
                rt::fatal!(V8_Fatal, c"--experimental is enabled by default");
            } else {
                V8_Fatal(c"--experimental is implied by %s".as_ptr(), rt::va!(flag_name));
            }
        }
    }
}

pub static ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_gtest_registering_dummy_() {
    *ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test_gtest_registering_dummy_.p() =
        ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test::AddToRegistry();
}

impl ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ExperimentalFlagImplicationTest::dtor(this as *mut ExperimentalFlagImplicationTest);
    }
}

/// Check that --test-only-unsafe is not enabled by default or implied by any of
/// the tested {FlagAndName} combinations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test {
    pub base: ExperimentalFlagImplicationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_vtable {
    pub destroy: unsafe fn(*mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test),
    pub delete: unsafe fn(*mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test),
    pub SetUp: unsafe fn(*mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test),
    pub TearDown: unsafe fn(*mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test),
    pub TestBody: unsafe fn(*mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test),
    pub Setup: unsafe fn(
        *mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_VTABLE: rt::Const<(
    rt::VTable<ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_vtable {
            destroy: ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test::dtor,
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test,
            base.base.base_WithParamInterface_FlagAndName
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<FlagAndName> {
            destroy: |p0| unsafe {
                ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test,
                    base.base.base_WithParamInterface_FlagAndName
                ))
                    as *mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test)
            },
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test,
                    base.base.base_WithParamInterface_FlagAndName
                ))
                    as *mut ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test,
                    base.base.base_WithParamInterface_FlagAndName
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        // Check that --test-only-unsafe is not enabled by default or implied by any of
        // the tested {FlagAndName} combinations.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<ExperimentalFlagImplicationTest, FlagAndName>::AddTestPattern_TestMetaFactoryBase_FlagAndName_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_ExperimentalFlagImplicationTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"ExperimentalFlagImplicationTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 308);
                t_2.live()
            }), c"ExperimentalFlagImplicationTest".as_ptr(), c"TestUnsafeNotEnabled".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, FlagAndName>>()) as *mut TestMetaFactory<Self, FlagAndName>, TestMetaFactory::<Self, FlagAndName>::internal_new_4bc12()) as *mut TestMetaFactoryBase<FlagAndName>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 308);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExperimentalFlagImplicationTest::ctor(this as *mut ExperimentalFlagImplicationTest);
        *(this as *mut *const rt::Table) =
            &raw const ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_FlagAndName.vptr =
            &raw const ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_VTABLE.0.1.slots as *const rt::Table;
        // Check that --test-only-unsafe is not enabled by default or implied by any of
        // the tested {FlagAndName} combinations.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        FlagList::EnforceFlagImplications();
        // In case unittests are executed with an unsafe flag (e.g. on PKU bots with
        // --force-memory-protection-keys), this test must take it into account.
        let already_in_unsafe = (*v8_flags.p()).test_only_unsafe.to_bool();
        let FlagAndName { value: flag_value, name: flag_name, .. } =
            *WithParamInterface::<FlagAndName>::testing_GetParam_97cbe();
        let _cmp = CmpEQImpl_bool_bool(flag_value.is_null(), flag_name.is_null());
        rt::check!(_cmp, V8_Fatal, c"flag_value == nullptr == flag_name == nullptr");
        if !flag_name.is_null() {
            let mut argc: i32 = 2;
            let mut argv: [*const i8; 2] = [rt::EMPTY.as_ptr(), flag_name];
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                FlagList::SetFlagsFromCommandLine(
                    &raw mut argc,
                    &raw mut argv as *mut *mut i8,
                    false,
                    FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"0 == FlagList::SetFlagsFromCommandLine( &argc, const_cast<char**>(argv), false)"
            );
            rt::check!((*flag_value).to_bool(), V8_Fatal, c"*flag_value");
            FlagList::EnforceFlagImplications();
        }
        if already_in_unsafe {
            if !(*v8_flags.p()).test_only_unsafe.to_bool() {
                rt::fatal!(V8_Fatal, c"--test-only-unsafe was enabled and then disabled");
            }
            return;
        }
        if (*v8_flags.p()).test_only_unsafe.to_bool() {
            if flag_value.is_null() {
                rt::fatal!(V8_Fatal, c"--test-only-unsafe is enabled by default");
            } else {
                V8_Fatal(c"--test-only-unsafe is implied by %s".as_ptr(), rt::va!(flag_name));
            }
        }
    }
}

pub static ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_gtest_registering_dummy_() {
    *ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test_gtest_registering_dummy_.p() =
        ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test::AddToRegistry();
}

impl ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ExperimentalFlagImplicationTest::dtor(this as *mut ExperimentalFlagImplicationTest);
    }
}

pub unsafe fn FlagNameToTestName(ret: *mut basic_string<i8>, info: TestParamInfo<FlagAndName>) {
    <basic_string<i8>>::ctor_0(ret, info.param.test_name, rt::zeroed!(allocator<i8>));
}

/// MVSC does not like an "#if" inside of a macro, hence define this list outside
/// of INSTANTIATE_TEST_SUITE_P.
pub unsafe fn GetFlagImplicationTestVariants() -> internal_ValueArray_b7f49<FlagAndName> {
    // V8_ENABLE_WEBASSEMBLY
    Values_FlagAndName_81f8(
        FlagAndName {
            value: std::ptr::null_mut::<FlagValue<bool>>(),
            name: std::ptr::null::<i8>(),
            test_name: c"Default".as_ptr(),
        },
        FlagAndName {
            value: &raw mut (*v8_flags.p()).future,
            name: c"--future".as_ptr(),
            test_name: c"Future".as_ptr(),
        },
        FlagAndName {
            value: &raw mut (*v8_flags.p()).wasm_staging,
            name: c"--wasm-staging".as_ptr(),
            test_name: c"WasmStaging".as_ptr(),
        },
        FlagAndName {
            value: &raw mut (*v8_flags.p()).harmony,
            name: c"--harmony".as_ptr(),
            test_name: c"Harmony".as_ptr(),
        },
    )
}

pub unsafe fn gtest_ExperimentalFlagImplicationExperimentalFlagImplicationTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<FlagAndName>,
) {
    if AlwaysFalse() {
        make_tuple_e701(&mut GetFlagImplicationTestVariants(), Some(FlagNameToTestName));
    }
    FlagNameToTestName(ret, *info);
}

pub unsafe fn gtest_ExperimentalFlagImplicationExperimentalFlagImplicationTest_EvalGenerator_(
    ret: *mut ParamGenerator<FlagAndName>,
) {
    <internal_ValueArray_b7f49<FlagAndName>>::to_ParamGenerator_FlagAndName_FlagAndName(
        ret,
        &GetFlagImplicationTestVariants(),
    );
}

pub static gtest_ExperimentalFlagImplicationExperimentalFlagImplicationTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_ExperimentalFlagImplicationExperimentalFlagImplicationTest_dummy_() {
    *gtest_ExperimentalFlagImplicationExperimentalFlagImplicationTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<ExperimentalFlagImplicationTest, FlagAndName>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_ExperimentalFlagImplicationTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"ExperimentalFlagImplicationTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        362,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(
                    t_4.p(),
                    c"ExperimentalFlagImplication".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_ExperimentalFlagImplicationExperimentalFlagImplicationTest_EvalGenerator_),
            Some(gtest_ExperimentalFlagImplicationExperimentalFlagImplicationTest_EvalGenerateName_),
            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
            362,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTest_ResolvesContradictions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTest_ResolvesContradictions_Test_vtable {
    pub destroy: unsafe fn(*mut FlagContradictionsTest_ResolvesContradictions_Test),
    pub delete: unsafe fn(*mut FlagContradictionsTest_ResolvesContradictions_Test),
    pub SetUp: unsafe fn(*mut FlagContradictionsTest_ResolvesContradictions_Test),
    pub TearDown: unsafe fn(*mut FlagContradictionsTest_ResolvesContradictions_Test),
    pub TestBody: unsafe fn(*mut FlagContradictionsTest_ResolvesContradictions_Test),
    pub Setup:
        unsafe fn(*mut FlagContradictionsTest_ResolvesContradictions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagContradictionsTest_ResolvesContradictions_Test_VTABLE: rt::Const<(
    rt::VTable<FlagContradictionsTest_ResolvesContradictions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagContradictionsTest_ResolvesContradictions_Test_vtable {
        destroy: FlagContradictionsTest_ResolvesContradictions_Test::dtor,
        delete: |p0| unsafe {
            FlagContradictionsTest_ResolvesContradictions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagContradictionsTest_ResolvesContradictions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagContradictionsTest_ResolvesContradictions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FlagContradictionsTest_ResolvesContradictions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut argc: i32 = 4;
        let mut argv: [*const i8; 4] =
            [c"Test".as_ptr(), c"--fuzzing".as_ptr(), c"--stress-maglev".as_ptr(), c"--jitless".as_ptr()];
        FlagList::SetFlagsFromCommandLine(
            &raw mut argc,
            &raw mut argv as *mut *mut i8,
            false,
            FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
        );
        rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
        rt::check!((*v8_flags.p()).jitless.to_bool(), V8_Fatal, c"v8_flags.jitless");
        rt::check!((*v8_flags.p()).stress_maglev.to_bool(), V8_Fatal, c"v8_flags.stress_maglev");
        FlagList::ResolveContradictionsWhenFuzzing();
        FlagList::EnforceFlagImplications();
        rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
        rt::check!(!(*v8_flags.p()).jitless.to_bool(), V8_Fatal, c"!v8_flags.jitless");
        rt::check!((*v8_flags.p()).stress_maglev.to_bool(), V8_Fatal, c"v8_flags.stress_maglev");
    }
}

pub static FlagContradictionsTest_ResolvesContradictions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagContradictionsTest_ResolvesContradictions_Test_test_info_() {
    *FlagContradictionsTest_ResolvesContradictions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d2cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagContradictionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResolvesContradictions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                364,
            ),
            unique_ptr_d2cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagContradictionsTest_ResolvesContradictions_Test>>(
                    TestFactoryImpl::<FlagContradictionsTest_ResolvesContradictions_Test>::internal_new_5c596(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagContradictionsTest_ResolvesContradictions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTest_ResolvesNegContradictions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTest_ResolvesNegContradictions_Test_vtable {
    pub destroy: unsafe fn(*mut FlagContradictionsTest_ResolvesNegContradictions_Test),
    pub delete: unsafe fn(*mut FlagContradictionsTest_ResolvesNegContradictions_Test),
    pub SetUp: unsafe fn(*mut FlagContradictionsTest_ResolvesNegContradictions_Test),
    pub TearDown: unsafe fn(*mut FlagContradictionsTest_ResolvesNegContradictions_Test),
    pub TestBody: unsafe fn(*mut FlagContradictionsTest_ResolvesNegContradictions_Test),
    pub Setup: unsafe fn(
        *mut FlagContradictionsTest_ResolvesNegContradictions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagContradictionsTest_ResolvesNegContradictions_Test_VTABLE: rt::Const<(
    rt::VTable<FlagContradictionsTest_ResolvesNegContradictions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagContradictionsTest_ResolvesNegContradictions_Test_vtable {
        destroy: FlagContradictionsTest_ResolvesNegContradictions_Test::dtor,
        delete: |p0| unsafe {
            FlagContradictionsTest_ResolvesNegContradictions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagContradictionsTest_ResolvesNegContradictions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagContradictionsTest_ResolvesNegContradictions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FlagContradictionsTest_ResolvesNegContradictions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut argc: i32 = 4;
            let mut argv: [*const i8; 4] = [
                c"Test".as_ptr(),
                c"--fuzzing".as_ptr(),
                c"--no-turbofan".as_ptr(),
                c"--always-osr-from-maglev".as_ptr(),
            ];
            FlagList::SetFlagsFromCommandLine(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                false,
                FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
            );
            rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
            rt::check!(!(*v8_flags.p()).turbofan.to_bool(), V8_Fatal, c"!v8_flags.turbofan");
            rt::check!((*v8_flags.p()).always_osr_from_maglev.to_bool(), V8_Fatal, c"v8_flags.always_osr_from_maglev");
            FlagList::ResolveContradictionsWhenFuzzing();
            FlagList::EnforceFlagImplications();
            rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
            rt::check!(!(*v8_flags.p()).turbofan.to_bool(), V8_Fatal, c"!v8_flags.turbofan");
            rt::check!(
                !(*v8_flags.p()).always_osr_from_maglev.to_bool(),
                V8_Fatal,
                c"!v8_flags.always_osr_from_maglev"
            );
            let _cmp = CmpEQImpl_FlagValue_i32_ref_i32((*v8_flags.p()).osr_from_maglev, 0);
            rt::check!(_cmp, V8_Fatal, c"v8_flags.osr_from_maglev == 0");
        }
        let mut argc: i32 = 4;
        let mut argv: [*const i8; 4] =
            [c"Test".as_ptr(), c"--fuzzing".as_ptr(), c"--no-turbofan".as_ptr(), c"--osr-from-maglev=4".as_ptr()];
        FlagList::SetFlagsFromCommandLine(
            &raw mut argc,
            &raw mut argv as *mut *mut i8,
            false,
            FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, std::ptr::null::<i8>()),
        );
        rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
        rt::check!(!(*v8_flags.p()).turbofan.to_bool(), V8_Fatal, c"!v8_flags.turbofan");
        let _cmp = CmpEQImpl_FlagValue_i32_ref_i32((*v8_flags.p()).osr_from_maglev, 4);
        rt::check!(_cmp, V8_Fatal, c"v8_flags.osr_from_maglev == 4");
        FlagList::ResolveContradictionsWhenFuzzing();
        FlagList::EnforceFlagImplications();
        rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
        rt::check!(!(*v8_flags.p()).turbofan.to_bool(), V8_Fatal, c"!v8_flags.turbofan");
        let _cmp = CmpEQImpl_FlagValue_i32_ref_i32((*v8_flags.p()).osr_from_maglev, 0);
        rt::check!(_cmp, V8_Fatal, c"v8_flags.osr_from_maglev == 0");
    }
}

pub static FlagContradictionsTest_ResolvesNegContradictions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagContradictionsTest_ResolvesNegContradictions_Test_test_info_() {
    *FlagContradictionsTest_ResolvesNegContradictions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_055d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagContradictionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResolvesNegContradictions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    380,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                380,
            ),
            unique_ptr_055d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagContradictionsTest_ResolvesNegContradictions_Test>>(
                    TestFactoryImpl::<FlagContradictionsTest_ResolvesNegContradictions_Test>::internal_new_445c9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagContradictionsTest_ResolvesNegContradictions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static smallerValues: rt::Global<[*const i8; 4]> =
    rt::Global::new([rt::EMPTY.as_ptr(), c"--a".as_ptr(), c"--a-b-c".as_ptr(), c"--a_b_c".as_ptr()]);

pub static largerValues: rt::Global<[*const i8; 6]> = rt::Global::new([
    c"--a-c-b".as_ptr(),
    c"--a_c_b".as_ptr(),
    c"--a_b_d".as_ptr(),
    c"--a-b-d".as_ptr(),
    c"--a_b_c_d".as_ptr(),
    c"--a-b-c-d".as_ptr(),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTest_CompareDifferentFlags_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTest_CompareDifferentFlags_Test_vtable {
    pub destroy: unsafe fn(*mut FlagHelpersTest_CompareDifferentFlags_Test),
    pub delete: unsafe fn(*mut FlagHelpersTest_CompareDifferentFlags_Test),
    pub SetUp: unsafe fn(*mut FlagHelpersTest_CompareDifferentFlags_Test),
    pub TearDown: unsafe fn(*mut FlagHelpersTest_CompareDifferentFlags_Test),
    pub TestBody: unsafe fn(*mut FlagHelpersTest_CompareDifferentFlags_Test),
    pub Setup: unsafe fn(*mut FlagHelpersTest_CompareDifferentFlags_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagHelpersTest_CompareDifferentFlags_Test_VTABLE: rt::Const<(
    rt::VTable<FlagHelpersTest_CompareDifferentFlags_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagHelpersTest_CompareDifferentFlags_Test_vtable {
        destroy: FlagHelpersTest_CompareDifferentFlags_Test::dtor,
        delete: |p0| unsafe {
            FlagHelpersTest_CompareDifferentFlags_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagHelpersTest_CompareDifferentFlags_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagHelpersTest_CompareDifferentFlags_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagHelpersTest_CompareDifferentFlags_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for smaller in rt::values_in(smallerValues.p()) {
            let mut smaller_done = false;
            while !smaller_done {
                {
                    rt::local!(gtest_trace_419, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_419,
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            419,
                            Message::op_shl_const_i8(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<8>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"smaller\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                smaller,
                            ),
                        );
                    }
                    let _gtest_trace_419 = rt::guard(gtest_trace_419);
                    while !smaller_done {
                        for larger in rt::values_in(largerValues.p()) {
                            let mut larger_done = false;
                            while !larger_done {
                                {
                                    rt::local!(gtest_trace_420, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_420,
                                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                            420,
                                            Message::op_shl_const_i8(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<7>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        rt::literal(b"larger\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                larger,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_420 = rt::guard(gtest_trace_420);
                                    while !larger_done {
                                        let _cmp = base_CmpEQImpl_T_T_424_52daf(
                                            -1,
                                            FlagHelpers::FlagNamesCmp(smaller, larger),
                                        );
                                        rt::check!(_cmp, V8_Fatal, c"-1 == FlagHelpers::FlagNamesCmp(smaller, larger)");
                                        let _cmp =
                                            base_CmpEQImpl_T_T_424_52daf(1, FlagHelpers::FlagNamesCmp(larger, smaller));
                                        rt::check!(_cmp, V8_Fatal, c"1 == FlagHelpers::FlagNamesCmp(larger, smaller)");
                                        larger_done = true;
                                    }
                                }
                            }
                        }
                        smaller_done = true;
                    }
                }
            }
        }
    }
}

pub static FlagHelpersTest_CompareDifferentFlags_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagHelpersTest_CompareDifferentFlags_Test_test_info_() {
    *FlagHelpersTest_CompareDifferentFlags_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_856e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagHelpersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareDifferentFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                418,
            ),
            unique_ptr_856e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagHelpersTest_CompareDifferentFlags_Test>>(
                    TestFactoryImpl::<FlagHelpersTest_CompareDifferentFlags_Test>::internal_new_f8326(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagHelpersTest_CompareDifferentFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn CheckEqualFlags(f1: *const i8, f2: *const i8) {
    rt::check!(FlagHelpers::EqualNames(f1, f2), V8_Fatal, c"FlagHelpers::EqualNames(f1, f2)");
    rt::check!(FlagHelpers::EqualNames(f2, f1), V8_Fatal, c"FlagHelpers::EqualNames(f2, f1)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTest_CompareSameFlags_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTest_CompareSameFlags_Test_vtable {
    pub destroy: unsafe fn(*mut FlagHelpersTest_CompareSameFlags_Test),
    pub delete: unsafe fn(*mut FlagHelpersTest_CompareSameFlags_Test),
    pub SetUp: unsafe fn(*mut FlagHelpersTest_CompareSameFlags_Test),
    pub TearDown: unsafe fn(*mut FlagHelpersTest_CompareSameFlags_Test),
    pub TestBody: unsafe fn(*mut FlagHelpersTest_CompareSameFlags_Test),
    pub Setup: unsafe fn(*mut FlagHelpersTest_CompareSameFlags_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagHelpersTest_CompareSameFlags_Test_VTABLE: rt::Const<(
    rt::VTable<FlagHelpersTest_CompareSameFlags_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagHelpersTest_CompareSameFlags_Test_vtable {
        destroy: FlagHelpersTest_CompareSameFlags_Test::dtor,
        delete: |p0| unsafe {
            FlagHelpersTest_CompareSameFlags_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagHelpersTest_CompareSameFlags_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagHelpersTest_CompareSameFlags_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagHelpersTest_CompareSameFlags_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckEqualFlags(rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr());
        CheckEqualFlags(c"--a".as_ptr(), c"--a".as_ptr());
        CheckEqualFlags(c"--a-b-c".as_ptr(), c"--a_b_c".as_ptr());
        CheckEqualFlags(c"--a-b-c".as_ptr(), c"--a-b-c".as_ptr());
    }
}

pub static FlagHelpersTest_CompareSameFlags_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagHelpersTest_CompareSameFlags_Test_test_info_() {
    *FlagHelpersTest_CompareSameFlags_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagHelpersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareSameFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_15f0::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FlagHelpersTest_CompareSameFlags_Test>>(TestFactoryImpl::<
                        FlagHelpersTest_CompareSameFlags_Test,
                    >::internal_new_24c97(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagHelpersTest_CompareSameFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn CheckFlagInvariants(s1: *const basic_string<i8>, s2: *const basic_string<i8>) {
    let f1 = <basic_string<i8>>::__Cr_c_str_const_e0295(s1);
    let f2 = <basic_string<i8>>::__Cr_c_str_const_e0295(s2);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        FlagHelpers::FlagNamesCmp(f1, f2).wrapping_neg(),
        FlagHelpers::FlagNamesCmp(f2, f1),
    );
    rt::check!(_cmp, V8_Fatal, c"-FlagHelpers::FlagNamesCmp(f1, f2) == FlagHelpers::FlagNamesCmp(f2, f1)");
    rt::check!(FlagHelpers::EqualNames(f1, f1), V8_Fatal, c"FlagHelpers::EqualNames(f1, f1)");
    rt::check!(FlagHelpers::EqualNames(f2, f2), V8_Fatal, c"FlagHelpers::EqualNames(f2, f2)");
}

pub static fuzztest_reg___FlagHelpersFuzzTest___CheckFlagInvariants: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___FlagHelpersFuzzTest___CheckFlagInvariants() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_NoFixture_fn_fcce);
        rt::temp!(t_6, SequenceContainerOfImpl_string_InRangeImpl_i8);
        rt::temp!(t_7, SequenceContainerOfImpl_string_InRangeImpl_i8);
        rt::temp!(t_1, Registration_NoFixture_fn_61b4);
        *RegistrationToken::op_assign_e829(&mut RegistrationToken { _empty: 0 }, {
            Registration_NoFixture_fn_fcce::WithDomains_a59a(
                t_1.p(),
                {
                    GetRegistration::<
                        unsafe fn(*const basic_string<i8>, *const basic_string<i8>),
                        DefaultRegistrationBase_string_string,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"FlagHelpersFuzzTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"CheckFlagInvariants".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        448,
                        Some(CheckFlagInvariants),
                    );
                    t_2.live()
                },
                {
                    AsciiString(t_6.p());
                    t_6.live()
                },
                {
                    AsciiString(t_7.p());
                    t_7.live()
                },
            );
            t_1.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupFlagByName_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupFlagByName_Test_vtable {
    pub destroy: unsafe fn(*mut FlagInternalsTest_LookupFlagByName_Test),
    pub delete: unsafe fn(*mut FlagInternalsTest_LookupFlagByName_Test),
    pub SetUp: unsafe fn(*mut FlagInternalsTest_LookupFlagByName_Test),
    pub TearDown: unsafe fn(*mut FlagInternalsTest_LookupFlagByName_Test),
    pub TestBody: unsafe fn(*mut FlagInternalsTest_LookupFlagByName_Test),
    pub Setup: unsafe fn(*mut FlagInternalsTest_LookupFlagByName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagInternalsTest_LookupFlagByName_Test_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTest_LookupFlagByName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTest_LookupFlagByName_Test_vtable {
        destroy: FlagInternalsTest_LookupFlagByName_Test::dtor,
        delete: |p0| unsafe {
            FlagInternalsTest_LookupFlagByName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagInternalsTest_LookupFlagByName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagInternalsTest_LookupFlagByName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagInternalsTest_LookupFlagByName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp(c"trace_opt".as_ptr(), Flag::name(FindFlagByName(c"trace_opt".as_ptr()))),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"trace_opt\", FindFlagByName(\"trace_opt\")->name())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp(c"trace_opt".as_ptr(), Flag::name(FindFlagByName(c"trace-opt".as_ptr()))),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"trace_opt\", FindFlagByName(\"trace-opt\")->name())");
        let _cmp =
            CmpEQImpl_mutrtcvoid_Flag_ptr(std::ptr::null_mut::<rt::c_void>(), FindFlagByName(c"trace?opt".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"nullptr == FindFlagByName(\"trace?opt\")");
    }
}

pub static FlagInternalsTest_LookupFlagByName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagInternalsTest_LookupFlagByName_Test_test_info_() {
    *FlagInternalsTest_LookupFlagByName_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_cf6b_bcf6b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LookupFlagByName".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        451,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                    451,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                    451,
                ),
                __Cr_unique_ptr_cf6b_bcf6b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagInternalsTest_LookupFlagByName_Test>>(
                        TestFactoryImpl::<FlagInternalsTest_LookupFlagByName_Test>::internal_new_405be(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FlagInternalsTest_LookupFlagByName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupAllFlagsByName_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupAllFlagsByName_Test_vtable {
    pub destroy: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByName_Test),
    pub delete: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByName_Test),
    pub SetUp: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByName_Test),
    pub TearDown: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByName_Test),
    pub TestBody: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByName_Test),
    pub Setup: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagInternalsTest_LookupAllFlagsByName_Test_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTest_LookupAllFlagsByName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTest_LookupAllFlagsByName_Test_vtable {
        destroy: FlagInternalsTest_LookupAllFlagsByName_Test::dtor,
        delete: |p0| unsafe {
            FlagInternalsTest_LookupAllFlagsByName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagInternalsTest_LookupAllFlagsByName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagInternalsTest_LookupAllFlagsByName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagInternalsTest_LookupAllFlagsByName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = Flags();
        for flag in rt::each(range_1.begin(), range_1.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_b3773::<Flag, Flag>(flag, FindFlagByName(Flag::name(flag)));
            rt::check!(_cmp, V8_Fatal, c"&flag == FindFlagByName(flag.name())");
        }
    }
}

pub static FlagInternalsTest_LookupAllFlagsByName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagInternalsTest_LookupAllFlagsByName_Test_test_info_() {
    *FlagInternalsTest_LookupAllFlagsByName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4123);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupAllFlagsByName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                457,
            ),
            unique_ptr_4123::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagInternalsTest_LookupAllFlagsByName_Test>>(
                    TestFactoryImpl::<FlagInternalsTest_LookupAllFlagsByName_Test>::internal_new_f824d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTest_LookupAllFlagsByName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupAllFlagsByPointer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupAllFlagsByPointer_Test_vtable {
    pub destroy: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByPointer_Test),
    pub delete: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByPointer_Test),
    pub SetUp: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByPointer_Test),
    pub TearDown: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByPointer_Test),
    pub TestBody: unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByPointer_Test),
    pub Setup:
        unsafe fn(*mut FlagInternalsTest_LookupAllFlagsByPointer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagInternalsTest_LookupAllFlagsByPointer_Test_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTest_LookupAllFlagsByPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTest_LookupAllFlagsByPointer_Test_vtable {
        destroy: FlagInternalsTest_LookupAllFlagsByPointer_Test::dtor,
        delete: |p0| unsafe {
            FlagInternalsTest_LookupAllFlagsByPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagInternalsTest_LookupAllFlagsByPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagInternalsTest_LookupAllFlagsByPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FlagInternalsTest_LookupAllFlagsByPointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = Flags();
        for flag in rt::each(range_1.begin(), range_1.end()) {
            if Flag::IsReadOnly(flag) {
                continue;
            }
            let _cmp = base_CmpEQImpl_T_T_424_b3773::<Flag, Flag>(flag, FindFlagByPointer((*flag).valptr_));
            rt::check!(_cmp, V8_Fatal, c"&flag == FindFlagByPointer(flag.valptr_)");
        }
    }
}

pub static FlagInternalsTest_LookupAllFlagsByPointer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagInternalsTest_LookupAllFlagsByPointer_Test_test_info_() {
    *FlagInternalsTest_LookupAllFlagsByPointer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7ba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupAllFlagsByPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                463,
            ),
            unique_ptr_f7ba::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagInternalsTest_LookupAllFlagsByPointer_Test>>(
                    TestFactoryImpl::<FlagInternalsTest_LookupAllFlagsByPointer_Test>::internal_new_17202(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTest_LookupAllFlagsByPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupAllImplicationFlagsByName_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_LookupAllImplicationFlagsByName_Test_vtable {
    pub destroy: unsafe fn(*mut FlagInternalsTest_LookupAllImplicationFlagsByName_Test),
    pub delete: unsafe fn(*mut FlagInternalsTest_LookupAllImplicationFlagsByName_Test),
    pub SetUp: unsafe fn(*mut FlagInternalsTest_LookupAllImplicationFlagsByName_Test),
    pub TearDown: unsafe fn(*mut FlagInternalsTest_LookupAllImplicationFlagsByName_Test),
    pub TestBody: unsafe fn(*mut FlagInternalsTest_LookupAllImplicationFlagsByName_Test),
    pub Setup: unsafe fn(
        *mut FlagInternalsTest_LookupAllImplicationFlagsByName_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagInternalsTest_LookupAllImplicationFlagsByName_Test_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTest_LookupAllImplicationFlagsByName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTest_LookupAllImplicationFlagsByName_Test_vtable {
        destroy: FlagInternalsTest_LookupAllImplicationFlagsByName_Test::dtor,
        delete: |p0| unsafe {
            FlagInternalsTest_LookupAllImplicationFlagsByName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagInternalsTest_LookupAllImplicationFlagsByName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagInternalsTest_LookupAllImplicationFlagsByName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FlagInternalsTest_LookupAllImplicationFlagsByName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = Flags();
        for flag in rt::each(range_1.begin(), range_1.end()) {
            let _cmp = base_CmpEQImpl_T_T_424_b3773::<Flag, Flag>(flag, FindImplicationFlagByName(Flag::name(flag)));
            rt::check!(_cmp, V8_Fatal, c"&flag == FindImplicationFlagByName(flag.name())");
            let mut name_with_suffix = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), Flag::name(flag), rt::zeroed!(allocator<i8>));
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut name_with_suffix,
                    t_1.live(),
                    c" < 3".as_ptr(),
                );
            }
            let _name_with_suffix = rt::guard(&raw mut name_with_suffix);
            let _cmp = base_CmpEQImpl_T_T_424_b3773::<Flag, Flag>(
                flag,
                FindImplicationFlagByName(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const name_with_suffix)),
            );
            rt::check!(_cmp, V8_Fatal, c"&flag == FindImplicationFlagByName(name_with_suffix.c_str())");
        }
    }
}

pub static FlagInternalsTest_LookupAllImplicationFlagsByName_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagInternalsTest_LookupAllImplicationFlagsByName_Test_test_info_() {
    *FlagInternalsTest_LookupAllImplicationFlagsByName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ebdc_1ebdc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupAllImplicationFlagsByName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    470,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                470,
            ),
            __Cr_unique_ptr_ebdc_1ebdc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagInternalsTest_LookupAllImplicationFlagsByName_Test>>(
                    TestFactoryImpl::<FlagInternalsTest_LookupAllImplicationFlagsByName_Test>::internal_new_1735e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTest_LookupAllImplicationFlagsByName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_ImplicationOrderShouldNotMatter_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_vtable {
    pub destroy: unsafe fn(*mut FlagInternalsTest_ImplicationOrderShouldNotMatter_Test),
    pub delete: unsafe fn(*mut FlagInternalsTest_ImplicationOrderShouldNotMatter_Test),
    pub SetUp: unsafe fn(*mut FlagInternalsTest_ImplicationOrderShouldNotMatter_Test),
    pub TearDown: unsafe fn(*mut FlagInternalsTest_ImplicationOrderShouldNotMatter_Test),
    pub TestBody: unsafe fn(*mut FlagInternalsTest_ImplicationOrderShouldNotMatter_Test),
    pub Setup: unsafe fn(
        *mut FlagInternalsTest_ImplicationOrderShouldNotMatter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_vtable {
        destroy: FlagInternalsTest_ImplicationOrderShouldNotMatter_Test::dtor,
        delete: |p0| unsafe {
            FlagInternalsTest_ImplicationOrderShouldNotMatter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagInternalsTest_ImplicationOrderShouldNotMatter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagInternalsTest_ImplicationOrderShouldNotMatter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).testing_bool_flag_C, true);
        FlagList::EnforceFlagImplications();
        rt::check!((*v8_flags.p()).testing_bool_flag_C.to_bool(), V8_Fatal, c"v8_flags.testing_bool_flag_C");
        rt::check!(!(*v8_flags.p()).testing_bool_flag_B.to_bool(), V8_Fatal, c"!v8_flags.testing_bool_flag_B");
        rt::check!(!(*v8_flags.p()).testing_bool_flag_A.to_bool(), V8_Fatal, c"!v8_flags.testing_bool_flag_A");
    }
}

pub static FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_test_info_() {
    *FlagInternalsTest_ImplicationOrderShouldNotMatter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImplicationOrderShouldNotMatter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    478,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                478,
            ),
            unique_ptr_ce89::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagInternalsTest_ImplicationOrderShouldNotMatter_Test>>(
                    TestFactoryImpl::<FlagInternalsTest_ImplicationOrderShouldNotMatter_Test>::internal_new_2e94a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTest_ImplicationOrderShouldNotMatter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagValueSetChecksContradictions_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_FlagValueSetChecksContradictions_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_FlagValueSetChecksContradictions_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_FlagValueSetChecksContradictions_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_FlagValueSetChecksContradictions_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_FlagValueSetChecksContradictions_Test),
    pub Setup: unsafe fn(
        *mut FlagDefinitionsTest_FlagValueSetChecksContradictions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_vtable {
        destroy: FlagDefinitionsTest_FlagValueSetChecksContradictions_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_FlagValueSetChecksContradictions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_FlagValueSetChecksContradictions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_FlagValueSetChecksContradictions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        FlagValue::<*const i8>::Set_i8_ptr(&raw mut (*v8_flags.p()).flag_processing_mode, c"abort-on-error".as_ptr());
        {
            rt::local!(inner_save, SaveFlags);
            SaveFlags::ctor(inner_save);
            let _inner_save = rt::guard(inner_save);
            FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).testing_bool_flag, true);
            // Setting the same boolean value again is allowed.
            FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).testing_bool_flag, true);
            // Setting a contradictory boolean value fails.
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_1, Matcher_string_ref);
                        !DeathTest::Create(
                            c"v8_flags.testing_bool_flag.Set(false)".as_ptr(),
                            {
                                MakeDeathTestMatcher(
                                    t_1.p(),
                                    c"Command-line provided flag --testing-bool-flag specified as both true and false"
                                        .as_ptr(),
                                );
                                t_1.live()
                            },
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            498,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).testing_bool_flag, false);
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            498,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                    return;
                }
                break;
            }
            // Overwriting bypasses contradiction checks.
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).testing_bool_flag, false);
            rt::check!(!(*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"!v8_flags.testing_bool_flag");
        }
        // {SaveFlags} and {FlagScope} restore flag metadata, so setting the flag to
        // different values across sequential scopes succeeds.
        {
            rt::local!(scope, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope, &raw mut (*v8_flags.p()).testing_bool_flag, false);
            let _scope = rt::guard(scope);
            rt::check!(!(*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"!v8_flags.testing_bool_flag");
        }
        {
            rt::local!(scope, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope, &raw mut (*v8_flags.p()).testing_bool_flag, true);
            let _scope_2 = rt::guard(scope);
            rt::check!((*v8_flags.p()).testing_bool_flag.to_bool(), V8_Fatal, c"v8_flags.testing_bool_flag");
        }
    }
}

pub static FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_test_info_() {
    *FlagDefinitionsTest_FlagValueSetChecksContradictions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dabc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlagValueSetChecksContradictions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    486,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                486,
            ),
            unique_ptr_dabc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FlagDefinitionsTest_FlagValueSetChecksContradictions_Test>,
                >(TestFactoryImpl::<
                    FlagDefinitionsTest_FlagValueSetChecksContradictions_Test,
                >::internal_new_6d0e1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_FlagValueSetChecksContradictions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test),
    pub Setup: unsafe fn(
        *mut FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_vtable {
        destroy: FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).test_only_unsafe.to_bool() {
            // Unittests were invoked with an explicit unsafe flag (e.g. PKU bots with
            // --force-memory-protection-keys).
            return;
        }
        {
            rt::local!(save_flags, SaveFlags);
            SaveFlags::ctor(save_flags);
            let _save_flags = rt::guard(save_flags);
            FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_trigger_failure, true);
            FlagList::EnforceFlagImplications();
            rt::check!((*v8_flags.p()).expose_trigger_failure.to_bool(), V8_Fatal, c"v8_flags.expose_trigger_failure");
            rt::check!((*v8_flags.p()).test_only_unsafe.to_bool(), V8_Fatal, c"v8_flags.test_only_unsafe");
        }
        {
            rt::local!(save_flags, SaveFlags);
            SaveFlags::ctor(save_flags);
            let _save_flags_2 = rt::guard(save_flags);
            FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_bounds_checks, false);
            FlagList::EnforceFlagImplications();
            rt::check!(!(*v8_flags.p()).wasm_bounds_checks.to_bool(), V8_Fatal, c"!v8_flags.wasm_bounds_checks");
            rt::check!((*v8_flags.p()).test_only_unsafe.to_bool(), V8_Fatal, c"v8_flags.test_only_unsafe");
        }
        {
            rt::local!(save_flags, SaveFlags);
            SaveFlags::ctor(save_flags);
            let _save_flags_3 = rt::guard(save_flags);
            FlagValue::<*const i8>::Set_i8_ptr(&raw mut (*v8_flags.p()).gc_fake_mmap, c"/tmp/foo".as_ptr());
            FlagList::EnforceFlagImplications();
            let _cmp =
                base_CmpEQImpl_T_T_424_52daf(0, strcmp((*v8_flags.p()).gc_fake_mmap.to_i8_ptr(), c"/tmp/foo".as_ptr()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(v8_flags.gc_fake_mmap, \"/tmp/foo\")");
            rt::check!((*v8_flags.p()).test_only_unsafe.to_bool(), V8_Fatal, c"v8_flags.test_only_unsafe");
        }
        {
            // Test conditional DISALLOW_UNSAFE_FLAG_IF: a non-default valid stack size
            // should not imply --test-only-unsafe, but an invalid one should.
            rt::local!(save_flags, SaveFlags);
            SaveFlags::ctor(save_flags);
            let _save_flags_4 = rt::guard(save_flags);
            FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).stack_size, 100);
            FlagList::EnforceFlagImplications();
            let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(100, (*v8_flags.p()).stack_size);
            rt::check!(_cmp, V8_Fatal, c"100 == v8_flags.stack_size");
            rt::check!(!(*v8_flags.p()).test_only_unsafe.to_bool(), V8_Fatal, c"!v8_flags.test_only_unsafe");
        }
        {
            rt::local!(save_flags, SaveFlags);
            SaveFlags::ctor(save_flags);
            let _save_flags_5 = rt::guard(save_flags);
            FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).stack_size, 40);
            FlagList::EnforceFlagImplications();
            let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(40, (*v8_flags.p()).stack_size);
            rt::check!(_cmp, V8_Fatal, c"40 == v8_flags.stack_size");
            rt::check!((*v8_flags.p()).test_only_unsafe.to_bool(), V8_Fatal, c"v8_flags.test_only_unsafe");
        }
    }
}

pub static FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_test_info_() {
    *FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5c8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnsafeFlagImpliesTestOnlyUnsafe".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    515,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                515,
            ),
            unique_ptr_b5c8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test>>(
                    TestFactoryImpl::<FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test>::internal_new_8658c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_UnsafeFlagImpliesTestOnlyUnsafe_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test),
    pub Setup: unsafe fn(
        *mut FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_vtable {
        destroy: FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Setting --disallow-unsafe-flags alone should not imply --fuzzing.
            rt::local!(save_flags, SaveFlags);
            SaveFlags::ctor(save_flags);
            let _save_flags = rt::guard(save_flags);
            FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).disallow_unsafe_flags, true);
            FlagList::EnforceFlagImplications();
            rt::check!((*v8_flags.p()).disallow_unsafe_flags.to_bool(), V8_Fatal, c"v8_flags.disallow_unsafe_flags");
            rt::check!(!(*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"!v8_flags.fuzzing");
        }
        {
            // Setting --fuzzing should imply --disallow-unsafe-flags and reset unsafe
            // flags to their defaults without aborting.
            rt::local!(save_flags, SaveFlags);
            SaveFlags::ctor(save_flags);
            let _save_flags_2 = rt::guard(save_flags);
            let str_: *const i8 = c"--fuzzing --mock-arraybuffer-allocator --gc-fake-mmap=/tmp/x --csa-trap-on-node=stub,1 --wasm-max-code-space-size-mb=2000 --expose-trigger-failure --stack-size=40".as_ptr();
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FlagList::SetFlagsFromString(str_, rt::strlen(str_)));
            rt::check!(_cmp, V8_Fatal, c"0 == FlagList::SetFlagsFromString(str, strlen(str))");
            FlagList::ResolveContradictionsWhenFuzzing();
            FlagList::EnforceFlagImplications();
            rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
            rt::check!((*v8_flags.p()).disallow_unsafe_flags.to_bool(), V8_Fatal, c"v8_flags.disallow_unsafe_flags");
            rt::check!(
                !(*v8_flags.p()).mock_arraybuffer_allocator.to_bool(),
                V8_Fatal,
                c"!v8_flags.mock_arraybuffer_allocator"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(c"/tmp/__v8_gc__".as_ptr(), (*v8_flags.p()).gc_fake_mmap.to_i8_ptr()),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"/tmp/__v8_gc__\", v8_flags.gc_fake_mmap)");
            let _cmp = CmpEQImpl_mutrtcvoid_02e0(std::ptr::null_mut::<rt::c_void>(), (*v8_flags.p()).csa_trap_on_node);
            rt::check!(_cmp, V8_Fatal, c"nullptr == v8_flags.csa_trap_on_node");
            let _cmp = CmpEQImpl_u32_FlagValue_u32_ref(
                kDefaultMaxWasmCodeSpaceSizeMb,
                (*v8_flags.p()).wasm_max_code_space_size_mb,
            );
            rt::check!(_cmp, V8_Fatal, c"kDefaultMaxWasmCodeSpaceSizeMb == v8_flags.wasm_max_code_space_size_mb");
            rt::check!(
                !(*v8_flags.p()).expose_trigger_failure.to_bool(),
                V8_Fatal,
                c"!v8_flags.expose_trigger_failure"
            );
            let _cmp = CmpEQImpl_i32_FlagValue_i32_ref(984, (*v8_flags.p()).stack_size);
            rt::check!(_cmp, V8_Fatal, c"984 == v8_flags.stack_size");
            rt::check!(!(*v8_flags.p()).test_only_unsafe.to_bool(), V8_Fatal, c"!v8_flags.test_only_unsafe");
        }
    }
}

pub static FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_test_info_() {
    *FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac8b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzingImpliesDisallowUnsafeFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    562,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                562,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                562,
            ),
            unique_ptr_ac8b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test>,
                >(TestFactoryImpl::<
                    FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test,
                >::internal_new_a32d3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_FuzzingImpliesDisallowUnsafeFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test {
    pub base: FlagDefinitionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_vtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test),
    pub SetUp: unsafe fn(*mut FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test),
    pub TearDown: unsafe fn(*mut FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test),
    pub TestBody: unsafe fn(*mut FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test),
    pub Setup: unsafe fn(
        *mut FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_vtable {
        destroy: FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test::dtor,
        delete: |p0| unsafe {
            FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FlagDefinitionsTest::SetUp(p0 as *mut FlagDefinitionsTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FlagDefinitionsTest::ctor(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).correctness_fuzzer_suppressions, true);
        FlagList::EnforceFlagImplications();
        rt::check!(
            (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool(),
            V8_Fatal,
            c"v8_flags.correctness_fuzzer_suppressions"
        );
        rt::check!((*v8_flags.p()).developer_only_features.to_bool(), V8_Fatal, c"v8_flags.developer_only_features");
    }
}

pub static FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_test_info_() {
    *FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce70);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CorrectnessFuzzerSuppressionsIsDeveloperOnly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    609,
                );
                t_2.live()
            },
            GetTypeId_FlagDefinitionsTest(),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                609,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                609,
            ),
            unique_ptr_ce70::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test>,
                >(TestFactoryImpl::<
                    FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test,
                >::internal_new_0ed5e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTest_CorrectnessFuzzerSuppressionsIsDeveloperOnly_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FlagDefinitionsTest::dtor(this as *mut FlagDefinitionsTest); }
}
