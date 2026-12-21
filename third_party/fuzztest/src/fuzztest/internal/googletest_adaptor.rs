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

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    abort, construct_with_file_and_warning_tag, exit, getenv, shl_string_view, stderr, str_cat_with_alpha_num,
};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{__optional_destruct_base, __optional_storage_base};
use crate::lib::string::{eq, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::fprintf_io_file;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::corpus_database::CorpusDatabase;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    for_each_test, get_set_up_test_suite, get_tear_down_test_suite,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzer, FuzzTestFuzzerImpl, RunMode, Runtime, regression_test_name_for_crashing_input,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EmptyTestEventListener, Test, TestInfo, TestSetupShouldBeSpelledSetUp, TestSuite, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::ExitedWithCode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{TestPartResult, TestPartResultType};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, get_bool_assertion_failure_message};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, in_death_test_child,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestTestAdaptor {
    pub base: Test,
    pub test: Ptr<FuzzTest>,
    pub argc: Ptr<i32>,
    pub argv: Ptr<Ptr<Ptr<i8>>>,
    pub configuration: Configuration,
}

rt::derives!(GTestTestAdaptor, base: Test);

impl GTestTestAdaptor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_TEST_TEST_ADAPTOR_VTABLE));
        self.configuration.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        test: Ptr<FuzzTest>,
        argc: Ptr<i32>,
        argv: Ptr<Ptr<Ptr<i8>>>,
        configuration: Ptr<Configuration>,
    ) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(G_TEST_TEST_ADAPTOR_VTABLE));
        self.m().test = test;
        self.m().argc = argc;
        self.m().argv = argv;
        self.configuration.construct_move(configuration);
    }

    #[inline]
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        Test::record_property(string_view::of(c"fuzz_test"), string_view::of(c"true"));
        rt::scoped!(unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>, test = self.test.make());
        {
            rt::object!(vector<string, allocator<string>>, t = self.get_fuzz_tests_in_current_shard());
            self.configuration.fuzz_tests_in_current_shard.assign_move_move(t);
        }
        // We replay a reproducer in the same process to help debugging when
        // (1) we're replaying a single reproducer and (2) we're running locally.
        let running_locally = Ptr::new(getenv(c"FUZZTEST_RUNNING_UNDER_CI".as_ptr())).is_null();
        self.m().configuration.replay_in_single_process =
            __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
                &self.configuration.crashing_input_to_reproduce.base,
            ) && UnitTest::get_instance().test_to_run_count() == 1
                && running_locally;
        if matches!(Runtime::instance().run_mode(), RunMode::UnitTest) {
            // In "bug reproduction" mode, sometimes we need to reproduce multiple
            // bugs, i.e., run multiple tests that lead to a crash.

            // EXPECT_EXIT is required in the death-test subprocess, but in
            // the subprocess there's only one test to run.
            let needs_subprocess = __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
                &self.configuration.crashing_input_to_reproduce.base,
            ) && (!self.configuration.replay_in_single_process || in_death_test_child());
            if needs_subprocess {
                self.configuration
                    .preprocess_crash_reproducing
                    .assign_move_test_body_closure(Ptr::to(&mut GTestTestAdaptorTestBodyClosure { _empty: 0 }));
                // `run_in_unit_test_mode` is supposed to fail and we wish to show the
                // failure to the user. Directly running the test would terminate the
                // process and using `EXPECT_DEATH` causes the test to pass. We use
                // `EXPECT_EXIT` so that the test exit unsuccessfully, meaning that the
                // test below fails without terminating the process.

                loop {
                    if jump == 0 && always_true() {
                        let mut gtest_dt = Ptr::<DeathTest>::null();
                        if {
                            rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                            !DeathTest::create(c"(test->RunInUnitTestMode(configuration_), void( R\"( FuzzTest failure! Please see 'actual message' below for the crash report. )\"), std::exit(0))".p(), t, c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h".p(), 83, gtest_dt.p())
                        } {
                            jump = 1;
                            continue;
                        }
                        if !gtest_dt.is_null() {
                            let _gtest_dt_ptr =
                                rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                            match gtest_dt.assume_role() {
                                TestRole::OVERSEE_TEST => {
                                    if {
                                        let mut t = rt::room!(ExitedWithCode);
                                        !gtest_dt.cast::<DeathTestImpl>().passed(
                                            ({
                                                t.construct(0);
                                                t.p()
                                            })
                                            .call(gtest_dt.cast::<ForkingDeathTest>().wait()),
                                        )
                                    } {
                                        jump = 1;
                                        continue;
                                    }
                                }
                                TestRole::EXECUTE_TEST => {
                                    let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                    if always_true() {
                                        test.arrow()
                                            .cast::<FuzzTestFuzzerImpl>()
                                            .run_in_unit_test_mode(self.configuration.p());
                                        exit(0);
                                    }
                                    gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                                }
                            }
                        }
                    } else {
                        jump = 0;
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h".p(),
                                83,
                                DeathTest::last_message()
                            )
                        );
                        t_2.assign(t);
                    }
                    break;
                }
            } else {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            test.arrow().cast::<FuzzTestFuzzerImpl>().run_in_unit_test_mode(self.configuration.p())
                                || Runtime::instance().skipping_requested()
                        ),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = t.shl_i8_array::<83>(Ptr::new(rt::literal(
                        b"Failure(s) found in the unit-test mode - please see the test log for more details.\0",
                    )));
                    let a_2 = string_view::of(c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"test->RunInUnitTestMode(configuration_) || Runtime::instance().skipping_requested()".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a_2,
                            89,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(a);
                }
            }
        } else {
            // TODO(b/245753736): Consider using `tolerate_failure` when FuzzTest can
            // tolerate crashes in fuzzing mode.
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        test.arrow().cast::<FuzzTestFuzzerImpl>().run_in_fuzzing_mode(
                            self.argc,
                            self.argv,
                            self.configuration.p()
                        ) || Runtime::instance().skipping_requested()
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_i8_array::<81>(Ptr::new(rt::literal(
                    b"Failure(s) found in the fuzzing mode - please see the test log for more details.\0",
                )));
                let a_2 = string_view::of(c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"test->RunInFuzzingMode(argc_, argv_, configuration_) || Runtime::instance().skipping_requested()".p(), c"false".p(), c"true".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        97,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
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
    pub unsafe fn call(&self) {
        // EXPECT_EXIT disables event forwarding in gtest and as a result,
        // EXPECT/ASSERT-s are disabled. Here, we overwrite this option.
        UnitTest::get_instance().listeners().suppress_event_forwarding(false);
    }
}

impl GTestTestAdaptor {
    #[inline]
    pub unsafe fn set_up_test_suite() {
        let set_up_test_suite =
            get_set_up_test_suite(string_view::from_value(UnitTest::get_instance().current_test_suite().name()));
        if set_up_test_suite.is_some() {
            rt::known(set_up_test_suite)();
        }
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        let tear_down_test_suite =
            get_tear_down_test_suite(string_view::from_value(UnitTest::get_instance().current_test_suite().name()));
        if tear_down_test_suite.is_some() {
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
        type_info: ptr::null(),
        slots: GTestTestAdaptorVtable {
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
pub struct GTestEventListener {
    pub base: EmptyTestEventListener,
}

rt::derives!(GTestEventListener, base: EmptyTestEventListener);

impl GTestEventListener {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: EmptyTestEventListener::new() };
        this.vptr = Ptr::new(rt::table!(G_TEST_EVENT_LISTENER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { EmptyTestEventListener::destroy(self); }

    #[inline]
    pub unsafe fn on_test_part_result(&self, test_part_result: Ptr<TestPartResult>) {
        if !test_part_result.failed() {
            return;
        }
        let runtime = Runtime::instance();
        if !runtime.reporter_enabled() {
            return;
        }
        runtime.set_crash_type_if_unset(Ptr::to(
            &mut rt::scoped(string::with_value(c"GoogleTest assertion failure".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        if matches!(runtime.run_mode(), RunMode::Fuzz) {
            if runtime.should_terminate_on_non_fatal_failure() {
                // The SIGABRT will trigger a report.
                abort();
            }
        } else {
            // Otherwise, we report it manually.
            runtime.print_report_on_default_sink();
        }
        runtime.set_external_failure_detected(true);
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
        type_info: ptr::null(),
        slots: GTestEventListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_program_start(Ptr::new(p1))
            },
            on_test_iteration_start: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_iteration_start(Ptr::new(p1), p2)
            },
            on_environments_set_up_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_set_up_start(Ptr::new(p1))
            },
            on_environments_set_up_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_set_up_end(Ptr::new(p1))
            },
            on_test_suite_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_suite_start(Ptr::new(p1))
            },
            on_test_case_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_case_start(Ptr::new(p1))
            },
            on_test_start: |p0, p1| unsafe { Ptr::new(p0 as *mut EmptyTestEventListener).on_test_start(Ptr::new(p1)) },
            on_test_disabled: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_disabled(Ptr::new(p1))
            },
            on_test_part_result: |p0, p1| unsafe { (*p0).on_test_part_result(Ptr::new(p1)) },
            on_test_end: |p0, p1| unsafe { Ptr::new(p0 as *mut EmptyTestEventListener).on_test_end(Ptr::new(p1)) },
            on_test_suite_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_suite_end(Ptr::new(p1))
            },
            on_test_case_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_case_end(Ptr::new(p1))
            },
            on_environments_tear_down_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_tear_down_start(Ptr::new(p1))
            },
            on_environments_tear_down_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_tear_down_end(Ptr::new(p1))
            },
            on_test_iteration_end: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_iteration_end(Ptr::new(p1), p2)
            },
            on_test_program_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_program_end(Ptr::new(p1))
            },
        },
    },));

