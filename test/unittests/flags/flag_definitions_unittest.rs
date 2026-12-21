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

use std::marker::PhantomData;
use std::ptr;
use crate::imports::strcmp;
use crate::lib::memory::{
    UniquePtrFlagContradictionsTestResolvesContradictionsTest,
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
use crate::lib::string::{add_string, string};
use crate::lib::tuple::{TupleSequenceContainerOfImpl, make_tuple_with_2_args};
use crate::src::base::logging::{check, check_2, check_3, check_eq, fatal, v8_fatal};
use crate::src::common::globals::DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB;
use crate::src::flags::flags::{
    ExitBehavior, FlagList, FlagValue, HelpOptions, V8_FLAGS, find_flag_by_name, find_flag_by_pointer,
    find_implication_flag_by_name, flags,
};
use crate::src::flags::flags_impl::FlagHelpers;
use crate::src::flags::save_flags::SaveFlags;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::tuple::{TupleFlagAndName, TupleStringBasicStringString};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_f64, cmp_eq_impl_flag, cmp_eq_impl_i32, cmp_eq_impl_i32_flag_value, cmp_eq_impl_str,
    cmp_eq_impl_u32_flag_value,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_flag_definitions_test;
use crate::third_party::fuzztest::src::fuzztest::domain_core::ascii_string;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplI8InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase2, RegistrationStringDefaultRegistrationBase, RegistrationStringRegistrationWithDomainsBase,
    get_registration,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, TestWithParam, UnitTest, WithParamInterface,
    WithParamInterfaceVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::{
    assert_death_if_supported, assert_death_if_supported_2, assert_death_if_supported_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_with_4_args;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple4, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, ValueArray,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTest {
    pub base: Test,
}

rt::derives!(FlagDefinitionsTest, base: Test);

impl FlagDefinitionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn set_up(&self) { FlagList::enforce_flag_implications(); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn test_default() {
    check_3!(V8_FLAGS.testing_bool_flag, c"v8_flags.testing_bool_flag");
    let _cmp = cmp_eq_impl_i32_flag_value(13, V8_FLAGS.testing_int_flag);
    rt::check!(_cmp, v8_fatal, c"13 == v8_flags.testing_int_flag");
    let _cmp = cmp_eq_impl_f64(2.5, V8_FLAGS.testing_float_flag);
    rt::check!(_cmp, v8_fatal, c"2.5 == v8_flags.testing_float_flag");
    check_eq!(
        0,
        strcmp(V8_FLAGS.testing_string_flag.to_value().raw(), c"Hello, world!".as_ptr()),
        c"0 == strcmp(v8_flags.testing_string_flag, \"Hello, world!\")"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefinitionsTestDefaultTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestDefaultTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestDefaultTest {
    pub unsafe fn test_body(&self) { test_default(); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Default".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                52,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                52,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestDefaultTest>(
                    TestFactoryImpl::<FlagDefinitionsTestDefaultTest>::new_flag_definitions_test_default_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestDefaultTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_DEFAULT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestDefaultTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags1Test {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags1Test, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags1Test {
    pub unsafe fn test_body(&self) { FlagList::print_help(); }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags1_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    54,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                54,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                54,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags1Test>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags1Test>::new_flag_definitions_test_flags1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags1TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags2Test {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags2Test, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags2Test {
    pub unsafe fn test_body(&self) {
        let mut argc: i32 = 8;
        let mut argv: [Ptr<i8>; 8] = [
            c"Test2".p(),
            c"-notesting-bool-flag".p(),
            c"--notesting-maybe-bool-flag".p(),
            c"notaflag".p(),
            c"--testing_int_flag=77".p(),
            c"-testing_float_flag=.25".p(),
            c"--testing_string_flag".p(),
            c"no way!".p(),
        ];
        check_eq!(
            0,
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                false,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null())
            ),
            c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), false)"
        );
        check_eq!(8, argc, c"8 == argc");
        check!(!V8_FLAGS.testing_bool_flag.to_value(), c"!v8_flags.testing_bool_flag");
        check!(
            V8_FLAGS.testing_maybe_bool_flag.value().has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            !*Ptr::to(&mut V8_FLAGS.testing_maybe_bool_flag.value()).value_move(),
            c"!v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(77, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"77 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64(0.25, V8_FLAGS.testing_float_flag);
        rt::check!(_cmp, v8_fatal, c".25 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp(V8_FLAGS.testing_string_flag.to_value().raw(), c"no way!".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"no way!\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags2_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    56,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                56,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                56,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags2Test>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags2Test>::new_flag_definitions_test_flags2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags2TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags2bTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags2bTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags2bTest {
    pub unsafe fn test_body(&self) {
        let str_ = c" -notesting-bool-flag notaflag   --testing_int_flag=77 -notesting-maybe-bool-flag   -testing_float_flag=.25  --testing_string_flag   no_way!  ".p();
        check_eq!(
            0,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
        check!(!V8_FLAGS.testing_bool_flag.to_value(), c"!v8_flags.testing_bool_flag");
        check!(
            V8_FLAGS.testing_maybe_bool_flag.value().has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            !*Ptr::to(&mut V8_FLAGS.testing_maybe_bool_flag.value()).value_move(),
            c"!v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(77, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"77 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64(0.25, V8_FLAGS.testing_float_flag);
        rt::check!(_cmp, v8_fatal, c".25 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp(V8_FLAGS.testing_string_flag.to_value().raw(), c"no_way!".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"no_way!\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS2B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags2b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS2B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags2b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    77,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                77,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                77,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags2bTest>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags2bTest>::new_flag_definitions_test_flags2b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags2bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS2B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags2bTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags3Test {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags3Test, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags3Test {
    pub unsafe fn test_body(&self) {
        let mut argc: i32 = 9;
        let mut argv: [Ptr<i8>; 9] = [
            c"Test3".p(),
            c"--testing_bool_flag".p(),
            c"--testing-maybe-bool-flag".p(),
            c"notaflag".p(),
            c"--testing_int_flag".p(),
            c"-666".p(),
            c"--testing_float_flag".p(),
            c"-12E10".p(),
            c"-testing-string-flag=foo-bar".p(),
        ];
        check_eq!(
            0,
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                true,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null())
            ),
            c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
        check_3!(V8_FLAGS.testing_bool_flag, c"v8_flags.testing_bool_flag");
        check!(
            V8_FLAGS.testing_maybe_bool_flag.value().has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            *Ptr::to(&mut V8_FLAGS.testing_maybe_bool_flag.value()).value_move(),
            c"v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(-666, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"-666 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64(-12E10, V8_FLAGS.testing_float_flag);
        rt::check!(_cmp, v8_fatal, c"-12E10 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp(V8_FLAGS.testing_string_flag.to_value().raw(), c"foo-bar".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"foo-bar\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags3_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    92,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                92,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                92,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags3Test>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags3Test>::new_flag_definitions_test_flags3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags3TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags3bTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags3bTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags3bTest {
    pub unsafe fn test_body(&self) {
        let str_ = c"--testing_bool_flag --testing-maybe-bool-flag notaflag --testing_int_flag -666 --testing_float_flag -12E10 -testing-string-flag=foo-bar".p();
        check_eq!(
            0,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
        check_3!(V8_FLAGS.testing_bool_flag, c"v8_flags.testing_bool_flag");
        check!(
            V8_FLAGS.testing_maybe_bool_flag.value().has_value(),
            c"v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
        check!(
            *Ptr::to(&mut V8_FLAGS.testing_maybe_bool_flag.value()).value_move(),
            c"v8_flags.testing_maybe_bool_flag.value().value()"
        );
        let _cmp = cmp_eq_impl_i32_flag_value(-666, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"-666 == v8_flags.testing_int_flag");
        let _cmp = cmp_eq_impl_f64(-12E10, V8_FLAGS.testing_float_flag);
        rt::check!(_cmp, v8_fatal, c"-12E10 == v8_flags.testing_float_flag");
        check_eq!(
            0,
            strcmp(V8_FLAGS.testing_string_flag.to_value().raw(), c"foo-bar".as_ptr()),
            c"0 == strcmp(v8_flags.testing_string_flag, \"foo-bar\")"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS3B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags3b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS3B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags3b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    114,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                114,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                114,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags3bTest>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags3bTest>::new_flag_definitions_test_flags3b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags3bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS3B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags3bTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags4Test {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags4Test, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags4Test {
    pub unsafe fn test_body(&self) {
        let mut argc: i32 = 3;
        let mut argv: [Ptr<i8>; 3] = [c"Test4".p(), c"--testing_bool_flag".p(), c"--foo".p()];
        check_eq!(
            0,
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                true,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null())
            ),
            c"0 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
        check!(
            !V8_FLAGS.testing_maybe_bool_flag.value().has_value(),
            c"!v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags4_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags4".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    129,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                129,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                129,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags4Test>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags4Test>::new_flag_definitions_test_flags4_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags4TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags4bTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags4bTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags4bTest {
    pub unsafe fn test_body(&self) {
        let str_ = c"--testing_bool_flag --foo".p();
        check_eq!(
            2,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"2 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
        check!(
            !V8_FLAGS.testing_maybe_bool_flag.value().has_value(),
            c"!v8_flags.testing_maybe_bool_flag.value().has_value()"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS4B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags4b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS4B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags4b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    138,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                138,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                138,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags4bTest>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags4bTest>::new_flag_definitions_test_flags4b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags4bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS4B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags4bTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags5Test {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags5Test, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags5Test {
    pub unsafe fn test_body(&self) {
        let mut argc: i32 = 2;
        let mut argv: [Ptr<i8>; 2] = [c"Test5".p(), c"--testing_int_flag=\"foobar\"".p()];
        check_eq!(
            1,
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                true,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null())
            ),
            c"1 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags5_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags5".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    144,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                144,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                144,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags5Test>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags5Test>::new_flag_definitions_test_flags5_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags5TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags5bTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags5bTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags5bTest {
    pub unsafe fn test_body(&self) {
        let str_ = c"                     --testing_int_flag=\"foobar\"".p();
        check_eq!(
            1,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"1 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS5B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags5b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS5B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags5b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    152,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                152,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                152,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags5bTest>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags5bTest>::new_flag_definitions_test_flags5b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags5bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS5B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags5bTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags6Test {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags6Test, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags6Test {
    pub unsafe fn test_body(&self) {
        let mut argc: i32 = 4;
        let mut argv: [Ptr<i8>; 4] = [c"Test5".p(), c"--testing-int-flag".p(), c"0".p(), c"--testing_float_flag".p()];
        check_eq!(
            3,
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                true,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null())
            ),
            c"3 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(2, argc, c"2 == argc");
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags6_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags6".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    157,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                157,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                157,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags6Test>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags6Test>::new_flag_definitions_test_flags6_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags6TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlags6bTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlags6bTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlags6bTest {
    pub unsafe fn test_body(&self) {
        let str_ = c"       --testing-int-flag 0      --testing_float_flag    ".p();
        check_eq!(
            3,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"3 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS6B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags6b_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS6B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Flags6b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    166,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                166,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                166,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlags6bTest>(
                    TestFactoryImpl::<FlagDefinitionsTestFlags6bTest>::new_flag_definitions_test_flags6b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFlags6bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS6B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FlagDefinitionsTestFlags6bTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestAssignReadOnlyStringFlagTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestAssignReadOnlyStringFlagTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestAssignReadOnlyStringFlagTest {
    pub unsafe fn test_body(&self) {
        let str_ = c"--print-opt-code-filter=MEH".p();
        check_eq!(
            0,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_ASSIGN_READ_ONLY_STRING_FLAG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_assign_read_only_string_flag_test_test_info() {
    *FLAG_DEFINITIONS_TEST_ASSIGN_READ_ONLY_STRING_FLAG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"AssignReadOnlyStringFlag".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 171)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 171), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 171), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestAssignReadOnlyStringFlagTest>(TestFactoryImpl::<FlagDefinitionsTestAssignReadOnlyStringFlagTest>::new_flag_definitions_test_assign_read_only_string_flag_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestAssignReadOnlyStringFlagTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_ASSIGN_READ_ONLY_STRING_FLAG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestAssignReadOnlyStringFlagTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest {
    pub unsafe fn test_body(&self) {
        let mut argc: i32 = 2;
        let mut argv: [Ptr<i8>; 2] = [c"Test".p(), c"--cpu-profiler-sampling-interval=-100".p()];
        check_eq!(
            1,
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                true,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null())
            ),
            c"1 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_eq!(
            1000,
            V8_FLAGS.cpu_profiler_sampling_interval.value(),
            c"1000u == v8_flags.cpu_profiler_sampling_interval.value()"
        );
    }
}

pub static FLAG_DEFINITIONS_TEST_REJECT_NEGATIVE_UNSIGNED_FLAG_AND_KEEP_DEFAULT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_reject_negative_unsigned_flag_and_keep_default_test_test_info() {
    *FLAG_DEFINITIONS_TEST_REJECT_NEGATIVE_UNSIGNED_FLAG_AND_KEEP_DEFAULT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RejectNegativeUnsignedFlagAndKeepDefault".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 176)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 176), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 176), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest>(TestFactoryImpl::<FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest>::new_flag_definitions_test_reject_negative_unsigned_flag_and_keep_default_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_REJECT_NEGATIVE_UNSIGNED_FLAG_AND_KEEP_DEFAULT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestRejectNegativeUnsignedFlagAndKeepDefaultTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlagsRemoveIncompleteTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlagsRemoveIncompleteTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlagsRemoveIncompleteTest {
    pub unsafe fn test_body(&self) {
        // Test that processed command line arguments are removed, even
        // if the list of arguments ends unexpectedly.
        let mut argc: i32 = 3;
        let mut argv: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"--testing-bool-flag".p(), c"--expose-gc-as".p()];
        check_eq!(
            2,
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                true,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null())
            ),
            c"2 == FlagList::SetFlagsFromCommandLine(&argc, const_cast<char**>(argv), true)"
        );
        check_2!(argv[1], c"argv[1]");
        check_eq!(2, argc, c"2 == argc");
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_REMOVE_INCOMPLETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags_remove_incomplete_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS_REMOVE_INCOMPLETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlagsRemoveIncomplete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 184)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 184), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 184), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlagsRemoveIncompleteTest>(TestFactoryImpl::<FlagDefinitionsTestFlagsRemoveIncompleteTest>::new_flag_definitions_test_flags_remove_incomplete_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestFlagsRemoveIncompleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS_REMOVE_INCOMPLETE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestFlagsRemoveIncompleteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlagsJitlessImplicationsTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlagsJitlessImplicationsTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlagsJitlessImplicationsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.jitless.to_value() {
            // Double-check implications work as expected. Our implication system is
            // fairly primitive and can break easily depending on the implication
            // definition order in flag-definitions.h.
            check!(!V8_FLAGS.turbofan.to_value(), c"!v8_flags.turbofan");
            check!(!V8_FLAGS.maglev.to_value(), c"!v8_flags.maglev");
            check!(!V8_FLAGS.sparkplug.to_value(), c"!v8_flags.sparkplug");
            check!(!V8_FLAGS.wasm_lazy_compilation.to_value(), c"!v8_flags.wasm_lazy_compilation");
        }
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_JITLESS_IMPLICATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags_jitless_implications_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS_JITLESS_IMPLICATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlagsJitlessImplications".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 195)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 195), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 195), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlagsJitlessImplicationsTest>(TestFactoryImpl::<FlagDefinitionsTestFlagsJitlessImplicationsTest>::new_flag_definitions_test_flags_jitless_implications_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestFlagsJitlessImplicationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS_JITLESS_IMPLICATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestFlagsJitlessImplicationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.disable_optimizing_compilers.to_value() {
            // Double-check implications work as expected. Our implication system is
            // fairly primitive and can break easily depending on the implication
            // definition order in flag-definitions.h.
            check!(!V8_FLAGS.turbofan.to_value(), c"!v8_flags.turbofan");
            check!(!V8_FLAGS.turboshaft.to_value(), c"!v8_flags.turboshaft");
            check!(!V8_FLAGS.maglev.to_value(), c"!v8_flags.maglev");
            check!(!V8_FLAGS.wasm_tier_up.to_value(), c"!v8_flags.wasm_tier_up");
            check!(!V8_FLAGS.wasm_dynamic_tiering.to_value(), c"!v8_flags.wasm_dynamic_tiering");
        }
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAGS_DISABLE_OPTIMIZING_COMPILERS_IMPLICATIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flags_disable_optimizing_compilers_implications_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAGS_DISABLE_OPTIMIZING_COMPILERS_IMPLICATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlagsDisableOptimizingCompilersImplications".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 209)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 209), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest>(TestFactoryImpl::<FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest>::new_flag_definitions_test_flags_disable_optimizing_compilers_implications_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAGS_DISABLE_OPTIMIZING_COMPILERS_IMPLICATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestFlagsDisableOptimizingCompilersImplicationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFreezeFlagsTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFreezeFlagsTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFreezeFlagsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // Before freezing, we can arbitrarily change values.
        // Initial (default) value.
        let _cmp = cmp_eq_impl_i32_flag_value(13, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"13 == v8_flags.testing_int_flag");
        V8_FLAGS.testing_int_flag.set(27);
        let _cmp = cmp_eq_impl_i32_flag_value(27, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"27 == v8_flags.testing_int_flag");
        // Get a direct pointer to the flag storage.
        let direct_testing_int_ptr = V8_FLAGS.p().testing_int_flag.p().cast::<i32>();
        check_eq!(27, *direct_testing_int_ptr, c"27 == *direct_testing_int_ptr");
        *direct_testing_int_ptr.m() = 42;
        let _cmp = cmp_eq_impl_i32_flag_value(42, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"42 == v8_flags.testing_int_flag");
        // Now freeze flags. Accesses via the API and via the direct pointer should
        // both crash.
        FlagList::freeze_flags();
        // Accessing via the API fails with a CHECK.
        assert_death_if_supported!(
            V8_FLAGS.testing_int_flag.set(41),
            c"Check failed: !IsFrozen\\(\\)".p(),
            jump,
            c"v8_flags.testing_int_flag.Set(41)",
            c"../../test/unittests/flags/flag-definitions-unittest.cc",
            243
        );
        assert_death_if_supported_2!(
            V8_FLAGS.testing_int_flag.overwrite(41),
            c"Check failed: !IsFrozen\\(\\)".p(),
            jump,
            c"v8_flags.testing_int_flag.Overwrite(41)",
            c"../../test/unittests/flags/flag-definitions-unittest.cc",
            245
        );
        // Writing to the memory directly results in a segfault.
        assert_death_if_supported_3!(
            *direct_testing_int_ptr.m() = 41,
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"*direct_testing_int_ptr = 41",
            c"../../test/unittests/flags/flag-definitions-unittest.cc",
            247
        );
        // We can still read the old value.
        let _cmp = cmp_eq_impl_i32_flag_value(42, V8_FLAGS.testing_int_flag);
        rt::check!(_cmp, v8_fatal, c"42 == v8_flags.testing_int_flag");
        check_eq!(42, *direct_testing_int_ptr, c"42 == *direct_testing_int_ptr");
    }
}

pub static FLAG_DEFINITIONS_TEST_FREEZE_FLAGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_freeze_flags_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FREEZE_FLAGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FreezeFlags".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    224,
                ))
                .0,
            ),
            get_type_id_flag_definitions_test(),
            SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                224,
            ),
            SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                224,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFreezeFlagsTest>(
                    TestFactoryImpl::<FlagDefinitionsTestFreezeFlagsTest>::new_flag_definitions_test_freeze_flags_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagDefinitionsTestFreezeFlagsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FREEZE_FLAGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestFreezeFlagsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagAndName {
    pub value: Ptr<FlagValue<bool>>,
    pub name: Ptr<i8>,
    pub test_name: Ptr<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalFlagImplicationTest {
    pub base: TestWithParam<FlagAndName>,
}

rt::derives!(ExperimentalFlagImplicationTest, base: TestWithParam<FlagAndName>);

impl ExperimentalFlagImplicationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithParam::<FlagAndName>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithParam::<FlagAndName>::destroy(self); }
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
    rt::VTable<WithParamInterfaceVtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExperimentalFlagImplicationTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FlagAndName> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface))
                    .cast::<ExperimentalFlagImplicationTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface))
                    .cast::<ExperimentalFlagImplicationTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ExperimentalFlagImplicationTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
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

rt::derives!(ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest, base: ExperimentalFlagImplicationTest);

impl ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest {
    pub unsafe fn test_body(&self) {
        rt::object!(save_flags = SaveFlags::construct());
        FlagList::enforce_flag_implications();
        // --experimental should normally be disabled by default. Note that unittests
        // do not normally get executed in variants for experimental features.
        // However, there may be exceptions and also the tests may run locally with
        // experimental flags explicitly set. In such cases, i.e., if experimental was
        // already enabled, this test must take it into account.
        let already_in_experimental = V8_FLAGS.experimental.to_value();
        let FlagAndName { value: flag_value, name: flag_name, .. } = *WithParamInterface::<FlagAndName>::get_param();
        check_eq!(flag_value.is_null(), flag_name.is_null(), c"flag_value == nullptr == flag_name == nullptr");
        if !flag_name.is_null() {
            let mut argc: i32 = 2;
            let mut argv: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), flag_name];
            check_eq!(
                0,
                FlagList::set_flags_from_command_line(
                    argc.p(),
                    argv.p().cast(),
                    false,
                    HelpOptions::new(ExitBehavior::Exit, Ptr::null())
                ),
                c"0 == FlagList::SetFlagsFromCommandLine( &argc, const_cast<char**>(argv), false)"
            );
            rt::check!(flag_value.to_value(), v8_fatal, c"*flag_value");
        }
        // Always enforce implications before checking if --experimental is set.
        FlagList::enforce_flag_implications();
        // If experimental was already enabled, we don't expect this to have changed.
        if already_in_experimental {
            if !V8_FLAGS.experimental.to_value() {
                fatal!(c"--experimental was enabled and then disabled");
            }
            return;
        }
        if V8_FLAGS.experimental.to_value() {
            if flag_value.is_null() {
                fatal!(c"--experimental is enabled by default");
            } else {
                fatal!(c"--experimental is implied by %s".p(), flag_name);
            }
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest::add_to_registry();
}

impl ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest {
    #[inline]
    pub unsafe fn destroy(&self) { ExperimentalFlagImplicationTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Check that no experimental feature is enabled; this is executed for different
        // {FlagAndName} combinations.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_experimental_flag_implication_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"ExperimentalFlagImplicationTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        264,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"ExperimentalFlagImplicationTest".p(),
                c"TestExperimentalNotEnabled".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, FlagAndName>>())
                        .cast::<TestMetaFactory<Self, FlagAndName>>(),
                    TestMetaFactory::<Self, FlagAndName>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        264,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        ExperimentalFlagImplicationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExperimentalFlagImplicationTestTestExperimentalNotEnabledTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FlagAndName> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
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

rt::derives!(ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, base: ExperimentalFlagImplicationTest);

impl ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest {
    pub unsafe fn test_body(&self) {
        rt::object!(save_flags = SaveFlags::construct());
        FlagList::enforce_flag_implications();
        // In case unittests are executed with an unsafe flag (e.g. on PKU bots with
        // --force-memory-protection-keys), this test must take it into account.
        let already_in_unsafe = V8_FLAGS.test_only_unsafe.to_value();
        let FlagAndName { value: flag_value, name: flag_name, .. } = *WithParamInterface::<FlagAndName>::get_param();
        check_eq!(flag_value.is_null(), flag_name.is_null(), c"flag_value == nullptr == flag_name == nullptr");
        if !flag_name.is_null() {
            let mut argc: i32 = 2;
            let mut argv: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), flag_name];
            check_eq!(
                0,
                FlagList::set_flags_from_command_line(
                    argc.p(),
                    argv.p().cast(),
                    false,
                    HelpOptions::new(ExitBehavior::Exit, Ptr::null())
                ),
                c"0 == FlagList::SetFlagsFromCommandLine( &argc, const_cast<char**>(argv), false)"
            );
            rt::check!(flag_value.to_value(), v8_fatal, c"*flag_value");
            FlagList::enforce_flag_implications();
        }
        if already_in_unsafe {
            if !V8_FLAGS.test_only_unsafe.to_value() {
                fatal!(c"--test-only-unsafe was enabled and then disabled");
            }
            return;
        }
        if V8_FLAGS.test_only_unsafe.to_value() {
            if flag_value.is_null() {
                fatal!(c"--test-only-unsafe is enabled by default");
            } else {
                fatal!(c"--test-only-unsafe is implied by %s".p(), flag_name);
            }
        }
    }
}

pub static EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_experimental_flag_implication_test_test_unsafe_not_enabled_test_gtest_registering_dummy() {
    *EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest::add_to_registry();
}

impl ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest {
    #[inline]
    pub unsafe fn destroy(&self) { ExperimentalFlagImplicationTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Check that --test-only-unsafe is not enabled by default or implied by any of
        // the tested {FlagAndName} combinations.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_experimental_flag_implication_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"ExperimentalFlagImplicationTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        308,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"ExperimentalFlagImplicationTest".p(),
                c"TestUnsafeNotEnabled".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, FlagAndName>>())
                        .cast::<TestMetaFactory<Self, FlagAndName>>(),
                    TestMetaFactory::<Self, FlagAndName>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        308,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        ExperimentalFlagImplicationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExperimentalFlagImplicationTestTestUnsafeNotEnabledTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FlagAndName> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn flag_name_to_test_name_plain(p0: *mut string, p1: TestParamInfo<FlagAndName>) {
    flag_name_to_test_name(Ptr::new(p0), p1)
}

pub unsafe fn flag_name_to_test_name(ret: Ptr<string>, info: TestParamInfo<FlagAndName>) {
    *ret.m() = string::with_value(info.param.test_name, rt::zeroed!(allocator<i8>));
}

/// MVSC does not like an "#if" inside of a macro, hence define this list outside
/// of INSTANTIATE_TEST_SUITE_P.
pub unsafe fn get_flag_implication_test_variants() -> ValueArray<FlatTuple4<FlagAndName>> {
    // V8_ENABLE_WEBASSEMBLY
    values_with_4_args(
        FlagAndName { value: Ptr::null(), name: Ptr::null(), test_name: c"Default".p() },
        FlagAndName { value: V8_FLAGS.p().future.p(), name: c"--future".p(), test_name: c"Future".p() },
        FlagAndName {
            value: V8_FLAGS.p().wasm_staging.p(),
            name: c"--wasm-staging".p(),
            test_name: c"WasmStaging".p(),
        },
        FlagAndName { value: V8_FLAGS.p().harmony.p(), name: c"--harmony".p(), test_name: c"Harmony".p() },
    )
}

pub unsafe fn gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<FlagAndName>,
) {
    gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<FlagAndName>>,
) {
    if always_false() {
        make_tuple_with_2_args::<
            ValueArray<FlatTuple4<FlagAndName>>,
            Option<unsafe fn(*mut string, TestParamInfo<FlagAndName>)>,
            Ptr<ValueArray<FlatTuple4<FlagAndName>>>,
            Option<unsafe fn(*mut string, TestParamInfo<FlagAndName>)>,
            TupleFlagAndName,
        >(Ptr::to(&mut get_flag_implication_test_variants()), Some(flag_name_to_test_name_plain));
    }
    flag_name_to_test_name(ret, *info);
}

pub unsafe fn gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generator_plain(
    p0: *mut ParamGenerator<FlagAndName>,
) {
    gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generator_(
    ret: Ptr<ParamGenerator<FlagAndName>>,
) {
    get_flag_implication_test_variants().to_param_generator(ret);
}

pub static GTEST_EXPERIMENTAL_FLAG_IMPLICATION_EXPERIMENTAL_FLAG_IMPLICATION_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_experimental_flag_implication_experimental_flag_implication_test_dummy() {
    *GTEST_EXPERIMENTAL_FLAG_IMPLICATION_EXPERIMENTAL_FLAG_IMPLICATION_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_experimental_flag_implication_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"ExperimentalFlagImplicationTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        362,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"ExperimentalFlagImplication".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                Some(gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generator_plain),
                Some(gtest_experimental_flag_implication_experimental_flag_implication_test_eval_generate_name_plain),
                c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                362,
            )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagContradictionsTestResolvesContradictionsTest {
    pub base: Test,
}

rt::derives!(FlagContradictionsTestResolvesContradictionsTest, base: Test);

impl FlagContradictionsTestResolvesContradictionsTest {
    pub unsafe fn test_body(&self) {
        let mut argc: i32 = 4;
        let mut argv: [Ptr<i8>; 4] = [c"Test".p(), c"--fuzzing".p(), c"--stress-maglev".p(), c"--jitless".p()];
        FlagList::set_flags_from_command_line(
            argc.p(),
            argv.p().cast(),
            false,
            HelpOptions::new(ExitBehavior::Exit, Ptr::null()),
        );
        check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
        check_3!(V8_FLAGS.jitless, c"v8_flags.jitless");
        check_3!(V8_FLAGS.stress_maglev, c"v8_flags.stress_maglev");
        FlagList::resolve_contradictions_when_fuzzing();
        FlagList::enforce_flag_implications();
        check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
        check!(!V8_FLAGS.jitless.to_value(), c"!v8_flags.jitless");
        check_3!(V8_FLAGS.stress_maglev, c"v8_flags.stress_maglev");
    }
}

pub static FLAG_CONTRADICTIONS_TEST_RESOLVES_CONTRADICTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_contradictions_test_resolves_contradictions_test_test_info() {
    *FLAG_CONTRADICTIONS_TEST_RESOLVES_CONTRADICTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagContradictionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResolvesContradictions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 364)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 364), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 364), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagContradictionsTestResolvesContradictionsTest>(TestFactoryImpl::<FlagContradictionsTestResolvesContradictionsTest>::new_flag_contradictions_test_resolves_contradictions_test())).0).release().cast())
    };
}

impl FlagContradictionsTestResolvesContradictionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_CONTRADICTIONS_TEST_RESOLVES_CONTRADICTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagContradictionsTestResolvesContradictionsTestVtable {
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
pub struct FlagContradictionsTestResolvesNegContradictionsTest {
    pub base: Test,
}

rt::derives!(FlagContradictionsTestResolvesNegContradictionsTest, base: Test);

impl FlagContradictionsTestResolvesNegContradictionsTest {
    pub unsafe fn test_body(&self) {
        {
            let mut argc: i32 = 4;
            let mut argv: [Ptr<i8>; 4] =
                [c"Test".p(), c"--fuzzing".p(), c"--no-turbofan".p(), c"--always-osr-from-maglev".p()];
            FlagList::set_flags_from_command_line(
                argc.p(),
                argv.p().cast(),
                false,
                HelpOptions::new(ExitBehavior::Exit, Ptr::null()),
            );
            check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
            check!(!V8_FLAGS.turbofan.to_value(), c"!v8_flags.turbofan");
            check_3!(V8_FLAGS.always_osr_from_maglev, c"v8_flags.always_osr_from_maglev");
            FlagList::resolve_contradictions_when_fuzzing();
            FlagList::enforce_flag_implications();
            check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
            check!(!V8_FLAGS.turbofan.to_value(), c"!v8_flags.turbofan");
            check!(!V8_FLAGS.always_osr_from_maglev.to_value(), c"!v8_flags.always_osr_from_maglev");
            let _cmp = cmp_eq_impl_i32(V8_FLAGS.osr_from_maglev, 0);
            rt::check!(_cmp, v8_fatal, c"v8_flags.osr_from_maglev == 0");
        }
        let mut argc: i32 = 4;
        let mut argv: [Ptr<i8>; 4] = [c"Test".p(), c"--fuzzing".p(), c"--no-turbofan".p(), c"--osr-from-maglev=4".p()];
        FlagList::set_flags_from_command_line(
            argc.p(),
            argv.p().cast(),
            false,
            HelpOptions::new(ExitBehavior::Exit, Ptr::null()),
        );
        check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
        check!(!V8_FLAGS.turbofan.to_value(), c"!v8_flags.turbofan");
        let _cmp = cmp_eq_impl_i32(V8_FLAGS.osr_from_maglev, 4);
        rt::check!(_cmp, v8_fatal, c"v8_flags.osr_from_maglev == 4");
        FlagList::resolve_contradictions_when_fuzzing();
        FlagList::enforce_flag_implications();
        check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
        check!(!V8_FLAGS.turbofan.to_value(), c"!v8_flags.turbofan");
        let _cmp = cmp_eq_impl_i32(V8_FLAGS.osr_from_maglev, 0);
        rt::check!(_cmp, v8_fatal, c"v8_flags.osr_from_maglev == 0");
    }
}

pub static FLAG_CONTRADICTIONS_TEST_RESOLVES_NEG_CONTRADICTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_contradictions_test_resolves_neg_contradictions_test_test_info() {
    *FLAG_CONTRADICTIONS_TEST_RESOLVES_NEG_CONTRADICTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagContradictionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResolvesNegContradictions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 380)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 380), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 380), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagContradictionsTestResolvesNegContradictionsTest>(TestFactoryImpl::<FlagContradictionsTestResolvesNegContradictionsTest>::new_flag_contradictions_test_resolves_neg_contradictions_test())).0).release().cast())
    };
}

impl FlagContradictionsTestResolvesNegContradictionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_CONTRADICTIONS_TEST_RESOLVES_NEG_CONTRADICTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagContradictionsTestResolvesNegContradictionsTestVtable {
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

pub static SMALLER_VALUES: rt::Global<[Ptr<i8>; 4]> = rt::Global::new([
    Ptr::new(rt::EMPTY.as_ptr()),
    Ptr::new(c"--a".as_ptr()),
    Ptr::new(c"--a-b-c".as_ptr()),
    Ptr::new(c"--a_b_c".as_ptr()),
]);

pub static LARGER_VALUES: rt::Global<[Ptr<i8>; 6]> = rt::Global::new([
    Ptr::new(c"--a-c-b".as_ptr()),
    Ptr::new(c"--a_c_b".as_ptr()),
    Ptr::new(c"--a_b_d".as_ptr()),
    Ptr::new(c"--a-b-d".as_ptr()),
    Ptr::new(c"--a_b_c_d".as_ptr()),
    Ptr::new(c"--a-b-c-d".as_ptr()),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTestCompareDifferentFlagsTest {
    pub base: Test,
}

rt::derives!(FlagHelpersTestCompareDifferentFlagsTest, base: Test);

impl FlagHelpersTestCompareDifferentFlagsTest {
    pub unsafe fn test_body(&self) {
        for smaller in rt::values_in(SMALLER_VALUES.p()) {
            let mut smaller_done = false;
            while !smaller_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                        419,
                        t.shl_i8_array::<8>(Ptr::new(rt::literal(b"smaller\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_4(smaller),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !smaller_done {
                    for larger in rt::values_in(LARGER_VALUES.p()) {
                        let mut larger_done = false;
                        while !larger_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/flags/flag-definitions-unittest.cc".p(),
                                    420,
                                    t.shl_i8_array::<7>(Ptr::new(rt::literal(b"larger\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_4(larger),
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
                    smaller_done = true;
                }
            }
        }
    }
}

pub static FLAG_HELPERS_TEST_COMPARE_DIFFERENT_FLAGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_helpers_test_compare_different_flags_test_test_info() {
    *FLAG_HELPERS_TEST_COMPARE_DIFFERENT_FLAGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagHelpersTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompareDifferentFlags".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 418)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 418), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 418), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagHelpersTestCompareDifferentFlagsTest>(TestFactoryImpl::<FlagHelpersTestCompareDifferentFlagsTest>::new_flag_helpers_test_compare_different_flags_test())).0).release().cast())
    };
}

impl FlagHelpersTestCompareDifferentFlagsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_HELPERS_TEST_COMPARE_DIFFERENT_FLAGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagHelpersTestCompareDifferentFlagsTestVtable {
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

pub unsafe fn check_equal_flags(f1: Ptr<i8>, f2: Ptr<i8>) {
    check!(FlagHelpers::equal_names(f1, f2), c"FlagHelpers::EqualNames(f1, f2)");
    check!(FlagHelpers::equal_names(f2, f1), c"FlagHelpers::EqualNames(f2, f1)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpersTestCompareSameFlagsTest {
    pub base: Test,
}

rt::derives!(FlagHelpersTestCompareSameFlagsTest, base: Test);

impl FlagHelpersTestCompareSameFlagsTest {
    pub unsafe fn test_body(&self) {
        check_equal_flags(Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr()));
        check_equal_flags(c"--a".p(), c"--a".p());
        check_equal_flags(c"--a-b-c".p(), c"--a_b_c".p());
        check_equal_flags(c"--a-b-c".p(), c"--a-b-c".p());
    }
}

pub static FLAG_HELPERS_TEST_COMPARE_SAME_FLAGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_helpers_test_compare_same_flags_test_test_info() {
    *FLAG_HELPERS_TEST_COMPARE_SAME_FLAGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagHelpersTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompareSameFlags".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 432)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 432), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 432), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagHelpersTestCompareSameFlagsTest>(TestFactoryImpl::<FlagHelpersTestCompareSameFlagsTest>::new_flag_helpers_test_compare_same_flags_test())).0).release().cast())
    };
}

impl FlagHelpersTestCompareSameFlagsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_HELPERS_TEST_COMPARE_SAME_FLAGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagHelpersTestCompareSameFlagsTestVtable {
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

pub unsafe fn check_flag_invariants_plain(p0: *const string, p1: *const string) {
    check_flag_invariants(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn check_flag_invariants(s1: Ptr<string>, s2: Ptr<string>) {
    let f1 = s1.c_str();
    let f2 = s2.c_str();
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
        rt::temp!(t, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        rt::temp!(t_2, RegistrationStringDefaultRegistrationBase);
        rt::temp!(t_3, SequenceContainerOfImplI8InRangeImpl);
        rt::temp!(t_4, SequenceContainerOfImplI8InRangeImpl);
        rt::temp!(t_7, RegistrationStringRegistrationWithDomainsBase);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_registration_with_domains_base::<*const string, *const string, TupleStringBasicStringString>({
            *t.p().m() = string::with_value(c"FlagHelpersFuzzTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_5.p().m() = string::with_value(c"CheckFlagInvariants".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_5.live();
            *t_6.p().m() = string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration::<unsafe fn(*const string, *const string), DefaultRegistrationBase2<string, string>>(t_2.p(), a, a_2, t_6.live(), 448, Some(check_flag_invariants_plain));
            t_2.live().with_domains_move::<SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl, TupleStringBasicStringString, TupleStringBasicStringString, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>>(t_7.p(), {
                ascii_string(t_3.p());
                t_3.live()
            }, {
                ascii_string(t_4.p());
                t_4.live()
            });
            t_7.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagInternalsTestLookupFlagByNameTest {
    pub base: Test,
}

rt::derives!(FlagInternalsTestLookupFlagByNameTest, base: Test);

impl FlagInternalsTestLookupFlagByNameTest {
    pub unsafe fn test_body(&self) {
        check_eq!(
            0,
            strcmp(c"trace_opt".as_ptr(), find_flag_by_name(c"trace_opt".p()).name().raw()),
            c"0 == strcmp(\"trace_opt\", FindFlagByName(\"trace_opt\")->name())"
        );
        check_eq!(
            0,
            strcmp(c"trace_opt".as_ptr(), find_flag_by_name(c"trace-opt".p()).name().raw()),
            c"0 == strcmp(\"trace_opt\", FindFlagByName(\"trace-opt\")->name())"
        );
        let _cmp = cmp_eq_impl_flag(Ptr::null(), find_flag_by_name(c"trace?opt".p()));
        rt::check!(_cmp, v8_fatal, c"nullptr == FindFlagByName(\"trace?opt\")");
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_FLAG_BY_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_flag_by_name_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_FLAG_BY_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagInternalsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LookupFlagByName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 451)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 451), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 451), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagInternalsTestLookupFlagByNameTest>(TestFactoryImpl::<FlagInternalsTestLookupFlagByNameTest>::new_flag_internals_test_lookup_flag_by_name_test())).0).release().cast())
    };
}

impl FlagInternalsTestLookupFlagByNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_INTERNALS_TEST_LOOKUP_FLAG_BY_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagInternalsTestLookupFlagByNameTestVtable {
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
pub struct FlagInternalsTestLookupAllFlagsByNameTest {
    pub base: Test,
}

rt::derives!(FlagInternalsTestLookupAllFlagsByNameTest, base: Test);

impl FlagInternalsTestLookupAllFlagsByNameTest {
    pub unsafe fn test_body(&self) {
        let range = flags();
        for flag in rt::each(range.begin(), range.end()) {
            check_eq!(flag, find_flag_by_name(flag.name()), c"&flag == FindFlagByName(flag.name())");
        }
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_all_flags_by_name_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagInternalsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LookupAllFlagsByName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 457)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 457), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 457), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagInternalsTestLookupAllFlagsByNameTest>(TestFactoryImpl::<FlagInternalsTestLookupAllFlagsByNameTest>::new_flag_internals_test_lookup_all_flags_by_name_test())).0).release().cast())
    };
}

impl FlagInternalsTestLookupAllFlagsByNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagInternalsTestLookupAllFlagsByNameTestVtable {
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
pub struct FlagInternalsTestLookupAllFlagsByPointerTest {
    pub base: Test,
}

rt::derives!(FlagInternalsTestLookupAllFlagsByPointerTest, base: Test);

impl FlagInternalsTestLookupAllFlagsByPointerTest {
    pub unsafe fn test_body(&self) {
        let range = flags();
        for flag in rt::each(range.begin(), range.end()) {
            if flag.is_read_only() {
                continue;
            }
            check_eq!(flag, find_flag_by_pointer(flag.valptr), c"&flag == FindFlagByPointer(flag.valptr_)");
        }
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_POINTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_all_flags_by_pointer_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagInternalsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LookupAllFlagsByPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 463)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 463), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 463), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagInternalsTestLookupAllFlagsByPointerTest>(TestFactoryImpl::<FlagInternalsTestLookupAllFlagsByPointerTest>::new_flag_internals_test_lookup_all_flags_by_pointer_test())).0).release().cast())
    };
}

impl FlagInternalsTestLookupAllFlagsByPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_INTERNALS_TEST_LOOKUP_ALL_FLAGS_BY_POINTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagInternalsTestLookupAllFlagsByPointerTestVtable {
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
pub struct FlagInternalsTestLookupAllImplicationFlagsByNameTest {
    pub base: Test,
}

rt::derives!(FlagInternalsTestLookupAllImplicationFlagsByNameTest, base: Test);

impl FlagInternalsTestLookupAllImplicationFlagsByNameTest {
    pub unsafe fn test_body(&self) {
        let range = flags();
        for flag in rt::each(range.begin(), range.end()) {
            check_eq!(
                flag,
                find_implication_flag_by_name(flag.name()),
                c"&flag == FindImplicationFlagByName(flag.name())"
            );
            rt::object!(string, mut name_with_suffix = add_string(Ptr::to(&mut rt::scoped(string::with_value(flag.name(), rt::zeroed!(allocator<i8>))).0), c" < 3".p()));
            check_eq!(
                flag,
                find_implication_flag_by_name(name_with_suffix.c_str()),
                c"&flag == FindImplicationFlagByName(name_with_suffix.c_str())"
            );
        }
    }
}

pub static FLAG_INTERNALS_TEST_LOOKUP_ALL_IMPLICATION_FLAGS_BY_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_lookup_all_implication_flags_by_name_test_test_info() {
    *FLAG_INTERNALS_TEST_LOOKUP_ALL_IMPLICATION_FLAGS_BY_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagInternalsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LookupAllImplicationFlagsByName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 470)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 470), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 470), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagInternalsTestLookupAllImplicationFlagsByNameTest>(TestFactoryImpl::<FlagInternalsTestLookupAllImplicationFlagsByNameTest>::new_flag_internals_test_lookup_all_implication_flags_by_name_test())).0).release().cast())
    };
}

impl FlagInternalsTestLookupAllImplicationFlagsByNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_INTERNALS_TEST_LOOKUP_ALL_IMPLICATION_FLAGS_BY_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagInternalsTestLookupAllImplicationFlagsByNameTestVtable {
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
pub struct FlagInternalsTestImplicationOrderShouldNotMatterTest {
    pub base: Test,
}

rt::derives!(FlagInternalsTestImplicationOrderShouldNotMatterTest, base: Test);

impl FlagInternalsTestImplicationOrderShouldNotMatterTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.testing_bool_flag_c.set(true);
        FlagList::enforce_flag_implications();
        check_3!(V8_FLAGS.testing_bool_flag_c, c"v8_flags.testing_bool_flag_C");
        check!(!V8_FLAGS.testing_bool_flag_b.to_value(), c"!v8_flags.testing_bool_flag_B");
        check!(!V8_FLAGS.testing_bool_flag_a.to_value(), c"!v8_flags.testing_bool_flag_A");
    }
}

pub static FLAG_INTERNALS_TEST_IMPLICATION_ORDER_SHOULD_NOT_MATTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_internals_test_implication_order_should_not_matter_test_test_info() {
    *FLAG_INTERNALS_TEST_IMPLICATION_ORDER_SHOULD_NOT_MATTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagInternalsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ImplicationOrderShouldNotMatter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 478)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 478), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 478), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagInternalsTestImplicationOrderShouldNotMatterTest>(TestFactoryImpl::<FlagInternalsTestImplicationOrderShouldNotMatterTest>::new_flag_internals_test_implication_order_should_not_matter_test())).0).release().cast())
    };
}

