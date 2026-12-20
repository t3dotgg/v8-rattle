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
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrFlagContradictionsTestResolvesContradictionsTest,
    UniquePtrFlagContradictionsTestResolvesNegContradictionsTest,
    UniquePtrFlagDefinitionsTestAssignReadOnlyStringFlagTest,
    UniquePtrFlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest,
    UniquePtrFlagDefinitionsTestDefaultTest, UniquePtrFlagDefinitionsTestFlagValueSetChecksContradictionsTest,
    UniquePtrFlagDefinitionsTestFlags1Test, UniquePtrFlagDefinitionsTestFlags2Test,
    UniquePtrFlagDefinitionsTestFlags2bTest, UniquePtrFlagDefinitionsTestFlags3Test,
    UniquePtrFlagDefinitionsTestFlags3bTest, UniquePtrFlagDefinitionsTestFlags4Test,
    UniquePtrFlagDefinitionsTestFlags4bTest, UniquePtrFlagDefinitionsTestFlags5Test,
    UniquePtrFlagDefinitionsTestFlags5bTest, UniquePtrFlagDefinitionsTestFlags6Test,
    UniquePtrFlagDefinitionsTestFlags6bTest,
    UniquePtrFlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest,
    UniquePtrFlagDefinitionsTestFlagsJitlessImplicationsTest, UniquePtrFlagDefinitionsTestFlagsRemoveIncompleteTest,
    UniquePtrFlagDefinitionsTestFreezeFlagsTest, UniquePtrFlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest,
    UniquePtrFlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest,
    UniquePtrFlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest, UniquePtrFlagHelpersTestCompareDifferentFlagsTest,
    UniquePtrFlagHelpersTestCompareSameFlagsTest, UniquePtrFlagInternalsTestImplicationOrderShouldNotMatterTest,
    UniquePtrFlagInternalsTestLookupAllFlagsByNameTest, UniquePtrFlagInternalsTestLookupAllFlagsByPointerTest,
    UniquePtrFlagInternalsTestLookupAllImplicationFlagsByNameTest, UniquePtrFlagInternalsTestLookupFlagByNameTest,
    allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::{add_move_str, basic_string};
use crate::src::base::logging::{
    check, check_2, check_3, check_eq, check_eq_2, check_eq_4, cmp_eq_impl_ptr, fatal, v8_fatal,
};
use crate::src::common::globals::DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB;
use crate::src::flags::flags::{
    ExitBehavior, FlagList, FlagValue, HelpOptions, V8_FLAGS, find_flag_by_name, find_flag_by_pointer,
    find_implication_flag_by_name, flags,
};
use crate::src::flags::flags_impl::{Flag, FlagHelpers};
use crate::src::flags::save_flags::SaveFlags;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::tuple::make_tuple_flag_and_name;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_f64_flag_value, cmp_eq_impl_flag, cmp_eq_impl_i32_flag_value, cmp_eq_impl_i32_i32, cmp_eq_impl_str,
    cmp_eq_impl_u32_flag_value,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_flag_definitions_test;
use crate::third_party::fuzztest::src::fuzztest::domain_core::ascii_string;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplI8InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseI8Allocator, RegistrationStringDefaultRegistrationBaseNoFixtureString,
    RegistrationStringRegistrationWithDomainsBaseNoFixture, get_registration,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, TestWithParam, UnitTest,
    WithParamInterface, WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_4;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, ValueArray_3,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest {
    pub base: Test,
}