impl GTestTestAdaptor {
    pub unsafe fn get_fuzz_tests_in_current_shard(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        {
            rt::object!(vector<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>, range = get_registered_tests());
            for test in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                if !test.should_run() {
                    continue;
                }
                if test.is_in_another_shard() {
                    continue;
                }
                for fuzztest in
                    rt::each(self.configuration.fuzz_tests.begin().__i, self.configuration.fuzz_tests.end().__i)
                {
                    if {
                        let mut t = AlphaNum::new(test.test_suite_name());
                        let mut t_2 = AlphaNum::new(c".".p());
                        let mut t_3 = AlphaNum::new(test.name());
                        rt::temp!(t_4, string);
                        str_cat_with_alpha_num(t_4.p().raw(), t.p().raw(), t_2.p().raw(), t_3.p().raw());
                        eq(fuzztest, t_4.live())
                    } {
                        ret.push_back_copy_3(fuzztest);
                        break;
                    }
                }
            }
        }
        core::mem::forget(_result);
    }
}

pub unsafe fn register_fuzz_test_as_g_test<T: Copy>(
    argc: Ptr<i32>,
    argv: Ptr<Ptr<Ptr<i8>>>,
    test: Ptr<FuzzTest>,
    configuration: Ptr<Configuration>,
    crashing_input_path: string_view,
) where
    Ptr<i8>: RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>,
{
    rt::local!(fixture_factory, RegisterFuzzTestAsGTestClosure<T>);
    fixture_factory.m().argc = argc;
    fixture_factory.m().argv = argv;
    fixture_factory.m().test = test;
    fixture_factory.configuration.construct_copy(configuration);
    let _fixture_factory = rt::guard(fixture_factory);
    if crashing_input_path.empty() {
        {
            rt::temp!(t, RegisterFuzzTestAsGTestClosure<T>);
            <Ptr<i8> as RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>>::register_test(
                test.suite_name().c_str(),
                test.test_name().c_str(),
                Ptr::null(),
                Ptr::null(),
                test.file().c_str(),
                test.line(),
                {
                    t.p().construct_move(fixture_factory);
                    t.live()
                },
            );
        }
        return;
    }
    rt::object!(
        StatusOr<string>,
        regression_test_name =
            regression_test_name_for_crashing_input(test.test_name().to_basic_string_view(), crashing_input_path)
    );
    if !regression_test_name.ok() {
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_warning_tag(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.cc".as_ptr(),
                63,
            );
            rt::zeroed!(Voidify).and(
                (*shl_string_view(
                    t.live()
                        .internal_stream()
                        .shl_i8::<55>(Ptr::new(rt::literal(
                            b"Failed to get regression test name for crashing input \0",
                        )))
                        .raw(),
                    rt::same_bytes(crashing_input_path),
                ))
                .shl_i8::<45>(Ptr::new(rt::literal(b". Not registering a regression test for it. \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Status: \0")))
                .shl_value_3(regression_test_name.status()),
            );
        }
        return;
    }
    rt::temp!(t, RegisterFuzzTestAsGTestClosure<T>);
    <Ptr<i8> as RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>>::register_test(
        test.suite_name().c_str(),
        regression_test_name.cast::<OperatorBase<string>>().c_str(),
        Ptr::null(),
        Ptr::null(),
        test.file().c_str(),
        test.line(),
        {
            t.p().construct_move(fixture_factory);
            t.live()
        },
    );
}