impl FlagInternalsTestImplicationOrderShouldNotMatterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_INTERNALS_TEST_IMPLICATION_ORDER_SHOULD_NOT_MATTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagInternalsTestImplicationOrderShouldNotMatterTestVtable {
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
pub struct FlagDefinitionsTestFlagValueSetChecksContradictionsTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFlagValueSetChecksContradictionsTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFlagValueSetChecksContradictionsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(save_flags = SaveFlags::construct());
        V8_FLAGS.flag_processing_mode.set(c"abort-on-error".p());
        {
            rt::object!(inner_save = SaveFlags::construct());
            V8_FLAGS.testing_bool_flag.set(true);
            // Setting the same boolean value again is allowed.
            V8_FLAGS.testing_bool_flag.set(true);
            // Setting a contradictory boolean value fails.
            assert_death_if_supported!(
                V8_FLAGS.testing_bool_flag.set(false),
                c"Command-line provided flag --testing-bool-flag specified as both true and false".p(),
                jump,
                c"v8_flags.testing_bool_flag.Set(false)",
                c"../../test/unittests/flags/flag-definitions-unittest.cc",
                498
            );
            // Overwriting bypasses contradiction checks.
            V8_FLAGS.testing_bool_flag.overwrite(false);
            check!(!V8_FLAGS.testing_bool_flag.to_value(), c"!v8_flags.testing_bool_flag");
        }
        // {SaveFlags} and {FlagScope} restore flag metadata, so setting the flag to
        // different values across sequential scopes succeeds.
        {
            rt::object!(scope = FlagScope::<bool>::construct(V8_FLAGS.p().testing_bool_flag.p(), false));
            check!(!V8_FLAGS.testing_bool_flag.to_value(), c"!v8_flags.testing_bool_flag");
        }
        rt::object!(scope = FlagScope::<bool>::construct(V8_FLAGS.p().testing_bool_flag.p(), true));
        check_3!(V8_FLAGS.testing_bool_flag, c"v8_flags.testing_bool_flag");
    }
}

