// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.cc, third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::imports::{abort, construct_with_file_and_warning_tag, exit, getenv, shl_string_view, stderr, str_cat_with_c};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::functional::function_6;
use crate::lib::memory::{UniquePtrDeathTest, UniquePtrFuzzTestFuzzer, allocator};
use crate::lib::optional::{OptionalStorageBaseStringBasicString, OptionalStringBasicString};
use crate::lib::string::{CharTraitsI8, basic_string, eq};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorTestInfoPtrAllocator};
use crate::src::compiler::js_operator;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_io_file;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::corpus_database::CorpusDatabase;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    for_each_test, get_set_up_test_suite, get_tear_down_test_suite,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl, RunMode, Runtime, regression_test_name_for_crashing_input,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EmptyTestEventListener, RegisterTest, Test, TestEventListeners, TestInfo,
    TestSetupShouldBeSpelledSetUp, TestSuite, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::ExitedWithCode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{TestPartResult, TestPartResultType};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteRegistry;
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, get_bool_assertion_failure_message};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, in_death_test_child,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestTestAdaptor {
    pub base: Test,
    pub test: *mut FuzzTest,
    pub argc: *mut i32,
    pub argv: *mut *mut *mut i8,
    pub configuration: Configuration,
}

impl GTestTestAdaptor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const G_TEST_TEST_ADAPTOR_VTABLE.0.0.slots as *const rt::Table;
        Configuration::destroy(&raw mut (*this).configuration);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        test: *mut FuzzTest,
        argc: *mut i32,
        argv: *mut *mut *mut i8,
        configuration: *mut Configuration,
    ) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const G_TEST_TEST_ADAPTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
        (*this).argc = argc;
        (*this).argv = argv;
        Configuration::construct_move(&raw mut (*this).configuration, configuration);
    }

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        Test::record_property(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"fuzz_test".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"true".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        rt::scoped!(UniquePtrFuzzTestFuzzer, test = FuzzTest::make((*this).test));
        {
            rt::temp!(t, VectorStringAllocator);
            Self::get_fuzz_tests_in_current_shard(t.p(), this);
            VectorStringAllocator::assign_move_move(
                &raw mut (*this).configuration.fuzz_tests_in_current_shard,
                t.live(),
            );
        }
        // We replay a reproducer in the same process to help debugging when
        // (1) we're replaying a single reproducer and (2) we're running locally.
        let running_locally = getenv(c"FUZZTEST_RUNNING_UNDER_CI".as_ptr()).is_null();
        (*this).configuration.replay_in_single_process = OptionalStorageBaseStringBasicString::has_value_2(
            &raw const (*this).configuration.crashing_input_to_reproduce.base.base.base.base.base,
        ) && UnitTest::test_to_run_count(UnitTest::get_instance())
            == 1
            && running_locally;
        if matches!(Runtime::run_mode(Runtime::instance()), RunMode::UnitTest) {
            // In "bug reproduction" mode, sometimes we need to reproduce multiple
            // bugs, i.e., run multiple tests that lead to a crash.

            // EXPECT_EXIT is required in the death-test subprocess, but in
            // the subprocess there's only one test to run.
            let needs_subprocess = OptionalStorageBaseStringBasicString::has_value_2(
                &raw const (*this).configuration.crashing_input_to_reproduce.base.base.base.base.base,
            ) && (!(*this).configuration.replay_in_single_process || in_death_test_child());
            if needs_subprocess {
                function_6::assign_move_test_body_closure(
                    &raw mut (*this).configuration.preprocess_crash_reproducing,
                    &mut GTestTestAdaptorTestBodyClosure { _empty: 0 },
                );
                // `run_in_unit_test_mode` is supposed to fail and we wish to show the
                // failure to the user. Directly running the test would terminate the
                // process and using `EXPECT_DEATH` causes the test to pass. We use
                // `EXPECT_EXIT` so that the test exit unsuccessfully, meaning that the
                // test below fails without terminating the process.

                loop {
                    if jump == 0 && always_true() {
                        let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                        if {
                            rt::temp!(t, MatcherString);
                            !DeathTest::create(c"(test->RunInUnitTestMode(configuration_), void( R\"( FuzzTest failure! Please see 'actual message' below for the crash report. )\"), std::exit(0))".as_ptr(), {
                                make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                                t.live()
                            }, c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h".as_ptr(), 83, &raw mut gtest_dt)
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
                                    if {
                                        let mut t = rt::room!(ExitedWithCode);
                                        !DeathTestImpl::passed(
                                            gtest_dt as *mut DeathTestImpl,
                                            ExitedWithCode::call(
                                                {
                                                    ExitedWithCode::construct(&raw mut t, 0);
                                                    &raw mut t
                                                },
                                                ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest),
                                            ),
                                        )
                                    } {
                                        jump = 1;
                                        continue;
                                    }
                                }
                                TestRole::EXECUTE_TEST => {
                                    let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                    if always_true() {
                                        let object = test.arrow();
                                        FuzzTestFuzzerImpl::run_in_unit_test_mode(
                                            object as *mut FuzzTestFuzzerImpl,
                                            &raw const (*this).configuration,
                                        );
                                        exit(0);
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
                                TestPartResultType::NonFatalFailure,
                                c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h".as_ptr(),
                                83,
                                DeathTest::last_message(),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                    break;
                }
            } else {
                {
                    let object = test.arrow();
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                FuzzTestFuzzerImpl::run_in_unit_test_mode(
                                    object as *mut FuzzTestFuzzerImpl,
                                    &raw const (*this).configuration
                                ) || Runtime::skipping_requested(Runtime::instance())
                            ),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl_i8_array::<83>(t.live(), rt::literal(b"Failure(s) found in the unit-test mode - please see the test log for more details.\0")) as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h"
                                        .as_ptr(),
                                    __size: 69,
                                    _of: std::marker::PhantomData,
                                },
                                89,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"test->RunInUnitTestMode(configuration_) || Runtime::instance().skipping_requested()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        } else {
            // TODO(b/245753736): Consider using `tolerate_failure` when FuzzTest can
            // tolerate crashes in fuzzing mode.
            {
                let object = test.arrow();
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            FuzzTestFuzzerImpl::run_in_fuzzing_mode(
                                object as *mut FuzzTestFuzzerImpl,
                                (*this).argc,
                                (*this).argv,
                                &raw const (*this).configuration
                            ) || Runtime::skipping_requested(Runtime::instance())
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl_i8_array::<81>(
                            t.live(),
                            rt::literal(
                                b"Failure(s) found in the fuzzing mode - please see the test log for more details.\0",
                            ),
                        ) as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h"
                                    .as_ptr(),
                                __size: 69,
                                _of: std::marker::PhantomData,
                            },
                            97,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"test->RunInFuzzingMode(argc_, argv_, configuration_) || Runtime::instance().skipping_requested()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestTestAdaptorTestBodyClosure {
    pub _empty: u8,
}

impl GTestTestAdaptorTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // EXPECT_EXIT disables event forwarding in gtest and as a result,
        // EXPECT/ASSERT-s are disabled. Here, we overwrite this option.
        TestEventListeners::suppress_event_forwarding(UnitTest::listeners(UnitTest::get_instance()), false);
    }
}

impl GTestTestAdaptor {
    #[inline]
    pub unsafe fn set_up_test_suite() {
        let set_up_test_suite = get_set_up_test_suite(basic_string_view::<i8, CharTraitsI8>::from_s(TestSuite::name(
            UnitTest::current_test_suite(UnitTest::get_instance()),
        )));
        if !set_up_test_suite.is_none() {
            rt::known(set_up_test_suite)();
        }
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        let tear_down_test_suite = get_tear_down_test_suite(basic_string_view::<i8, CharTraitsI8>::from_s(
            TestSuite::name(UnitTest::current_test_suite(UnitTest::get_instance())),
        ));
        if !tear_down_test_suite.is_none() {
            rt::known(tear_down_test_suite)();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestTestAdaptorVtable {
    pub destroy: unsafe fn(*mut GTestTestAdaptor),
    pub delete: unsafe fn(*mut GTestTestAdaptor),
    pub set_up: unsafe fn(*mut GTestTestAdaptor),
    pub tear_down: unsafe fn(*mut GTestTestAdaptor),
    pub test_body: unsafe fn(*mut GTestTestAdaptor),
    pub setup: unsafe fn(*mut GTestTestAdaptor) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static G_TEST_TEST_ADAPTOR_VTABLE: rt::Const<(rt::VTable<GTestTestAdaptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GTestTestAdaptorVtable {
            destroy: GTestTestAdaptor::destroy,
            delete: |p0| unsafe {
                GTestTestAdaptor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GTestTestAdaptor::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call for GTestTestAdaptorTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { GTestTestAdaptorTestBodyClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestEventListener {
    pub base: EmptyTestEventListener,
}

impl GTestEventListener {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: EmptyTestEventListener::new() };
        this.base.base.vptr = &raw const G_TEST_EVENT_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmptyTestEventListener::destroy(this as *mut EmptyTestEventListener); }

    #[inline]
    pub unsafe fn on_test_part_result(this: *mut Self, test_part_result: *const TestPartResult) {
        if !TestPartResult::failed(test_part_result) {
            return;
        }
        let runtime = Runtime::instance();
        if !Runtime::reporter_enabled(runtime) {
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"GoogleTest assertion failure".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Runtime::set_crash_type_if_unset(runtime, t.live());
        }
        if matches!(Runtime::run_mode(runtime), RunMode::Fuzz) {
            if Runtime::should_terminate_on_non_fatal_failure(runtime) {
                // The SIGABRT will trigger a report.
                abort();
            }
        } else {
            // Otherwise, we report it manually.
            Runtime::print_report_on_default_sink(runtime);
        }
        Runtime::set_external_failure_detected(runtime, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestEventListenerVtable {
    pub destroy: unsafe fn(*mut GTestEventListener),
    pub delete: unsafe fn(*mut GTestEventListener),
    pub on_test_program_start: unsafe fn(*mut GTestEventListener, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut GTestEventListener, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut GTestEventListener, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut GTestEventListener, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut GTestEventListener, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut GTestEventListener, *const TestSuite),
    pub on_test_start: unsafe fn(*mut GTestEventListener, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut GTestEventListener, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut GTestEventListener, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut GTestEventListener, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut GTestEventListener, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut GTestEventListener, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut GTestEventListener, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut GTestEventListener, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut GTestEventListener, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut GTestEventListener, *const UnitTest),
}

pub static G_TEST_EVENT_LISTENER_VTABLE: rt::Const<(rt::VTable<GTestEventListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GTestEventListenerVtable {
            destroy: GTestEventListener::destroy,
            delete: |p0| unsafe {
                GTestEventListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_program_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_iteration_start: |p0, p1, p2| unsafe {
                EmptyTestEventListener::on_test_iteration_start(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            on_environments_set_up_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_set_up_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_set_up_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_set_up_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_suite_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_suite_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_case_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_case_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_disabled: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_disabled(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_part_result: GTestEventListener::on_test_part_result,
            on_test_end: |p0, p1| unsafe { EmptyTestEventListener::on_test_end(p0 as *mut EmptyTestEventListener, p1) },
            on_test_suite_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_suite_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_case_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_case_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_tear_down_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_tear_down_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_tear_down_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_tear_down_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_iteration_end: |p0, p1, p2| unsafe {
                EmptyTestEventListener::on_test_iteration_end(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            on_test_program_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_program_end(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl GTestTestAdaptor {
    pub unsafe fn get_fuzz_tests_in_current_shard(ret: *mut VectorStringAllocator, this: *const Self) {
        *ret = VectorStringAllocator::new();
        let _result = rt::guard(ret);
        {
            rt::object!(VectorTestInfoPtrAllocator, range = get_registered_tests());
            for test in
                rt::values(VectorTestInfoPtrAllocator::begin(range).__i, VectorTestInfoPtrAllocator::end(range).__i)
            {
                if !TestInfo::should_run(test) {
                    continue;
                }
                if TestInfo::is_in_another_shard(test) {
                    continue;
                }
                for fuzztest in rt::each(
                    VectorStringAllocator::begin_const(&raw const (*this).configuration.fuzz_tests).__i,
                    VectorStringAllocator::end_const(&raw const (*this).configuration.fuzz_tests).__i,
                ) {
                    if {
                        let mut t = rt::room!(AlphaNum);
                        let mut t_2 = rt::room!(AlphaNum);
                        let mut t_3 = rt::room!(AlphaNum);
                        rt::temp!(t_4, basic_string<i8>);
                        str_cat_with_c(
                            t_4.p(),
                            {
                                t = AlphaNum::new(TestInfo::test_suite_name(test));
                                &raw const t
                            },
                            {
                                t_2 = AlphaNum::new(c".".as_ptr());
                                &raw const t_2
                            },
                            {
                                t_3 = AlphaNum::new(TestInfo::name(test));
                                &raw const t_3
                            },
                        );
                        eq(fuzztest, t_4.live())
                    } {
                        VectorStringAllocator::push_back_string_basic_string_2(ret, fuzztest);
                        break;
                    }
                }
            }
        }
        core::mem::forget(_result);
    }
}

pub unsafe fn register_fuzz_test_as_g_test<T: Copy>(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
    crashing_input_path: basic_string_view<i8, CharTraitsI8>,
) where
    *const i8: RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>,
{
    rt::local!(fixture_factory, RegisterFuzzTestAsGTestClosure<T>);
    (*fixture_factory).argc = argc;
    (*fixture_factory).argv = argv;
    (*fixture_factory).test = test;
    Configuration::construct_copy(&raw mut (*fixture_factory).configuration, configuration);
    let _fixture_factory = rt::guard(fixture_factory);
    if crashing_input_path.empty() {
        {
            rt::temp!(t, RegisterFuzzTestAsGTestClosure<T>);
            <*const i8 as RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>>::register_test(
                <basic_string<i8>>::c_str(FuzzTest::suite_name(test)),
                <basic_string<i8>>::c_str(FuzzTest::test_name(test)),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                <basic_string<i8>>::c_str(FuzzTest::file(test)),
                FuzzTest::line(test),
                {
                    RegisterFuzzTestAsGTestClosure::<T>::construct_move(t.p(), fixture_factory);
                    t.live()
                },
            );
        }
        return;
    }
    rt::object!(
        StatusOr<basic_string<i8>>,
        regression_test_name = regression_test_name_for_crashing_input(
            <basic_string<i8>>::to_string_view(FuzzTest::test_name(test)),
            crashing_input_path
        )
    );
    if !<StatusOr<basic_string<i8>>>::ok(regression_test_name) {
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_warning_tag(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.cc".as_ptr(),
                63,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_v_2::<*const Status>(
                LogMessage::shl_i8::<9>(
                    LogMessage::shl_i8::<45>(
                        shl_string_view(
                            LogMessage::shl_i8::<55>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"Failed to get regression test name for crashing input \0"),
                            ),
                            crashing_input_path,
                        ),
                        rt::literal(b". Not registering a regression test for it. \0"),
                    ),
                    rt::literal(b"Status: \0"),
                ),
                <StatusOr<basic_string<i8>>>::status(regression_test_name),
            ));
        }
        return;
    }
    {
        rt::temp!(t, RegisterFuzzTestAsGTestClosure<T>);
        <*const i8 as RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>>::register_test(
            <basic_string<i8>>::c_str(FuzzTest::suite_name(test)),
            <basic_string<i8>>::c_str(OperatorBase::<basic_string<i8>>::arrow(
                regression_test_name as *const OperatorBase<basic_string<i8>>,
            )),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            <basic_string<i8>>::c_str(FuzzTest::file(test)),
            FuzzTest::line(test),
            {
                RegisterFuzzTestAsGTestClosure::<T>::construct_move(t.p(), fixture_factory);
                t.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFuzzTestAsGTestClosure<T> {
    pub argc: *mut i32,
    pub argv: *mut *mut *mut i8,
    pub test: *mut FuzzTest,
    pub configuration: Configuration,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> RegisterFuzzTestAsGTestClosure<T> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).argc = (*p1).argc;
        (*this).argv = (*p1).argv;
        (*this).test = (*p1).test;
        Configuration::construct_move(&raw mut (*this).configuration, &raw mut (*p1).configuration);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Configuration::destroy(&raw mut (*this).configuration); }
}

impl RegisterFuzzTestAsGTestClosure<Test> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut Test {
        rt::temp!(t, Configuration);
        let p = rt::operator_new(size_of::<GTestTestAdaptor>()) as *mut GTestTestAdaptor;
        GTestTestAdaptor::construct(p, (*this).test, (*this).argc, (*this).argv, {
            Configuration::construct_move(t.p(), &raw mut (*this).configuration);
            t.live()
        });
        p as *mut Test
    }
}

impl RegisterFuzzTestAsGTestClosure<GTestTestAdaptor> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut GTestTestAdaptor {
        rt::temp!(t, Configuration);
        let p = rt::operator_new(size_of::<GTestTestAdaptor>()) as *mut GTestTestAdaptor;
        GTestTestAdaptor::construct(p, (*this).test, (*this).argc, (*this).argv, {
            Configuration::construct_move(t.p(), &raw mut (*this).configuration);
            t.live()
        });
        p
    }
}

impl<T: Copy> rt::Destroy for RegisterFuzzTestAsGTestClosure<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterFuzzTestAsGTestClosure<T>) {
        RegisterFuzzTestAsGTestClosure::<T>::destroy(this)
    }
}

pub unsafe fn register_separate_regression_test_for_each_crashing_input<T: Copy>(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
) where
    *const i8: RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>,
{
    if !(*configuration).reproduce_findings_as_separate_tests {
        return;
    }
    rt::object!(corpus_database = CorpusDatabase::construct(configuration));
    rt::local!(crash_inputs, VectorStringAllocator);
    {
        rt::temp!(t, basic_string<i8>);
        FuzzTest::full_name(t.p(), test);
        CorpusDatabase::get_crashing_inputs_if_any(
            crash_inputs,
            corpus_database,
            <basic_string<i8>>::to_string_view(t.live()),
        );
    }
    let _crash_inputs = rt::guard(crash_inputs);
    for input in rt::each(
        VectorStringAllocator::begin_const(crash_inputs).__i,
        VectorStringAllocator::end_const(crash_inputs).__i,
    ) {
        rt::object!(updated_configuration = Configuration::construct_copy(configuration));
        OptionalStringBasicString::assign_v_string::<*const basic_string<i8>>(
            &raw mut (*updated_configuration).crashing_input_to_reproduce,
            input,
        );
        register_fuzz_test_as_g_test::<T>(
            argc,
            argv,
            test,
            updated_configuration,
            <basic_string<i8>>::to_string_view(input),
        );
    }
}

pub unsafe fn register_tests<T: Copy>(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
) where
    *const i8: RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>,
{
    register_fuzz_test_as_g_test::<T>(
        argc,
        argv,
        test,
        configuration,
        basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
    );
    register_separate_regression_test_for_each_crashing_input::<T>(argc, argv, test, configuration);
}

/// Registers FUZZ_TEST as GoogleTest TEST-s.
pub unsafe fn register_fuzz_tests_as_google_tests(
    mut argc: *mut i32,
    mut argv: *mut *mut *mut i8,
    configuration: *const Configuration,
) {
    for_each_test(FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new::<
        *mut RegisterFuzzTestsAsGoogleTestsClosure,
        RegisterFuzzTestsAsGoogleTestsClosure,
    >(&mut RegisterFuzzTestsAsGoogleTestsClosure {
        argc: &raw mut argc,
        argv: &raw mut argv,
        configuration,
    }));
    TestEventListeners::append(
        UnitTest::listeners(UnitTest::get_instance()),
        &raw mut (*rt::new_at(
            rt::operator_new(size_of::<GTestEventListener>()) as *mut GTestEventListener,
            GTestEventListener::new(),
        ))
        .base
        .base,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFuzzTestsAsGoogleTestsClosure {
    pub argc: *mut *mut i32,
    pub argv: *mut *mut *mut *mut i8,
    pub configuration: *const Configuration,
}

impl RegisterFuzzTestsAsGoogleTestsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut FuzzTest) {
        if FuzzTest::uses_fixture(test) {
            register_tests::<GTestTestAdaptor>(*(*this).argc, *(*this).argv, test, (*this).configuration);
        } else {
            register_tests::<Test>(*(*this).argc, *(*this).argv, test, (*this).configuration);
        }
    }
}

impl js_operator::Call<*mut FuzzTest, FuzzTest, 0, 0, ()> for RegisterFuzzTestsAsGoogleTestsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, test: *mut FuzzTest) { RegisterFuzzTestsAsGoogleTestsClosure::call(this, test) }
}

/// A singleton validator class with Run() called when GoogleTest begins to run
/// the tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestListingModeValidator {
    pub listing_mode: bool,
}

impl FuzzTestListingModeValidator {
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        if (*this).listing_mode {
            // Since init_fuzz_test calls std::exit after listing the fuzz tests, we
            // would not reach here if init_fuzz_test is called before.
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c"[!] --list_fuzz_tests not handled by InitFuzzTest - fuzz tests would not be listed even if defined.\n".as_ptr()));
            exit(0);
        }
    }

    #[inline]
    pub unsafe fn set_listing_mode(this: *mut Self, listing_mode: bool) { (*this).listing_mode = listing_mode; }

    #[inline]
    pub unsafe fn get_instance() -> *mut Self {
        if GET_INSTANCE_INSTANCE_GUARD.begin() {
            *GET_INSTANCE_INSTANCE.p() = GetInstanceClosure::call(&GetInstanceClosure { _empty: 0 });
            GET_INSTANCE_INSTANCE_GUARD.end();
        }
        *GET_INSTANCE_INSTANCE.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetInstanceClosure {
    pub _empty: u8,
}

impl GetInstanceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut FuzzTestListingModeValidator {
        FuzzTestListingModeValidator::register_google_test_listener(
            FUZZ_TEST_LISTING_MODE_VALIDATOR_GET_INSTANCE_INSTANCE.p(),
        );
        FUZZ_TEST_LISTING_MODE_VALIDATOR_GET_INSTANCE_INSTANCE.p()
    }
}

pub static GET_INSTANCE_INSTANCE: rt::Global<*mut FuzzTestListingModeValidator> = rt::Global::zeroed();

pub static GET_INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static FUZZ_TEST_LISTING_MODE_VALIDATOR_GET_INSTANCE_INSTANCE: rt::Global<FuzzTestListingModeValidator> =
    rt::Global::zeroed();

/// The proxy GoogleTest listener that calls the validator, needed as a separate
/// class since GoogleTest takes the life-time of the listener.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidatorProxyListener {
    pub base: EmptyTestEventListener,
    pub validator: *mut FuzzTestListingModeValidator,
}

impl ValidatorProxyListener {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmptyTestEventListener::destroy(this as *mut EmptyTestEventListener); }

    #[inline]
    pub unsafe fn on_test_program_start(this: *mut Self, unit_test: *const UnitTest) {
        FuzzTestListingModeValidator::run((*this).validator);
    }

    #[inline]
    pub unsafe fn new(validator: *mut FuzzTestListingModeValidator) -> Self {
        let mut this = Self { base: EmptyTestEventListener::new(), validator };
        this.base.base.vptr = &raw const VALIDATOR_PROXY_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidatorProxyListenerVtable {
    pub destroy: unsafe fn(*mut ValidatorProxyListener),
    pub delete: unsafe fn(*mut ValidatorProxyListener),
    pub on_test_program_start: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut ValidatorProxyListener, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub on_test_start: unsafe fn(*mut ValidatorProxyListener, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut ValidatorProxyListener, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut ValidatorProxyListener, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut ValidatorProxyListener, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut ValidatorProxyListener, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
}

pub static VALIDATOR_PROXY_LISTENER_VTABLE: rt::Const<(rt::VTable<ValidatorProxyListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidatorProxyListenerVtable {
            destroy: ValidatorProxyListener::destroy,
            delete: |p0| unsafe {
                ValidatorProxyListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: ValidatorProxyListener::on_test_program_start,
            on_test_iteration_start: |p0, p1, p2| unsafe {
                EmptyTestEventListener::on_test_iteration_start(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            on_environments_set_up_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_set_up_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_set_up_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_set_up_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_suite_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_suite_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_case_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_case_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_disabled: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_disabled(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_part_result: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_part_result(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_end: |p0, p1| unsafe { EmptyTestEventListener::on_test_end(p0 as *mut EmptyTestEventListener, p1) },
            on_test_suite_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_suite_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_case_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_case_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_tear_down_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_tear_down_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_tear_down_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_tear_down_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_iteration_end: |p0, p1, p2| unsafe {
                EmptyTestEventListener::on_test_iteration_end(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            on_test_program_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_program_end(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl FuzzTestListingModeValidator {
    pub unsafe fn register_google_test_listener(this: *mut Self) {
        TestEventListeners::append(
            UnitTest::listeners(UnitTest::get_instance()),
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<ValidatorProxyListener>()) as *mut ValidatorProxyListener,
                ValidatorProxyListener::new(this),
            ))
            .base
            .base,
        );
    }
}

/// Set listing mode validator for GoogleTest to check that fuzz test listing was
/// properly handled.
pub unsafe fn set_fuzz_test_listing_mode_validator_for_google_test(listing_mode: bool) {
    FuzzTestListingModeValidator::set_listing_mode(FuzzTestListingModeValidator::get_instance(), listing_mode);
}

/// Returns the list of registered tests.
pub unsafe fn get_registered_tests(ret: *mut VectorTestInfoPtrAllocator) {
    *ret = VectorTestInfoPtrAllocator::new();
    let _result = rt::guard(ret);
    let unit_test = UnitTest::get_instance();
    // TODO(b/416466508): Remove this call once the bug is fixed. This function is
    // internal to GoogleTest.
    ParameterizedTestSuiteRegistry::register_tests(UnitTest::parameterized_test_registry(unit_test));
    let mut i: i32 = 0;
    while i < UnitTest::total_test_suite_count(unit_test) {
        let mut j: i32 = 0;
        while j < TestSuite::total_test_count(UnitTest::get_test_suite(unit_test, i)) {
            VectorTestInfoPtrAllocator::push_back_move_move(
                ret,
                TestSuite::get_test_info(UnitTest::get_test_suite(unit_test, i), j),
            );
            j += 1;
        }
        i += 1;
    }
    core::mem::forget(_result);
}