pub trait RegisterTest<T, Factory>: Sized {
    unsafe fn register_test(
        test_suite_name: Ptr<i8>,
        test_name: Ptr<i8>,
        type_param: Ptr<i8>,
        value_param: Ptr<i8>,
        file: Ptr<i8>,
        line: i32,
        factory: Ptr<Factory>,
    ) -> Ptr<TestInfo>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFuzzTestAsGTestClosure<T> {
    pub argc: Ptr<i32>,
    pub argv: Ptr<Ptr<Ptr<i8>>>,
    pub test: Ptr<FuzzTest>,
    pub configuration: Configuration,
    pub _of: PhantomData<T>,
}

impl<T: Copy> RegisterFuzzTestAsGTestClosure<T> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().argc = other.argc;
        self.m().argv = other.argv;
        self.m().test = other.test;
        self.configuration.construct_move(other.configuration.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.configuration.destroy(); }
}

impl RegisterFuzzTestAsGTestClosure<Test> {
    #[inline]
    pub unsafe fn call(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<GTestTestAdaptor>()).cast::<GTestTestAdaptor>();
        rt::temp!(t, Configuration);
        p.construct(self.test, self.argc, self.argv, {
            t.p().construct_move(self.configuration.p());
            t.live()
        });
        p.cast()
    }
}