pub static FLAG_DEFINITIONS_TEST_FLAG_VALUE_SET_CHECKS_CONTRADICTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_flag_value_set_checks_contradictions_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FLAG_VALUE_SET_CHECKS_CONTRADICTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlagValueSetChecksContradictions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 486)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 486), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 486), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFlagValueSetChecksContradictionsTest>(TestFactoryImpl::<FlagDefinitionsTestFlagValueSetChecksContradictionsTest>::new_flag_definitions_test_flag_value_set_checks_contradictions_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestFlagValueSetChecksContradictionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FLAG_VALUE_SET_CHECKS_CONTRADICTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestFlagValueSetChecksContradictionsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.test_only_unsafe.to_value() {
            // Unittests were invoked with an explicit unsafe flag (e.g. PKU bots with
            // --force-memory-protection-keys).
            return;
        }
        {
            rt::object!(save_flags = SaveFlags::construct());
            V8_FLAGS.expose_trigger_failure.set(true);
            FlagList::enforce_flag_implications();
            check_3!(V8_FLAGS.expose_trigger_failure, c"v8_flags.expose_trigger_failure");
            check_3!(V8_FLAGS.test_only_unsafe, c"v8_flags.test_only_unsafe");
        }
        {
            rt::object!(save_flags = SaveFlags::construct());
            V8_FLAGS.wasm_bounds_checks.set(false);
            FlagList::enforce_flag_implications();
            check!(!V8_FLAGS.wasm_bounds_checks.to_value(), c"!v8_flags.wasm_bounds_checks");
            check_3!(V8_FLAGS.test_only_unsafe, c"v8_flags.test_only_unsafe");
        }
        {
            rt::object!(save_flags = SaveFlags::construct());
            V8_FLAGS.gc_fake_mmap.set(c"/tmp/foo".p());
            FlagList::enforce_flag_implications();
            check_eq!(
                0,
                strcmp(V8_FLAGS.gc_fake_mmap.to_value().raw(), c"/tmp/foo".as_ptr()),
                c"0 == strcmp(v8_flags.gc_fake_mmap, \"/tmp/foo\")"
            );
            check_3!(V8_FLAGS.test_only_unsafe, c"v8_flags.test_only_unsafe");
        }
        {
            // Test conditional DISALLOW_UNSAFE_FLAG_IF: a non-default valid stack size
            // should not imply --test-only-unsafe, but an invalid one should.
            rt::object!(save_flags = SaveFlags::construct());
            V8_FLAGS.stack_size.set(100);
            FlagList::enforce_flag_implications();
            let _cmp = cmp_eq_impl_i32_flag_value(100, V8_FLAGS.stack_size);
            rt::check!(_cmp, v8_fatal, c"100 == v8_flags.stack_size");
            check!(!V8_FLAGS.test_only_unsafe.to_value(), c"!v8_flags.test_only_unsafe");
        }
        rt::object!(save_flags = SaveFlags::construct());
        V8_FLAGS.stack_size.set(40);
        FlagList::enforce_flag_implications();
        let _cmp = cmp_eq_impl_i32_flag_value(40, V8_FLAGS.stack_size);
        rt::check!(_cmp, v8_fatal, c"40 == v8_flags.stack_size");
        check_3!(V8_FLAGS.test_only_unsafe, c"v8_flags.test_only_unsafe");
    }
}