impl FlagDefinitionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FLAG_DEFINITIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) { FlagList::enforce_flag_implications(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestVtable {
            destroy: FlagDefinitionsTest::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: FlagDefinitionsTest::set_up,
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn test_default() {
    check_3!((*V8_FLAGS.p()).testing_bool_flag, c"v8_flags.testing_bool_flag");
    let _cmp = cmp_eq_impl_i32_flag_value(13, (*V8_FLAGS.p()).testing_int_flag);
    rt::check!(_cmp, v8_fatal, c"13 == v8_flags.testing_int_flag");
    let _cmp = cmp_eq_impl_f64_flag_value(2.5, (*V8_FLAGS.p()).testing_float_flag);
    rt::check!(_cmp, v8_fatal, c"2.5 == v8_flags.testing_float_flag");
    check_eq!(
        0,
        strcmp((*V8_FLAGS.p()).testing_string_flag.to_str(), c"Hello, world!".as_ptr()),
        c"0 == strcmp(v8_flags.testing_string_flag, \"Hello, world!\")"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestDefaultTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestDefaultTest {
    pub unsafe fn test_body(this: *mut Self) { test_default(); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestDefaultTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Default".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrFlagDefinitionsTestDefaultTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestDefaultTest>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestDefaultTest>::new_flag_definitions_test_default_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestDefaultTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_DEFAULT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestDefaultTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestDefaultTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestDefaultTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestDefaultTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestDefaultTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestDefaultTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestDefaultTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_DEFAULT_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestDefaultTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestDefaultTestVtable {
            destroy: FlagDefinitionsTestDefaultTest::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestDefaultTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestDefaultTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags1Test {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags1Test {
    pub unsafe fn test_body(this: *mut Self) { FlagList::print_help(); }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags1_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrFlagDefinitionsTestFlags1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags1Test>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags1Test>::new_flag_definitions_test_flags1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags1TestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags1Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags1Test),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags1Test),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags1Test),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags1Test),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS1_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags1TestVtable {
            destroy: FlagDefinitionsTestFlags1Test::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags2Test {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags2Test {
    pub unsafe fn test_body(this: *mut Self) {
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
        check_eq!(
            0,
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                false,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
            ),
            c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), false)"
        );
        check_eq!(8, argc, c"8 == argc");
        check!(!(*V8_FLAGS.p()).testing_bool_flag.to_bool(), c"!v8_flags.testing_bool_flag");
        check!(
            (*V8_FLAGS.p()).testing_maybe_bool_flag.value().base.base.base.base.base.has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            !*optional::<bool>::value_mut_3(&mut (*V8_FLAGS.p()).testing_maybe_bool_flag.value()),
            c"!v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(77, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"77 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64_flag_value(0.25, (*V8_FLAGS.p()).testing_float_flag);
        rt::check!(_cmp, v8_fatal, c".25 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp((*V8_FLAGS.p()).testing_string_flag.to_str(), c"no way!".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"no way!\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags2_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrFlagDefinitionsTestFlags2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags2Test>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags2Test>::new_flag_definitions_test_flags2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags2TestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags2Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags2Test),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags2Test),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags2Test),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags2Test),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS2_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags2TestVtable {
            destroy: FlagDefinitionsTestFlags2Test::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags2bTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags2bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_: *const i8 = c" -notesting-bool-flag notaflag   --testing_int_flag=77 -notesting-maybe-bool-flag   -testing_float_flag=.25  --testing_string_flag   no_way!  ".as_ptr();
        check_eq!(
            0,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
        check!(!(*V8_FLAGS.p()).testing_bool_flag.to_bool(), c"!v8_flags.testing_bool_flag");
        check!(
            (*V8_FLAGS.p()).testing_maybe_bool_flag.value().base.base.base.base.base.has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            !*optional::<bool>::value_mut_3(&mut (*V8_FLAGS.p()).testing_maybe_bool_flag.value()),
            c"!v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(77, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"77 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64_flag_value(0.25, (*V8_FLAGS.p()).testing_float_flag);
        rt::check!(_cmp, v8_fatal, c".25 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp((*V8_FLAGS.p()).testing_string_flag.to_str(), c"no_way!".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"no_way!\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS2B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags2b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS2B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags2bTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrFlagDefinitionsTestFlags2bTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags2bTest>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags2bTest>::new_flag_definitions_test_flags2b_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags2bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS2B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags2bTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags2bTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags2bTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags2bTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags2bTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags2bTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags2bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS2B_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags2bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags2bTestVtable {
            destroy: FlagDefinitionsTestFlags2bTest::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags2bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags2bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags3Test {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags3Test {
    pub unsafe fn test_body(this: *mut Self) {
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
        check_eq!(
            0,
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
            ),
            c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
        check_3!((*V8_FLAGS.p()).testing_bool_flag, c"v8_flags.testing_bool_flag");
        check!(
            (*V8_FLAGS.p()).testing_maybe_bool_flag.value().base.base.base.base.base.has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            *optional::<bool>::value_mut_3(&mut (*V8_FLAGS.p()).testing_maybe_bool_flag.value()),
            c"v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(-666, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"-666 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64_flag_value(-12E10, (*V8_FLAGS.p()).testing_float_flag);
        rt::check!(_cmp, v8_fatal, c"-12E10 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp((*V8_FLAGS.p()).testing_string_flag.to_str(), c"foo-bar".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"foo-bar\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags3_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrFlagDefinitionsTestFlags3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags3Test>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags3Test>::new_flag_definitions_test_flags3_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags3TestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags3Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags3Test),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags3Test),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags3Test),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags3Test),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS3_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags3TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags3TestVtable {
            destroy: FlagDefinitionsTestFlags3Test::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags3Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags3Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags3bTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags3bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_: *const i8 = c"--testing_bool_flag --testing-maybe-bool-flag notaflag --testing_int_flag -666 --testing_float_flag -12E10 -testing-string-flag=foo-bar".as_ptr();
        check_eq!(
            0,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
        check_3!((*V8_FLAGS.p()).testing_bool_flag, c"v8_flags.testing_bool_flag");
        check!(
            (*V8_FLAGS.p()).testing_maybe_bool_flag.value().base.base.base.base.base.has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            *optional::<bool>::value_mut_3(&mut (*V8_FLAGS.p()).testing_maybe_bool_flag.value()),
            c"v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(-666, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"-666 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64_flag_value(-12E10, (*V8_FLAGS.p()).testing_float_flag);
        rt::check!(_cmp, v8_fatal, c"-12E10 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp((*V8_FLAGS.p()).testing_string_flag.to_str(), c"foo-bar".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"foo-bar\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS3B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags3b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS3B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags3bTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags3b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrFlagDefinitionsTestFlags3bTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags3bTest>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags3bTest>::new_flag_definitions_test_flags3b_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags3bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS3B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags3bTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags3bTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags3bTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags3bTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags3bTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags3bTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags3bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS3B_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags3bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags3bTestVtable {
            destroy: FlagDefinitionsTestFlags3bTest::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags3bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags3bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags4Test {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags4Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut argc: i32 = 3;
        let mut argv: [*const i8; 3] = [c"Test4".as_ptr(), c"--testing_bool_flag".as_ptr(), c"--foo".as_ptr()];
        check_eq!(
            0,
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
            ),
            c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
        check!(
            !(*V8_FLAGS.p()).testing_maybe_bool_flag.value().base.base.base.base.base.has_value(),
            c"!v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags4_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrFlagDefinitionsTestFlags4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags4Test>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags4Test>::new_flag_definitions_test_flags4_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags4TestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags4Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags4Test),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags4Test),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags4Test),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags4Test),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS4_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags4TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags4TestVtable {
            destroy: FlagDefinitionsTestFlags4Test::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags4Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags4Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags4bTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags4bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_: *const i8 = c"--testing_bool_flag --foo".as_ptr();
        check_eq!(
            2,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"2 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
        check!(
            !(*V8_FLAGS.p()).testing_maybe_bool_flag.value().base.base.base.base.base.has_value(),
            c"!v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS4B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags4b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS4B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags4bTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags4b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                138,
            ),
            UniquePtrFlagDefinitionsTestFlags4bTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags4bTest>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags4bTest>::new_flag_definitions_test_flags4b_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags4bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS4B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags4bTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags4bTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags4bTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags4bTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags4bTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags4bTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags4bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS4B_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags4bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags4bTestVtable {
            destroy: FlagDefinitionsTestFlags4bTest::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags4bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags4bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags5Test {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags5Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut argc: i32 = 2;
        let mut argv: [*const i8; 2] = [c"Test5".as_ptr(), c"--testing_int_flag=\"foobar\"".as_ptr()];
        check_eq!(
            1,
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
            ),
            c"1 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags5_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrFlagDefinitionsTestFlags5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags5Test>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags5Test>::new_flag_definitions_test_flags5_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags5TestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags5Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags5Test),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags5Test),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags5Test),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags5Test),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS5_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags5TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags5TestVtable {
            destroy: FlagDefinitionsTestFlags5Test::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags5Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags5Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags5bTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags5bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_: *const i8 = c"                     --testing_int_flag=\"foobar\"".as_ptr();
        check_eq!(
            1,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"1 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS5B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags5b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS5B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags5bTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags5b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrFlagDefinitionsTestFlags5bTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags5bTest>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags5bTest>::new_flag_definitions_test_flags5b_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags5bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS5B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags5bTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags5bTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags5bTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags5bTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags5bTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags5bTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags5bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS5B_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags5bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags5bTestVtable {
            destroy: FlagDefinitionsTestFlags5bTest::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags5bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags5bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags6Test {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags6Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut argc: i32 = 4;
        let mut argv: [*const i8; 4] =
            [c"Test5".as_ptr(), c"--testing-int-flag".as_ptr(), c"0".as_ptr(), c"--testing_float_flag".as_ptr()];
        check_eq!(
            3,
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
            ),
            c"3 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS6_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags6_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrFlagDefinitionsTestFlags6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags6Test>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags6Test>::new_flag_definitions_test_flags6_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS6_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags6TestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags6Test),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags6Test),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags6Test),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags6Test),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags6Test),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS6_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags6TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags6TestVtable {
            destroy: FlagDefinitionsTestFlags6Test::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags6Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags6Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags6bTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlags6bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_: *const i8 = c"       --testing-int-flag 0      --testing_float_flag    ".as_ptr();
        check_eq!(
            3,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"3 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS6B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags6b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS6B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlags6bTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Flags6b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                166,
            ),
            UniquePtrFlagDefinitionsTestFlags6bTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlags6bTest>>(
                    TestFactoryImplVtable::<FlagDefinitionsTestFlags6bTest>::new_flag_definitions_test_flags6b_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlags6bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr = &raw const FLAG_DEFINITIONS_TEST_FLAGS6B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlags6bTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlags6bTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlags6bTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlags6bTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlags6bTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlags6bTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlags6bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS6B_TEST_VTABLE: rt::Const<(rt::VTable<FlagDefinitionsTestFlags6bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagDefinitionsTestFlags6bTestVtable {
            destroy: FlagDefinitionsTestFlags6bTest::destroy,
            delete: |p0| unsafe {
                FlagDefinitionsTestFlags6bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagDefinitionsTestFlags6bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestAssignReadOnlyStringFlagTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestAssignReadOnlyStringFlagTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_: *const i8 = c"--print-opt-code-filter=MEH".as_ptr();
        check_eq!(
            0,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_ASSIGN_READ_ONLY_STRING_FLAG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_assign_read_only_string_flag_test_test_info() {
    *FLAG_DEFINITIONS_TEST_ASSIGN_READ_ONLY_STRING_FLAG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestAssignReadOnlyStringFlagTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssignReadOnlyStringFlag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                171,
            ),
            UniquePtrFlagDefinitionsTestAssignReadOnlyStringFlagTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestAssignReadOnlyStringFlagTest>>(TestFactoryImplVtable::<FlagDefinitionsTestAssignReadOnlyStringFlagTest>::new_flag_definitions_test_assign_read_only_string_flag_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestAssignReadOnlyStringFlagTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_ASSIGN_READ_ONLY_STRING_FLAG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestAssignReadOnlyStringFlagTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestAssignReadOnlyStringFlagTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestAssignReadOnlyStringFlagTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestAssignReadOnlyStringFlagTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestAssignReadOnlyStringFlagTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestAssignReadOnlyStringFlagTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestAssignReadOnlyStringFlagTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_ASSIGN_READ_ONLY_STRING_FLAG_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestAssignReadOnlyStringFlagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestAssignReadOnlyStringFlagTestVtable {
        destroy: FlagDefinitionsTestAssignReadOnlyStringFlagTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestAssignReadOnlyStringFlagTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestAssignReadOnlyStringFlagTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut argc: i32 = 2;
        let mut argv: [*const i8; 2] = [c"Test".as_ptr(), c"--cpu-profiler-sampling-interval=-100".as_ptr()];
        check_eq!(
            1,
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
            ),
            c"1 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq_2!(
            1000,
            (*V8_FLAGS.p()).cpu_profiler_sampling_interval.value(),
            c"1000u == v8_flags.cpu_profiler_sampling_interval.value()"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_REJECT_NEGATIVE_UNSIGNED_FLAG_AND_KEEP_DEFAULT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_reject_negative_unsigned_flag_and_keep_default_test_test_info() {
    *FLAG_DEFINITIONS_TEST_REJECT_NEGATIVE_UNSIGNED_FLAG_AND_KEEP_DEFAULT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RejectNegativeUnsignedFlagAndKeepDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                176,
            ),
            UniquePtrFlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest>>(TestFactoryImplVtable::<FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest>::new_flag_definitions_test_reject_negative_unsigned_flag_and_keep_default_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_REJECT_NEGATIVE_UNSIGNED_FLAG_AND_KEEP_DEFAULT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest),
    pub setup: unsafe fn(
        *mut FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_REJECT_NEGATIVE_UNSIGNED_FLAG_AND_KEEP_DEFAULT_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTestVtable {
        destroy: FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagsRemoveIncompleteTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlagsRemoveIncompleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that processed command line arguments are removed, even
        // if the list of arguments ends unexpectedly.
        let mut argc: i32 = 3;
        let mut argv: [*const i8; 3] =
            [rt::EMPTY.as_ptr(), c"--testing-bool-flag".as_ptr(), c"--expose-gc-as".as_ptr()];
        check_eq!(
            2,
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                true,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
            ),
            c"2 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_2!(argv[1], c"argv[1]");
        check_eq!(2, argc, c"2 == argc");
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_REMOVE_INCOMPLETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags_remove_incomplete_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS_REMOVE_INCOMPLETE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlagsRemoveIncompleteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FlagsRemoveIncomplete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrFlagDefinitionsTestFlagsRemoveIncompleteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlagsRemoveIncompleteTest>>(TestFactoryImplVtable::<FlagDefinitionsTestFlagsRemoveIncompleteTest>::new_flag_definitions_test_flags_remove_incomplete_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlagsRemoveIncompleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_FLAGS_REMOVE_INCOMPLETE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagsRemoveIncompleteTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlagsRemoveIncompleteTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlagsRemoveIncompleteTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlagsRemoveIncompleteTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlagsRemoveIncompleteTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlagsRemoveIncompleteTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlagsRemoveIncompleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_REMOVE_INCOMPLETE_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestFlagsRemoveIncompleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestFlagsRemoveIncompleteTestVtable {
        destroy: FlagDefinitionsTestFlagsRemoveIncompleteTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestFlagsRemoveIncompleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestFlagsRemoveIncompleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagsJitlessImplicationsTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlagsJitlessImplicationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).jitless.to_bool() {
            // Double-check implications work as expected. Our implication system is
            // fairly primitive and can break easily depending on the implication
            // definition order in flag-definitions.h.
            check!(!(*V8_FLAGS.p()).turbofan.to_bool(), c"!v8_flags.turbofan");
            check!(!(*V8_FLAGS.p()).maglev.to_bool(), c"!v8_flags.maglev");
            check!(!(*V8_FLAGS.p()).sparkplug.to_bool(), c"!v8_flags.sparkplug");
            check!(!(*V8_FLAGS.p()).wasm_lazy_compilation.to_bool(), c"!v8_flags.wasm_lazy_compilation");
        }
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_JITLESS_IMPLICATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags_jitless_implications_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS_JITLESS_IMPLICATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlagsJitlessImplicationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FlagsJitlessImplications".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                195,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                195,
            ),
            UniquePtrFlagDefinitionsTestFlagsJitlessImplicationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlagsJitlessImplicationsTest>>(TestFactoryImplVtable::<FlagDefinitionsTestFlagsJitlessImplicationsTest>::new_flag_definitions_test_flags_jitless_implications_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlagsJitlessImplicationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_FLAGS_JITLESS_IMPLICATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagsJitlessImplicationsTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlagsJitlessImplicationsTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlagsJitlessImplicationsTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlagsJitlessImplicationsTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlagsJitlessImplicationsTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlagsJitlessImplicationsTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFlagsJitlessImplicationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_JITLESS_IMPLICATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestFlagsJitlessImplicationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestFlagsJitlessImplicationsTestVtable {
        destroy: FlagDefinitionsTestFlagsJitlessImplicationsTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestFlagsJitlessImplicationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestFlagsJitlessImplicationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).disable_optimizing_compilers.to_bool() {
            // Double-check implications work as expected. Our implication system is
            // fairly primitive and can break easily depending on the implication
            // definition order in flag-definitions.h.
            check!(!(*V8_FLAGS.p()).turbofan.to_bool(), c"!v8_flags.turbofan");
            check!(!(*V8_FLAGS.p()).turboshaft.to_bool(), c"!v8_flags.turboshaft");
            check!(!(*V8_FLAGS.p()).maglev.to_bool(), c"!v8_flags.maglev");
            check!(!(*V8_FLAGS.p()).wasm_tier_up.to_bool(), c"!v8_flags.wasm_tier_up");
            check!(!(*V8_FLAGS.p()).wasm_dynamic_tiering.to_bool(), c"!v8_flags.wasm_dynamic_tiering");
        }
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_DISABLE_OPTIMIZING_COMPILERS_IMPLICATIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags_disable_optimizing_compilers_implications_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS_DISABLE_OPTIMIZING_COMPILERS_IMPLICATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FlagsDisableOptimizingCompilersImplications".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                209,
            ),
            UniquePtrFlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest>>(TestFactoryImplVtable::<FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest>::new_flag_definitions_test_flags_disable_optimizing_compilers_implications_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_FLAGS_DISABLE_OPTIMIZING_COMPILERS_IMPLICATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest),
    pub setup: unsafe fn(
        *mut FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_DISABLE_OPTIMIZING_COMPILERS_IMPLICATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTestVtable {
        destroy: FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFreezeFlagsTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFreezeFlagsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // Before freezing, we can arbitrarily change values.
        // Initial (default) value.
        let _cmp = cmp_eq_impl_i32_flag_value(13, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"13 == v8_flags.testing_int_flag");
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).testing_int_flag, 27);
        let _cmp = cmp_eq_impl_i32_flag_value(27, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"27 == v8_flags.testing_int_flag");
        // Get a direct pointer to the flag storage.
        let direct_testing_int_ptr = &raw mut (*V8_FLAGS.p()).testing_int_flag as *mut i32;
        check_eq!(27, *direct_testing_int_ptr, c"27 == *direct_testing_int_ptr");
        *direct_testing_int_ptr = 42;
        let _cmp = cmp_eq_impl_i32_flag_value(42, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"42 == v8_flags.testing_int_flag");
        // Now freeze flags. Accesses via the API and via the direct pointer should
        // both crash.
        FlagList::freeze_flags();
        // Accessing via the API fails with a CHECK.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"v8_flags.testing_int_flag.Set(41)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Check failed: !IsFrozen\\(\\)".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).testing_int_flag, 41);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        243,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"v8_flags.testing_int_flag.Overwrite(41)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Check failed: !IsFrozen\\(\\)".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).testing_int_flag, 41);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        245,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        // Writing to the memory directly results in a segfault.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"*direct_testing_int_ptr = 41".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                *direct_testing_int_ptr = 41;
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                        247,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        // We can still read the old value.
        let _cmp = cmp_eq_impl_i32_flag_value(42, (*V8_FLAGS.p()).testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"42 == v8_flags.testing_int_flag");
        check_eq!(42, *direct_testing_int_ptr, c"42 == *direct_testing_int_ptr");
    }
}

pub static FLAG_DEFINITIONS_TEST_FREEZE_FLAGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_freeze_flags_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FREEZE_FLAGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFreezeFlagsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreezeFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                224,
            ),
            UniquePtrFlagDefinitionsTestFreezeFlagsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFreezeFlagsTest>>(TestFactoryImplVtable::<FlagDefinitionsTestFreezeFlagsTest>::new_flag_definitions_test_freeze_flags_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFreezeFlagsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_FREEZE_FLAGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFreezeFlagsTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFreezeFlagsTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFreezeFlagsTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFreezeFlagsTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFreezeFlagsTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFreezeFlagsTest),
    pub setup: unsafe fn(*mut FlagDefinitionsTestFreezeFlagsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FREEZE_FLAGS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestFreezeFlagsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestFreezeFlagsTestVtable {
        destroy: FlagDefinitionsTestFreezeFlagsTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestFreezeFlagsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestFreezeFlagsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    pub base: TestWithParam<FlagAndName>,
}

impl ExperimentalFlagImplicationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<FlagAndName>::construct(this as *mut TestWithParam<FlagAndName>);
        (*this).base.base_test.vptr =
            &raw const EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithParam::<FlagAndName>::destroy(this as *mut TestWithParam<FlagAndName>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTestVtable {
    pub destroy: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub delete: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub set_up: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub tear_down: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub test_body: unsafe fn(*mut ExperimentalFlagImplicationTest),
    pub setup: unsafe fn(*mut ExperimentalFlagImplicationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ExperimentalFlagImplicationTestVtable>,
    rt::VTable<WithParamInterface<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExperimentalFlagImplicationTestVtable {
            destroy: ExperimentalFlagImplicationTest::destroy,
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<FlagAndName> {
            destroy: |p0| unsafe {
                ExperimentalFlagImplicationTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface))
                        as *mut ExperimentalFlagImplicationTest,
                )
            },
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface))
                        as *mut ExperimentalFlagImplicationTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

/// Check that no experimental feature is enabled; this is executed for different
/// {FlagAndName} combinations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest {
    pub base: ExperimentalFlagImplicationTest,
}

impl ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(save_flags = SaveFlags::construct());
        FlagList::enforce_flag_implications();
        // --experimental should normally be disabled by default. Note that unittests
        // do not normally get executed in variants for experimental features.
        // However, there may be exceptions and also the tests may run locally with
        // experimental flags explicitly set. In such cases, i.e., if experimental was
        // already enabled, this test must take it into account.
        let already_in_experimental = (*V8_FLAGS.p()).experimental.to_bool();
        let FlagAndName { value: flag_value, name: flag_name, .. } = *WithParamInterface_2::<FlagAndName>::get_param();
        check_eq_4!(flag_value.is_null(), flag_name.is_null(), c"flag_value == nullptr == flag_name == nullptr");
        if !flag_name.is_null() {
            let mut argc: i32 = 2;
            let mut argv: [*const i8; 2] = [rt::EMPTY.as_ptr(), flag_name];
            check_eq!(
                0,
                FlagList::set_flags_from_command_line(
                    &raw mut argc,
                    &raw mut argv as *mut *mut i8,
                    false,
                    HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
                ),
                c"0 == FlagList::SetFlagsFromCommandLine( &argc, const_cast<char**>(argv), false)"
            );
            rt::check!((*flag_value).to_bool(), v8_fatal, c"*flag_value");
        }
        // Always enforce implications before checking if --experimental is set.
        FlagList::enforce_flag_implications();
        // If experimental was already enabled, we don't expect this to have changed.
        if already_in_experimental {
            if !(*V8_FLAGS.p()).experimental.to_bool() {
                fatal!(c"--experimental was enabled and then disabled");
            }
            return;
        }
        if (*V8_FLAGS.p()).experimental.to_bool() {
            if flag_value.is_null() {
                fatal!(c"--experimental is enabled by default");
            } else {
                fatal!(c"--experimental is implied by %s".as_ptr(), flag_name);
            }
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest::add_to_registry();
}

impl ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExperimentalFlagImplicationTest::destroy(this as *mut ExperimentalFlagImplicationTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Check that no experimental feature is enabled; this is executed for different
        // {FlagAndName} combinations.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<ExperimentalFlagImplicationTest, FlagAndName>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_experimental_flag_implication_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"ExperimentalFlagImplicationTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            264,
                        );
                        t_2.live()
                    },
                ),
                c"ExperimentalFlagImplicationTest".as_ptr(),
                c"TestExperimentalNotEnabled".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, FlagAndName>>())
                        as *mut TestMetaFactoryVtable<Self, FlagAndName>,
                    TestMetaFactoryVtable::<Self, FlagAndName>::new(),
                ) as *mut TestMetaFactoryBase<FlagAndName>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        264,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExperimentalFlagImplicationTest::construct(this as *mut ExperimentalFlagImplicationTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE.0.1.slots
                as *const rt::Table;
        // Check that no experimental feature is enabled; this is executed for different
        // {FlagAndName} combinations.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTestTestExperimentalNotEnabledTestVtable {
    pub destroy: unsafe fn(*mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest),
    pub delete: unsafe fn(*mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest),
    pub set_up: unsafe fn(*mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest),
    pub tear_down: unsafe fn(*mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest),
    pub test_body: unsafe fn(*mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest),
    pub setup: unsafe fn(
        *mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTestVtable>,
    rt::VTable<WithParamInterface<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExperimentalFlagImplicationTestTestExperimentalNotEnabledTestVtable {
            destroy: ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest::destroy,
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<FlagAndName> {
            destroy: |p0| unsafe {
                ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest::destroy((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
                    base.base.base_with_param_interface
                ))
                    as *mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest)
            },
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest::destroy((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
                    base.base.base_with_param_interface
                ))
                    as *mut ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

/// Check that --test-only-unsafe is not enabled by default or implied by any of
/// the tested {FlagAndName} combinations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest {
    pub base: ExperimentalFlagImplicationTest,
}

impl ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(save_flags = SaveFlags::construct());
        FlagList::enforce_flag_implications();
        // In case unittests are executed with an unsafe flag (e.g. on PKU bots with
        // --force-memory-protection-keys), this test must take it into account.
        let already_in_unsafe = (*V8_FLAGS.p()).test_only_unsafe.to_bool();
        let FlagAndName { value: flag_value, name: flag_name, .. } = *WithParamInterface_2::<FlagAndName>::get_param();
        check_eq_4!(flag_value.is_null(), flag_name.is_null(), c"flag_value == nullptr == flag_name == nullptr");
        if !flag_name.is_null() {
            let mut argc: i32 = 2;
            let mut argv: [*const i8; 2] = [rt::EMPTY.as_ptr(), flag_name];
            check_eq!(
                0,
                FlagList::set_flags_from_command_line(
                    &raw mut argc,
                    &raw mut argv as *mut *mut i8,
                    false,
                    HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>())
                ),
                c"0 == FlagList::SetFlagsFromCommandLine( &argc, const_cast<char**>(argv), false)"
            );
            rt::check!((*flag_value).to_bool(), v8_fatal, c"*flag_value");
            FlagList::enforce_flag_implications();
        }
        if already_in_unsafe {
            if !(*V8_FLAGS.p()).test_only_unsafe.to_bool() {
                fatal!(c"--test-only-unsafe was enabled and then disabled");
            }
            return;
        }
        if (*V8_FLAGS.p()).test_only_unsafe.to_bool() {
            if flag_value.is_null() {
                fatal!(c"--test-only-unsafe is enabled by default");
            } else {
                fatal!(c"--test-only-unsafe is implied by %s".as_ptr(), flag_name);
            }
        }
    }
}

pub static EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_experimental_flag_implication_test_test_unsafe_not_enabled_test_gtest_registering_dummy() {
    *EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_GTEST_REGISTERING_DUMMY.p() =
        ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest::add_to_registry();
}

impl ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExperimentalFlagImplicationTest::destroy(this as *mut ExperimentalFlagImplicationTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Check that --test-only-unsafe is not enabled by default or implied by any of
        // the tested {FlagAndName} combinations.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<ExperimentalFlagImplicationTest, FlagAndName>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_experimental_flag_implication_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"ExperimentalFlagImplicationTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            308,
                        );
                        t_2.live()
                    },
                ),
                c"ExperimentalFlagImplicationTest".as_ptr(),
                c"TestUnsafeNotEnabled".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, FlagAndName>>())
                        as *mut TestMetaFactoryVtable<Self, FlagAndName>,
                    TestMetaFactoryVtable::<Self, FlagAndName>::new(),
                ) as *mut TestMetaFactoryBase<FlagAndName>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        308,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExperimentalFlagImplicationTest::construct(this as *mut ExperimentalFlagImplicationTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE.0.1.slots
                as *const rt::Table;
        // Check that --test-only-unsafe is not enabled by default or implied by any of
        // the tested {FlagAndName} combinations.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTestTestUnsafeNotEnabledTestVtable {
    pub destroy: unsafe fn(*mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest),
    pub delete: unsafe fn(*mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest),
    pub set_up: unsafe fn(*mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest),
    pub tear_down: unsafe fn(*mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest),
    pub test_body: unsafe fn(*mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest),
    pub setup:
        unsafe fn(*mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTestVtable>,
    rt::VTable<WithParamInterface<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExperimentalFlagImplicationTestTestUnsafeNotEnabledTestVtable {
            destroy: ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest::destroy,
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<FlagAndName> {
            destroy: |p0| unsafe {
                ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest::destroy((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
                    base.base.base_with_param_interface
                ))
                    as *mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest)
            },
            delete: |p0| unsafe {
                ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest::destroy((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
                    base.base.base_with_param_interface
                ))
                    as *mut ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn flag_name_to_test_name(ret: *mut basic_string<i8>, info: TestParamInfo<FlagAndName>) {
    <basic_string<i8>>::construct_with_s(ret, info.param.test_name, rt::zeroed!(allocator<i8>));
}

/// MVSC does not like an "#if" inside of a macro, hence define this list outside
/// of INSTANTIATE_TEST_SUITE_P.
pub unsafe fn get_flag_implication_test_variants() -> ValueArray_3<FlagAndName> {
    // V8_ENABLE_WEBASSEMBLY
    values_4::<FlagAndName>(
        FlagAndName {
            value: std::ptr::null_mut::<FlagValue<bool>>(),
            name: std::ptr::null::<i8>(),
            test_name: c"Default".as_ptr(),
        },
        FlagAndName {
            value: &raw mut (*V8_FLAGS.p()).future,
            name: c"--future".as_ptr(),
            test_name: c"Future".as_ptr(),
        },
        FlagAndName {
            value: &raw mut (*V8_FLAGS.p()).wasm_staging,
            name: c"--wasm-staging".as_ptr(),
            test_name: c"WasmStaging".as_ptr(),
        },
        FlagAndName {
            value: &raw mut (*V8_FLAGS.p()).harmony,
            name: c"--harmony".as_ptr(),
            test_name: c"Harmony".as_ptr(),
        },
    )
}

pub unsafe fn gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<FlagAndName>,
) {
    if always_false() {
        make_tuple_flag_and_name(&mut get_flag_implication_test_variants(), Some(flag_name_to_test_name));
    }
    flag_name_to_test_name(ret, *info);
}

pub unsafe fn gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generator_(
    ret: *mut ParamGenerator<FlagAndName>,
) {
    ValueArray_3::<FlagAndName>::to_flag_and_name_param_generator(ret, &get_flag_implication_test_variants());
}

pub static GTEST_EXPERIMENTAL_FLAG_IMPLICATION_EXPERIMENTAL_FLAG_IMPLICATION_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_experimental_flag_implication_experimental_flag_implication_test_dummy() {
    *GTEST_EXPERIMENTAL_FLAG_IMPLICATION_EXPERIMENTAL_FLAG_IMPLICATION_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<ExperimentalFlagImplicationTest, FlagAndName>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_experimental_flag_implication_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"ExperimentalFlagImplicationTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                <basic_string<i8>>::construct_with_s(
                    t_4.p(),
                    c"ExperimentalFlagImplication".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generator_),
            Some(gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generate_name_),
            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
            362,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTestResolvesContradictionsTest {
    pub base: Test,
}

impl FlagContradictionsTestResolvesContradictionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut argc: i32 = 4;
        let mut argv: [*const i8; 4] =
            [c"Test".as_ptr(), c"--fuzzing".as_ptr(), c"--stress-maglev".as_ptr(), c"--jitless".as_ptr()];
        FlagList::set_flags_from_command_line(
            &raw mut argc,
            &raw mut argv as *mut *mut i8,
            false,
            HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>()),
        );
        check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
        check_3!((*V8_FLAGS.p()).jitless, c"v8_flags.jitless");
        check_3!((*V8_FLAGS.p()).stress_maglev, c"v8_flags.stress_maglev");
        FlagList::resolve_contradictions_when_fuzzing();
        FlagList::enforce_flag_implications();
        check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
        check!(!(*V8_FLAGS.p()).jitless.to_bool(), c"!v8_flags.jitless");
        check_3!((*V8_FLAGS.p()).stress_maglev, c"v8_flags.stress_maglev");
    }
}

pub static FLAG_CONTRADICTIONS_TEST_RESOLVES_CONTRADICTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_contradictions_test_resolves_contradictions_test_test_info() {
    *FLAG_CONTRADICTIONS_TEST_RESOLVES_CONTRADICTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagContradictionsTestResolvesContradictionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagContradictionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResolvesContradictions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                364,
            ),
            UniquePtrFlagContradictionsTestResolvesContradictionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagContradictionsTestResolvesContradictionsTest>>(TestFactoryImplVtable::<FlagContradictionsTestResolvesContradictionsTest>::new_flag_contradictions_test_resolves_contradictions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagContradictionsTestResolvesContradictionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FLAG_CONTRADICTIONS_TEST_RESOLVES_CONTRADICTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTestResolvesContradictionsTestVtable {
    pub destroy: unsafe fn(*mut FlagContradictionsTestResolvesContradictionsTest),
    pub delete: unsafe fn(*mut FlagContradictionsTestResolvesContradictionsTest),
    pub set_up: unsafe fn(*mut FlagContradictionsTestResolvesContradictionsTest),
    pub tear_down: unsafe fn(*mut FlagContradictionsTestResolvesContradictionsTest),
    pub test_body: unsafe fn(*mut FlagContradictionsTestResolvesContradictionsTest),
    pub setup: unsafe fn(*mut FlagContradictionsTestResolvesContradictionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_CONTRADICTIONS_TEST_RESOLVES_CONTRADICTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagContradictionsTestResolvesContradictionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagContradictionsTestResolvesContradictionsTestVtable {
        destroy: FlagContradictionsTestResolvesContradictionsTest::destroy,
        delete: |p0| unsafe {
            FlagContradictionsTestResolvesContradictionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagContradictionsTestResolvesContradictionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTestResolvesNegContradictionsTest {
    pub base: Test,
}

impl FlagContradictionsTestResolvesNegContradictionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut argc: i32 = 4;
            let mut argv: [*const i8; 4] = [
                c"Test".as_ptr(),
                c"--fuzzing".as_ptr(),
                c"--no-turbofan".as_ptr(),
                c"--always-osr-from-maglev".as_ptr(),
            ];
            FlagList::set_flags_from_command_line(
                &raw mut argc,
                &raw mut argv as *mut *mut i8,
                false,
                HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>()),
            );
            check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
            check!(!(*V8_FLAGS.p()).turbofan.to_bool(), c"!v8_flags.turbofan");
            check_3!((*V8_FLAGS.p()).always_osr_from_maglev, c"v8_flags.always_osr_from_maglev");
            FlagList::resolve_contradictions_when_fuzzing();
            FlagList::enforce_flag_implications();
            check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
            check!(!(*V8_FLAGS.p()).turbofan.to_bool(), c"!v8_flags.turbofan");
            check!(!(*V8_FLAGS.p()).always_osr_from_maglev.to_bool(), c"!v8_flags.always_osr_from_maglev");
            let _cmp = cmp_eq_impl_i32_i32((*V8_FLAGS.p()).osr_from_maglev, 0);
            rt::check!(_cmp, v8_fatal, c"v8_flags.osr_from_maglev == 0");
        }
        let mut argc: i32 = 4;
        let mut argv: [*const i8; 4] =
            [c"Test".as_ptr(), c"--fuzzing".as_ptr(), c"--no-turbofan".as_ptr(), c"--osr-from-maglev=4".as_ptr()];
        FlagList::set_flags_from_command_line(
            &raw mut argc,
            &raw mut argv as *mut *mut i8,
            false,
            HelpOptions::new(ExitBehavior::Exit, std::ptr::null::<i8>()),
        );
        check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
        check!(!(*V8_FLAGS.p()).turbofan.to_bool(), c"!v8_flags.turbofan");
        let _cmp = cmp_eq_impl_i32_i32((*V8_FLAGS.p()).osr_from_maglev, 4);
        rt::check!(_cmp, v8_fatal, c"v8_flags.osr_from_maglev == 4");
        FlagList::resolve_contradictions_when_fuzzing();
        FlagList::enforce_flag_implications();
        check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
        check!(!(*V8_FLAGS.p()).turbofan.to_bool(), c"!v8_flags.turbofan");
        let _cmp = cmp_eq_impl_i32_i32((*V8_FLAGS.p()).osr_from_maglev, 0);
        rt::check!(_cmp, v8_fatal, c"v8_flags.osr_from_maglev == 0");
    }
}

pub static FLAG_CONTRADICTIONS_TEST_RESOLVES_NEG_CONTRADICTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_contradictions_test_resolves_neg_contradictions_test_test_info() {
    *FLAG_CONTRADICTIONS_TEST_RESOLVES_NEG_CONTRADICTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagContradictionsTestResolvesNegContradictionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagContradictionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResolvesNegContradictions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                380,
            ),
            UniquePtrFlagContradictionsTestResolvesNegContradictionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagContradictionsTestResolvesNegContradictionsTest>>(TestFactoryImplVtable::<FlagContradictionsTestResolvesNegContradictionsTest>::new_flag_contradictions_test_resolves_neg_contradictions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagContradictionsTestResolvesNegContradictionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FLAG_CONTRADICTIONS_TEST_RESOLVES_NEG_CONTRADICTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTestResolvesNegContradictionsTestVtable {
    pub destroy: unsafe fn(*mut FlagContradictionsTestResolvesNegContradictionsTest),
    pub delete: unsafe fn(*mut FlagContradictionsTestResolvesNegContradictionsTest),
    pub set_up: unsafe fn(*mut FlagContradictionsTestResolvesNegContradictionsTest),
    pub tear_down: unsafe fn(*mut FlagContradictionsTestResolvesNegContradictionsTest),
    pub test_body: unsafe fn(*mut FlagContradictionsTestResolvesNegContradictionsTest),
    pub setup:
        unsafe fn(*mut FlagContradictionsTestResolvesNegContradictionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_CONTRADICTIONS_TEST_RESOLVES_NEG_CONTRADICTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagContradictionsTestResolvesNegContradictionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagContradictionsTestResolvesNegContradictionsTestVtable {
        destroy: FlagContradictionsTestResolvesNegContradictionsTest::destroy,
        delete: |p0| unsafe {
            FlagContradictionsTestResolvesNegContradictionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagContradictionsTestResolvesNegContradictionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static SMALLER_VALUES: rt::Global<[*const i8; 4]> =
    rt::Global::new([rt::EMPTY.as_ptr(), c"--a".as_ptr(), c"--a-b-c".as_ptr(), c"--a_b_c".as_ptr()]);

pub static LARGER_VALUES: rt::Global<[*const i8; 6]> = rt::Global::new([
    c"--a-c-b".as_ptr(),
    c"--a_c_b".as_ptr(),
    c"--a_b_d".as_ptr(),
    c"--a-b-d".as_ptr(),
    c"--a_b_c_d".as_ptr(),
    c"--a-b-c-d".as_ptr(),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTestCompareDifferentFlagsTest {
    pub base: Test,
}

impl FlagHelpersTestCompareDifferentFlagsTest {
    pub unsafe fn test_body(this: *mut Self) {
        for smaller in rt::values_in(SMALLER_VALUES.p()) {
            let mut smaller_done = false;
            while !smaller_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            419,
                            Message::shl_i8_const(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<8>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"smaller\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                smaller,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !smaller_done {
                        for larger in rt::values_in(LARGER_VALUES.p()) {
                            let mut larger_done = false;
                            while !larger_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                            420,
                                            Message::shl_i8_const(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<7>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"larger\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                larger,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !larger_done {
                                        check_eq!(
                                            -1,
                                            FlagHelpers::flag_names_cmp(smaller, larger),
                                            c"-1 == FlagHelpers::FlagNamesCmp(smaller, larger)"
                                        );
                                        check_eq!(
                                            1,
                                            FlagHelpers::flag_names_cmp(larger, smaller),
                                            c"1 == FlagHelpers::FlagNamesCmp(larger, smaller)"
                                        );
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

pub static FLAG_HELPERS_TEST_COMPARE_DIFFERENT_FLAGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_helpers_test_compare_different_flags_test_test_info() {
    *FLAG_HELPERS_TEST_COMPARE_DIFFERENT_FLAGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagHelpersTestCompareDifferentFlagsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagHelpersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareDifferentFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                418,
            ),
            UniquePtrFlagHelpersTestCompareDifferentFlagsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagHelpersTestCompareDifferentFlagsTest>>(TestFactoryImplVtable::<FlagHelpersTestCompareDifferentFlagsTest>::new_flag_helpers_test_compare_different_flags_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagHelpersTestCompareDifferentFlagsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FLAG_HELPERS_TEST_COMPARE_DIFFERENT_FLAGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTestCompareDifferentFlagsTestVtable {
    pub destroy: unsafe fn(*mut FlagHelpersTestCompareDifferentFlagsTest),
    pub delete: unsafe fn(*mut FlagHelpersTestCompareDifferentFlagsTest),
    pub set_up: unsafe fn(*mut FlagHelpersTestCompareDifferentFlagsTest),
    pub tear_down: unsafe fn(*mut FlagHelpersTestCompareDifferentFlagsTest),
    pub test_body: unsafe fn(*mut FlagHelpersTestCompareDifferentFlagsTest),
    pub setup: unsafe fn(*mut FlagHelpersTestCompareDifferentFlagsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_HELPERS_TEST_COMPARE_DIFFERENT_FLAGS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagHelpersTestCompareDifferentFlagsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagHelpersTestCompareDifferentFlagsTestVtable {
        destroy: FlagHelpersTestCompareDifferentFlagsTest::destroy,
        delete: |p0| unsafe {
            FlagHelpersTestCompareDifferentFlagsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagHelpersTestCompareDifferentFlagsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_equal_flags(f1: *const i8, f2: *const i8) {
    check!(FlagHelpers::equal_names(f1, f2), c"FlagHelpers::EqualNames(f1, f2)");
    check!(FlagHelpers::equal_names(f2, f1), c"FlagHelpers::EqualNames(f2, f1)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTestCompareSameFlagsTest {
    pub base: Test,
}

impl FlagHelpersTestCompareSameFlagsTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_equal_flags(rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr());
        check_equal_flags(c"--a".as_ptr(), c"--a".as_ptr());
        check_equal_flags(c"--a-b-c".as_ptr(), c"--a_b_c".as_ptr());
        check_equal_flags(c"--a-b-c".as_ptr(), c"--a-b-c".as_ptr());
    }
}

pub static FLAG_HELPERS_TEST_COMPARE_SAME_FLAGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_helpers_test_compare_same_flags_test_test_info() {
    *FLAG_HELPERS_TEST_COMPARE_SAME_FLAGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagHelpersTestCompareSameFlagsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagHelpersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareSameFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                432,
            ),
            UniquePtrFlagHelpersTestCompareSameFlagsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagHelpersTestCompareSameFlagsTest>>(TestFactoryImplVtable::<FlagHelpersTestCompareSameFlagsTest>::new_flag_helpers_test_compare_same_flags_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagHelpersTestCompareSameFlagsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FLAG_HELPERS_TEST_COMPARE_SAME_FLAGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTestCompareSameFlagsTestVtable {
    pub destroy: unsafe fn(*mut FlagHelpersTestCompareSameFlagsTest),
    pub delete: unsafe fn(*mut FlagHelpersTestCompareSameFlagsTest),
    pub set_up: unsafe fn(*mut FlagHelpersTestCompareSameFlagsTest),
    pub tear_down: unsafe fn(*mut FlagHelpersTestCompareSameFlagsTest),
    pub test_body: unsafe fn(*mut FlagHelpersTestCompareSameFlagsTest),
    pub setup: unsafe fn(*mut FlagHelpersTestCompareSameFlagsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_HELPERS_TEST_COMPARE_SAME_FLAGS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagHelpersTestCompareSameFlagsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagHelpersTestCompareSameFlagsTestVtable {
        destroy: FlagHelpersTestCompareSameFlagsTest::destroy,
        delete: |p0| unsafe {
            FlagHelpersTestCompareSameFlagsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagHelpersTestCompareSameFlagsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_flag_invariants(s1: *const basic_string<i8>, s2: *const basic_string<i8>) {
    let f1 = <basic_string<i8>>::c_str(s1);
    let f2 = <basic_string<i8>>::c_str(s2);
    check_eq!(
        FlagHelpers::flag_names_cmp(f1, f2).wrapping_neg(),
        FlagHelpers::flag_names_cmp(f2, f1),
        c"-FlagHelpers::FlagNamesCmp(f1, f2) == FlagHelpers::FlagNamesCmp(f2, f1)"
    );
    check!(FlagHelpers::equal_names(f1, f1), c"FlagHelpers::EqualNames(f1, f1)");
    check!(FlagHelpers::equal_names(f2, f2), c"FlagHelpers::EqualNames(f2, f2)");
}

pub static FUZZTEST_REG_FLAG_HELPERS_FUZZ_TEST_CHECK_FLAG_INVARIANTS: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_flag_helpers_fuzz_test_check_flag_invariants() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationStringDefaultRegistrationBaseNoFixtureString);
        rt::temp!(t_5, SequenceContainerOfImplI8InRangeImpl);
        rt::temp!(t_6, SequenceContainerOfImplI8InRangeImpl);
        rt::temp!(t_7, RegistrationStringRegistrationWithDomainsBaseNoFixture);
        *RegistrationToken::assign_registration_with_domains_base::<
            *const basic_string<i8>,
            *const basic_string<i8>,
            basic_string<i8>,
            basic_string<i8>,
            i8,
            SequenceContainerOfImplI8InRangeImpl,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationStringDefaultRegistrationBaseNoFixtureString::with_domains_move_2::<
                SequenceContainerOfImplI8InRangeImpl,
                SequenceContainerOfImplI8InRangeImpl,
                basic_string<i8>,
                basic_string<i8>,
            >(
                t_7.p(),
                {
                    get_registration::<
                        unsafe fn(*const basic_string<i8>, *const basic_string<i8>),
                        DefaultRegistrationBaseI8Allocator,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"FlagHelpersFuzzTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"CheckFlagInvariants".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        448,
                        Some(check_flag_invariants),
                    );
                    t_2.live()
                },
                {
                    ascii_string(t_5.p());
                    t_5.live()
                },
                {
                    ascii_string(t_6.p());
                    t_6.live()
                },
            );
            t_7.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupFlagByNameTest {
    pub base: Test,
}

impl FlagInternalsTestLookupFlagByNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            0,
            strcmp(c"trace_opt".as_ptr(), Flag::name(find_flag_by_name(c"trace_opt".as_ptr()))),
            c"0 == strcmp(\"trace_opt\", FindFlagByName(\"trace_opt\")->name())"
        );
        check_eq!(
            0,
            strcmp(c"trace_opt".as_ptr(), Flag::name(find_flag_by_name(c"trace-opt".as_ptr()))),
            c"0 == strcmp(\"trace_opt\", FindFlagByName(\"trace-opt\")->name())"
        );
        let _cmp = cmp_eq_impl_flag(std::ptr::null_mut::<rt::c_void>(), find_flag_by_name(c"trace?opt".as_ptr()));
        rt::check!(_cmp, v8_fatal, c"nullptr == FindFlagByName(\"trace?opt\")");
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_FLAG_BY_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_flag_by_name_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_FLAG_BY_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagInternalsTestLookupFlagByNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LookupFlagByName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                451,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                451,
            ),
            UniquePtrFlagInternalsTestLookupFlagByNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagInternalsTestLookupFlagByNameTest>>(TestFactoryImplVtable::<FlagInternalsTestLookupFlagByNameTest>::new_flag_internals_test_lookup_flag_by_name_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTestLookupFlagByNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FLAG_INTERNALS_TEST_LOOKUP_FLAG_BY_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupFlagByNameTestVtable {
    pub destroy: unsafe fn(*mut FlagInternalsTestLookupFlagByNameTest),
    pub delete: unsafe fn(*mut FlagInternalsTestLookupFlagByNameTest),
    pub set_up: unsafe fn(*mut FlagInternalsTestLookupFlagByNameTest),
    pub tear_down: unsafe fn(*mut FlagInternalsTestLookupFlagByNameTest),
    pub test_body: unsafe fn(*mut FlagInternalsTestLookupFlagByNameTest),
    pub setup: unsafe fn(*mut FlagInternalsTestLookupFlagByNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_INTERNALS_TEST_LOOKUP_FLAG_BY_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTestLookupFlagByNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTestLookupFlagByNameTestVtable {
        destroy: FlagInternalsTestLookupFlagByNameTest::destroy,
        delete: |p0| unsafe {
            FlagInternalsTestLookupFlagByNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagInternalsTestLookupFlagByNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupAllFlagsByNameTest {
    pub base: Test,
}

impl FlagInternalsTestLookupAllFlagsByNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = flags();
        for flag in rt::each(range.begin(), range.end()) {
            let _cmp = cmp_eq_impl_ptr::<Flag, Flag>(flag, find_flag_by_name(Flag::name(flag)));
            rt::check!(_cmp, v8_fatal, c"&flag == FindFlagByName(flag.name())");
        }
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_all_flags_by_name_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagInternalsTestLookupAllFlagsByNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LookupAllFlagsByName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                457,
            ),
            UniquePtrFlagInternalsTestLookupAllFlagsByNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagInternalsTestLookupAllFlagsByNameTest>>(TestFactoryImplVtable::<FlagInternalsTestLookupAllFlagsByNameTest>::new_flag_internals_test_lookup_all_flags_by_name_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTestLookupAllFlagsByNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupAllFlagsByNameTestVtable {
    pub destroy: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByNameTest),
    pub delete: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByNameTest),
    pub set_up: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByNameTest),
    pub tear_down: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByNameTest),
    pub test_body: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByNameTest),
    pub setup: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTestLookupAllFlagsByNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTestLookupAllFlagsByNameTestVtable {
        destroy: FlagInternalsTestLookupAllFlagsByNameTest::destroy,
        delete: |p0| unsafe {
            FlagInternalsTestLookupAllFlagsByNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagInternalsTestLookupAllFlagsByNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupAllFlagsByPointerTest {
    pub base: Test,
}

impl FlagInternalsTestLookupAllFlagsByPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = flags();
        for flag in rt::each(range.begin(), range.end()) {
            if Flag::is_read_only(flag) {
                continue;
            }
            let _cmp = cmp_eq_impl_ptr::<Flag, Flag>(flag, find_flag_by_pointer((*flag).valptr));
            rt::check!(_cmp, v8_fatal, c"&flag == FindFlagByPointer(flag.valptr_)");
        }
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_all_flags_by_pointer_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagInternalsTestLookupAllFlagsByPointerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LookupAllFlagsByPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                463,
            ),
            UniquePtrFlagInternalsTestLookupAllFlagsByPointerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagInternalsTestLookupAllFlagsByPointerTest>>(TestFactoryImplVtable::<FlagInternalsTestLookupAllFlagsByPointerTest>::new_flag_internals_test_lookup_all_flags_by_pointer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTestLookupAllFlagsByPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_POINTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupAllFlagsByPointerTestVtable {
    pub destroy: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByPointerTest),
    pub delete: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByPointerTest),
    pub set_up: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByPointerTest),
    pub tear_down: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByPointerTest),
    pub test_body: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByPointerTest),
    pub setup: unsafe fn(*mut FlagInternalsTestLookupAllFlagsByPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTestLookupAllFlagsByPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTestLookupAllFlagsByPointerTestVtable {
        destroy: FlagInternalsTestLookupAllFlagsByPointerTest::destroy,
        delete: |p0| unsafe {
            FlagInternalsTestLookupAllFlagsByPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagInternalsTestLookupAllFlagsByPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupAllImplicationFlagsByNameTest {
    pub base: Test,
}

impl FlagInternalsTestLookupAllImplicationFlagsByNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = flags();
        for flag in rt::each(range.begin(), range.end()) {
            let _cmp = cmp_eq_impl_ptr::<Flag, Flag>(flag, find_implication_flag_by_name(Flag::name(flag)));
            rt::check!(_cmp, v8_fatal, c"&flag == FindImplicationFlagByName(flag.name())");
            let mut name_with_suffix = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), Flag::name(flag), rt::zeroed!(allocator<i8>));
                add_move_str(&raw mut name_with_suffix, t.live(), c" < 3".as_ptr());
            }
            let _name_with_suffix = rt::guard(&raw mut name_with_suffix);
            let _cmp = cmp_eq_impl_ptr::<Flag, Flag>(
                flag,
                find_implication_flag_by_name(<basic_string<i8>>::c_str(&raw const name_with_suffix)),
            );
            rt::check!(_cmp, v8_fatal, c"&flag == FindImplicationFlagByName(name_with_suffix.c_str())");
        }
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_IMPLICATION_FLAGS_BY_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_all_implication_flags_by_name_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_ALL_IMPLICATION_FLAGS_BY_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagInternalsTestLookupAllImplicationFlagsByNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LookupAllImplicationFlagsByName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                470,
            ),
            UniquePtrFlagInternalsTestLookupAllImplicationFlagsByNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagInternalsTestLookupAllImplicationFlagsByNameTest>>(TestFactoryImplVtable::<FlagInternalsTestLookupAllImplicationFlagsByNameTest>::new_flag_internals_test_lookup_all_implication_flags_by_name_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTestLookupAllImplicationFlagsByNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FLAG_INTERNALS_TEST_LOOKUP_ALL_IMPLICATION_FLAGS_BY_NAME_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupAllImplicationFlagsByNameTestVtable {
    pub destroy: unsafe fn(*mut FlagInternalsTestLookupAllImplicationFlagsByNameTest),
    pub delete: unsafe fn(*mut FlagInternalsTestLookupAllImplicationFlagsByNameTest),
    pub set_up: unsafe fn(*mut FlagInternalsTestLookupAllImplicationFlagsByNameTest),
    pub tear_down: unsafe fn(*mut FlagInternalsTestLookupAllImplicationFlagsByNameTest),
    pub test_body: unsafe fn(*mut FlagInternalsTestLookupAllImplicationFlagsByNameTest),
    pub setup:
        unsafe fn(*mut FlagInternalsTestLookupAllImplicationFlagsByNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_IMPLICATION_FLAGS_BY_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTestLookupAllImplicationFlagsByNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTestLookupAllImplicationFlagsByNameTestVtable {
        destroy: FlagInternalsTestLookupAllImplicationFlagsByNameTest::destroy,
        delete: |p0| unsafe {
            FlagInternalsTestLookupAllImplicationFlagsByNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagInternalsTestLookupAllImplicationFlagsByNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestImplicationOrderShouldNotMatterTest {
    pub base: Test,
}

impl FlagInternalsTestImplicationOrderShouldNotMatterTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).testing_bool_flag_c, true);
        FlagList::enforce_flag_implications();
        check_3!((*V8_FLAGS.p()).testing_bool_flag_c, c"v8_flags.testing_bool_flag_C");
        check!(!(*V8_FLAGS.p()).testing_bool_flag_b.to_bool(), c"!v8_flags.testing_bool_flag_B");
        check!(!(*V8_FLAGS.p()).testing_bool_flag_a.to_bool(), c"!v8_flags.testing_bool_flag_A");
    }
}

pub static FLAG_INTERNALS_TEST_IMPLICATION_ORDER_SHOULD_NOT_MATTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_implication_order_should_not_matter_test_test_info() {
    *FLAG_INTERNALS_TEST_IMPLICATION_ORDER_SHOULD_NOT_MATTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagInternalsTestImplicationOrderShouldNotMatterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagInternalsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ImplicationOrderShouldNotMatter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                478,
            ),
            UniquePtrFlagInternalsTestImplicationOrderShouldNotMatterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagInternalsTestImplicationOrderShouldNotMatterTest>>(TestFactoryImplVtable::<FlagInternalsTestImplicationOrderShouldNotMatterTest>::new_flag_internals_test_implication_order_should_not_matter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagInternalsTestImplicationOrderShouldNotMatterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FLAG_INTERNALS_TEST_IMPLICATION_ORDER_SHOULD_NOT_MATTER_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestImplicationOrderShouldNotMatterTestVtable {
    pub destroy: unsafe fn(*mut FlagInternalsTestImplicationOrderShouldNotMatterTest),
    pub delete: unsafe fn(*mut FlagInternalsTestImplicationOrderShouldNotMatterTest),
    pub set_up: unsafe fn(*mut FlagInternalsTestImplicationOrderShouldNotMatterTest),
    pub tear_down: unsafe fn(*mut FlagInternalsTestImplicationOrderShouldNotMatterTest),
    pub test_body: unsafe fn(*mut FlagInternalsTestImplicationOrderShouldNotMatterTest),
    pub setup:
        unsafe fn(*mut FlagInternalsTestImplicationOrderShouldNotMatterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_INTERNALS_TEST_IMPLICATION_ORDER_SHOULD_NOT_MATTER_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagInternalsTestImplicationOrderShouldNotMatterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagInternalsTestImplicationOrderShouldNotMatterTestVtable {
        destroy: FlagInternalsTestImplicationOrderShouldNotMatterTest::destroy,
        delete: |p0| unsafe {
            FlagInternalsTestImplicationOrderShouldNotMatterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagInternalsTestImplicationOrderShouldNotMatterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagValueSetChecksContradictionsTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFlagValueSetChecksContradictionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(save_flags = SaveFlags::construct());
        FlagValue::<*const i8>::set(&raw mut (*V8_FLAGS.p()).flag_processing_mode, c"abort-on-error".as_ptr());
        {
            rt::object!(inner_save = SaveFlags::construct());
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).testing_bool_flag, true);
            // Setting the same boolean value again is allowed.
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).testing_bool_flag, true);
            // Setting a contradictory boolean value fails.
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"v8_flags.testing_bool_flag.Set(false)".as_ptr(),
                            {
                                make_death_test_matcher(
                                    t.p(),
                                    c"Command-line provided flag --testing-bool-flag specified as both true and false"
                                        .as_ptr(),
                                );
                                t.live()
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
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).testing_bool_flag, false);
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                            498,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
            // Overwriting bypasses contradiction checks.
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).testing_bool_flag, false);
            check!(!(*V8_FLAGS.p()).testing_bool_flag.to_bool(), c"!v8_flags.testing_bool_flag");
        }
        // {SaveFlags} and {FlagScope} restore flag metadata, so setting the flag to
        // different values across sequential scopes succeeds.
        {
            rt::object!(scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).testing_bool_flag, false));
            check!(!(*V8_FLAGS.p()).testing_bool_flag.to_bool(), c"!v8_flags.testing_bool_flag");
        }
        {
            rt::object!(scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).testing_bool_flag, true));
            check_3!((*V8_FLAGS.p()).testing_bool_flag, c"v8_flags.testing_bool_flag");
        }
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAG_VALUE_SET_CHECKS_CONTRADICTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flag_value_set_checks_contradictions_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAG_VALUE_SET_CHECKS_CONTRADICTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFlagValueSetChecksContradictionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FlagValueSetChecksContradictions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                486,
            ),
            UniquePtrFlagDefinitionsTestFlagValueSetChecksContradictionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFlagValueSetChecksContradictionsTest>>(TestFactoryImplVtable::<FlagDefinitionsTestFlagValueSetChecksContradictionsTest>::new_flag_definitions_test_flag_value_set_checks_contradictions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFlagValueSetChecksContradictionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_FLAG_VALUE_SET_CHECKS_CONTRADICTIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFlagValueSetChecksContradictionsTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFlagValueSetChecksContradictionsTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFlagValueSetChecksContradictionsTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFlagValueSetChecksContradictionsTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFlagValueSetChecksContradictionsTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFlagValueSetChecksContradictionsTest),
    pub setup:
        unsafe fn(*mut FlagDefinitionsTestFlagValueSetChecksContradictionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FLAG_VALUE_SET_CHECKS_CONTRADICTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestFlagValueSetChecksContradictionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestFlagValueSetChecksContradictionsTestVtable {
        destroy: FlagDefinitionsTestFlagValueSetChecksContradictionsTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestFlagValueSetChecksContradictionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestFlagValueSetChecksContradictionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).test_only_unsafe.to_bool() {
            // Unittests were invoked with an explicit unsafe flag (e.g. PKU bots with
            // --force-memory-protection-keys).
            return;
        }
        {
            rt::object!(save_flags = SaveFlags::construct());
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_trigger_failure, true);
            FlagList::enforce_flag_implications();
            check_3!((*V8_FLAGS.p()).expose_trigger_failure, c"v8_flags.expose_trigger_failure");
            check_3!((*V8_FLAGS.p()).test_only_unsafe, c"v8_flags.test_only_unsafe");
        }
        {
            rt::object!(save_flags = SaveFlags::construct());
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_bounds_checks, false);
            FlagList::enforce_flag_implications();
            check!(!(*V8_FLAGS.p()).wasm_bounds_checks.to_bool(), c"!v8_flags.wasm_bounds_checks");
            check_3!((*V8_FLAGS.p()).test_only_unsafe, c"v8_flags.test_only_unsafe");
        }
        {
            rt::object!(save_flags = SaveFlags::construct());
            FlagValue::<*const i8>::set(&raw mut (*V8_FLAGS.p()).gc_fake_mmap, c"/tmp/foo".as_ptr());
            FlagList::enforce_flag_implications();
            check_eq!(
                0,
                strcmp((*V8_FLAGS.p()).gc_fake_mmap.to_str(), c"/tmp/foo".as_ptr()),
                c"0 == strcmp(v8_flags.gc_fake_mmap, \"/tmp/foo\")"
            );
            check_3!((*V8_FLAGS.p()).test_only_unsafe, c"v8_flags.test_only_unsafe");
        }
        {
            // Test conditional DISALLOW_UNSAFE_FLAG_IF: a non-default valid stack size
            // should not imply --test-only-unsafe, but an invalid one should.
            rt::object!(save_flags = SaveFlags::construct());
            FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).stack_size, 100);
            FlagList::enforce_flag_implications();
            let _cmp = cmp_eq_impl_i32_flag_value(100, (*V8_FLAGS.p()).stack_size);
            rt::check!(_cmp, v8_fatal, c"100 == v8_flags.stack_size");
            check!(!(*V8_FLAGS.p()).test_only_unsafe.to_bool(), c"!v8_flags.test_only_unsafe");
        }
        {
            rt::object!(save_flags = SaveFlags::construct());
            FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).stack_size, 40);
            FlagList::enforce_flag_implications();
            let _cmp = cmp_eq_impl_i32_flag_value(40, (*V8_FLAGS.p()).stack_size);
            rt::check!(_cmp, v8_fatal, c"40 == v8_flags.stack_size");
            check_3!((*V8_FLAGS.p()).test_only_unsafe, c"v8_flags.test_only_unsafe");
        }
    }
}

pub static FLAG_DEFINITIONS_TEST_UNSAFE_FLAG_IMPLIES_TEST_ONLY_UNSAFE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_unsafe_flag_implies_test_only_unsafe_test_test_info() {
    *FLAG_DEFINITIONS_TEST_UNSAFE_FLAG_IMPLIES_TEST_ONLY_UNSAFE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnsafeFlagImpliesTestOnlyUnsafe".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                515,
            ),
            UniquePtrFlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest>>(TestFactoryImplVtable::<FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest>::new_flag_definitions_test_unsafe_flag_implies_test_only_unsafe_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_UNSAFE_FLAG_IMPLIES_TEST_ONLY_UNSAFE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest),
    pub setup:
        unsafe fn(*mut FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_UNSAFE_FLAG_IMPLIES_TEST_ONLY_UNSAFE_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTestVtable {
        destroy: FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Setting --disallow-unsafe-flags alone should not imply --fuzzing.
            rt::object!(save_flags = SaveFlags::construct());
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).disallow_unsafe_flags, true);
            FlagList::enforce_flag_implications();
            check_3!((*V8_FLAGS.p()).disallow_unsafe_flags, c"v8_flags.disallow_unsafe_flags");
            check!(!(*V8_FLAGS.p()).fuzzing.to_bool(), c"!v8_flags.fuzzing");
        }
        {
            // Setting --fuzzing should imply --disallow-unsafe-flags and reset unsafe
            // flags to their defaults without aborting.
            rt::object!(save_flags = SaveFlags::construct());
            let str_: *const i8 = c"--fuzzing --mock-arraybuffer-allocator --gc-fake-mmap=/tmp/x --csa-trap-on-node=stub,1 --wasm-max-code-space-size-mb=2000 --expose-trigger-failure --stack-size=40".as_ptr();
            check_eq!(
                0,
                FlagList::set_flags_from_string(str_, rt::strlen(str_)),
                c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
            );
            FlagList::resolve_contradictions_when_fuzzing();
            FlagList::enforce_flag_implications();
            check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
            check_3!((*V8_FLAGS.p()).disallow_unsafe_flags, c"v8_flags.disallow_unsafe_flags");
            check!(!(*V8_FLAGS.p()).mock_arraybuffer_allocator.to_bool(), c"!v8_flags.mock_arraybuffer_allocator");
            check_eq!(
                0,
                strcmp(c"/tmp/__v8_gc__".as_ptr(), (*V8_FLAGS.p()).gc_fake_mmap.to_str()),
                c"0 == strcmp(\"/tmp/__v8_gc__\", v8_flags.gc_fake_mmap)"
            );
            let _cmp = cmp_eq_impl_str(std::ptr::null_mut::<rt::c_void>(), (*V8_FLAGS.p()).csa_trap_on_node);
            rt::check!(_cmp, v8_fatal, c"nullptr == v8_flags.csa_trap_on_node");
            let _cmp = cmp_eq_impl_u32_flag_value(
                DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB,
                (*V8_FLAGS.p()).wasm_max_code_space_size_mb,
            );
            rt::check!(_cmp, v8_fatal, c"kDefaultMaxWasmCodeSpaceSizeMb == v8_flags.wasm_max_code_space_size_mb");
            check!(!(*V8_FLAGS.p()).expose_trigger_failure.to_bool(), c"!v8_flags.expose_trigger_failure");
            let _cmp = cmp_eq_impl_i32_flag_value(984, (*V8_FLAGS.p()).stack_size);
            rt::check!(_cmp, v8_fatal, c"984 == v8_flags.stack_size");
            check!(!(*V8_FLAGS.p()).test_only_unsafe.to_bool(), c"!v8_flags.test_only_unsafe");
        }
    }
}

pub static FLAG_DEFINITIONS_TEST_FUZZING_IMPLIES_DISALLOW_UNSAFE_FLAGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_fuzzing_implies_disallow_unsafe_flags_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FUZZING_IMPLIES_DISALLOW_UNSAFE_FLAGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzingImpliesDisallowUnsafeFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                562,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                562,
            ),
            UniquePtrFlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest>>(TestFactoryImplVtable::<FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest>::new_flag_definitions_test_fuzzing_implies_disallow_unsafe_flags_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_FUZZING_IMPLIES_DISALLOW_UNSAFE_FLAGS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest),
    pub setup:
        unsafe fn(*mut FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_FUZZING_IMPLIES_DISALLOW_UNSAFE_FLAGS_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTestVtable {
        destroy: FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest {
    pub base: FlagDefinitionsTest,
}

impl FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(save_flags = SaveFlags::construct());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).correctness_fuzzer_suppressions, true);
        FlagList::enforce_flag_implications();
        check_3!((*V8_FLAGS.p()).correctness_fuzzer_suppressions, c"v8_flags.correctness_fuzzer_suppressions");
        check_3!((*V8_FLAGS.p()).developer_only_features, c"v8_flags.developer_only_features");
    }
}

pub static FLAG_DEFINITIONS_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_IS_DEVELOPER_ONLY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_correctness_fuzzer_suppressions_is_developer_only_test_test_info() {
    *FLAG_DEFINITIONS_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_IS_DEVELOPER_ONLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagDefinitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CorrectnessFuzzerSuppressionsIsDeveloperOnly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                609,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".as_ptr(),
                609,
            ),
            UniquePtrFlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest>>(TestFactoryImplVtable::<FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest>::new_flag_definitions_test_correctness_fuzzer_suppressions_is_developer_only_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FlagDefinitionsTest::construct(this as *mut FlagDefinitionsTest);
        (*this).base.base.vptr =
            &raw const FLAG_DEFINITIONS_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_IS_DEVELOPER_ONLY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlagDefinitionsTest::destroy(this as *mut FlagDefinitionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTestVtable {
    pub destroy: unsafe fn(*mut FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest),
    pub delete: unsafe fn(*mut FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest),
    pub set_up: unsafe fn(*mut FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest),
    pub tear_down: unsafe fn(*mut FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest),
    pub test_body: unsafe fn(*mut FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest),
    pub setup: unsafe fn(
        *mut FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAG_DEFINITIONS_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_IS_DEVELOPER_ONLY_TEST_VTABLE: rt::Const<(
    rt::VTable<FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTestVtable {
        destroy: FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest::destroy,
        delete: |p0| unsafe {
            FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FlagDefinitionsTest::set_up(p0 as *mut FlagDefinitionsTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