impl RegisterFuzzTestAsGTestClosure<GTestTestAdaptor> {
    #[inline]
    pub unsafe fn call(&self) -> Ptr<GTestTestAdaptor> {
        let p = rt::operator_new(size_of::<GTestTestAdaptor>()).cast::<GTestTestAdaptor>();
        rt::temp!(t, Configuration);
        p.construct(self.test, self.argc, self.argv, {
            t.p().construct_move(self.configuration.p());
            t.live()
        });
        p
    }
}

impl<T: Copy> rt::Destroy for RegisterFuzzTestAsGTestClosure<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterFuzzTestAsGTestClosure<T>) {
        RegisterFuzzTestAsGTestClosure::<T>::destroy(&*this)
    }
}

pub unsafe fn register_separate_regression_test_for_each_crashing_input<T: Copy>(
    argc: Ptr<i32>,
    argv: Ptr<Ptr<Ptr<i8>>>,
    test: Ptr<FuzzTest>,
    configuration: Ptr<Configuration>,
) where
    Ptr<i8>: RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>,
{
    if !configuration.reproduce_findings_as_separate_tests {
        return;
    }
    rt::object!(corpus_database = CorpusDatabase::construct(configuration));
    rt::local!(crash_inputs, vector<string, allocator<string>>);
    {
        rt::object!(string, t = test.full_name());
        corpus_database.get_crashing_inputs_if_any(crash_inputs, t.to_basic_string_view());
    }
    let _crash_inputs = rt::guard(crash_inputs);
    for input in rt::each(crash_inputs.begin().__i, crash_inputs.end().__i) {
        rt::object!(updated_configuration = Configuration::construct_copy(configuration));
        updated_configuration.crashing_input_to_reproduce.assign_value_string_2(input);
        register_fuzz_test_as_g_test::<T>(argc, argv, test, updated_configuration, input.to_basic_string_view());
    }
}