pub static FLAG_DEFINITIONS_TEST_UNSAFE_FLAG_IMPLIES_TEST_ONLY_UNSAFE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_unsafe_flag_implies_test_only_unsafe_test_test_info() {
    *FLAG_DEFINITIONS_TEST_UNSAFE_FLAG_IMPLIES_TEST_ONLY_UNSAFE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnsafeFlagImpliesTestOnlyUnsafe".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 515)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 515), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest>(TestFactoryImpl::<FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest>::new_flag_definitions_test_unsafe_flag_implies_test_only_unsafe_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_UNSAFE_FLAG_IMPLIES_TEST_ONLY_UNSAFE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestUnsafeFlagImpliesTestOnlyUnsafeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest {
    pub unsafe fn test_body(&self) {
        {
            // Setting --disallow-unsafe-flags alone should not imply --fuzzing.
            rt::object!(save_flags = SaveFlags::construct());
            V8_FLAGS.disallow_unsafe_flags.set(true);
            FlagList::enforce_flag_implications();
            check_3!(V8_FLAGS.disallow_unsafe_flags, c"v8_flags.disallow_unsafe_flags");
            check!(!V8_FLAGS.fuzzing.to_value(), c"!v8_flags.fuzzing");
        }
        // Setting --fuzzing should imply --disallow-unsafe-flags and reset unsafe
        // flags to their defaults without aborting.
        rt::object!(save_flags = SaveFlags::construct());
        let str_ = c"--fuzzing --mock-arraybuffer-allocator --gc-fake-mmap=/tmp/x --csa-trap-on-node=stub,1 --wasm-max-code-space-size-mb=2000 --expose-trigger-failure --stack-size=40".p();
        check_eq!(
            0,
            FlagList::set_flags_from_string(str_, rt::strlen(str_)),
            c"0 == FlagList::SetFlagsFromString(str, strlen(str))"
        );
        FlagList::resolve_contradictions_when_fuzzing();
        FlagList::enforce_flag_implications();
        check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
        check_3!(V8_FLAGS.disallow_unsafe_flags, c"v8_flags.disallow_unsafe_flags");
        check!(!V8_FLAGS.mock_arraybuffer_allocator.to_value(), c"!v8_flags.mock_arraybuffer_allocator");
        check_eq!(
            0,
            strcmp(c"/tmp/__v8_gc__".as_ptr(), V8_FLAGS.gc_fake_mmap.to_value().raw()),
            c"0 == strcmp(\"/tmp/__v8_gc__\", v8_flags.gc_fake_mmap)"
        );
        let _cmp = cmp_eq_impl_str(Ptr::null(), V8_FLAGS.csa_trap_on_node);
        rt::check!(_cmp, v8_fatal, c"nullptr == v8_flags.csa_trap_on_node");
        let _cmp =
            cmp_eq_impl_u32_flag_value(DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB, V8_FLAGS.wasm_max_code_space_size_mb);
        rt::check!(_cmp, v8_fatal, c"kDefaultMaxWasmCodeSpaceSizeMb == v8_flags.wasm_max_code_space_size_mb");
        check!(!V8_FLAGS.expose_trigger_failure.to_value(), c"!v8_flags.expose_trigger_failure");
        let _cmp = cmp_eq_impl_i32_flag_value(984, V8_FLAGS.stack_size);
        rt::check!(_cmp, v8_fatal, c"984 == v8_flags.stack_size");
        check!(!V8_FLAGS.test_only_unsafe.to_value(), c"!v8_flags.test_only_unsafe");
    }
}