pub unsafe fn register_tests<T: Copy>(
    argc: Ptr<i32>,
    argv: Ptr<Ptr<Ptr<i8>>>,
    test: Ptr<FuzzTest>,
    configuration: Ptr<Configuration>,
) where
    Ptr<i8>: RegisterTest<T, RegisterFuzzTestAsGTestClosure<T>>,
{
    register_fuzz_test_as_g_test::<T>(
        argc,
        argv,
        test,
        configuration,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
    );
    register_separate_regression_test_for_each_crashing_input::<T>(argc, argv, test, configuration);
}

/// Registers FUZZ_TEST as GoogleTest TEST-s.
pub unsafe fn register_fuzz_tests_as_google_tests(
    mut argc: Ptr<i32>,
    mut argv: Ptr<Ptr<Ptr<i8>>>,
    configuration: Ptr<Configuration>,
) {
    for_each_test(FunctionRef::new::<RegisterFuzzTestsAsGoogleTestsClosure, _>(Ptr::to(
        &mut RegisterFuzzTestsAsGoogleTestsClosure { argc: argc.p(), argv: argv.p(), configuration },
    )));
    UnitTest::get_instance().listeners().append(
        rt::new_at(
            rt::operator_new(size_of::<GTestEventListener>()).cast::<GTestEventListener>(),
            GTestEventListener::new(),
        )
        .base
        .base
        .p(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFuzzTestsAsGoogleTestsClosure {
    pub argc: Ptr<Ptr<i32>>,
    pub argv: Ptr<Ptr<Ptr<Ptr<i8>>>>,
    pub configuration: Ptr<Configuration>,
}

impl RegisterFuzzTestsAsGoogleTestsClosure {
    #[inline]
    pub unsafe fn call(&self, test: Ptr<FuzzTest>) {
        if test.uses_fixture() {
            register_tests::<GTestTestAdaptor>(*self.argc, *self.argv, test, self.configuration);
        } else {
            register_tests::<Test>(*self.argc, *self.argv, test, self.configuration);
        }
    }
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
    pub unsafe fn run(&self) {
        if self.listing_mode {
            // Since init_fuzz_test calls std::exit after listing the fuzz tests, we
            // would not reach here if init_fuzz_test is called before.
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"[!] --list_fuzz_tests not handled by InitFuzzTest - fuzz tests would not be listed even if defined.\n".p())));
            exit(0);
        }
    }

    #[inline]
    pub unsafe fn set_listing_mode(&self, listing_mode: bool) { self.m().listing_mode = listing_mode; }

    #[inline]
    pub unsafe fn get_instance() -> Ptr<Self> {
        if GET_INSTANCE_INSTANCE_GUARD.begin() {
            FUZZ_TEST_LISTING_MODE_VALIDATOR_GET_INSTANCE_INSTANCE.p().register_google_test_listener();
            *GET_INSTANCE_INSTANCE.p().m() = FUZZ_TEST_LISTING_MODE_VALIDATOR_GET_INSTANCE_INSTANCE.p();
            GET_INSTANCE_INSTANCE_GUARD.end();
        }
        *GET_INSTANCE_INSTANCE.p()
    }
}

pub static GET_INSTANCE_INSTANCE: rt::Global<Ptr<FuzzTestListingModeValidator>> = rt::Global::zeroed();

pub static GET_INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static FUZZ_TEST_LISTING_MODE_VALIDATOR_GET_INSTANCE_INSTANCE: rt::Global<FuzzTestListingModeValidator> =
    rt::Global::zeroed();

/// The proxy GoogleTest listener that calls the validator, needed as a separate
/// class since GoogleTest takes the life-time of the listener.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidatorProxyListener {
    pub base: EmptyTestEventListener,
    pub validator: Ptr<FuzzTestListingModeValidator>,
}

rt::derives!(ValidatorProxyListener, base: EmptyTestEventListener);

impl ValidatorProxyListener {
    #[inline]
    pub unsafe fn destroy(&self) { EmptyTestEventListener::destroy(self); }

    #[inline]
    pub unsafe fn on_test_program_start(&self, unit_test: Ptr<UnitTest>) { self.validator.run(); }

    #[inline]
    pub unsafe fn new(validator: Ptr<FuzzTestListingModeValidator>) -> Self {
        let mut this = Self { base: EmptyTestEventListener::new(), validator };
        this.vptr = Ptr::new(rt::table!(VALIDATOR_PROXY_LISTENER_VTABLE));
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
        type_info: ptr::null(),
        slots: ValidatorProxyListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| unsafe { (*p0).on_test_program_start(Ptr::new(p1)) },
            on_test_iteration_start: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_iteration_start(Ptr::new(p1), p2)
            },
            on_environments_set_up_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_set_up_start(Ptr::new(p1))
            },
            on_environments_set_up_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_set_up_end(Ptr::new(p1))
            },
            on_test_suite_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_suite_start(Ptr::new(p1))
            },
            on_test_case_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_case_start(Ptr::new(p1))
            },
            on_test_start: |p0, p1| unsafe { Ptr::new(p0 as *mut EmptyTestEventListener).on_test_start(Ptr::new(p1)) },
            on_test_disabled: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_disabled(Ptr::new(p1))
            },
            on_test_part_result: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_part_result(Ptr::new(p1))
            },
            on_test_end: |p0, p1| unsafe { Ptr::new(p0 as *mut EmptyTestEventListener).on_test_end(Ptr::new(p1)) },
            on_test_suite_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_suite_end(Ptr::new(p1))
            },
            on_test_case_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_case_end(Ptr::new(p1))
            },
            on_environments_tear_down_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_tear_down_start(Ptr::new(p1))
            },
            on_environments_tear_down_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_tear_down_end(Ptr::new(p1))
            },
            on_test_iteration_end: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_iteration_end(Ptr::new(p1), p2)
            },
            on_test_program_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_program_end(Ptr::new(p1))
            },
        },
    },));

impl FuzzTestListingModeValidator {
    pub unsafe fn register_google_test_listener(&self) {
        UnitTest::get_instance().listeners().append(
            rt::new_at(
                rt::operator_new(size_of::<ValidatorProxyListener>()).cast::<ValidatorProxyListener>(),
                ValidatorProxyListener::new(self.p()),
            )
            .base
            .base
            .p(),
        );
    }
}

/// Set listing mode validator for GoogleTest to check that fuzz test listing was
/// properly handled.
pub unsafe fn set_fuzz_test_listing_mode_validator_for_google_test(listing_mode: bool) {
    FuzzTestListingModeValidator::get_instance().set_listing_mode(listing_mode);
}

/// Returns the list of registered tests.
pub unsafe fn get_registered_tests(ret: Ptr<vector<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>>) {
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    let unit_test = UnitTest::get_instance();
    // TODO(b/416466508): Remove this call once the bug is fixed. This function is
    // internal to GoogleTest.
    unit_test.parameterized_test_registry().register_tests();
    let mut i: i32 = 0;
    while i < unit_test.total_test_suite_count() {
        let mut j: i32 = 0;
        while j < unit_test.get_test_suite(i).total_test_count() {
            ret.push_back_move(unit_test.get_test_suite(i).get_test_info(j));
            j += 1;
        }
        i += 1;
    }
    core::mem::forget(_result);
}