pub static FLAG_DEFINITIONS_TEST_FUZZING_IMPLIES_DISALLOW_UNSAFE_FLAGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_fuzzing_implies_disallow_unsafe_flags_test_test_info() {
    *FLAG_DEFINITIONS_TEST_FUZZING_IMPLIES_DISALLOW_UNSAFE_FLAGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzingImpliesDisallowUnsafeFlags".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 562)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 562), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 562), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest>(TestFactoryImpl::<FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest>::new_flag_definitions_test_fuzzing_implies_disallow_unsafe_flags_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_FUZZING_IMPLIES_DISALLOW_UNSAFE_FLAGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestFuzzingImpliesDisallowUnsafeFlagsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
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
pub struct FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest {
    pub base: FlagDefinitionsTest,
}

rt::derives!(FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest, base: FlagDefinitionsTest);

impl FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(save_flags = SaveFlags::construct());
        V8_FLAGS.correctness_fuzzer_suppressions.set(true);
        FlagList::enforce_flag_implications();
        check_3!(V8_FLAGS.correctness_fuzzer_suppressions, c"v8_flags.correctness_fuzzer_suppressions");
        check_3!(V8_FLAGS.developer_only_features, c"v8_flags.developer_only_features");
    }
}

pub static FLAG_DEFINITIONS_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_IS_DEVELOPER_ONLY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_flag_definitions_test_correctness_fuzzer_suppressions_is_developer_only_test_test_info() {
    *FLAG_DEFINITIONS_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_IS_DEVELOPER_ONLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FlagDefinitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CorrectnessFuzzerSuppressionsIsDeveloperOnly".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 609)).0), get_type_id_flag_definitions_test(), SuiteApiResolver::<FlagDefinitionsTest>::get_set_up_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 609), SuiteApiResolver::<FlagDefinitionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/flags/flag-definitions-unittest.cc".p(), 609), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest>(TestFactoryImpl::<FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest>::new_flag_definitions_test_correctness_fuzzer_suppressions_is_developer_only_test())).0).release().cast())
    };
}

impl FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FlagDefinitionsTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(FLAG_DEFINITIONS_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_IS_DEVELOPER_ONLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FlagDefinitionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FlagDefinitionsTestCorrectnessFuzzerSuppressionsIsDeveloperOnlyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FlagDefinitionsTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
