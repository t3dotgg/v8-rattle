// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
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
// From third_party/googletest/src/googletest/src/gtest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::builtin::__va_list_tag;
use crate::imports::{
    close, connect, cout, exit, fclose, fflush, freeaddrinfo, from_time_t, fwrite, gai_strerror, getaddrinfo,
    localtime_r, nextafter, now_2, now_3, remove, socket, stdout, strcmp, strncmp, wcscasecmp, wcscmp, wcslen_with_i32,
    wcsstr,
};
use crate::lib::{algorithm, iomanip, unordered_map};
use crate::lib::algorithm::{any_of, find_if_2, find_ptr_wrap_iter_5, move_string, reverse, stable_sort};
use crate::lib::chrono::{duration_cast, nanoseconds, steady_clock, sub_time_point, system_clock, time_point};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t5, print___iom_t6, setfill, setprecision_2, setw};
use crate::lib::ios::{fixed_plain, hex_plain, showpoint_plain, uppercase_plain};
use crate::lib::iterator::{__wrap_iter, distance, eq_wrap_iter, inserter, sub_wrap_iter};
use crate::lib::list::{ListI8, __list_const_iterator, ne_list_const_iterator};
use crate::lib::map::{MapUsizeString, ne};
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::netdb::addrinfo;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    GetShortPointer, GetShortSize, IsLong, StrFindWithValue, add_str, add_str_copy, add_string, add_string_copy,
    add_string_string, add_string_string_copy, basic_string, eq, eq_str, strchr_str, string, strstr_str, wstring,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeTypeParameterizedTestSuiteInfo, __tree_node, ne_tree_const_iterator};
use crate::lib::unordered_map::UnorderedMapTestSuite;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorEditType, VectorF64Vector, vector};
use crate::lib::x86_64_linux_gnu::bits::socket_type::SOCK_STREAM;
use crate::lib::x86_64_linux_gnu::bits::stdio::vprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::string::{add, add_copy};
use crate::test_::common::copies::lib::algorithm::partition;
use crate::third_party::googletest::src::googlemock::src::gmock::{InitGoogleTest, StreamableToString};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, AssertHelperData, EmptyTestEventListener, Environment, MAX_STACK_TRACE_DEPTH, NewMove, ScopedTrace,
    TEST_SUITE_VTABLE, TEST_VTABLE, Test, TestEventListener, TestEventListeners, TestInfo, TestProperty, TestResult,
    TestSetupShouldBeSpelledSetUp, TestSuite, TestSuiteVtable, TestVtable, UNIT_TEST_VTABLE, UnitTest, register_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, streamable_to_string};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalTersePrinterI32, UniversalTersePrinterStr, print_to_string,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_spi::{
    InterceptMode, SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE, ScopedFakeTestPartResultReporter, SingleFailureChecker,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResultArray, TestPartResultReporterInterface, TestPartResultType,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, DefaultDeathTestFactory, InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_filepath::FilePath;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Double, EditType, Float, Random, TestFactoryBase, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    MarkAsIgnored, ParameterizedTestSuiteRegistry, TypeParameterizedTestSuiteInfo, TypeParameterizedTestSuiteRegistry,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, GTestMutexLock, InstanceValueHolderFactory, ThreadLocal, abort, f_close, f_open,
    file_no, get_env, gtest_check_, is_atty, str_case_cmp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    FLAGS_GTEST_DEATH_TEST_STYLE, FLAGS_GTEST_DEATH_TEST_USE_FORK, FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST,
};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    DEFAULT_GLOBAL_TEST_PART_RESULT_REPORTER_VTABLE, DEFAULT_PER_THREAD_TEST_PART_RESULT_REPORTER_VTABLE,
    DefaultGlobalTestPartResultReporter, DefaultPerThreadTestPartResultReporter, GTestFlagSaver, OsStackTraceGetter,
    OsStackTraceGetterInterface, ReactionToSharding, SocketWriter, StreamingListener, TestPropertyKeyIs, TraceInfo,
    UNIT_TEST_IMPL_VTABLE, UnitTestImpl, UnitTestImplVtable, UnitTestOptions, count_if, count_if_test_part_result,
    delete_plain_environment, delete_plain_test_event_listener, delete_plain_test_info, delete_plain_test_suite,
    for_each, get_element_or, get_next_random_seed, get_random_seed_from_flag, get_unit_test_impl, shuffle,
    shuffle_range,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::{
    bool_from_g_test_env, format_compiler_independent_file_location, format_file_location, int32_from_g_test_env,
    output_flag_also_check_env_var, parse_int32, read_entire_file, string_from_g_test_env,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// Constants.

/// A test whose test suite name or test name matches this filter is
/// disabled and not run.
pub static DISABLE_TEST_FILTER: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"DISABLED_*:*/DISABLED_*"));

/// A test suite whose name matches this filter is considered a death
/// test suite and will be run before test suites whose name doesn't
/// match this filter.
pub static DEATH_TEST_SUITE_FILTER: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"*DeathTest:*DeathTest/*"));

/// A test filter that matches everything.
pub static UNIVERSAL_FILTER: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"*"));

/// The default output format.
pub static DEFAULT_OUTPUT_FORMAT: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"xml"));

/// The default output file.
pub static DEFAULT_OUTPUT_FILE: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"test_detail"));

/// These environment variables are set by Bazel.
/// https://bazel.build/reference/test-encyclopedia#initial-conditions
///
/// The environment variable name for the test shard index.
pub static TEST_SHARD_INDEX: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"GTEST_SHARD_INDEX"));

/// The environment variable name for the total number of test shards.
pub static TEST_TOTAL_SHARDS: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"GTEST_TOTAL_SHARDS"));

/// The environment variable name for the test shard status file.
pub static TEST_SHARD_STATUS_FILE: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"GTEST_SHARD_STATUS_FILE"));

/// The environment variable name for the test output warnings file.
pub static TEST_WARNINGS_OUTPUT_FILE: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"TEST_WARNINGS_OUTPUT_FILE"));

/// The text used in failure messages to indicate the start of the
/// stack trace.
pub static STACK_TRACE_MARKER: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"\nStack trace:\n"));

/// g_help_flag is true if and only if the --help flag or an equivalent form
/// is specified on the command line.
pub static G_HELP_FLAG: rt::Global<bool> = rt::Global::new(false);

/// Utility function to Open File for Writing
pub unsafe fn open_file_for_writing(output_file: Ptr<string>) -> Ptr<IOFILE> {
    let mut fileout: Ptr<IOFILE> = Ptr::null();
    rt::object!(output_file_path = FilePath::construct(Ptr::to(&mut rt::scoped(string::new_copy(output_file)).0)));
    rt::object!(FilePath, output_dir = output_file_path.remove_file_name());
    if output_dir.create_directories_recursively() {
        fileout = f_open(output_file.c_str(), c"w".p());
    }
    if fileout.is_null() {
        rt::temp!(t, GTestLog);
        t.p().construct(
            GTestLogSeverity::GTEST_FATAL,
            c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
            229,
        );
        print_str(
            print_string(print_str(t.live().get_stream(), c"Unable to open file \"".p()), output_file),
            c"\"".p(),
        );
    }
    fileout
}

/// Bazel passes in the argument to '--test_filter' via the TESTBRIDGE_TEST_ONLY
/// environment variable.
pub unsafe fn get_default_filter() -> Ptr<i8> {
    let testbridge_test_only = get_env(c"TESTBRIDGE_TEST_ONLY".p());
    if !testbridge_test_only.is_null() {
        return testbridge_test_only;
    }
    UNIVERSAL_FILTER.p().cast()
}

/// Bazel passes in the argument to '--test_runner_fail_fast' via the
/// TESTBRIDGE_TEST_RUNNER_FAIL_FAST environment variable.
pub unsafe fn get_default_fail_fast() -> bool {
    let testbridge_test_runner_fail_fast = get_env(c"TESTBRIDGE_TEST_RUNNER_FAIL_FAST".p());
    if !testbridge_test_runner_fail_fast.is_null() {
        return strcmp(testbridge_test_runner_fail_fast.raw(), c"1".as_ptr()) == 0;
    }
    false
}

pub static FLAGS_GTEST_FAIL_FAST: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_fail_fast() {
    *FLAGS_GTEST_FAIL_FAST.p().m() = bool_from_g_test_env(c"fail_fast".p(), get_default_fail_fast());
}

pub static FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_fail_if_no_test_linked() {
    *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p().m() = bool_from_g_test_env(c"fail_if_no_test_linked".p(), false);
}

pub static FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_fail_if_no_test_selected() {
    *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p().m() = bool_from_g_test_env(c"fail_if_no_test_selected".p(), false);
}

pub static FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_also_run_disabled_tests() {
    *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p().m() = bool_from_g_test_env(c"also_run_disabled_tests".p(), false);
}

pub static FLAGS_GTEST_BREAK_ON_FAILURE: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_break_on_failure() {
    *FLAGS_GTEST_BREAK_ON_FAILURE.p().m() = bool_from_g_test_env(c"break_on_failure".p(), false);
}

pub static FLAGS_GTEST_CATCH_EXCEPTIONS: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_catch_exceptions() {
    *FLAGS_GTEST_CATCH_EXCEPTIONS.p().m() = bool_from_g_test_env(c"catch_exceptions".p(), true);
}

pub static FLAGS_GTEST_COLOR: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_color() {
    *FLAGS_GTEST_COLOR.p().m() =
        string::with_value(string_from_g_test_env(c"color".p(), c"auto".p()), rt::zeroed!(allocator<i8>));
    rt::at_exit!(FLAGS_GTEST_COLOR.p());
}

pub static FLAGS_GTEST_FILTER: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_filter() {
    *FLAGS_GTEST_FILTER.p().m() =
        string::with_value(string_from_g_test_env(c"filter".p(), get_default_filter()), rt::zeroed!(allocator<i8>));
    rt::at_exit!(FLAGS_GTEST_FILTER.p());
}

pub static FLAGS_GTEST_INSTALL_FAILURE_SIGNAL_HANDLER: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_install_failure_signal_handler() {
    *FLAGS_GTEST_INSTALL_FAILURE_SIGNAL_HANDLER.p().m() =
        bool_from_g_test_env(c"install_failure_signal_handler".p(), false);
}

pub static FLAGS_GTEST_LIST_TESTS: rt::Global<bool> = rt::Global::new(false);

/// The net priority order after flag processing is thus:
///   --gtest_output command line flag
///   GTEST_OUTPUT environment variable
///   XML_OUTPUT_FILE environment variable
///   ''
pub static FLAGS_GTEST_OUTPUT: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_output() {
    *FLAGS_GTEST_OUTPUT.p().m() = {
        rt::temp!(t, string);
        output_flag_also_check_env_var(t.p());
        string::with_value(string_from_g_test_env(c"output".p(), t.live().c_str()), rt::zeroed!(allocator<i8>))
    };
    rt::at_exit!(FLAGS_GTEST_OUTPUT.p());
}

pub static FLAGS_GTEST_BRIEF: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_brief() { *FLAGS_GTEST_BRIEF.p().m() = bool_from_g_test_env(c"brief".p(), false); }

pub static FLAGS_GTEST_PRINT_TIME: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_print_time() {
    *FLAGS_GTEST_PRINT_TIME.p().m() = bool_from_g_test_env(c"print_time".p(), true);
}

pub static FLAGS_GTEST_PRINT_UTF8: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_print_utf8() {
    *FLAGS_GTEST_PRINT_UTF8.p().m() = bool_from_g_test_env(c"print_utf8".p(), true);
}

pub static FLAGS_GTEST_RANDOM_SEED: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_random_seed() {
    *FLAGS_GTEST_RANDOM_SEED.p().m() = int32_from_g_test_env(c"random_seed".p(), 0);
}

pub static FLAGS_GTEST_REPEAT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_repeat() { *FLAGS_GTEST_REPEAT.p().m() = int32_from_g_test_env(c"repeat".p(), 1); }

pub static FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_recreate_environments_when_repeating() {
    *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p().m() =
        bool_from_g_test_env(c"recreate_environments_when_repeating".p(), false);
}

pub static FLAGS_GTEST_SHOW_INTERNAL_STACK_FRAMES: rt::Global<bool> = rt::Global::new(false);

pub static FLAGS_GTEST_SHUFFLE: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_shuffle() {
    *FLAGS_GTEST_SHUFFLE.p().m() = bool_from_g_test_env(c"shuffle".p(), false);
}

pub static FLAGS_GTEST_STACK_TRACE_DEPTH: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_stack_trace_depth() {
    *FLAGS_GTEST_STACK_TRACE_DEPTH.p().m() = int32_from_g_test_env(c"stack_trace_depth".p(), MAX_STACK_TRACE_DEPTH);
}

pub static FLAGS_GTEST_STREAM_RESULT_TO: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_stream_result_to() {
    *FLAGS_GTEST_STREAM_RESULT_TO.p().m() = string::with_value(
        string_from_g_test_env(c"stream_result_to".p(), Ptr::new(rt::EMPTY.as_ptr())),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_GTEST_STREAM_RESULT_TO.p());
}

pub static FLAGS_GTEST_THROW_ON_FAILURE: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_throw_on_failure() {
    *FLAGS_GTEST_THROW_ON_FAILURE.p().m() = bool_from_g_test_env(c"throw_on_failure".p(), false);
}

pub static FLAGS_GTEST_SHARD_INDEX: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_shard_index() {
    *FLAGS_GTEST_SHARD_INDEX.p().m() = int32_from_env_or_die(TEST_SHARD_INDEX.p().cast(), -1);
}

pub static FLAGS_GTEST_TOTAL_SHARDS: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_total_shards() {
    *FLAGS_GTEST_TOTAL_SHARDS.p().m() = int32_from_env_or_die(TEST_TOTAL_SHARDS.p().cast(), -1);
}

pub static FLAGS_GTEST_FLAGFILE: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_flagfile() {
    *FLAGS_GTEST_FLAGFILE.p().m() = string::with_value(
        string_from_g_test_env(c"flagfile".p(), Ptr::new(rt::EMPTY.as_ptr())),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_GTEST_FLAGFILE.p());
}

impl Random {
    /// Generates a random number from [0, range).  Crashes if 'range' is
    /// 0 or greater than MAX_RANGE.
    /// Generates a random number from [0, range), using a Linear
    /// Congruential Generator (LCG).  Crashes if 'range' is 0 or greater
    /// than MAX_RANGE.
    pub unsafe fn generate(&self, range: u32) -> u32 {
        // These constants are the same as are used in glibc's rand(3).
        // Use wider types than necessary to prevent unsigned overflow diagnostics.
        self.m().state = (1103515245 * self.state as u64 + 12345) as u32 % Self::MAX_RANGE;
        if !is_true(range > 0) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    441
                )
            );
            print_str(
                print_str(t.get_stream(), c"Condition range > 0 failed. ".p()),
                c"Cannot generate a number in the range [0, 0).".p(),
            );
        }
        if !is_true(range <= Self::MAX_RANGE) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    442
                )
            );
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(t.get_stream(), c"Condition range <= kMaxRange failed. ".p()),
                            c"Generation of a number in [0, ".p(),
                        )
                        .shl_u32(range),
                        c") was requested, ".p(),
                    ),
                    c"but this can only generate numbers in [0, ".p(),
                )
                .shl_u32(Self::MAX_RANGE),
                c").".p(),
            );
        }
        // Converting via modulus introduces a bit of downward bias, but
        // it's simple, and a linear congruential generator isn't too good
        // to begin with.
        rt::rem(self.state, range)
    }
}

/// g_test_is_initialized() returns true if and only if the user has initialized
/// Google Test.  Useful for catching the user mistake of not initializing
/// Google Test before calling RUN_ALL_TESTS().
pub unsafe fn g_test_is_initialized() -> bool {
    rt::object!(vector<string, allocator<string>>, t = get_argvs());
    !t.empty()
}

/// Iterates over a vector of TestSuites, keeping a running sum of the
/// results of calling a given int-returning method on each.
/// Returns the sum.
pub unsafe fn sum_over_test_suite_list(
    case_list: Ptr<vector<Ptr<TestSuite>, allocator<Ptr<TestSuite>>>>,
    method: rt::MemberFn,
) -> i32 {
    let mut sum: i32 = 0;
    let mut i: usize = 0;
    while i < case_list.size() {
        sum = sum.wrapping_add({
            let object = *case_list.index(i);
            method.get::<unsafe fn(*mut TestSuite) -> i32, _>(object)(method.adjust(object).raw())
        });
        i += 1;
    }
    sum
}

pub unsafe fn test_suite_passed_plain(p0: *const TestSuite) -> bool { test_suite_passed(Ptr::new(p0)) }

/// Returns true if and only if the test suite passed.
pub unsafe fn test_suite_passed(test_suite: Ptr<TestSuite>) -> bool { test_suite.should_run() && test_suite.passed() }

pub unsafe fn test_suite_failed_plain(p0: *const TestSuite) -> bool { test_suite_failed(Ptr::new(p0)) }

/// Returns true if and only if the test suite failed.
pub unsafe fn test_suite_failed(test_suite: Ptr<TestSuite>) -> bool { test_suite.should_run() && test_suite.failed() }

pub unsafe fn should_run_test_suite_plain(p0: *const TestSuite) -> bool { should_run_test_suite(Ptr::new(p0)) }

/// Returns true if and only if test_suite contains at least one test that
/// should run.
pub unsafe fn should_run_test_suite(test_suite: Ptr<TestSuite>) -> bool { test_suite.should_run() }

/// Returns true if test part results of type `type` should include a stack
/// trace.
pub unsafe fn should_emit_stack_trace_for_result_type(type_: TestPartResultType) -> bool {
    // Suppress emission of the stack trace for SUCCEED() since it likely never
    // requires investigation, and GTEST_SKIP() since skipping is an intentional
    // act by the developer rather than a failure requiring investigation.
    !matches!(type_, TestPartResultType::Success | TestPartResultType::Skip)
}

impl AssertHelper {
    /// Constructor.
    /// AssertHelper constructor.
    pub unsafe fn construct(&self, type_: TestPartResultType, file: Ptr<i8>, line: i32, message: Ptr<i8>) {
        self.construct_string_view(
            type_,
            if file.is_null() { string_view::new() } else { string_view::from_value(file) },
            line,
            if message.is_null() { string_view::new() } else { string_view::from_value(message) },
        );
    }

    pub unsafe fn construct_string_view(
        &self,
        type_: TestPartResultType,
        file: string_view,
        line: i32,
        message: string_view,
    ) {
        self.m().data = rt::new_at(
            rt::operator_new(size_of::<AssertHelperData>()).cast::<AssertHelperData>(),
            AssertHelperData::new(type_, file, line, message),
        );
    }

    pub unsafe fn destroy(&self) {
        if !self.data.is_null() {
            self.data.destroy();
            rt::operator_delete(self.data.cast::<rt::c_void>());
        }
    }

    /// Message assignment is a semantic trick to enable assertion
    /// streaming; see the GTEST_MESSAGE_ macro below.
    /// Message assignment, for assertion streaming support.
    pub unsafe fn assign(&self, message: Ptr<Message>) {
        // Skips the stack frame for this function itself.
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        UnitTest::get_instance().add_test_part_result(
            self.data.type_,
            self.data.file,
            self.data.line,
            {
                append_user_message(t.p(), self.data.message.p(), message);
                t.live()
            },
            {
                if should_emit_stack_trace_for_result_type(self.data.type_) {
                    UnitTest::get_instance().impl_mut().current_os_stack_trace_except_top(t_2.p(), 1);
                } else {
                    *t_2.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                }
                t_2.live()
            },
        );
    }
}

/// When TEST_P is found without a matching INSTANTIATE_TEST_SUITE_P
/// to creates test cases for it, a synthetic test case is
/// inserted to report ether an error or a log message.
///
/// This configuration bit will likely be removed at some point.
pub const ERROR_ON_UNINSTANTIATED_PARAMETERIZED_TEST: bool = true;

pub const ERROR_ON_UNINSTANTIATED_TYPE_PARAMETERIZED_TEST: bool = true;

/// A test that fails at a given file/line location with a given message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureTest {
    pub base: Test,
    pub loc: CodeLocation,
    pub error_message: string,
    pub as_error: bool,
}

rt::derives!(FailureTest, base: Test);

impl FailureTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FAILURE_TEST_VTABLE));
        self.error_message.destroy();
        self.loc.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, loc: Ptr<CodeLocation>, error_message: Ptr<string>, as_error: bool) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FAILURE_TEST_VTABLE));
        self.m().loc = CodeLocation::new_copy(loc);
        self.m().error_message = string::new_move(error_message);
        self.m().as_error = as_error;
    }

    #[inline]
    pub unsafe fn test_body(&self) {
        if self.as_error {
            rt::object!(t = Message::construct());
            let a = t.shl_string(self.error_message.p());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    self.loc.file.c_str(),
                    self.loc.line,
                    Ptr::new(rt::EMPTY.as_ptr())
                )
            );
            t_2.assign(a);
        } else {
            print_string(cout.p(), self.error_message.p()).shl(Some(endl_plain));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureTestVtable {
    pub destroy: unsafe fn(*mut FailureTest),
    pub delete: unsafe fn(*mut FailureTest),
    pub set_up: unsafe fn(*mut FailureTest),
    pub tear_down: unsafe fn(*mut FailureTest),
    pub test_body: unsafe fn(*mut FailureTest),
    pub setup: unsafe fn(*mut FailureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FAILURE_TEST_VTABLE: rt::Const<(rt::VTable<FailureTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FailureTestVtable {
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

pub unsafe fn get_ignored_parameterized_test_suites() -> Ptr<SetStringString> {
    UnitTest::get_instance().impl_mut().ignored_parameterized_test_suites()
}

impl MarkAsIgnored {
    /// Add a given test_suit to the list of them allow to go un-instantiated.
    pub unsafe fn construct(&self, test_suite: Ptr<i8>) {
        get_ignored_parameterized_test_suites()
            .insert_move_2(Ptr::to(&mut rt::scoped(string::with_value(test_suite, rt::zeroed!(allocator<i8>))).0));
    }
}

/// If this parameterized test suite has no instantiations (and that
/// has not been marked as okay), emit a test case reporting that.
pub unsafe fn insert_synthetic_test_case(name: Ptr<string>, location: Ptr<CodeLocation>, has_test_p: bool) {
    let ignored = get_ignored_parameterized_test_suites();
    if ne_tree_const_iterator(ignored.find::<__tree_node<string, string>>(name), ignored.end()) {
        return;
    }
    let mut message = rt::room!(string);
    {
        rt::object!(string, t = add_str_copy(c"Parameterized test suite ".p(), name));
        rt::object!(
            string,
            t_3 =
                add_string(t, if has_test_p { MISSING_INSTANTIATION.p().cast() } else { MISSING_TEST_CASE.p().cast() })
        );
        rt::object!(string, t_2 = add_string(t_3, c"\n\nTo suppress this error for this test suite, insert the following line (in a non-header) in the namespace it is defined in:\n\nGTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(".p()));
        rt::object!(string, t_4 = add_string_string_copy(t_2, name));
        add_string(message.p(), t_4, c");".p());
    }
    let _message = rt::guard(message.p());
    let mut full_name = rt::room!(string);
    {
        rt::object!(string, t = add_str_copy(c"UninstantiatedParameterizedTestSuite<".p(), name));
        add_string(full_name.p(), t, c">".p());
    }
    let _full_name = rt::guard(full_name.p());
    //
    register_test(
        c"GoogleTestVerification".p(),
        full_name.c_str(),
        /* No type parameter. */ Ptr::null(),
        /* No value parameter. */ Ptr::null(),
        location.file.c_str(),
        location.line,
        Ptr::to(
            &mut rt::scoped(InsertSyntheticTestCaseClosure {
                message: string::new_copy(message.p()),
                location: CodeLocation::new_copy(location),
            })
            .0,
        ),
    );
}

pub static MISSING_INSTANTIATION: rt::Const<[i8; 378]> = rt::Const::new(rt::chars(b" is defined via TEST_P, but never instantiated. None of the test cases will run. Either no INSTANTIATE_TEST_SUITE_P is provided or the only ones provided expand to nothing.\n\nIdeally, TEST_P definitions should only ever be included as part of binaries that intend to use them. (As opposed to, for example, being placed in a library that may be linked in to get other utilities.)"));

pub static MISSING_TEST_CASE: rt::Const<[i8; 348]> = rt::Const::new(rt::chars(b" is instantiated via INSTANTIATE_TEST_SUITE_P, but no tests are defined via TEST_P . No test cases will run.\n\nIdeally, INSTANTIATE_TEST_SUITE_P should only ever be invoked from code that always depend on code that provides TEST_P. Failing to do so is often an indication of dead code, e.g. the last TEST_P was removed but the rest got left behind."));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertSyntheticTestCaseClosure {
    pub message: string,
    pub location: CodeLocation,
}

impl InsertSyntheticTestCaseClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { message: string::new_move(other.message.p()), location: CodeLocation::new_move(other.location.p()) }
    }

    #[inline]
    pub unsafe fn call(&self) -> Ptr<FailureTest> {
        let p = rt::operator_new(size_of::<FailureTest>()).cast::<FailureTest>();
        rt::scoped!(string, t = string::new_copy(self.message.p()));
        p.construct(self.location.p(), t.p(), ERROR_ON_UNINSTANTIATED_PARAMETERIZED_TEST);
        p
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.location.destroy();
        self.message.destroy();
    }
}

impl rt::Destroy for InsertSyntheticTestCaseClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut InsertSyntheticTestCaseClosure) { InsertSyntheticTestCaseClosure::destroy(&*this) }
}

rt::forward!(InsertSyntheticTestCaseClosure as NewMove: new_move(other: Ptr<InsertSyntheticTestCaseClosure>) -> Self = Self::new_move);

pub unsafe fn register_type_parameterized_test_suite(test_suite_name: Ptr<i8>, code_location: Ptr<CodeLocation>) {
    get_unit_test_impl()
        .type_parameterized_test_registry()
        .register_test_suite(test_suite_name, Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0));
}

pub unsafe fn register_type_parameterized_test_suite_instantiation(case_name: Ptr<i8>) {
    get_unit_test_impl().type_parameterized_test_registry().register_instantiation(case_name);
}

impl TypeParameterizedTestSuiteRegistry {
    /// Add a suite definition
    pub unsafe fn register_test_suite(&self, test_suite_name: Ptr<i8>, code_location: Ptr<CodeLocation>) {
        self.suites.emplace::<string, TypeParameterizedTestSuiteInfo, _, TreeNodeTypeParameterizedTestSuiteInfo, allocator<TreeNodeTypeParameterizedTestSuiteInfo>>(Ptr::to(&mut rt::scoped(string::with_value(test_suite_name, rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(TypeParameterizedTestSuiteInfo::new(Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0))).0));
    }

    /// Add an instantiation of a suit.
    pub unsafe fn register_instantiation(&self, test_suite_name: Ptr<i8>) {
        let it = self
            .suites
            .find_mut(Ptr::to(&mut rt::scoped(string::with_value(test_suite_name, rt::zeroed!(allocator<i8>))).0));
        if ne(it, self.suites.end_mut()) {
            it.arrow().m().second.instantiated = true;
        } else {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_ERROR,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                641,
            );
            print_str(
                print_str(
                    print_str(t.live().get_stream(), c"Unknown type parameterized test suit '".p()),
                    test_suite_name,
                ),
                c"'".p(),
            );
        }
    }

    /// For each suit repored as defined but not reported as instantiation,
    /// emit a test that reports that fact (configurably, as an error).
    pub unsafe fn check_for_instantiations(&self) {
        let ignored = get_ignored_parameterized_test_suites();
        let begin = self.suites.begin_mut();
        let end = self.suites.end_mut();
        while ne(begin, end) {
            'next: {
                let testcase = begin.deref();
                if testcase.second.instantiated {
                    break 'next;
                }
                if ne_tree_const_iterator(
                    ignored.find::<__tree_node<string, string>>(testcase.first.p()),
                    ignored.end(),
                ) {
                    break 'next;
                }
                let mut message = rt::room!(string);
                {
                    rt::object!(string, t = add_str_copy(c"Type parameterized test suite ".p(), testcase.first.p()));
                    rt::object!(string, t_2 = add_string(t, c" is defined via REGISTER_TYPED_TEST_SUITE_P, but never instantiated via INSTANTIATE_TYPED_TEST_SUITE_P. None of the test cases will run.\n\nIdeally, TYPED_TEST_P definitions should only ever be included as part of binaries that intend to use them. (As opposed to, for example, being placed in a library that may be linked in to get other utilities.)\n\nTo suppress this error for this test suite, insert the following line (in a non-header) in the namespace it is defined in:\n\nGTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, testcase.first.p()));
                    add_string(message.p(), t_3, c");".p());
                }
                let _message = rt::guard(message.p());
                let mut full_name = rt::room!(string);
                {
                    rt::object!(
                        string,
                        t = add_str_copy(c"UninstantiatedTypeParameterizedTestSuite<".p(), testcase.first.p())
                    );
                    add_string(full_name.p(), t, c">".p());
                }
                let _full_name = rt::guard(full_name.p());
                //
                register_test(
                    c"GoogleTestVerification".p(),
                    full_name.c_str(),
                    /* No type parameter. */ Ptr::null(),
                    /* No value parameter. */ Ptr::null(),
                    testcase.second.code_location.file.c_str(),
                    testcase.second.code_location.line,
                    Ptr::to(
                        &mut rt::scoped(CheckForInstantiationsClosure {
                            message: string::new_copy(message.p()),
                            testcase: pair::<string, TypeParameterizedTestSuiteInfo>::new_copy_string_const(testcase),
                        })
                        .0,
                    ),
                );
            }
            begin.inc();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckForInstantiationsClosure {
    pub message: string,
    pub testcase: pair<string, TypeParameterizedTestSuiteInfo>,
}

impl CheckForInstantiationsClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            message: string::new_move(other.message.p()),
            testcase: pair::<string, TypeParameterizedTestSuiteInfo>::new_copy_string_const(other.testcase.p()),
        }
    }

    #[inline]
    pub unsafe fn call(&self) -> Ptr<FailureTest> {
        let p = rt::operator_new(size_of::<FailureTest>()).cast::<FailureTest>();
        rt::scoped!(string, t = string::new_copy(self.message.p()));
        p.construct(self.testcase.second.code_location.p(), t.p(), ERROR_ON_UNINSTANTIATED_TYPE_PARAMETERIZED_TEST);
        p
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.testcase.destroy_type_parameterized_test_suite_info();
        self.message.destroy();
    }
}

impl rt::Destroy for CheckForInstantiationsClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckForInstantiationsClosure) { CheckForInstantiationsClosure::destroy(&*this) }
}

rt::forward!(CheckForInstantiationsClosure as NewMove: new_move(other: Ptr<CheckForInstantiationsClosure>) -> Self = Self::new_move);

/// A copy of all command line arguments.  Set by InitGoogleTest().
pub static G_ARGVS: rt::Global<vector<string, allocator<string>>> = rt::Global::zeroed();

pub unsafe fn start_g_argvs() {
    rt::at_exit!(G_ARGVS.p());
}

pub unsafe fn get_argvs(ret: Ptr<vector<string, allocator<string>>>) {
    *ret.m() = vector::new_copy_vector(G_ARGVS.p());
}

/// Returns the current application's name, removing directory path if that
/// is present.
pub unsafe fn get_current_executable_name(ret: Ptr<FilePath>) {
    rt::scoped!(FilePath, result = FilePath::new());
    rt::object!(vector<string, allocator<string>>, args = get_argvs());
    if !args.empty() {
        rt::scoped!(string, t = string::new_copy(args.index_mut(0)));
        rt::object!(t_2 = FilePath::construct(t.p()));
        result.set(t_2);
    }
    result.remove_directory_name(ret);
}

impl UnitTestOptions {
    // Functions for processing the gtest_output flag.

    // Functions for processing the gtest_output flag.

    /// Returns the output format, or "" for normal printed output.
    pub unsafe fn get_output_format(ret: Ptr<string>) {
        rt::scoped!(string, s = string::new_copy(FLAGS_GTEST_OUTPUT.p()));
        let gtest_output_flag = s.c_str();
        let colon = strchr_str(gtest_output_flag, b':' as i32);
        *ret.m() = if colon.is_null() {
            string::with_value(gtest_output_flag, rt::zeroed!(allocator<i8>))
        } else {
            string::with_value_and_n(
                gtest_output_flag,
                rt::ptr_diff(colon, gtest_output_flag) as usize,
                rt::zeroed!(allocator<i8>),
            )
        };
    }

    /// Returns the absolute path of the requested output file, or the
    /// default (test_detail.xml in the original working directory) if
    /// none was explicitly specified.
    /// Returns the name of the requested output file, or the default if none
    /// was explicitly specified.
    pub unsafe fn get_absolute_path_to_output_file(ret: Ptr<string>) {
        rt::scoped!(string, s = string::new_copy(FLAGS_GTEST_OUTPUT.p()));
        let gtest_output_flag = s.c_str();
        rt::object!(string, format = Self::get_output_format());
        if format.empty() {
            format.assign_str_2(DEFAULT_OUTPUT_FORMAT.p().cast());
        }
        let colon = strchr_str(gtest_output_flag, b':' as i32);
        if colon.is_null() {
            *ret.m() = {
                rt::scoped!(
                    string,
                    t = string::with_value(UnitTest::get_instance().original_working_dir(), rt::zeroed!(allocator<i8>))
                );
                rt::object!(t_2 = FilePath::construct(t.p()));
                rt::scoped!(
                    string,
                    t_4 = string::with_value(DEFAULT_OUTPUT_FILE.p().cast(), rt::zeroed!(allocator<i8>))
                );
                rt::object!(t_3 = FilePath::construct(t_4.p()));
                rt::object!(t_5 = FilePath::make_file_name(t_2, t_3, 0, format.c_str()));
                string::new_copy(t_5.string())
            };
            return;
        }
        rt::object!(
            output_name = FilePath::construct(Ptr::to(
                &mut rt::scoped(string::with_value(colon.add(1), rt::zeroed!(allocator<i8>))).0
            ))
        );
        if !output_name.is_absolute_path() {
            rt::scoped!(
                string,
                t = string::with_value(UnitTest::get_instance().original_working_dir(), rt::zeroed!(allocator<i8>))
            );
            rt::object!(t_2 = FilePath::construct(t.p()));
            rt::scoped!(string, t_3 = string::with_value(colon.add(1), rt::zeroed!(allocator<i8>)));
            rt::object!(t_4 = FilePath::construct(t_3.p()));
            rt::object!(t_5 = FilePath::concat_paths(t_2, t_4));
            output_name.assign_move(t_5);
        }
        if !output_name.is_directory() {
            *ret.m() = string::new_copy(output_name.string());
            return;
        }
        rt::local!(result, FilePath);
        {
            rt::object!(FilePath, t = get_current_executable_name());
            rt::object!(string, t_2 = Self::get_output_format());
            FilePath::generate_unique_file_name(result, output_name, t, t_2.c_str());
        }
        let _result = rt::guard(result);
        *ret.m() = string::new_copy(result.string());
    }
}

/// Returns true if and only if the wildcard pattern matches the string. Each
/// pattern consists of regular characters, single-character wildcards (?), and
/// multi-character wildcards (*).
///
/// This function implements a linear-time string globbing algorithm based on
/// https://research.swtch.com/glob.
pub unsafe fn pattern_matches_string(name_str: Ptr<string>, mut pattern: Ptr<i8>, pattern_end: Ptr<i8>) -> bool {
    let mut name = name_str.c_str();
    let name_begin = name;
    let name_end = name.add(name_str.size());
    let mut pattern_next = pattern;
    let mut name_next = name;
    while pattern < pattern_end || name < name_end {
        if pattern < pattern_end {
            match *pattern as u8 {
                // Match any single character.
                b'?' => {
                    if name < name_end {
                        pattern = pattern.add(1);
                        name = name.add(1);
                        continue;
                    }
                }
                b'*' => {
                    // Match zero or more characters. Start by skipping over the wildcard
                    // and matching zero characters from name. If that fails, restart and
                    // match one more character than the last attempt.
                    pattern_next = pattern;
                    name_next = name.add(1);
                    pattern = pattern.add(1);
                    continue;
                }
                // Match an ordinary character.
                _ => {
                    if name < name_end && *name == *pattern {
                        pattern = pattern.add(1);
                        name = name.add(1);
                        continue;
                    }
                }
            }
        }
        // Failed to match a character. Restart if possible.
        if name_begin < name_next && name_next <= name_end {
            pattern = pattern_next;
            name = name_next;
            continue;
        }
        return false;
    }
    true
}

pub unsafe fn is_glob_pattern_plain(p0: *const string) -> bool { is_glob_pattern(Ptr::new(p0)) }

pub unsafe fn is_glob_pattern(pattern: Ptr<string>) -> bool {
    any_of::<_, i8>(pattern.begin(), pattern.end(), |c: i8| c as u8 == b'?' || c as u8 == b'*')
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestFilter {
    pub glob_patterns: vector<string, allocator<string>>,
    pub exact_match_patterns: UnorderedSetString,
}

impl UnitTestFilter {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.glob_patterns.assign_move_move(other.glob_patterns.p());
        self.exact_match_patterns.assign_move(other.exact_match_patterns.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.exact_match_patterns.destroy_2();
        self.glob_patterns.destroy_2();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { glob_patterns: vector::new(), exact_match_patterns: UnorderedSetString::new() }
    }

    /// Constructs a filter from a string of patterns separated by `:`.
    #[inline]
    pub unsafe fn construct(&self, filter: Ptr<string>) {
        self.m().glob_patterns = vector::<string, allocator<string>>::new();
        self.m().exact_match_patterns = UnorderedSetString::new();
        // By design "" filter matches "" string.
        rt::scoped!(vector<string, allocator<string>>, all_patterns = vector::<string, allocator<string>>::new());
        split_string(filter, b':' as i8, all_patterns.p());
        let exact_match_patterns_begin =
            partition(all_patterns.begin_mut(), all_patterns.end_mut(), Some(is_glob_pattern_plain));
        self.glob_patterns.reserve(distance(all_patterns.begin_mut(), exact_match_patterns_begin) as usize);
        move_string(
            all_patterns.begin_mut(),
            exact_match_patterns_begin,
            inserter(self.glob_patterns.p(), self.glob_patterns.begin_mut()),
        );
        move_string(
            exact_match_patterns_begin,
            all_patterns.end_mut(),
            inserter(self.exact_match_patterns.p(), self.exact_match_patterns.begin_mut()),
        );
    }

    /// Returns true if and only if name matches at least one of the patterns in
    /// the filter.
    #[inline]
    pub unsafe fn matches_name(&self, name: Ptr<string>) -> bool {
        ne_hash_const_iterator(self.exact_match_patterns.find(name), self.exact_match_patterns.end())
            || any_of(self.glob_patterns.begin(), self.glob_patterns.end(), move |pattern: Ptr<string>| {
                pattern_matches_string(name, pattern.c_str(), pattern.c_str().add(pattern.size()))
            })
    }
}

impl rt::Destroy for UnitTestFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnitTestFilter) { UnitTestFilter::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositiveAndNegativeUnitTestFilter {
    pub positive_filter: UnitTestFilter,
    pub negative_filter: UnitTestFilter,
}

impl PositiveAndNegativeUnitTestFilter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.negative_filter.destroy();
        self.positive_filter.destroy();
    }

    /// Constructs a positive and a negative filter from a string. The string
    /// contains a positive filter optionally followed by a '-' character and a
    /// negative filter. In case only a negative filter is provided the positive
    /// filter will be assumed "*".
    /// A filter is a list of patterns separated by ':'.
    #[inline]
    pub unsafe fn construct(&self, filter: Ptr<string>) {
        self.m().positive_filter = UnitTestFilter::new();
        self.m().negative_filter = UnitTestFilter::new();
        rt::scoped!(vector<string, allocator<string>>, positive_and_negative_filters = vector::<string, allocator<string>>::new());
        // NOTE: `split_string` always returns a non-empty container.
        split_string(filter, b'-' as i8, positive_and_negative_filters.p());
        let positive_filter = positive_and_negative_filters.front_mut();
        if positive_and_negative_filters.size() > 1 {
            {
                rt::scoped!(
                    string,
                    t = if positive_filter.empty() {
                        string::with_value(UNIVERSAL_FILTER.p().cast(), rt::zeroed!(allocator<i8>))
                    } else {
                        string::new_copy(positive_filter)
                    }
                );
                rt::object!(t_2 = UnitTestFilter::construct(t.p()));
                self.positive_filter.assign_move(t_2);
            }
            // TODO(b/214626361): Fail on multiple '-' characters
            // For the moment to preserve old behavior we concatenate the rest of the
            // string parts with `-` as separator to generate the negative filter.
            rt::scoped!(string, negative_filter_string = string::new_copy(positive_and_negative_filters.index_mut(1)));
            let mut i: usize = 2;
            while i < positive_and_negative_filters.size() {
                {
                    rt::object!(string, t = add_copy(negative_filter_string.p(), b'-' as i8));
                    rt::object!(string, t_2 = add_string_string_copy(t, positive_and_negative_filters.index_mut(i)));
                    negative_filter_string.assign_move(t_2);
                }
                i += 1;
            }
            rt::object!(t = UnitTestFilter::construct(negative_filter_string.p()));
            self.negative_filter.assign_move(t);
        } else {
            // In case we don't have a negative filter and positive filter is ""
            // we do not use UNIVERSAL_FILTER by design as opposed to when we have a
            // negative filter.
            rt::object!(t = UnitTestFilter::construct(positive_filter));
            self.positive_filter.assign_move(t);
        }
    }

    /// Returns true if and only if test name (this is generated by appending test
    /// suit name and test name via a '.' character) matches the positive filter
    /// and does not match the negative filter.
    #[inline]
    pub unsafe fn matches_test(&self, test_suite_name: Ptr<string>, test_name: Ptr<string>) -> bool {
        rt::object!(string, t = add_string_copy(test_suite_name, c".".p()));
        rt::object!(string, t_2 = add_string_string_copy(t, test_name));
        self.matches_name(t_2)
    }

    /// Returns true if and only if name matches the positive filter and does not
    /// match the negative filter.
    #[inline]
    pub unsafe fn matches_name(&self, name: Ptr<string>) -> bool {
        self.positive_filter.matches_name(name) && !self.negative_filter.matches_name(name)
    }
}

impl rt::Destroy for PositiveAndNegativeUnitTestFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut PositiveAndNegativeUnitTestFilter) {
        PositiveAndNegativeUnitTestFilter::destroy(&*this)
    }
}

impl UnitTestOptions {
    /// Returns true if "name" matches the ':' separated list of glob-style
    /// filters in "filter".
    pub unsafe fn matches_filter(name_str: Ptr<string>, filter: Ptr<i8>) -> bool {
        rt::scoped!(string, t = string::with_value(filter, rt::zeroed!(allocator<i8>)));
        rt::object!(t_2 = UnitTestFilter::construct(t.p()));
        t_2.matches_name(name_str)
    }

    // Functions for processing the gtest_filter flag.

    /// Returns true if and only if the user-specified filter matches the test
    /// suite name and the test name.
    pub unsafe fn filter_matches_test(test_suite_name: Ptr<string>, test_name: Ptr<string>) -> bool {
        // Split --gtest_filter at '-', if there is one, to separate into
        // positive filter and negative filter portions
        rt::object!(t = PositiveAndNegativeUnitTestFilter::construct(FLAGS_GTEST_FILTER.p()));
        t.matches_test(test_suite_name, test_name)
    }
}

impl ScopedFakeTestPartResultReporter {
    /// The c'tor sets this object as the test part result reporter used
    /// by Google Test.  The 'result' parameter specifies where to report the
    /// results. This reporter will only catch failures generated in the current
    /// thread. DEPRECATED
    /// The c'tor sets this object as the test part result reporter used by
    /// Google Test.  The 'result' parameter specifies where to report the
    /// results. Intercepts only failures from the current thread.
    pub unsafe fn construct(&self, result: Ptr<TestPartResultArray>) {
        *self.p().cast::<TestPartResultReporterInterface>().m() = TestPartResultReporterInterface::new();
        self.m().vptr = Ptr::new(rt::table!(SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE));
        self.m().intercept_mode = InterceptMode::INTERCEPT_ONLY_CURRENT_THREAD;
        self.m().result = result;
        self.init();
    }

    /// Same as above, but you can choose the interception scope of this object.
    /// The c'tor sets this object as the test part result reporter used by
    /// Google Test.  The 'result' parameter specifies where to report the
    /// results.
    pub unsafe fn construct_with_intercept_mode(
        &self,
        intercept_mode: InterceptMode,
        result: Ptr<TestPartResultArray>,
    ) {
        *self.p().cast::<TestPartResultReporterInterface>().m() = TestPartResultReporterInterface::new();
        self.m().vptr = Ptr::new(rt::table!(SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE));
        self.m().intercept_mode = intercept_mode;
        self.m().result = result;
        self.init();
    }

    pub unsafe fn init(&self) {
        let impl_ = get_unit_test_impl();
        if matches!(self.intercept_mode, InterceptMode::INTERCEPT_ALL_THREADS) {
            self.m().old_reporter = impl_.get_global_test_part_result_reporter();
            impl_.set_global_test_part_result_reporter(self.p().cast());
        } else {
            self.m().old_reporter = impl_.get_test_part_result_reporter_for_current_thread();
            impl_.set_test_part_result_reporter_for_current_thread(self.p().cast());
        }
    }

    /// The d'tor restores the previous test part result reporter.
    /// The d'tor restores the test part result reporter used by Google Test
    /// before.
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE));
        let impl_ = get_unit_test_impl();
        if matches!(self.intercept_mode, InterceptMode::INTERCEPT_ALL_THREADS) {
            impl_.set_global_test_part_result_reporter(self.old_reporter);
        } else {
            impl_.set_test_part_result_reporter_for_current_thread(self.old_reporter);
        }
        TestPartResultReporterInterface::destroy(self);
    }

    /// Appends the TestPartResult object to the TestPartResultArray
    /// received in the constructor.
    ///
    /// This method is from the TestPartResultReporterInterface
    /// interface.
    /// Increments the test part result count and remembers the result.
    /// This method is from the TestPartResultReporterInterface interface.
    pub unsafe fn report_test_part_result(&self, result: Ptr<TestPartResult>) { self.result.append(result); }
}

/// Returns the type ID of ::testing::Test.  We should always call this
/// instead of get_type_id< ::testing::Test>() to get the type ID of
/// testing::Test.  This is to work around a suspected linker bug when
/// using Google Test as a framework on Mac OS X.  The bug causes
/// get_type_id< ::testing::Test>() to return different values depending
/// on whether the call is from the Google Test framework itself or
/// from user test code.  get_test_type_id() is guaranteed to always
/// return the same value, as it always calls get_type_id<>() from the
/// gtest.cc, which is within the Google Test framework.
pub unsafe fn get_test_type_id() -> Ptr<rt::c_void> { get_type_id_test() }

/// The value of get_test_type_id() as seen from within the Google Test
/// library.  This is solely for testing get_test_type_id().
pub static TEST_TYPE_ID_IN_GOOGLE_TEST: rt::Late<Ptr<rt::c_void>> = rt::Late::zeroed();

pub unsafe fn start_test_type_id_in_google_test() { *TEST_TYPE_ID_IN_GOOGLE_TEST.start().m() = get_test_type_id(); }

/// This predicate-formatter checks that 'results' contains a test part
/// failure of the given type and that the failure message contains the
/// given substring.
pub unsafe fn has_one_failure(
    ret: Ptr<AssertionResult>,
    p1: Ptr<i8>,
    p2: Ptr<i8>,
    p3: Ptr<i8>,
    results: Ptr<TestPartResultArray>,
    type_: TestPartResultType,
    substr: Ptr<string>,
) {
    rt::scoped!(
        string,
        expected = string::with_value(
            if matches!(type_, TestPartResultType::FatalFailure) {
                c"1 fatal failure".p()
            } else {
                c"1 non-fatal failure".p()
            },
            rt::zeroed!(allocator<i8>)
        )
    );
    rt::object!(msg = Message::construct());
    if results.size() != 1 {
        msg.shl_i8_array::<11>(Ptr::new(rt::literal(b"Expected: \0")))
            .shl_string(expected.p())
            .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
            .shl_i8_array::<11>(Ptr::new(rt::literal(b"  Actual: \0")))
            .shl(results.size())
            .shl_i8_array::<10>(Ptr::new(rt::literal(b" failures\0")));
        let mut i: i32 = 0;
        while i < results.size() {
            msg.shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0"))).shl_2(results.get_test_part_result(i));
            i += 1;
        }
        {
            rt::object!(AssertionResult, t = assertion_failure());
            ret.construct_copy(t.shl_3(msg));
        }
        return;
    }
    let r = results.get_test_part_result(0);
    if r.type_() != type_ {
        {
            rt::object!(AssertionResult, t = assertion_failure());
            ret.construct_copy(
                t.shl::<[i8; 11]>(Ptr::new(rt::literal(b"Expected: \0")))
                    .shl(expected.p())
                    .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
                    .shl::<[i8; 11]>(Ptr::new(rt::literal(b"  Actual:\n\0")))
                    .shl_3(r),
            );
        }
        return;
    }
    if strstr_str(r.message(), substr.c_str()).is_null() {
        {
            rt::object!(AssertionResult, t = assertion_failure());
            ret.construct_copy(
                t.shl::<[i8; 11]>(Ptr::new(rt::literal(b"Expected: \0")))
                    .shl(expected.p())
                    .shl::<[i8; 14]>(Ptr::new(rt::literal(b" containing \"\0")))
                    .shl(substr)
                    .shl::<[i8; 3]>(Ptr::new(rt::literal(b"\"\n\0")))
                    .shl::<[i8; 11]>(Ptr::new(rt::literal(b"  Actual:\n\0")))
                    .shl_3(r),
            );
        }
        return;
    }
    assertion_success(ret);
}

impl SingleFailureChecker {
    /// The constructor remembers the arguments.
    /// The constructor of SingleFailureChecker remembers where to look up
    /// test part results, what type of failure we expect, and what
    /// substring the failure message should contain.
    pub unsafe fn construct(&self, results: Ptr<TestPartResultArray>, type_: TestPartResultType, substr: Ptr<string>) {
        self.m().results = results;
        self.m().type_ = type_;
        self.m().substr = string::new_copy(substr);
    }

    /// The destructor of SingleFailureChecker verifies that the given
    /// TestPartResultArray contains exactly one failure that has the given
    /// type and contains the given substring.  If that's not the case, a
    /// non-fatal failure will be generated.
    pub unsafe fn destroy(&self) {
        {
            rt::object!(AssertionResult, mut gtest_ar = has_one_failure(c"*results_".p(), c"type_".p(), c"substr_".p(), self.results, self.type_, self.substr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                        1090,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.substr.destroy();
    }
}

impl DefaultGlobalTestPartResultReporter {
    pub unsafe fn construct(&self, unit_test: Ptr<UnitTestImpl>) {
        *self.p().cast::<TestPartResultReporterInterface>().m() = TestPartResultReporterInterface::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_GLOBAL_TEST_PART_RESULT_REPORTER_VTABLE));
        self.m().unit_test = unit_test;
    }

    /// Implements the TestPartResultReporterInterface. Reports the test part
    /// result in the current test.
    pub unsafe fn report_test_part_result(&self, result: Ptr<TestPartResult>) {
        self.unit_test.current_test_result().add_test_part_result(result);
        self.unit_test.listeners().repeater().on_test_part_result(result);
    }
}

impl DefaultPerThreadTestPartResultReporter {
    pub unsafe fn construct(&self, unit_test: Ptr<UnitTestImpl>) {
        *self.p().cast::<TestPartResultReporterInterface>().m() = TestPartResultReporterInterface::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_PER_THREAD_TEST_PART_RESULT_REPORTER_VTABLE));
        self.m().unit_test = unit_test;
    }

    /// Implements the TestPartResultReporterInterface. The implementation just
    /// delegates to the current global test part result reporter of *unit_test.
    pub unsafe fn report_test_part_result(&self, result: Ptr<TestPartResult>) {
        self.unit_test.get_global_test_part_result_reporter().report_test_part_result(result);
    }
}

impl UnitTestImpl {
    // There are two different ways to register your own TestPartResultReporter.
    // You can register your own reporter to listen either only for test results
    // from the current thread or for results from all threads.
    // By default, each per-thread test result reporter just passes a new
    // TestPartResult to the global test result reporter, which registers the
    // test part result for the currently running test.

    /// Returns the global test part result reporter.
    pub unsafe fn get_global_test_part_result_reporter(&self) -> Ptr<TestPartResultReporterInterface> {
        rt::object!(lock = GTestMutexLock::construct(self.global_test_part_result_reporter_mutex.base.p()));
        self.global_test_part_result_reporter
    }

    /// Sets the global test part result reporter.
    pub unsafe fn set_global_test_part_result_reporter(&self, reporter: Ptr<TestPartResultReporterInterface>) {
        rt::object!(lock = GTestMutexLock::construct(self.global_test_part_result_reporter_mutex.base.p()));
        self.m().global_test_part_result_reporter = reporter;
    }

    /// Returns the test part result reporter for the current thread.
    pub unsafe fn get_test_part_result_reporter_for_current_thread(&self) -> Ptr<TestPartResultReporterInterface> {
        *self.per_thread_test_part_result_reporter.get::<InstanceValueHolderFactory>()
    }

    /// Sets the test part result reporter for the current thread.
    pub unsafe fn set_test_part_result_reporter_for_current_thread(
        &self,
        reporter: Ptr<TestPartResultReporterInterface>,
    ) {
        self.per_thread_test_part_result_reporter.set::<InstanceValueHolderFactory>(reporter);
    }

    /// Gets the number of successful test suites.
    pub unsafe fn successful_test_suite_count(&self) -> i32 {
        count_if(self.test_suites.p(), Some(test_suite_passed_plain))
    }

    /// Gets the number of failed test suites.
    pub unsafe fn failed_test_suite_count(&self) -> i32 {
        count_if(self.test_suites.p(), Some(test_suite_failed_plain))
    }

    /// Gets the number of all test suites.
    pub unsafe fn total_test_suite_count(&self) -> i32 { self.test_suites.size() as i32 }

    /// Gets the number of all test suites that contain at least one test
    /// that should run.
    pub unsafe fn test_suite_to_run_count(&self) -> i32 {
        count_if(self.test_suites.p(), Some(should_run_test_suite_plain))
    }

    /// Gets the number of successful tests.
    pub unsafe fn successful_test_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::successful_test_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of skipped tests.
    pub unsafe fn skipped_test_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::skipped_test_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of failed tests.
    pub unsafe fn failed_test_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::failed_test_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::reportable_disabled_test_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of disabled tests.
    pub unsafe fn disabled_test_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::disabled_test_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::reportable_test_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of all tests.
    pub unsafe fn total_test_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::total_test_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of tests that should run.
    pub unsafe fn test_to_run_count(&self) -> i32 {
        sum_over_test_suite_list(
            self.test_suites.p(),
            rt::MemberFn::new(TestSuite::test_to_run_count_plain as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Returns the current OS stack trace as an std::string.
    ///
    /// The maximum number of stack frames to be included is specified by
    /// the gtest_stack_trace_depth flag.  The skip_count parameter
    /// specifies the number of top frames to be skipped, which doesn't
    /// count against the number of frames to be included.
    ///
    /// For example, if Foo() calls bar(), which in turn calls
    /// current_os_stack_trace_except_top(1), Foo() will be included in the
    /// trace but bar() and current_os_stack_trace_except_top() won't.
    #[inline(never)]
    pub unsafe fn current_os_stack_trace_except_top(&self, ret: Ptr<string>, skip_count: i32) {
        // Skips the user-specified number of frames plus this function
        // itself.
        // NOLINT
        self.os_stack_trace_getter().cast::<OsStackTraceGetter>().current_stack_trace(
            ret,
            *FLAGS_GTEST_STACK_TRACE_DEPTH.p(),
            skip_count.wrapping_add(1),
        );
    }
}

/// A helper class for measuring elapsed times.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Timer {
    pub start: time_point<steady_clock, nanoseconds>,
}

impl Timer {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: rt::same_bytes(now_2()) } }

    /// Return time elapsed in milliseconds since the timer was created.
    #[inline]
    pub unsafe fn elapsed(&self) -> isize {
        duration_cast::<_, i64, 1000, 1000000, 1000000>(sub_time_point(rt::same_bytes(now_2()), self.start)).count()
            as isize
    }
}

/// Returns a timestamp as milliseconds since the epoch. Note this time may jump
/// around subject to adjustments by the system, to measure elapsed time use
/// Timer instead.
pub unsafe fn get_time_in_millis() -> isize {
    duration_cast::<_, i64, 1000, 1000, 1000>(sub_time_point::<system_clock, 1000000>(
        rt::same_bytes(now_3()),
        rt::same_bytes(from_time_t(0)),
    ))
    .count() as isize
}

impl String {
    /// Compares two C strings.  Returns true if and only if they have the same
    /// content.
    ///
    /// Unlike strcmp(), this function can handle NULL argument(s).  A
    /// NULL C string is considered different to any non-NULL C string,
    /// including the empty string.
    /// Compares two C strings.  Returns true if and only if they have the same
    /// content.
    ///
    /// Unlike strcmp(), this function can handle NULL argument(s).  A NULL
    /// C string is considered different to any non-NULL C string,
    /// including the empty string.
    pub unsafe fn c_string_equals(lhs: Ptr<i8>, rhs: Ptr<i8>) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        strcmp(lhs.raw(), rhs.raw()) == 0
    }
}

/// Converts an array of wide chars to a narrow string using the UTF-8
/// encoding, and streams the result to the given Message object.
pub unsafe fn stream_wide_chars_to_message(wstr: Ptr<i32>, length: usize, msg: Ptr<Message>) {
    let mut i: usize = 0;
    while i != length {
        // NOLINT
        if *wstr.add(i) != 0 {
            {
                rt::object!(string, t = wide_string_to_utf8(wstr.add(i), length.wrapping_sub(i) as i32));
                msg.shl_string(t);
            }
            while i != length && *wstr.add(i) != 0 {
                i = i.wrapping_add(1);
            }
        } else {
            msg.shl_3::<i8, _>(0);
            i = i.wrapping_add(1);
        }
    }
}

/// Splits a given string on a given delimiter, populating a given
/// vector with the fields.
pub unsafe fn split_string(str_: Ptr<string>, delimiter: i8, dest: Ptr<vector<string, allocator<string>>>) {
    rt::scoped!(vector<string, allocator<string>>, parsed = vector::<string, allocator<string>>::new());
    let mut pos: usize = 0;
    while always_true() {
        let colon = str_.find_2(delimiter, pos);
        if colon == usize::MAX {
            {
                rt::object!(string, t = str_.substr(pos, usize::MAX));
                parsed.push_back(t);
            }
            break;
        } else {
            {
                rt::object!(string, t = str_.substr(pos, colon.wrapping_sub(pos)));
                parsed.push_back(t);
            }
            pos = colon.wrapping_add(1);
        }
    }
    dest.swap(parsed.p());
}

impl Message {
    /// Constructs an empty Message.
    /// Constructs an empty Message.
    /// We allocate the stringstream separately because otherwise each use of
    /// ASSERT/EXPECT in a procedure adds over 200 bytes to the procedure's
    /// stack frame leading to huge stack frames in some cases; gcc does not reuse
    /// the stack space.
    pub unsafe fn construct(&self) {
        let p = rt::operator_new(size_of::<stringstream>()).cast::<stringstream>();
        p.construct();
        self.m().ss = unique_ptr::<stringstream, default_delete<stringstream>>::with_ptr(p);
        // By default, we want there to be enough precision when printing
        // a double to a Message.
        print___iom_t5(self.ss.deref().cast::<u8>().add(16).cast(), setprecision_2(15 + 2));
    }

    /// These two overloads allow streaming a wide C string to a Message
    /// using the UTF-8 encoding.
    pub unsafe fn shl_i32(&self, wide_c_str: Ptr<i32>) -> Ptr<Self> {
        rt::object!(string, t = String::show_wide_c_string(wide_c_str));
        self.shl_string(t)
    }

    pub unsafe fn shl_i32_mut(&self, wide_c_str: Ptr<i32>) -> Ptr<Self> {
        rt::object!(string, t = String::show_wide_c_string(wide_c_str));
        self.shl_string(t)
    }

    /// Converts the given wide string to a narrow string using the UTF-8
    /// encoding, and streams the result to this Message object.
    pub unsafe fn shl_wstring(&self, wstr: Ptr<wstring>) -> Ptr<Self> {
        stream_wide_chars_to_message(wstr.c_str(), wstr.length(), self.p());
        self.p()
    }

    /// Gets the text streamed to this object so far as an std::string.
    /// Each '\0' character in the buffer is replaced with "\\0".
    ///
    /// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
    pub unsafe fn get_string(&self, ret: Ptr<string>) { string_stream_to_string(ret, self.ss.get()); }
}

pub unsafe fn calculate_optimal_edits(
    ret: Ptr<vector<EditType, allocator<EditType>>>,
    left: Ptr<vector<usize, allocator<usize>>>,
    right: Ptr<vector<usize, allocator<usize>>>,
) {
    rt::scoped!(
        VectorF64Vector,
        costs = VectorF64Vector::with_n_and_value_3(
            left.size().wrapping_add(1),
            Ptr::to(&mut rt::scoped(vector::<f64, allocator<f64>>::with_n(right.size().wrapping_add(1))).0)
        )
    );
    rt::scoped!(
        VectorEditType,
        best_move = VectorEditType::with_n_and_value_3(
            left.size().wrapping_add(1),
            Ptr::to(&mut rt::scoped(vector::<EditType, allocator<EditType>>::with_n(right.size().wrapping_add(1))).0)
        )
    );
    // Populate for empty right.
    let mut l_i: usize = 0;
    while l_i < costs.size() {
        *costs.index_mut(l_i).index_mut(0).m() = l_i as f64;
        *best_move.index_mut(l_i).index_mut(0).m() = EditType::Remove;
        l_i += 1;
    }
    // Populate for empty left.
    let mut r_i: usize = 1;
    while r_i < costs.index_mut(0).size() {
        *costs.index_mut(0).index_mut(r_i).m() = r_i as f64;
        *best_move.index_mut(0).index_mut(r_i).m() = EditType::Add;
        r_i += 1;
    }
    let mut l_i: usize = 0;
    while l_i < left.size() {
        let mut r_i: usize = 0;
        while r_i < right.size() {
            'next: {
                if *left.index(l_i) == *right.index(r_i) {
                    // Found a match. Consume it.
                    *costs.index_mut(l_i + 1).index_mut(r_i + 1).m() = *costs.index_mut(l_i).index_mut(r_i);
                    *best_move.index_mut(l_i + 1).index_mut(r_i + 1).m() = EditType::Match;
                    break 'next;
                }
                let add = *costs.index_mut(l_i + 1).index_mut(r_i);
                let remove = *costs.index_mut(l_i).index_mut(r_i + 1);
                let replace = *costs.index_mut(l_i).index_mut(r_i);
                if add < remove && add < replace {
                    *costs.index_mut(l_i + 1).index_mut(r_i + 1).m() = add + 1.0;
                    *best_move.index_mut(l_i + 1).index_mut(r_i + 1).m() = EditType::Add;
                } else if remove < add && remove < replace {
                    *costs.index_mut(l_i + 1).index_mut(r_i + 1).m() = remove + 1.0;
                    *best_move.index_mut(l_i + 1).index_mut(r_i + 1).m() = EditType::Remove;
                } else {
                    // We make replace a little more expensive than add/remove to lower
                    // their priority.
                    *costs.index_mut(l_i + 1).index_mut(r_i + 1).m() = replace + 1.00001;
                    *best_move.index_mut(l_i + 1).index_mut(r_i + 1).m() = EditType::Replace;
                }
            }
            r_i += 1;
        }
        l_i += 1;
    }
    // Reconstruct the best path. We do it in reverse order.
    *ret.m() = vector::new();
    let _best_path = rt::guard(ret);
    let mut l_i = left.size();
    let mut r_i = right.size();
    while l_i > 0 || r_i > 0 {
        let move_ = *best_move.index_mut(l_i).index_mut(r_i);
        ret.push_back_copy(move_);
        l_i = l_i.wrapping_sub(!matches!(move_, EditType::Add) as usize);
        r_i = r_i.wrapping_sub(!matches!(move_, EditType::Remove) as usize);
    }
    reverse(ret.begin_mut(), ret.end_mut());
    core::mem::forget(_best_path);
}

/// Helper class to convert string into ids with deduplication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalStrings {
    pub ids: MapUsizeString,
}

impl InternalStrings {
    #[inline]
    pub unsafe fn construct(&self) { self.ids.construct(); }

    #[inline]
    pub unsafe fn destroy(&self) { self.ids.destroy(); }

    #[inline]
    pub unsafe fn get_id(&self, str_: Ptr<string>) -> usize {
        let it = self.ids.find_mut(str_);
        if ne(it, self.ids.end_mut()) {
            return it.arrow().second;
        }
        let id = self.ids.size();
        let p = self.ids.index_copy(str_);
        *p.m() = id;
        *p
    }
}

impl rt::Destroy for InternalStrings {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalStrings) { InternalStrings::destroy(&*this) }
}

pub unsafe fn calculate_optimal_edits_string(
    ret: Ptr<vector<EditType, allocator<EditType>>>,
    left: Ptr<vector<string, allocator<string>>>,
    right: Ptr<vector<string, allocator<string>>>,
) {
    rt::scoped!(vector<usize, allocator<usize>>, left_ids = vector::<usize, allocator<usize>>::new());
    rt::scoped!(vector<usize, allocator<usize>>, right_ids = vector::<usize, allocator<usize>>::new());
    {
        rt::object!(intern_table = InternalStrings::construct());
        let mut i: usize = 0;
        while i < left.size() {
            left_ids.push_back_usize(intern_table.get_id(left.index(i)));
            i += 1;
        }
        let mut i: usize = 0;
        while i < right.size() {
            right_ids.push_back_usize(intern_table.get_id(right.index(i)));
            i += 1;
        }
    }
    calculate_optimal_edits(ret, left_ids.p(), right_ids.p());
}

/// Helper class that holds the state for one hunk and prints it out to the
/// stream.
/// It reorders adds/removes when possible to group all removes before all
/// adds. It also adds the hunk header before printint into the stream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hunk {
    pub left_start: usize,
    pub right_start: usize,
    pub adds: usize,
    pub removes: usize,
    pub common: usize,
    pub hunk: ListI8,
    pub hunk_adds: ListI8,
    pub hunk_removes: ListI8,
}

impl Hunk {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.hunk_removes.destroy::<()>();
        self.hunk_adds.destroy::<()>();
        self.hunk.destroy::<()>();
    }

    #[inline]
    pub unsafe fn construct(&self, left_start: usize, right_start: usize) {
        self.m().left_start = left_start;
        self.m().right_start = right_start;
        self.m().adds = 0;
        self.m().removes = 0;
        self.m().common = 0;
        self.hunk.construct();
        self.hunk_adds.construct();
        self.hunk_removes.construct();
    }

    #[inline]
    pub unsafe fn push_line(&self, edit: i8, line: Ptr<i8>) {
        match edit as u8 {
            b' ' => {
                self.m().common = self.common.wrapping_add(1);
                self.flush_edits();
                self.hunk.push_back(Ptr::to(&mut make_pair::<i8, Ptr<Ptr<i8>>, _, _, i8, Ptr<i8>>(b' ' as i8, line)));
            }
            b'-' => {
                self.m().removes = self.removes.wrapping_add(1);
                self.hunk_removes
                    .push_back(Ptr::to(&mut make_pair::<i8, Ptr<Ptr<i8>>, _, _, i8, Ptr<i8>>(b'-' as i8, line)));
            }
            b'+' => {
                self.m().adds = self.adds.wrapping_add(1);
                self.hunk_adds
                    .push_back(Ptr::to(&mut make_pair::<i8, Ptr<Ptr<i8>>, _, _, i8, Ptr<i8>>(b'+' as i8, line)));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn print_to(&self, os: Ptr<ostream>) {
        self.print_header(os);
        self.flush_edits();
        let it = __list_const_iterator::from___list_iterator(self.hunk.begin_mut());
        while ne_list_const_iterator(it, __list_const_iterator::from___list_iterator(self.hunk.end_mut())) {
            print_str(print_str(print_i8(os, it.first), it.second), c"\n".p());
            it.inc();
        }
    }

    #[inline]
    pub unsafe fn has_edits(&self) -> bool { self.adds != 0 || self.removes != 0 }

    #[inline]
    pub unsafe fn flush_edits(&self) {
        self.hunk.splice(__list_const_iterator::from___list_iterator(self.hunk.end_mut()), self.hunk_removes.p());
        self.hunk.splice(__list_const_iterator::from___list_iterator(self.hunk.end_mut()), self.hunk_adds.p());
    }

    /// Print a unified diff header for one hunk.
    /// The format is
    ///   "@@ -<left_start>,<left_length> +<right_start>,<right_length> @@"
    /// where the left/right lengths are omitted if unnecessary.
    #[inline]
    pub unsafe fn print_header(&self, ss: Ptr<ostream>) {
        let left_length = self.removes.wrapping_add(self.common);
        let right_length = self.adds.wrapping_add(self.common);
        print_str(print_str(ss, c"@@ ".p()), c"-".p()).shl_usize(self.left_start);
        if left_length != 1 {
            print_str(ss, c",".p()).shl_usize(left_length);
        }
        print_str(print_str(ss, c" ".p()), c"+".p()).shl_usize(self.right_start);
        if right_length != 1 {
            print_str(ss, c",".p()).shl_usize(right_length);
        }
        print_str(ss, c" @@\n".p());
    }
}

impl rt::Destroy for Hunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut Hunk) { Hunk::destroy(&*this) }
}

/// Create a list of diff hunks in Unified diff format.
/// Each hunk has a header generated by print_header above plus a body with
/// lines prefixed with ' ' for no change, '-' for deletion and '+' for
/// addition.
/// 'context' represents the desired unchanged prefix/suffix around the diff.
/// If two hunks are close enough that their contexts overlap, then they are
/// joined into one hunk.
pub unsafe fn create_unified_diff(
    ret: Ptr<string>,
    left: Ptr<vector<string, allocator<string>>>,
    right: Ptr<vector<string, allocator<string>>>,
    context: usize,
) {
    rt::object!(vector<EditType, allocator<EditType>>, edits = calculate_optimal_edits_string(left, right));
    let mut l_i: usize = 0;
    let mut r_i: usize = 0;
    let mut edit_i: usize = 0;
    rt::object!(ss = stringstream::construct());
    while edit_i < edits.size() {
        // Find first edit.
        while edit_i < edits.size() && matches!(*edits.index(edit_i), EditType::Match) {
            l_i = l_i.wrapping_add(1);
            r_i = r_i.wrapping_add(1);
            edit_i += 1;
        }
        // Find the first line to include in the hunk.
        let prefix_context = l_i.min(context);
        rt::object!(
            hunk = Hunk::construct(
                l_i.wrapping_sub(prefix_context).wrapping_add(1),
                r_i.wrapping_sub(prefix_context).wrapping_add(1)
            )
        );
        let mut i = prefix_context;
        while i > 0 {
            hunk.push_line(b' ' as i8, left.index(l_i.wrapping_sub(i)).c_str());
            i -= 1;
        }
        // Iterate the edits until we found enough suffix for the hunk or the input
        // is over.
        let mut n_suffix: usize = 0;
        while edit_i < edits.size() {
            if n_suffix >= context {
                // Continue only if the next hunk is very close.
                let it = edits.begin().add(edit_i as i32 as isize);
                while !eq_wrap_iter(it, edits.end()) && matches!(*it.deref(), EditType::Match) {
                    it.inc();
                }
                if eq_wrap_iter(it, edits.end())
                    || (sub_wrap_iter(it, edits.begin()) as usize).wrapping_sub(edit_i) >= context
                {
                    // There is no next edit or it is too far away.
                    break;
                }
            }
            let edit = *edits.index(edit_i);
            // Reset count when a non match is found.
            n_suffix = if matches!(edit, EditType::Match) { n_suffix.wrapping_add(1) } else { 0 };
            if matches!(edit, EditType::Match | EditType::Remove | EditType::Replace) {
                hunk.push_line(
                    if matches!(edit, EditType::Match) { b' ' as i8 } else { b'-' as i8 },
                    left.index(l_i).c_str(),
                );
            }
            if matches!(edit, EditType::Add | EditType::Replace) {
                hunk.push_line(b'+' as i8, right.index(r_i).c_str());
            }
            // Advance indices, depending on edit type.
            l_i = l_i.wrapping_add(!matches!(edit, EditType::Add) as usize);
            r_i = r_i.wrapping_add(!matches!(edit, EditType::Remove) as usize);
            edit_i += 1;
        }
        if !hunk.has_edits() {
            // We are done. We don't want this hunk.
            break;
        }
        hunk.print_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    }
    ss.str(ret);
}

/// The string representation of the values received in eq_failure() are already
/// escaped. Split them on escaped '\n' boundaries. Leave all other escaped
/// characters the same.
pub unsafe fn split_escaped_string(ret: Ptr<vector<string, allocator<string>>>, str_: Ptr<string>) {
    *ret.m() = vector::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    let mut end = str_.size();
    if end > 2 && *str_.index(0) as u8 == b'"' && *str_.index(end - 1) as u8 == b'"' {
        start = start.wrapping_add(1);
        end -= 1;
    }
    let mut escaped = false;
    let mut i = start;
    while i.wrapping_add(1) < end {
        if escaped {
            escaped = false;
            if *str_.index(i) as u8 == b'n' {
                {
                    rt::object!(string, t = str_.substr(start, i.wrapping_sub(start).wrapping_sub(1)));
                    ret.push_back(t);
                }
                start = i.wrapping_add(1);
            }
        } else {
            escaped = *str_.index(i) == 92;
        }
        i = i.wrapping_add(1);
    }
    {
        rt::object!(string, t = str_.substr(start, end.wrapping_sub(start)));
        ret.push_back(t);
    }
    core::mem::forget(_lines);
}

/// Constructs and returns the message for an equality assertion
/// (e.g. ASSERT_EQ, EXPECT_STREQ, etc) failure.
///
/// The first four parameters are the expressions used in the assertion
/// and their values, as strings.  For example, for ASSERT_EQ(foo, bar)
/// where foo is 5 and bar is 6, we have:
///
///   lhs_expression: "foo"
///   rhs_expression: "bar"
///   lhs_value:      "5"
///   rhs_value:      "6"
///
/// The ignoring_case parameter is true if and only if the assertion is a
/// *_STRCASEEQ*.  When it's true, the string "Ignoring case" will
/// be inserted into the message.
pub unsafe fn eq_failure(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs_value: Ptr<string>,
    rhs_value: Ptr<string>,
    ignoring_case: bool,
) {
    rt::object!(msg = Message::construct());
    msg.shl_i8_array::<35>(Ptr::new(rt::literal(b"Expected equality of these values:\0")));
    msg.shl_i8_array::<4>(Ptr::new(rt::literal(b"\n  \0"))).shl_4(lhs_expression);
    if !eq_str(lhs_value, lhs_expression) {
        msg.shl_i8_array::<16>(Ptr::new(rt::literal(b"\n    Which is: \0"))).shl_string(lhs_value);
    }
    msg.shl_i8_array::<4>(Ptr::new(rt::literal(b"\n  \0"))).shl_4(rhs_expression);
    if !eq_str(rhs_value, rhs_expression) {
        msg.shl_i8_array::<16>(Ptr::new(rt::literal(b"\n    Which is: \0"))).shl_string(rhs_value);
    }
    if ignoring_case {
        msg.shl_i8_array::<15>(Ptr::new(rt::literal(b"\nIgnoring case\0")));
    }
    if !lhs_value.empty() && !rhs_value.empty() {
        rt::object!(vector<string, allocator<string>>, lhs_lines = split_escaped_string(lhs_value));
        rt::object!(vector<string, allocator<string>>, rhs_lines = split_escaped_string(rhs_value));
        if lhs_lines.size() > 1 || rhs_lines.size() > 1 {
            rt::temp!(t, string);
            msg.shl_i8_array::<13>(Ptr::new(rt::literal(b"\nWith diff:\n\0"))).shl_string({
                create_unified_diff(t.p(), lhs_lines, rhs_lines, 2);
                t.live()
            });
        }
    }
    rt::object!(AssertionResult, t = assertion_failure());
    ret.construct_copy(t.shl_3(msg));
}

/// Constructs a failure message for Boolean assertions such as EXPECT_TRUE.
pub unsafe fn get_bool_assertion_failure_message(
    ret: Ptr<string>,
    assertion_result: Ptr<AssertionResult>,
    expression_text: Ptr<i8>,
    actual_predicate_value: Ptr<i8>,
    expected_predicate_value: Ptr<i8>,
) {
    let actual_message = assertion_result.message();
    rt::object!(msg = Message::construct());
    msg.shl_i8_array::<11>(Ptr::new(rt::literal(b"Value of: \0")))
        .shl_4(expression_text)
        .shl_i8_array::<12>(Ptr::new(rt::literal(b"\n  Actual: \0")))
        .shl_4(actual_predicate_value);
    if *actual_message.add(0) != 0 {
        msg.shl_i8_array::<3>(Ptr::new(rt::literal(b" (\0")))
            .shl_4(actual_message)
            .shl_i8_array::<2>(Ptr::new(rt::literal(b")\0")));
    }
    msg.shl_i8_array::<12>(Ptr::new(rt::literal(b"\nExpected: \0"))).shl_4(expected_predicate_value);
    msg.get_string(ret);
}

/// Helper function for implementing ASSERT_NEAR. Treats infinity as a specific
/// value, such that comparing infinity to infinity is equal, the distance
/// between -infinity and +infinity is infinity, and infinity <= infinity is
/// true.
pub unsafe fn double_near_pred_format(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    abs_error_expr: Ptr<i8>,
    val1: f64,
    val2: f64,
    abs_error: f64,
) {
    // We want to return success when the two values are infinity and at least
    // one of the following is true:
    //  * The values are the same-signed infinity.
    //  * The error limit itself is infinity.
    // This is done here so that we don't end up with a NaN when calculating the
    // difference in values.
    if isinf_f64(val1)
        && isinf_f64(val2)
        && (signbit_f64(val1) == signbit_f64(val2) || (abs_error > 0.0 && isinf_f64(abs_error)))
    {
        assertion_success(ret);
        return;
    }
    let diff: f64 = rt::math::fabs(val1 - val2);
    if diff <= abs_error {
        assertion_success(ret);
        return;
    }
    // Find the value which is closest to zero.
    let min_abs: f64 = rt::min(rt::math::fabs(val1), rt::math::fabs(val2));
    // Find the distance to the next double from that value.
    let epsilon = nextafter(min_abs, f64::INFINITY) - min_abs;
    // Detect the case where abs_error is so small that EXPECT_NEAR is
    // effectively the same as EXPECT_EQUAL, and give an informative error
    // message so that the situation can be more easily understood without
    // requiring exotic floating-point knowledge.
    // Don't do an epsilon check if abs_error is zero because that implies
    // that an equality check was actually intended.
    if !isnan_f64(val1) && !isnan_f64(val2) && abs_error > 0.0 && abs_error < epsilon {
        {
            rt::object!(AssertionResult, t = assertion_failure());
            ret.construct_copy(t.shl::<[i8; 24]>(Ptr::new(rt::literal(b"The difference between \0"))).shl_2(expr1.p()).shl::<[i8; 6]>(Ptr::new(rt::literal(b" and \0"))).shl_2(expr2.p()).shl::<[i8; 5]>(Ptr::new(rt::literal(b" is \0"))).shl_2(diff.p()).shl::<[i8; 9]>(Ptr::new(rt::literal(b", where\n\0"))).shl_2(expr1.p()).shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0"))).shl_2(val1.p()).shl::<[i8; 3]>(Ptr::new(rt::literal(b",\n\0"))).shl_2(expr2.p()).shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0"))).shl_2(val2.p()).shl::<[i8; 27]>(Ptr::new(rt::literal(b".\nThe abs_error parameter \0"))).shl_2(abs_error_expr.p()).shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0"))).shl_2(abs_error.p()).shl::<[i8; 100]>(Ptr::new(rt::literal(b" which is smaller than the minimum distance between doubles for numbers of this magnitude which is \0"))).shl_2(epsilon.p()).shl::<[i8; 106]>(Ptr::new(rt::literal(b", thus making this EXPECT_NEAR check equivalent to EXPECT_EQUAL. Consider using EXPECT_DOUBLE_EQ instead.\0"))));
        }
        return;
    }
    rt::object!(AssertionResult, t = assertion_failure());
    ret.construct_copy(
        t.shl::<[i8; 24]>(Ptr::new(rt::literal(b"The difference between \0")))
            .shl_2(expr1.p())
            .shl::<[i8; 6]>(Ptr::new(rt::literal(b" and \0")))
            .shl_2(expr2.p())
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" is \0")))
            .shl_2(diff.p())
            .shl::<[i8; 17]>(Ptr::new(rt::literal(b", which exceeds \0")))
            .shl_2(abs_error_expr.p())
            .shl::<[i8; 9]>(Ptr::new(rt::literal(b", where\n\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl_2(val1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b",\n\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl_2(val2.p())
            .shl::<[i8; 7]>(Ptr::new(rt::literal(b", and\n\0")))
            .shl_2(abs_error_expr.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl_2(abs_error.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b".\0"))),
    );
}

/// Helper template for implementing float_le() and double_le().
pub unsafe fn floating_point_le_f64(ret: Ptr<AssertionResult>, expr1: Ptr<i8>, expr2: Ptr<i8>, val1: f64, val2: f64) {
    // Returns success if val1 is less than val2,
    if val1 < val2 {
        assertion_success(ret);
        return;
    }
    // or if val1 is almost equal to val2.
    let lhs = Double::new(val1);
    let rhs = Double::new(val2);
    if lhs.almost_equals(rhs.p()) {
        assertion_success(ret);
        return;
    }
    // Note that the above two checks will both fail if either val1 or
    // val2 is NaN, as the IEEE floating-point standard requires that
    // any predicate involving a NaN must return false.

    rt::object!(val1_ss = stringstream::construct());
    print___iom_t5(val1_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setprecision_2(15 + 2))
        .shl_f64(val1);
    rt::object!(val2_ss = stringstream::construct());
    print___iom_t5(val2_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setprecision_2(15 + 2))
        .shl_f64(val2);
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 7]>(Ptr::new(rt::literal(b") <= (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b")\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"  Actual: \0")))
            .shl::<string>({
                string_stream_to_string(t_2.p(), val1_ss);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                string_stream_to_string(t_3.p(), val2_ss);
                t_3.live()
            }),
    );
}

pub unsafe fn floating_point_le_f32(ret: Ptr<AssertionResult>, expr1: Ptr<i8>, expr2: Ptr<i8>, val1: f32, val2: f32) {
    // Returns success if val1 is less than val2,
    if val1 < val2 {
        assertion_success(ret);
        return;
    }
    // or if val1 is almost equal to val2.
    let lhs = Float::new(val1);
    let rhs = Float::new(val2);
    if lhs.almost_equals(rhs.p()) {
        assertion_success(ret);
        return;
    }
    // Note that the above two checks will both fail if either val1 or
    // val2 is NaN, as the IEEE floating-point standard requires that
    // any predicate involving a NaN must return false.

    rt::object!(val1_ss = stringstream::construct());
    print___iom_t5(val1_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setprecision_2(6 + 2))
        .shl_f32(val1);
    rt::object!(val2_ss = stringstream::construct());
    print___iom_t5(val2_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setprecision_2(6 + 2))
        .shl_f32(val2);
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 7]>(Ptr::new(rt::literal(b") <= (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b")\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"  Actual: \0")))
            .shl::<string>({
                string_stream_to_string(t_2.p(), val1_ss);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                string_stream_to_string(t_3.p(), val2_ss);
                t_3.live()
            }),
    );
}

/// Asserts that val1 is less than, or almost equal to, val2.  Fails
/// otherwise.  In particular, it fails if either val1 or val2 is NaN.
pub unsafe fn float_le(ret: Ptr<AssertionResult>, expr1: Ptr<i8>, expr2: Ptr<i8>, val1: f32, val2: f32) {
    floating_point_le_f32(ret, expr1, expr2, val1, val2);
}

/// Asserts that val1 is less than, or almost equal to, val2.  Fails
/// otherwise.  In particular, it fails if either val1 or val2 is NaN.
pub unsafe fn double_le(ret: Ptr<AssertionResult>, expr1: Ptr<i8>, expr2: Ptr<i8>, val1: f64, val2: f64) {
    floating_point_le_f64(ret, expr1, expr2, val1, val2);
}

/// The helper function for {ASSERT|EXPECT}_STREQ.
pub unsafe fn cmp_helper_streq(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i8>,
    rhs: Ptr<i8>,
) {
    if String::c_string_equals(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    rt::object!(string, t = print_to_string::<Ptr<i8>, UniversalTersePrinterStr, ()>(lhs.p()));
    rt::object!(string, t_2 = print_to_string::<Ptr<i8>, UniversalTersePrinterStr, ()>(rhs.p()));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

/// The helper function for {ASSERT|EXPECT}_STRCASEEQ.
pub unsafe fn cmp_helper_strcaseeq(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i8>,
    rhs: Ptr<i8>,
) {
    if String::case_insensitive_c_string_equals(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    rt::object!(string, t = print_to_string::<Ptr<i8>, UniversalTersePrinterStr, ()>(lhs.p()));
    rt::object!(string, t_2 = print_to_string::<Ptr<i8>, UniversalTersePrinterStr, ()>(rhs.p()));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, true);
}

/// The helper function for {ASSERT|EXPECT}_STRNE.
pub unsafe fn cmp_helper_strne(
    ret: Ptr<AssertionResult>,
    s1_expression: Ptr<i8>,
    s2_expression: Ptr<i8>,
    s1: Ptr<i8>,
    s2: Ptr<i8>,
) {
    if !String::c_string_equals(s1, s2) {
        assertion_success(ret);
    } else {
        rt::object!(AssertionResult, t = assertion_failure());
        ret.construct_copy(
            t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
                .shl_2(s1_expression.p())
                .shl::<[i8; 7]>(Ptr::new(rt::literal(b") != (\0")))
                .shl_2(s2_expression.p())
                .shl::<[i8; 13]>(Ptr::new(rt::literal(b"), actual: \"\0")))
                .shl_2(s1.p())
                .shl::<[i8; 7]>(Ptr::new(rt::literal(b"\" vs \"\0")))
                .shl_2(s2.p())
                .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\"\0"))),
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_STRCASENE.
pub unsafe fn cmp_helper_strcasene(
    ret: Ptr<AssertionResult>,
    s1_expression: Ptr<i8>,
    s2_expression: Ptr<i8>,
    s1: Ptr<i8>,
    s2: Ptr<i8>,
) {
    if !String::case_insensitive_c_string_equals(s1, s2) {
        assertion_success(ret);
    } else {
        rt::object!(AssertionResult, t = assertion_failure());
        ret.construct_copy(
            t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
                .shl_2(s1_expression.p())
                .shl::<[i8; 7]>(Ptr::new(rt::literal(b") != (\0")))
                .shl_2(s2_expression.p())
                .shl::<[i8; 29]>(Ptr::new(rt::literal(b") (ignoring case), actual: \"\0")))
                .shl_2(s1.p())
                .shl::<[i8; 7]>(Ptr::new(rt::literal(b"\" vs \"\0")))
                .shl_2(s2.p())
                .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\"\0"))),
        );
    }
}

// Helper functions for implementing IsSubString() and is_not_substring().

// This group of overloaded functions return true if and only if needle
// is a substring of haystack.  NULL is considered a substring of
// itself only.

pub unsafe fn is_substring_pred(needle: Ptr<i8>, haystack: Ptr<i8>) -> bool {
    if needle.is_null() || haystack.is_null() {
        return needle == haystack;
    }
    !strstr_str(haystack, needle).is_null()
}

rt::forward!(Ptr<i8> as IsSubstringPred: is_substring_pred(needle: Self, haystack: Self) -> bool = is_substring_pred);

pub unsafe fn is_substring_pred_i32(needle: Ptr<i32>, haystack: Ptr<i32>) -> bool {
    if needle.is_null() || haystack.is_null() {
        return needle == haystack;
    }
    !Ptr::new(wcsstr(haystack.raw(), needle.raw())).is_null()
}

rt::forward!(Ptr<i32> as IsSubstringPred: is_substring_pred(needle: Self, haystack: Self) -> bool = is_substring_pred_i32);

/// StringType here can be either ::std::string or ::std::wstring.
pub unsafe fn is_substring_pred_needle<T: Copy, U: Copy, V: Copy>(
    needle: Ptr<basic_string<T, U, V>>,
    haystack: Ptr<basic_string<T, U, V>>,
) -> bool
where
    Ptr<T>: StrFindWithValue<U>,
    basic_string<T, U, V>: IsLong + GetShortPointer<T> + GetShortSize,
{
    haystack.find(needle, 0) != usize::MAX
}

pub trait Shl<T>: Sized {
    unsafe fn shl(&self, value: Ptr<T>) -> Ptr<AssertionResult>;
}

pub trait IsSubstringPred: Sized {
    unsafe fn is_substring_pred(needle: Self, haystack: Self) -> bool;
}

/// This function implements either is_substring() or is_not_substring(),
/// depending on the value of the expected_to_be_substring parameter.
/// StringType here can be const char*, const wchar_t*, ::std::string,
/// or ::std::wstring.
pub unsafe fn is_substring_impl<T: Copy>(
    ret: Ptr<AssertionResult>,
    expected_to_be_substring: bool,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<Ptr<T>>,
    haystack: Ptr<Ptr<T>>,
) where
    Ptr<T>: IsSubstringPred,
    AssertionResult: Shl<Ptr<T>>,
{
    if <Ptr<T> as IsSubstringPred>::is_substring_pred(*needle, *haystack) == expected_to_be_substring {
        assertion_success(ret);
        return;
    }
    let is_wide_string = size_of::<T>() > 1;
    let begin_string_quote: Ptr<i8> = if is_wide_string { c"L\"".p() } else { c"\"".p() };
    rt::object!(AssertionResult, t = assertion_failure());
    ret.construct_copy(
        <AssertionResult as Shl<Ptr<T>>>::shl(
            &<AssertionResult as Shl<Ptr<T>>>::shl(
                &t.shl::<[i8; 11]>(Ptr::new(rt::literal(b"Value of: \0")))
                    .shl_2(needle_expr.p())
                    .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
                    .shl::<[i8; 11]>(Ptr::new(rt::literal(b"  Actual: \0")))
                    .shl_2(begin_string_quote.p()),
                needle,
            )
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b"\"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"Expected: \0")))
            .shl_2::<Ptr<i8>, _>(Ptr::to(&mut if expected_to_be_substring {
                Ptr::new(rt::EMPTY.as_ptr())
            } else {
                c"not ".p()
            }))
            .shl::<[i8; 16]>(Ptr::new(rt::literal(b"a substring of \0")))
            .shl_2(haystack_expr.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"Which is: \0")))
            .shl_2(begin_string_quote.p()),
            haystack,
        )
        .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\"\0"))),
    );
}

pub unsafe fn is_substring_impl_string(
    ret: Ptr<AssertionResult>,
    expected_to_be_substring: bool,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<string>,
    haystack: Ptr<string>,
) {
    if is_substring_pred_needle(needle, haystack) == expected_to_be_substring {
        assertion_success(ret);
        return;
    }
    let is_wide_string = size_of::<i8>() > 1;
    let begin_string_quote: Ptr<i8> = if is_wide_string { c"L\"".p() } else { c"\"".p() };
    rt::object!(AssertionResult, t = assertion_failure());
    ret.construct_copy(
        t.shl::<[i8; 11]>(Ptr::new(rt::literal(b"Value of: \0")))
            .shl_2(needle_expr.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"  Actual: \0")))
            .shl_2(begin_string_quote.p())
            .shl(needle)
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b"\"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"Expected: \0")))
            .shl_2::<Ptr<i8>, _>(Ptr::to(&mut if expected_to_be_substring {
                Ptr::new(rt::EMPTY.as_ptr())
            } else {
                c"not ".p()
            }))
            .shl::<[i8; 16]>(Ptr::new(rt::literal(b"a substring of \0")))
            .shl_2(haystack_expr.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"Which is: \0")))
            .shl_2(begin_string_quote.p())
            .shl(haystack)
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\"\0"))),
    );
}

pub unsafe fn is_substring_impl_wstring(
    ret: Ptr<AssertionResult>,
    expected_to_be_substring: bool,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<wstring>,
    haystack: Ptr<wstring>,
) {
    if is_substring_pred_needle(needle, haystack) == expected_to_be_substring {
        assertion_success(ret);
        return;
    }
    let is_wide_string = size_of::<i32>() > 1;
    let begin_string_quote: Ptr<i8> = if is_wide_string { c"L\"".p() } else { c"\"".p() };
    rt::object!(AssertionResult, t = assertion_failure());
    ret.construct_copy(
        t.shl::<[i8; 11]>(Ptr::new(rt::literal(b"Value of: \0")))
            .shl_2(needle_expr.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"  Actual: \0")))
            .shl_2(begin_string_quote.p())
            .shl_wstring(needle)
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b"\"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"Expected: \0")))
            .shl_2::<Ptr<i8>, _>(Ptr::to(&mut if expected_to_be_substring {
                Ptr::new(rt::EMPTY.as_ptr())
            } else {
                c"not ".p()
            }))
            .shl::<[i8; 16]>(Ptr::new(rt::literal(b"a substring of \0")))
            .shl_2(haystack_expr.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl::<[i8; 11]>(Ptr::new(rt::literal(b"Which is: \0")))
            .shl_2(begin_string_quote.p())
            .shl_wstring(haystack)
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\"\0"))),
    );
}

// is_substring() and is_not_substring() check whether needle is a
// substring of haystack (NULL is considered a substring of itself
// only), and return an appropriate error message when they fail.

pub unsafe fn is_substring(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<i8>,
    haystack: Ptr<i8>,
) {
    is_substring_impl(ret, true, needle_expr, haystack_expr, needle.p(), haystack.p());
}

pub unsafe fn is_not_substring(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<i8>,
    haystack: Ptr<i8>,
) {
    is_substring_impl(ret, false, needle_expr, haystack_expr, needle.p(), haystack.p());
}

pub unsafe fn is_substring_string(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<string>,
    haystack: Ptr<string>,
) {
    is_substring_impl_string(ret, true, needle_expr, haystack_expr, needle, haystack);
}

pub unsafe fn is_not_substring_string(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<string>,
    haystack: Ptr<string>,
) {
    is_substring_impl_string(ret, false, needle_expr, haystack_expr, needle, haystack);
}

pub unsafe fn is_substring_i32(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<i32>,
    haystack: Ptr<i32>,
) {
    is_substring_impl(ret, true, needle_expr, haystack_expr, needle.p(), haystack.p());
}

pub unsafe fn is_not_substring_i32(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<i32>,
    haystack: Ptr<i32>,
) {
    is_substring_impl(ret, false, needle_expr, haystack_expr, needle.p(), haystack.p());
}

pub unsafe fn is_substring_wstring(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<wstring>,
    haystack: Ptr<wstring>,
) {
    is_substring_impl_wstring(ret, true, needle_expr, haystack_expr, needle, haystack);
}

pub unsafe fn is_not_substring_wstring(
    ret: Ptr<AssertionResult>,
    needle_expr: Ptr<i8>,
    haystack_expr: Ptr<i8>,
    needle: Ptr<wstring>,
    haystack: Ptr<wstring>,
) {
    is_substring_impl_wstring(ret, false, needle_expr, haystack_expr, needle, haystack);
}

// Utility functions for encoding Unicode text (wide strings) in
// UTF-8.

// A Unicode code-point can have up to 21 bits, and is encoded in UTF-8
// like this:
//
// Code-point length   Encoding
//   0 -  7 bits       0xxxxxxx
//   8 - 11 bits       110xxxxx 10xxxxxx
//  12 - 16 bits       1110xxxx 10xxxxxx 10xxxxxx
//  17 - 21 bits       11110xxx 10xxxxxx 10xxxxxx 10xxxxxx

/// The maximum code-point a one-byte UTF-8 sequence can represent.
pub const MAX_CODE_POINT1: u32 = (1 << 7) - 1;

/// The maximum code-point a two-byte UTF-8 sequence can represent.
pub const MAX_CODE_POINT2: u32 = (1 << (5i32 + 6)) - 1;

/// The maximum code-point a three-byte UTF-8 sequence can represent.
pub const MAX_CODE_POINT3: u32 = (1 << (4i32 + 2 * 6)) - 1;

/// The maximum code-point a four-byte UTF-8 sequence can represent.
pub const MAX_CODE_POINT4: u32 = (1 << (3i32 + 3 * 6)) - 1;

/// Chops off the n lowest bits from a bit pattern.  Returns the n
/// lowest bits.  As a side effect, the original bit pattern will be
/// shifted to the right by n bits.
#[inline]
pub unsafe fn chop_low_bits(bits: Ptr<u32>, n: i32) -> u32 {
    let low_bits = *bits & 1u32.wrapping_shl(n as u32).wrapping_sub(1);
    *bits.m() = (*bits).wrapping_shr(n as u32);
    low_bits
}

/// Converts a Unicode code point to a narrow string in UTF-8 encoding.
/// code_point parameter is of type uint32_t because wchar_t may not be
/// wide enough to contain a code point.
/// If the code_point is not a valid Unicode code point
/// (i.e. outside of Unicode range U+0 to U+10FFFF) it will be converted
/// to "(Invalid Unicode 0xXXXXXXXX)".
pub unsafe fn code_point_to_utf8(ret: Ptr<string>, mut code_point: u32) {
    if code_point > MAX_CODE_POINT4 {
        {
            rt::object!(string, t = String::format_hex_uint32(code_point));
            rt::object!(string, t_2 = add_str(c"(Invalid Unicode 0x".p(), t));
            add_string(ret, t_2, c")".p());
        }
        return;
    }
    rt::local!(str_, [i8; 5]); // Big enough for the largest valid code point.
    if code_point <= MAX_CODE_POINT1 {
        str_.m()[1] = 0;
        str_.m()[0] = code_point as i8; // 0xxxxxxx
    } else if code_point <= MAX_CODE_POINT2 {
        str_.m()[2] = 0;
        str_.m()[1] = (0x80 | chop_low_bits(code_point.p(), 6)) as i8; // 10xxxxxx
        str_.m()[0] = (0xC0 | code_point) as i8; // 110xxxxx
    } else if code_point <= MAX_CODE_POINT3 {
        str_.m()[3] = 0;
        str_.m()[2] = (0x80 | chop_low_bits(code_point.p(), 6)) as i8; // 10xxxxxx
        str_.m()[1] = (0x80 | chop_low_bits(code_point.p(), 6)) as i8; // 10xxxxxx
        str_.m()[0] = (0xE0 | code_point) as i8; // 1110xxxx
    } else {
        // code_point <= MAX_CODE_POINT4
        str_.m()[4] = 0;
        str_.m()[3] = (0x80 | chop_low_bits(code_point.p(), 6)) as i8; // 10xxxxxx
        str_.m()[2] = (0x80 | chop_low_bits(code_point.p(), 6)) as i8; // 10xxxxxx
        str_.m()[1] = (0x80 | chop_low_bits(code_point.p(), 6)) as i8; // 10xxxxxx
        str_.m()[0] = (0xF0 | code_point) as i8; // 11110xxx
    }
    *ret.m() = string::with_value(str_.cast(), rt::zeroed!(allocator<i8>));
}

// The following two functions only make sense if the system
// uses UTF-16 for wide string encoding. All supported systems
// with 16 bit wchar_t (Windows, Cygwin) do use UTF-16.

/// Determines if the arguments constitute UTF-16 surrogate pair
/// and thus should be combined into a single Unicode code point
/// using create_code_point_from_utf16_surrogate_pair.
#[inline]
pub unsafe fn is_utf16_surrogate_pair(first: i32, second: i32) -> bool {
    size_of::<i32>() == 2 && (first & 0xFC00) == 0xD800 && (second & 0xFC00) == 0xDC00
}

/// Creates a Unicode code point from UTF16 surrogate pair.
#[inline]
pub unsafe fn create_code_point_from_utf16_surrogate_pair(first: i32, second: i32) -> u32 {
    let first_u = first as u32;
    let second_u = second as u32;
    let mask: u32 = (1u32 << 10).wrapping_sub(1);
    // This function should not be called when the condition is
    // false, but we provide a sensible default in case it is.
    if size_of::<i32>() == 2 { (((first_u & mask) << 10) | (second_u & mask)) + 0x10000 } else { first_u }
}

/// Converts a wide string to a narrow string in UTF-8 encoding.
/// The wide string is assumed to have the following encoding:
///   UTF-16 if sizeof(wchar_t) == 2 (on Windows, Cygwin)
///   UTF-32 if sizeof(wchar_t) == 4 (on Linux)
/// Parameter str points to a null-terminated wide string.
/// Parameter num_chars may additionally limit the number
/// of wchar_t characters processed. -1 is used when the entire string
/// should be processed.
/// If the string contains code points that are not valid Unicode code points
/// (i.e. outside of Unicode range U+0 to U+10FFFF) they will be output
/// as '(Invalid Unicode 0xXXXXXXXX)'. If the string is in UTF16 encoding
/// and contains invalid UTF-16 surrogate pairs, values in those pairs
/// will be encoded as individual Unicode characters from Basic Normal Plane.
pub unsafe fn wide_string_to_utf8(ret: Ptr<string>, str_: Ptr<i32>, mut num_chars: i32) {
    if num_chars == -1 {
        num_chars = wcslen_with_i32(str_.raw()) as i32;
    }
    rt::object!(stream = stringstream::construct());
    let mut i: i32 = 0;
    while i < num_chars {
        {
            let unicode_code_point: u32;
            if *str_.offset(i as isize) == 0 {
                break;
            } else if i.wrapping_add(1) < num_chars
                && is_utf16_surrogate_pair(*str_.offset(i as isize), *str_.offset(i.wrapping_add(1) as isize))
            {
                unicode_code_point = create_code_point_from_utf16_surrogate_pair(
                    *str_.offset(i as isize),
                    *str_.offset(i.wrapping_add(1) as isize),
                );
                i += 1;
            } else {
                unicode_code_point = *str_.offset(i as isize) as u32;
            }
            rt::temp!(t, string);
            print_string(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                code_point_to_utf8(t.p(), unicode_code_point);
                t.live()
            });
        }
        i = i.wrapping_add(1);
    }
    string_stream_to_string(ret, stream);
}

impl String {
    /// Converts a wide C string to a String using the UTF-8 encoding.
    /// NULL will be converted to "(null)".  If an error occurred during
    /// the conversion, "(failed to convert from wide string)" is
    /// returned.
    /// Converts a wide C string to an std::string using the UTF-8 encoding.
    /// NULL will be converted to "(null)".
    pub unsafe fn show_wide_c_string(ret: Ptr<string>, wide_c_str: Ptr<i32>) {
        if wide_c_str.is_null() {
            *ret.m() = string::with_value(c"(null)".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        wide_string_to_utf8(ret, wide_c_str, -1);
    }

    /// Compares two wide C strings.  Returns true if and only if they have the
    /// same content.
    ///
    /// Unlike wcscmp(), this function can handle NULL argument(s).  A
    /// NULL C string is considered different to any non-NULL C string,
    /// including the empty string.
    /// Compares two wide C strings.  Returns true if and only if they have the
    /// same content.
    ///
    /// Unlike wcscmp(), this function can handle NULL argument(s).  A NULL
    /// C string is considered different to any non-NULL C string,
    /// including the empty string.
    pub unsafe fn wide_c_string_equals(lhs: Ptr<i32>, rhs: Ptr<i32>) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        wcscmp(lhs.raw(), rhs.raw()) == 0
    }
}

/// Helper function for *_STREQ on wide strings.
pub unsafe fn cmp_helper_streq_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<i32>,
) {
    if String::wide_c_string_equals(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    rt::object!(string, t = print_to_string::<Ptr<i32>, UniversalTersePrinterI32, ()>(lhs.p()));
    rt::object!(string, t_2 = print_to_string::<Ptr<i32>, UniversalTersePrinterI32, ()>(rhs.p()));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

/// Helper function for *_STRNE on wide strings.
pub unsafe fn cmp_helper_strne_i32(
    ret: Ptr<AssertionResult>,
    s1_expression: Ptr<i8>,
    s2_expression: Ptr<i8>,
    s1: Ptr<i32>,
    s2: Ptr<i32>,
) {
    if !String::wide_c_string_equals(s1, s2) {
        assertion_success(ret);
        return;
    }
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(s1_expression.p())
            .shl::<[i8; 7]>(Ptr::new(rt::literal(b") != (\0")))
            .shl_2(s2_expression.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                print_to_string::<_, UniversalTersePrinterI32, _>(t_2.p(), s1.p());
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                print_to_string::<_, UniversalTersePrinterI32, _>(t_3.p(), s2.p());
                t_3.live()
            }),
    );
}

impl String {
    /// Compares two C strings, ignoring case.  Returns true if and only if
    /// they have the same content.
    ///
    /// Unlike strcasecmp(), this function can handle NULL argument(s).
    /// A NULL C string is considered different to any non-NULL C string,
    /// including the empty string.
    /// Compares two C strings, ignoring case.  Returns true if and only if they have
    /// the same content.
    ///
    /// Unlike strcasecmp(), this function can handle NULL argument(s).  A
    /// NULL C string is considered different to any non-NULL C string,
    /// including the empty string.
    pub unsafe fn case_insensitive_c_string_equals(lhs: Ptr<i8>, rhs: Ptr<i8>) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        str_case_cmp(lhs, rhs) == 0
    }

    /// Compares two wide C strings, ignoring case.  Returns true if and only if
    /// they have the same content.
    ///
    /// Unlike wcscasecmp(), this function can handle NULL argument(s).
    /// A NULL C string is considered different to any non-NULL wide C string,
    /// including the empty string.
    /// NB: The implementations on different platforms slightly differ.
    /// On windows, this method uses _wcsicmp which compares according to LC_CTYPE
    /// environment variable. On GNU platform this method uses wcscasecmp
    /// which compares according to LC_CTYPE category of the current locale.
    /// On MacOS X, it uses towlower, which also uses LC_CTYPE category of the
    /// current locale.
    /// Compares two wide C strings, ignoring case.  Returns true if and only if they
    /// have the same content.
    ///
    /// Unlike wcscasecmp(), this function can handle NULL argument(s).
    /// A NULL C string is considered different to any non-NULL wide C string,
    /// including the empty string.
    /// NB: The implementations on different platforms slightly differ.
    /// On windows, this method uses _wcsicmp which compares according to LC_CTYPE
    /// environment variable. On GNU platform this method uses wcscasecmp
    /// which compares according to LC_CTYPE category of the current locale.
    /// On MacOS X, it uses towlower, which also uses LC_CTYPE category of the
    /// current locale.
    pub unsafe fn case_insensitive_wide_c_string_equals(lhs: Ptr<i32>, rhs: Ptr<i32>) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        wcscasecmp(lhs.raw(), rhs.raw()) == 0
    }

    /// Returns true if and only if the given string ends with the given suffix,
    /// ignoring case. Any string is considered to end with an empty suffix.
    /// Returns true if and only if str ends with the given suffix, ignoring case.
    /// Any string is considered to end with an empty suffix.
    pub unsafe fn ends_with_case_insensitive(str_: Ptr<string>, suffix: Ptr<string>) -> bool {
        let str_len = str_.length();
        let suffix_len = suffix.length();
        str_len >= suffix_len
            && Self::case_insensitive_c_string_equals(
                str_.c_str().add(str_len).offset((suffix_len as isize).wrapping_neg()),
                suffix.c_str(),
            )
    }

    /// Formats an int value as "%02d".
    /// "%02d" for width == 2
    pub unsafe fn format_int_width2(ret: Ptr<string>, value: i32) { Self::format_int_width_n(ret, value, 2); }

    /// Formats an int value to given width with leading zeros.
    pub unsafe fn format_int_width_n(ret: Ptr<string>, value: i32, width: i32) {
        rt::object!(ss = stringstream::construct());
        print___iom_t6(
            iomanip::print_i8(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setfill(b'0' as i8)),
            setw(width),
        )
        .shl_i32(value);
        ss.str(ret);
    }

    /// Formats an int value as "%X".
    pub unsafe fn format_hex_uint32(ret: Ptr<string>, value: u32) {
        rt::object!(ss = stringstream::construct());
        ss.cast::<u8>()
            .add(offset_of!(stringstream, vptr_16))
            .cast::<ostream>()
            .shl_2(Some(hex_plain))
            .shl_2(Some(uppercase_plain))
            .shl_u32(value);
        ss.str(ret);
    }

    /// Formats an int value as "%X".
    pub unsafe fn format_hex_int(ret: Ptr<string>, value: i32) { Self::format_hex_uint32(ret, value as u32); }

    /// Formats a byte as "%02X".
    pub unsafe fn format_byte(ret: Ptr<string>, value: u8) {
        rt::object!(ss = stringstream::construct());
        print___iom_t6(
            iomanip::print_i8(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setfill(b'0' as i8)),
            setw(2),
        )
        .shl_2(Some(hex_plain))
        .shl_2(Some(uppercase_plain))
        .shl_u32(value as u32);
        ss.str(ret);
    }
}

/// Converts the buffer in a stringstream to an std::string, converting NUL
/// bytes to "\\0" along the way.
pub unsafe fn string_stream_to_string(ret: Ptr<string>, ss: Ptr<stringstream>) {
    rt::object!(string, mut str_ = ss.str());
    let start = str_.c_str();
    let end = start.add(str_.length());
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    ret.reserve(2isize.wrapping_mul(rt::ptr_diff(end, start)) as usize);
    let mut ch = start;
    while ch != end {
        if *ch == 0 {
            ret.add_assign_2(c"\\0".p()); // Replaces NUL with "\\0";
        } else {
            ret.add_assign_i8(*ch);
        }
        ch = ch.add(1);
    }
    core::mem::forget(_result);
}

/// Appends the user-supplied message to the Google-Test-generated message.
pub unsafe fn append_user_message(ret: Ptr<string>, gtest_msg: Ptr<string>, user_msg: Ptr<Message>) {
    // Appends the user message if it's non-empty.
    rt::object!(string, user_msg_string = user_msg.get_string());
    if user_msg_string.empty() {
        *ret.m() = string::new_copy(gtest_msg);
        return;
    }
    if gtest_msg.empty() {
        *ret.m() = string::new_copy(user_msg_string);
        return;
    }
    rt::object!(string, t = add_string_copy(gtest_msg, c"\n".p()));
    add_string_string_copy(ret, t, user_msg_string);
}

impl TestResult {
    // class TestResult

    /// Creates an empty TestResult.
    pub unsafe fn construct(&self) {
        self.test_properties_mutex.construct();
        self.m().test_part_results = vector::<TestPartResult, allocator<TestPartResult>>::new();
        self.m().test_properties = vector::<TestProperty, allocator<TestProperty>>::new();
        self.m().death_test_count = 0;
        self.m().start_timestamp = 0;
        self.m().elapsed_time = 0;
    }

    /// D'tor.  Do not inherit from TestResult.
    pub unsafe fn destroy(&self) {
        self.test_properties.destroy_2();
        self.test_part_results.destroy_2();
        self.test_properties_mutex.destroy();
    }

    /// Returns the i-th test part result among all the results. i can range from 0
    /// to total_part_count() - 1. If i is not in that range, aborts the program.
    /// Returns the i-th test part result among all the results. i can
    /// range from 0 to total_part_count() - 1. If i is not in that range,
    /// aborts the program.
    pub unsafe fn get_test_part_result(&self, i: i32) -> Ptr<TestPartResult> {
        if i < 0 || i >= self.total_part_count() {
            abort();
        }
        self.test_part_results.at(i as usize)
    }

    /// Returns the i-th test property. i can range from 0 to
    /// test_property_count() - 1. If i is not in that range, aborts the
    /// program.
    pub unsafe fn get_test_property(&self, i: i32) -> Ptr<TestProperty> {
        if i < 0 || i >= self.test_property_count() {
            abort();
        }
        self.test_properties.at(i as usize)
    }

    /// Clears the test part results.
    pub unsafe fn clear_test_part_results(&self) { self.test_part_results.clear_2(); }

    /// Adds a test part result to the list.
    pub unsafe fn add_test_part_result(&self, test_part_result: Ptr<TestPartResult>) {
        self.test_part_results.push_back_copy_2(test_part_result);
    }

    /// Adds a test property to the list. The property is validated and may add
    /// a non-fatal failure if invalid (e.g., if it conflicts with reserved
    /// key names). If a property is already recorded for the same key, the
    /// value will be updated, rather than storing multiple values for the same
    /// key.  xml_element specifies the element for which the property is being
    /// recorded and is used for validation.
    /// Adds a test property to the list. If a property with the same key as the
    /// supplied property is already represented, the value of this test_property
    /// replaces the old value for that key.
    pub unsafe fn record_property(&self, xml_element: Ptr<string>, test_property: Ptr<TestProperty>) {
        if !Self::validate_test_property(xml_element, test_property) {
            return;
        }
        rt::object!(lock = GTestMutexLock::construct(self.test_properties_mutex.base.p()));
        let property_with_matching_key = find_if_2(
            self.test_properties.begin_mut(),
            self.test_properties.end_mut(),
            Ptr::to(
                &mut rt::scoped(TestPropertyKeyIs::new(Ptr::to(
                    &mut rt::scoped(string::with_value(test_property.key(), rt::zeroed!(allocator<i8>))).0,
                )))
                .0,
            ),
        );
        if eq_wrap_iter(property_with_matching_key, self.test_properties.end_mut()) {
            self.test_properties.push_back_copy_2(test_property);
            return;
        }
        property_with_matching_key.set_value(string_view::from_value(test_property.value()));
    }
}

/// The list of reserved attributes used in the <testsuites> element of XML
/// output.
pub static RESERVED_TEST_SUITES_ATTRIBUTES: rt::Const<[Ptr<i8>; 8]> = rt::Const::new([
    Ptr::new(c"disabled".as_ptr()),
    Ptr::new(c"errors".as_ptr()),
    Ptr::new(c"failures".as_ptr()),
    Ptr::new(c"name".as_ptr()),
    Ptr::new(c"random_seed".as_ptr()),
    Ptr::new(c"tests".as_ptr()),
    Ptr::new(c"time".as_ptr()),
    Ptr::new(c"timestamp".as_ptr()),
]);

/// The list of reserved attributes used in the <testsuite> element of XML
/// output.
pub static RESERVED_TEST_SUITE_ATTRIBUTES: rt::Const<[Ptr<i8>; 8]> = rt::Const::new([
    Ptr::new(c"disabled".as_ptr()),
    Ptr::new(c"errors".as_ptr()),
    Ptr::new(c"failures".as_ptr()),
    Ptr::new(c"name".as_ptr()),
    Ptr::new(c"tests".as_ptr()),
    Ptr::new(c"time".as_ptr()),
    Ptr::new(c"timestamp".as_ptr()),
    Ptr::new(c"skipped".as_ptr()),
]);

/// The list of reserved attributes used in the <testcase> element of XML output.
pub static RESERVED_TEST_CASE_ATTRIBUTES: rt::Const<[Ptr<i8>; 8]> = rt::Const::new([
    Ptr::new(c"classname".as_ptr()),
    Ptr::new(c"name".as_ptr()),
    Ptr::new(c"status".as_ptr()),
    Ptr::new(c"time".as_ptr()),
    Ptr::new(c"type_param".as_ptr()),
    Ptr::new(c"value_param".as_ptr()),
    Ptr::new(c"file".as_ptr()),
    Ptr::new(c"line".as_ptr()),
]);

/// Use a slightly different set for allowed output to ensure existing tests can
/// still record_property("result") or record_property("timestamp")
pub static RESERVED_OUTPUT_TEST_CASE_ATTRIBUTES: rt::Const<[Ptr<i8>; 10]> = rt::Const::new([
    Ptr::new(c"classname".as_ptr()),
    Ptr::new(c"name".as_ptr()),
    Ptr::new(c"status".as_ptr()),
    Ptr::new(c"time".as_ptr()),
    Ptr::new(c"type_param".as_ptr()),
    Ptr::new(c"value_param".as_ptr()),
    Ptr::new(c"file".as_ptr()),
    Ptr::new(c"line".as_ptr()),
    Ptr::new(c"result".as_ptr()),
    Ptr::new(c"timestamp".as_ptr()),
]);

pub unsafe fn array_as_vector<const SIZE: usize>(
    ret: Ptr<vector<string, allocator<string>>>,
    array: Ptr<[Ptr<i8>; SIZE]>,
) {
    *ret.m() = vector::with_first_first_3::<Ptr<Ptr<i8>>, _>(array.cast(), array.cast::<Ptr<i8>>().add(SIZE));
}

pub unsafe fn get_reserved_attributes_for_element(
    ret: Ptr<vector<string, allocator<string>>>,
    xml_element: Ptr<string>,
) {
    if eq_str(xml_element, c"testsuites".p()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITES_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testsuite".p()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITE_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testcase".p()) {
        array_as_vector::<8>(ret, RESERVED_TEST_CASE_ATTRIBUTES.p());
        return;
    } else if !is_true(false) {
        rt::object!(
            t = GTestLog::construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                2428
            )
        );
        print_string(
            print_str(
                print_str(t.get_stream(), c"Condition false failed. ".p()),
                c"Unrecognized xml_element provided: ".p(),
            ),
            xml_element,
        );
    }
    // This code is unreachable but some compilers may not realizes that.
    *ret.m() = vector::new();
}

/// TODO(jdesprez): Merge the two getReserved attributes once skip is improved
/// This function is only used when file systems are enabled.
pub unsafe fn get_reserved_output_attributes_for_element(
    ret: Ptr<vector<string, allocator<string>>>,
    xml_element: Ptr<string>,
) {
    if eq_str(xml_element, c"testsuites".p()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITES_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testsuite".p()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITE_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testcase".p()) {
        array_as_vector::<10>(ret, RESERVED_OUTPUT_TEST_CASE_ATTRIBUTES.p());
        return;
    } else if !is_true(false) {
        rt::object!(
            t = GTestLog::construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                2446
            )
        );
        print_string(
            print_str(
                print_str(t.get_stream(), c"Condition false failed. ".p()),
                c"Unrecognized xml_element provided: ".p(),
            ),
            xml_element,
        );
    }
    // This code is unreachable but some compilers may not realizes that.
    *ret.m() = vector::new();
}

pub unsafe fn format_word_list(ret: Ptr<string>, words: Ptr<vector<string, allocator<string>>>) {
    rt::object!(word_list = Message::construct());
    let mut i: usize = 0;
    while i < words.size() {
        if i > 0 && words.size() > 2 {
            word_list.shl_i8_array::<3>(Ptr::new(rt::literal(b", \0")));
        }
        if i == words.size().wrapping_sub(1) {
            word_list.shl_i8_array::<5>(Ptr::new(rt::literal(b"and \0")));
        }
        word_list
            .shl_i8_array::<2>(Ptr::new(rt::literal(b"'\0")))
            .shl_string(words.index(i))
            .shl_i8_array::<2>(Ptr::new(rt::literal(b"'\0")));
        i += 1;
    }
    word_list.get_string(ret);
}

pub unsafe fn validate_test_property_name(
    property_name: Ptr<string>,
    reserved_names: Ptr<vector<string, allocator<string>>>,
) -> bool {
    if !eq_wrap_iter(
        find_ptr_wrap_iter_5(reserved_names.begin(), reserved_names.end(), property_name),
        reserved_names.end(),
    ) {
        {
            rt::object!(t = Message::construct());
            rt::temp!(t_2, string);
            let a = t
                .shl_i8_array::<40>(Ptr::new(rt::literal(b"Reserved key used in RecordProperty(): \0")))
                .shl_string(property_name)
                .shl_i8_array::<3>(Ptr::new(rt::literal(b" (\0")))
                .shl_string({
                    format_word_list(t_2.p(), reserved_names);
                    t_2.live()
                })
                .shl_i8_array::<18>(Ptr::new(rt::literal(b" are reserved by \0")))
                .shl_i8_array::<12>(Ptr::new(rt::literal(b"Google Test\0")))
                .shl_i8_array::<2>(Ptr::new(rt::literal(b")\0")));
            rt::object!(
                t_3 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    2472,
                    c"Failed".p()
                )
            );
            t_3.assign(a);
        }
        return false;
    }
    true
}

impl TestResult {
    /// Adds a failure if the key is a reserved attribute of Google Test
    /// testsuite tags.  Returns true if the property is valid.
    /// FIXME: Validate attribute names are legal and human readable.
    /// Adds a failure if the key is a reserved attribute of the element named
    /// xml_element.  Returns true if the property is valid.
    pub unsafe fn validate_test_property(xml_element: Ptr<string>, test_property: Ptr<TestProperty>) -> bool {
        rt::scoped!(string, t = string::with_value(test_property.key(), rt::zeroed!(allocator<i8>)));
        rt::object!(vector<string, allocator<string>>, t_2 = get_reserved_attributes_for_element(xml_element));
        validate_test_property_name(t.p(), t_2)
    }

    /// Clears the object.
    pub unsafe fn clear(&self) {
        self.test_part_results.clear_2();
        self.test_properties.clear_2();
        self.m().death_test_count = 0;
        self.m().elapsed_time = 0;
    }
}

pub unsafe fn test_part_skipped_plain(p0: *const TestPartResult) -> bool { test_part_skipped(Ptr::new(p0)) }

/// Returns true off the test part was skipped.
pub unsafe fn test_part_skipped(result: Ptr<TestPartResult>) -> bool { result.skipped() }

impl TestResult {
    /// Returns true if and only if the test was skipped.
    pub unsafe fn skipped(&self) -> bool {
        !self.failed() && count_if_test_part_result(self.test_part_results.p(), Some(test_part_skipped_plain)) > 0
    }

    /// Returns true if and only if the test failed.
    pub unsafe fn failed(&self) -> bool {
        let mut i: i32 = 0;
        while i < self.total_part_count() {
            if self.get_test_part_result(i).failed() {
                return true;
            }
            i += 1;
        }
        false
    }
}

pub unsafe fn test_part_fatally_failed_plain(p0: *const TestPartResult) -> bool {
    test_part_fatally_failed(Ptr::new(p0))
}

/// Returns true if and only if the test part fatally failed.
pub unsafe fn test_part_fatally_failed(result: Ptr<TestPartResult>) -> bool { result.fatally_failed() }

impl TestResult {
    /// Returns true if and only if the test fatally failed.
    pub unsafe fn has_fatal_failure(&self) -> bool {
        count_if_test_part_result(self.test_part_results.p(), Some(test_part_fatally_failed_plain)) > 0
    }
}

pub unsafe fn test_part_nonfatally_failed_plain(p0: *const TestPartResult) -> bool {
    test_part_nonfatally_failed(Ptr::new(p0))
}

/// Returns true if and only if the test part non-fatally failed.
pub unsafe fn test_part_nonfatally_failed(result: Ptr<TestPartResult>) -> bool { result.nonfatally_failed() }

impl TestResult {
    /// Returns true if and only if the test has a non-fatal failure.
    pub unsafe fn has_nonfatal_failure(&self) -> bool {
        count_if_test_part_result(self.test_part_results.p(), Some(test_part_nonfatally_failed_plain)) > 0
    }

    /// Gets the number of all test parts.  This is the sum of the number
    /// of successful test parts and the number of failed test parts.
    pub unsafe fn total_part_count(&self) -> i32 { self.test_part_results.size() as i32 }

    /// Returns the number of the test properties.
    pub unsafe fn test_property_count(&self) -> i32 { self.test_properties.size() as i32 }
}

impl Test {
    // class Test

    // Creates a Test object.

    /// Creates a Test object.
    /// The c'tor saves the states of all flags.
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_VTABLE));
        let p = rt::operator_new(size_of::<GTestFlagSaver>()).cast::<GTestFlagSaver>();
        p.construct();
        self.m().gtest_flag_saver = unique_ptr::<GTestFlagSaver, default_delete<GTestFlagSaver>>::with_ptr(p);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestVtable>>()).delete)(self.p().raw()) }

    /// The d'tor is virtual as we intend to inherit from Test.
    /// The d'tor restores the states of all flags.  The actual work is
    /// done by the d'tor of the gtest_flag_saver field, and thus not
    /// visible here.
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_VTABLE));
        self.gtest_flag_saver.destroy::<(), (), (), ()>();
    }

    /// Sets up the test fixture.
    /// Sets up the test fixture.
    ///
    /// A sub-class may override this.
    pub unsafe fn set_up(&self) {}

    /// Tears down the test fixture.
    /// Tears down the test fixture.
    ///
    /// A sub-class may override this.
    pub unsafe fn tear_down(&self) {}

    /// Logs a property for the current test, test suite, or for the entire
    /// invocation of the test program when used outside of the context of a
    /// test suite.  Only the last value for a given key is remembered.  These
    /// are public static so they can be called from utility functions that are
    /// not members of the test fixture.  Calls to record_property made during
    /// lifespan of the test (from the moment its constructor starts to the
    /// moment its destructor finishes) will be output in XML as attributes of
    /// the <testcase> element.  Properties recorded from fixture's
    /// set_up_test_suite or tear_down_test_suite are logged as attributes of the
    /// corresponding <testsuite> element.  Calls to record_property made in the
    /// global context (before or after invocation of RUN_ALL_TESTS and from
    /// SetUp/TearDown method of Environment objects registered with Google
    /// Test) will be output as attributes of the <testsuites> element.
    /// Allows user supplied key value pairs to be recorded for later output.
    pub unsafe fn record_property(key: string_view, value: string_view) {
        UnitTest::get_instance().record_property(key, value);
    }
}

pub unsafe fn report_failure_in_unknown_location(result_type: TestPartResultType, message: Ptr<string>) {
    // This function is a friend of UnitTest and as such has access to
    // add_test_part_result.
    UnitTest::get_instance().add_test_part_result(
        result_type,
        /* No info about the source file where the exception occurred. */ string_view::new(),
        /* We have no info on which line caused the exception. */ -1,
        message,
        Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
    ); // No stack trace, either.
}

impl Test {
    /// Returns true if and only if the current test has the same fixture class
    /// as the first test in the current test suite.
    /// Google Test requires all tests in the same test suite to use the same test
    /// fixture class.  This function checks if the current test has the
    /// same fixture class as the first test in the current test suite.  If
    /// yes, it returns true; otherwise it generates a Google Test failure and
    /// returns false.
    pub unsafe fn has_same_fixture_class() -> bool {
        let impl_ = get_unit_test_impl();
        let test_suite = impl_.current_test_suite();
        // Info about the first test in the current test suite.
        let first_test_info = *test_suite.test_info_list().index(0);
        let first_fixture_id = first_test_info.fixture_class_id;
        let first_test_name = first_test_info.name();
        // Info about the current test.
        let this_test_info = impl_.current_test_info_mut();
        let this_fixture_id = this_test_info.fixture_class_id;
        let this_test_name = this_test_info.name();
        if this_fixture_id != first_fixture_id {
            // Is the first test defined using TEST?
            let first_is_test = first_fixture_id == get_test_type_id();
            // Is this test defined using TEST?
            let this_is_test = this_fixture_id == get_test_type_id();
            if first_is_test || this_is_test {
                // Both TEST and TEST_F appear in same test suite, which is incorrect.
                // Tell the user how to fix this.

                // Gets the name of the TEST and the name of the TEST_F.  Note
                // that first_is_TEST and this_is_TEST cannot both be true, as
                // the fixture IDs are different for the two tests.
                let test_name: Ptr<i8> = if first_is_test { first_test_name } else { this_test_name };
                let test_f_name: Ptr<i8> = if first_is_test { this_test_name } else { first_test_name };
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<65>(Ptr::new(rt::literal(
                        b"All tests in the same test suite must use the same test fixture\n\0",
                    )))
                    .shl_i8_array::<60>(Ptr::new(rt::literal(
                        b"class, so mixing TEST_F and TEST in the same test suite is\n\0",
                    )))
                    .shl_i8_array::<25>(Ptr::new(rt::literal(b"illegal.  In test suite \0")))
                    .shl_4(this_test_info.test_suite_name())
                    .shl_i8_array::<3>(Ptr::new(rt::literal(b",\n\0")))
                    .shl_i8_array::<6>(Ptr::new(rt::literal(b"test \0")))
                    .shl_4(test_f_name)
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" is defined using TEST_F but\n\0")))
                    .shl_i8_array::<6>(Ptr::new(rt::literal(b"test \0")))
                    .shl_4(test_name)
                    .shl_i8_array::<39>(Ptr::new(rt::literal(b" is defined using TEST.  You probably\n\0")))
                    .shl_i8_array::<62>(Ptr::new(rt::literal(
                        b"want to change the TEST to TEST_F or move it to another test\n\0",
                    )))
                    .shl_i8_array::<6>(Ptr::new(rt::literal(b"case.\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                        2626,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            } else {
                // Two fixture classes with the same name appear in two different
                // namespaces, which is not allowed. Tell the user how to fix this.
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<65>(Ptr::new(rt::literal(
                        b"All tests in the same test suite must use the same test fixture\n\0",
                    )))
                    .shl_i8_array::<32>(Ptr::new(rt::literal(b"class.  However, in test suite \0")))
                    .shl_4(this_test_info.test_suite_name())
                    .shl_i8_array::<3>(Ptr::new(rt::literal(b",\n\0")))
                    .shl_i8_array::<18>(Ptr::new(rt::literal(b"you defined test \0")))
                    .shl_4(first_test_name)
                    .shl_i8_array::<11>(Ptr::new(rt::literal(b" and test \0")))
                    .shl_4(this_test_name)
                    .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
                    .shl_i8_array::<63>(Ptr::new(rt::literal(
                        b"using two different test fixture classes.  This can happen if\n\0",
                    )))
                    .shl_i8_array::<62>(Ptr::new(rt::literal(
                        b"the two classes are from different namespaces or translation\n\0",
                    )))
                    .shl_i8_array::<63>(Ptr::new(rt::literal(
                        b"units and have the same name.  You should probably rename one\n\0",
                    )))
                    .shl_i8_array::<60>(Ptr::new(rt::literal(
                        b"of the classes to put the tests into different test suites.\0",
                    )));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                        2638,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return false;
        }
        true
    }
}

// We put these helper functions in the internal namespace as IBM's xlC
// compiler rejects the code if they were declared static.

/// Runs the given method and handles SEH exceptions it throws, when
/// SEH is supported; returns the 0-value for type Result in case of an
/// SEH exception.  (Microsoft compilers cannot handle SEH and C++
/// exceptions in the same function.  Therefore, we provide a separate
/// wrapper function for handling SEH exceptions.)
pub unsafe fn handle_seh_exceptions_in_method_if_supported<T: Copy>(
    object: Ptr<T>,
    method: rt::MemberFn,
    location: Ptr<i8>,
) {
    method.get::<unsafe fn(*mut T), _>(object)(method.adjust(object).raw());
}

pub unsafe fn handle_seh_exceptions_in_method_if_supported_test_factory_base(
    object: Ptr<TestFactoryBase>,
    method: rt::MemberFn,
    location: Ptr<i8>,
) -> Ptr<Test> {
    Ptr::new(method.get::<unsafe fn(*mut TestFactoryBase) -> *mut Test, _>(object)(method.adjust(object).raw()))
}

pub unsafe fn handle_seh_exceptions_in_method_if_supported_unit_test_impl(
    object: Ptr<UnitTestImpl>,
    method: rt::MemberFn,
    location: Ptr<i8>,
) -> bool {
    method.get::<unsafe fn(*mut UnitTestImpl) -> bool, _>(object)(method.adjust(object).raw())
}

/// Runs the given method and catches and reports C++ and/or SEH-style
/// exceptions, if they are supported; returns the default-value for type
/// Result in case of an SEH exception.
pub unsafe fn handle_exceptions_in_method_if_supported<T: Copy>(
    object: Ptr<T>,
    method: rt::MemberFn,
    location: Ptr<i8>,
) {
    // NOTE: The user code can affect the way in which Google Test handles
    // exceptions by setting GTEST_FLAG(catch_exceptions), but only before
    // RUN_ALL_TESTS() starts. It is technically possible to check the flag
    // after the exception is caught and either report or re-throw the
    // exception based on the flag's value:
    //
    // try {
    //   // Perform the test method.
    // } catch (...) {
    //   if (GTEST_FLAG_GET(catch_exceptions))
    //     // Report the exception as failure.
    //   else
    //     throw;  // Re-throws the original exception.
    // }
    //
    // However, the purpose of this flag is to allow the program to drop into
    // the debugger when the exception is thrown. On most platforms, once the
    // control enters the catch block, the exception origin information is
    // lost and the debugger will stop the program at the point of the
    // re-throw in this function -- instead of at the point of the original
    // throw statement in the code under test.  For this reason, we perform
    // the check early, sacrificing the ability to affect Google Test's
    // exception handling in the method where the exception is thrown.
    if get_unit_test_impl().catch_exceptions() {
        handle_seh_exceptions_in_method_if_supported(object, method, location);
    } else {
        method.get::<unsafe fn(*mut T), _>(object)(method.adjust(object).raw());
    }
}

pub unsafe fn handle_exceptions_in_method_if_supported_test_factory_base(
    object: Ptr<TestFactoryBase>,
    method: rt::MemberFn,
    location: Ptr<i8>,
) -> Ptr<Test> {
    // NOTE: The user code can affect the way in which Google Test handles
    // exceptions by setting GTEST_FLAG(catch_exceptions), but only before
    // RUN_ALL_TESTS() starts. It is technically possible to check the flag
    // after the exception is caught and either report or re-throw the
    // exception based on the flag's value:
    //
    // try {
    //   // Perform the test method.
    // } catch (...) {
    //   if (GTEST_FLAG_GET(catch_exceptions))
    //     // Report the exception as failure.
    //   else
    //     throw;  // Re-throws the original exception.
    // }
    //
    // However, the purpose of this flag is to allow the program to drop into
    // the debugger when the exception is thrown. On most platforms, once the
    // control enters the catch block, the exception origin information is
    // lost and the debugger will stop the program at the point of the
    // re-throw in this function -- instead of at the point of the original
    // throw statement in the code under test.  For this reason, we perform
    // the check early, sacrificing the ability to affect Google Test's
    // exception handling in the method where the exception is thrown.
    if get_unit_test_impl().catch_exceptions() {
        handle_seh_exceptions_in_method_if_supported_test_factory_base(object, method, location)
    } else {
        Ptr::new(method.get::<unsafe fn(*mut TestFactoryBase) -> *mut Test, _>(object)(method.adjust(object).raw()))
    }
}

pub unsafe fn handle_exceptions_in_method_if_supported_unit_test_impl(
    object: Ptr<UnitTestImpl>,
    method: rt::MemberFn,
    location: Ptr<i8>,
) -> bool {
    // NOTE: The user code can affect the way in which Google Test handles
    // exceptions by setting GTEST_FLAG(catch_exceptions), but only before
    // RUN_ALL_TESTS() starts. It is technically possible to check the flag
    // after the exception is caught and either report or re-throw the
    // exception based on the flag's value:
    //
    // try {
    //   // Perform the test method.
    // } catch (...) {
    //   if (GTEST_FLAG_GET(catch_exceptions))
    //     // Report the exception as failure.
    //   else
    //     throw;  // Re-throws the original exception.
    // }
    //
    // However, the purpose of this flag is to allow the program to drop into
    // the debugger when the exception is thrown. On most platforms, once the
    // control enters the catch block, the exception origin information is
    // lost and the debugger will stop the program at the point of the
    // re-throw in this function -- instead of at the point of the original
    // throw statement in the code under test.  For this reason, we perform
    // the check early, sacrificing the ability to affect Google Test's
    // exception handling in the method where the exception is thrown.
    if get_unit_test_impl().catch_exceptions() {
        handle_seh_exceptions_in_method_if_supported_unit_test_impl(object, method, location)
    } else {
        method.get::<unsafe fn(*mut UnitTestImpl) -> bool, _>(object)(method.adjust(object).raw())
    }
}

impl Test {
    /// Sets up, executes, and tears down the test.
    /// Runs the test and updates the test result.
    pub unsafe fn run(&self) {
        if !Self::has_same_fixture_class() {
            return;
        }
        let impl_ = get_unit_test_impl();
        impl_.os_stack_trace_getter().cast::<OsStackTraceGetter>().upon_leaving_g_test();
        handle_exceptions_in_method_if_supported(
            self.p(),
            rt::MemberFn::new(Self::set_up_by_pointer as unsafe fn(*mut Self)),
            c"SetUp()".p(),
        );
        // We will run the test only if set_up() was successful and didn't call
        // GTEST_SKIP().
        if !Self::has_fatal_failure() && !Self::is_skipped() {
            impl_.os_stack_trace_getter().cast::<OsStackTraceGetter>().upon_leaving_g_test();
            handle_exceptions_in_method_if_supported(
                self.p(),
                rt::MemberFn::new(Self::test_body_by_pointer as unsafe fn(*mut Self)),
                c"the test body".p(),
            );
        }
        // However, we want to clean up as much as possible.  Hence we will
        // always call tear_down(), even if set_up() or the test body has
        // failed.
        impl_.os_stack_trace_getter().cast::<OsStackTraceGetter>().upon_leaving_g_test();
        handle_exceptions_in_method_if_supported(
            self.p(),
            rt::MemberFn::new(Self::tear_down_by_pointer as unsafe fn(*mut Self)),
            c"TearDown()".p(),
        );
    }

    /// Returns true if and only if the current test has a fatal failure.
    pub unsafe fn has_fatal_failure() -> bool { get_unit_test_impl().current_test_result().has_fatal_failure() }

    /// Returns true if and only if the current test has a non-fatal failure.
    pub unsafe fn has_nonfatal_failure() -> bool { get_unit_test_impl().current_test_result().has_nonfatal_failure() }

    /// Returns true if and only if the current test was skipped.
    pub unsafe fn is_skipped() -> bool { get_unit_test_impl().current_test_result().skipped() }
}

impl TestInfo {
    // class TestInfo

    /// Constructs a TestInfo object. The newly constructed instance assumes
    /// ownership of the factory object.
    /// Constructs a TestInfo object. It assumes ownership of the test factory
    /// object.
    pub unsafe fn construct(
        &self,
        a_test_suite_name: Ptr<string>,
        a_name: Ptr<string>,
        a_type_param: Ptr<i8>,
        a_value_param: Ptr<i8>,
        a_code_location: Ptr<CodeLocation>,
        fixture_class_id: Ptr<rt::c_void>,
        factory: Ptr<TestFactoryBase>,
    ) {
        self.m().test_suite_name = string::new_move(a_test_suite_name);
        self.m().name = string::new_move(a_name);
        self.m().type_param = unique_ptr::<string, default_delete<string>>::with_ptr(if !a_type_param.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<string>()).cast::<string>(),
                string::with_value(a_type_param, rt::zeroed!(allocator<i8>)),
            )
        } else {
            Ptr::null()
        });
        self.m().value_param = unique_ptr::<string, default_delete<string>>::with_ptr(if !a_value_param.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<string>()).cast::<string>(),
                string::with_value(a_value_param, rt::zeroed!(allocator<i8>)),
            )
        } else {
            Ptr::null()
        });
        self.m().location = CodeLocation::new_move(a_code_location);
        self.m().fixture_class_id = fixture_class_id;
        self.m().should_run = false;
        self.m().is_disabled = false;
        self.m().matches_filter = false;
        self.m().is_in_another_shard = false;
        self.m().factory = factory;
        self.result.construct();
    }

    /// Destructs a TestInfo object.  This function is not virtual, so
    /// don't inherit from TestInfo.
    pub unsafe fn destroy(&self) {
        if !self.factory.is_null() {
            self.factory.delete();
        }
        self.result.destroy();
        self.location.destroy();
        self.value_param.destroy::<(), (), (), ()>();
        self.type_param.destroy::<(), (), (), ()>();
        self.name.destroy();
        self.test_suite_name.destroy();
    }
}

/// Creates a new TestInfo object and registers it with Google Test;
/// returns the created object.
///
/// Arguments:
///
///   test_suite_name:  name of the test suite
///   name:             name of the test
///   type_param:       the name of the test's type parameter, or NULL if
///                     this is not a typed or a type-parameterized test.
///   value_param:      text representation of the test's value parameter,
///                     or NULL if this is not a value-parameterized test.
///   code_location:    code location where the test is defined
///   fixture_class_id: ID of the test fixture class
///   set_up_tc:        pointer to the function that sets up the test suite
///   tear_down_tc:     pointer to the function that tears down the test suite
///   factory:          pointer to the factory that creates a test object.
///                     The newly created TestInfo instance will assume
///                     ownership of the factory object.
pub unsafe fn make_and_register_test_info(
    test_suite_name: Ptr<string>,
    name: Ptr<i8>,
    type_param: Ptr<i8>,
    value_param: Ptr<i8>,
    code_location: Ptr<CodeLocation>,
    fixture_class_id: Ptr<rt::c_void>,
    set_up_tc: Option<unsafe fn()>,
    tear_down_tc: Option<unsafe fn()>,
    factory: Ptr<TestFactoryBase>,
) -> Ptr<TestInfo> {
    let test_info: Ptr<TestInfo> = {
        let p = rt::operator_new(size_of::<TestInfo>()).cast::<TestInfo>();
        rt::scoped!(string, t = string::new_move(test_suite_name));
        rt::scoped!(string, t_2 = string::with_value(name, rt::zeroed!(allocator<i8>)));
        rt::scoped!(CodeLocation, t_3 = CodeLocation::new_move(code_location));
        p.construct(t.p(), t_2.p(), type_param, value_param, t_3.p(), fixture_class_id, factory);
        p
    };
    get_unit_test_impl().add_test_info(set_up_tc, tear_down_tc, test_info);
    test_info
}

pub unsafe fn report_invalid_test_suite_type(test_suite_name: Ptr<i8>, code_location: Ptr<CodeLocation>) {
    rt::object!(errors = Message::construct());
    errors
        .shl_i8_array::<38>(Ptr::new(rt::literal(b"Attempted redefinition of test suite \0")))
        .shl_4(test_suite_name)
        .shl_i8_array::<3>(Ptr::new(rt::literal(b".\n\0")))
        .shl_i8_array::<65>(Ptr::new(rt::literal(
            b"All tests in the same test suite must use the same test fixture\n\0",
        )))
        .shl_i8_array::<32>(Ptr::new(rt::literal(b"class.  However, in test suite \0")))
        .shl_4(test_suite_name)
        .shl_i8_array::<13>(Ptr::new(rt::literal(b", you tried\n\0")))
        .shl_i8_array::<63>(Ptr::new(rt::literal(b"to define a test using a fixture class different from the one\n\0")))
        .shl_i8_array::<62>(Ptr::new(rt::literal(b"used earlier. This can happen if the two fixture classes are\n\0")))
        .shl_i8_array::<62>(Ptr::new(rt::literal(b"from different namespaces and have the same name. You should\n\0")))
        .shl_i8_array::<68>(Ptr::new(rt::literal(
            b"probably rename one of the classes to put the tests into different\n\0",
        )))
        .shl_i8_array::<13>(Ptr::new(rt::literal(b"test suites.\0")));
    rt::temp!(t, GTestLog);
    t.p().construct(
        GTestLogSeverity::GTEST_ERROR,
        c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
        2876,
    );
    let a = t.live().get_stream();
    rt::object!(string, t_2 = format_file_location(code_location.file.c_str(), code_location.line));
    let a_2 = print_str(print_string(a, t_2), c" ".p());
    rt::object!(string, t_3 = errors.get_string());
    print_string(a_2, t_3);
}

impl UnitTestImpl {
    /// Registers all parameterized tests defined using TEST_P and
    /// INSTANTIATE_TEST_SUITE_P, creating regular tests for each test/parameter
    /// combination. This method can be called more then once; it has guards
    /// protecting from registering the tests more then once.  If
    /// value-parameterized tests are disabled, register_parameterized_tests is
    /// present but does nothing.
    /// This method expands all parameterized tests registered with macros TEST_P
    /// and INSTANTIATE_TEST_SUITE_P into regular tests and registers those.
    /// This will be done just once during the program runtime.
    pub unsafe fn register_parameterized_tests(&self) {
        if !self.parameterized_tests_registered {
            self.parameterized_test_registry.register_tests();
            self.type_parameterized_test_registry.check_for_instantiations();
            self.m().parameterized_tests_registered = true;
        }
    }
}

impl TestInfo {
    /// Creates the test object, runs it, records its result, and then
    /// deletes it.
    pub unsafe fn run(&self) {
        let repeater = UnitTest::get_instance().listeners().repeater();
        if !self.should_run {
            if self.is_disabled && self.matches_filter {
                repeater.dyn_on_test_disabled(self.p());
            }
            return;
        }
        // Tells UnitTest where to store test result.
        UnitTest::get_instance().set_current_test_info(self.p());
        // Notifies the unit test event listeners that a test is about to start.
        repeater.on_test_start(self.p());
        self.result.set_start_timestamp(get_time_in_millis());
        let timer = Timer::new();
        UnitTest::get_instance().upon_leaving_g_test();
        // Creates the test object.
        let test = handle_exceptions_in_method_if_supported_test_factory_base(
            self.factory,
            rt::MemberFn::new(TestFactoryBase::create_test_by_pointer as unsafe fn(*mut TestFactoryBase) -> *mut Test),
            c"the test fixture's constructor".p(),
        );
        // Runs the test if the constructor didn't generate a fatal failure or invoke
        // GTEST_SKIP().
        // Note that the object will not be null
        if !Test::has_fatal_failure() && !Test::is_skipped() {
            // This doesn't throw as all user code that can throw are wrapped into
            // exception handling code.
            test.run();
        }
        if !test.is_null() {
            // Deletes the test object.
            UnitTest::get_instance().upon_leaving_g_test();
            handle_exceptions_in_method_if_supported(
                test,
                rt::MemberFn::new(Test::delete_self_plain as unsafe fn(*mut Test)),
                c"the test fixture's destructor".p(),
            );
        }
        self.result.set_elapsed_time(timer.elapsed());
        // Notifies the unit test event listener that a test has just finished.
        repeater.on_test_end(self.p());
        // Tells UnitTest to stop associating assertion results to this
        // test.
        UnitTest::get_instance().set_current_test_info(Ptr::null());
    }

    /// Skip and records the test result for this object.
    /// Skip and records a skipped test result for this object.
    pub unsafe fn skip(&self) {
        if !self.should_run {
            return;
        }
        UnitTest::get_instance().set_current_test_info(self.p());
        let repeater = UnitTest::get_instance().listeners().repeater();
        // Notifies the unit test event listeners that a test is about to start.
        repeater.on_test_start(self.p());
        rt::scoped!(
            TestPartResult,
            test_part_result = TestPartResult::new(
                TestPartResultType::Skip,
                string_view::from_value(self.file()),
                self.line(),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        get_unit_test_impl()
            .get_test_part_result_reporter_for_current_thread()
            .report_test_part_result(test_part_result.p());
        // Notifies the unit test event listener that a test has just finished.
        repeater.on_test_end(self.p());
        UnitTest::get_instance().set_current_test_info(Ptr::null());
    }
}

impl TestSuite {
    // class TestSuite

    /// Gets the number of successful tests in this test suite.
    pub unsafe fn successful_test_count(&self) -> i32 {
        count_if(self.test_info_list.p(), Some(Self::test_passed_plain))
    }

    /// Gets the number of skipped tests in this test suite.
    /// Gets the number of successful tests in this test suite.
    pub unsafe fn skipped_test_count(&self) -> i32 { count_if(self.test_info_list.p(), Some(Self::test_skipped_plain)) }

    /// Gets the number of failed tests in this test suite.
    pub unsafe fn failed_test_count(&self) -> i32 { count_if(self.test_info_list.p(), Some(Self::test_failed_plain)) }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(&self) -> i32 {
        count_if(self.test_info_list.p(), Some(Self::test_reportable_disabled_plain))
    }

    /// Gets the number of disabled tests in this test suite.
    pub unsafe fn disabled_test_count(&self) -> i32 {
        count_if(self.test_info_list.p(), Some(Self::test_disabled_plain))
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(&self) -> i32 {
        count_if(self.test_info_list.p(), Some(Self::test_reportable_plain))
    }

    /// Get the number of tests in this test suite that should run.
    pub unsafe fn test_to_run_count(&self) -> i32 {
        count_if(self.test_info_list.p(), Some(Self::should_run_test_plain))
    }

    /// Gets the number of all tests in this test suite.
    /// Gets the number of all tests.
    pub unsafe fn total_test_count(&self) -> i32 { self.test_info_list.size() as i32 }

    /// Creates a TestSuite with the given name.
    ///
    /// TestSuite does NOT have a default constructor.  Always use this
    /// constructor to create a TestSuite object.
    ///
    /// Arguments:
    ///
    ///   name:         name of the test suite
    ///   a_type_param: the name of the test's type parameter, or NULL if
    ///                 this is not a type-parameterized test.
    ///   set_up_tc:    pointer to the function that sets up the test suite
    ///   tear_down_tc: pointer to the function that tears down the test suite
    /// Creates a TestSuite with the given name.
    ///
    /// Arguments:
    ///
    ///   a_name:       name of the test suite
    ///   a_type_param: the name of the test suite's type parameter, or NULL if
    ///                 this is not a typed or a type-parameterized test suite.
    ///   set_up_tc:    pointer to the function that sets up the test suite
    ///   tear_down_tc: pointer to the function that tears down the test suite
    pub unsafe fn construct(
        &self,
        a_name: Ptr<string>,
        a_type_param: Ptr<i8>,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(TEST_SUITE_VTABLE));
        self.m().name = string::new_copy(a_name);
        self.m().type_param = unique_ptr::<string, default_delete<string>>::with_ptr(if !a_type_param.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<string>()).cast::<string>(),
                string::with_value(a_type_param, rt::zeroed!(allocator<i8>)),
            )
        } else {
            Ptr::null()
        });
        self.m().test_info_list = vector::<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>::new();
        self.m().test_indices = vector::<i32, allocator<i32>>::new();
        self.m().set_up_tc = set_up_tc;
        self.m().tear_down_tc = tear_down_tc;
        self.m().should_run = false;
        self.m().start_timestamp = 0;
        self.m().elapsed_time = 0;
        self.ad_hoc_test_result.construct();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestSuiteVtable>>()).delete)(self.p().raw()) }

    /// Destructor of TestSuite.
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_SUITE_VTABLE));
        // Deletes every Test in the collection.
        for_each(self.test_info_list.p(), Some(delete_plain_test_info));
        self.ad_hoc_test_result.destroy();
        self.test_indices.destroy();
        self.test_info_list.destroy();
        self.type_param.destroy::<(), (), (), ()>();
        self.name.destroy();
    }

    /// Returns the i-th test among all the tests. i can range from 0 to
    /// total_test_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_test_info(&self, i: i32) -> Ptr<TestInfo> {
        let index = get_element_or(self.test_indices.p(), i, -1);
        if index < 0 { Ptr::null() } else { *self.test_info_list.index(index as usize) }
    }

    /// Returns the i-th test among all the tests. i can range from 0 to
    /// total_test_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_mutable_test_info(&self, i: i32) -> Ptr<TestInfo> {
        let index = get_element_or(self.test_indices.p(), i, -1);
        if index < 0 { Ptr::null() } else { *self.test_info_list.index_mut(index as usize) }
    }

    /// Adds a TestInfo to this test suite.  Will delete the TestInfo upon
    /// destruction of the TestSuite object.
    /// Adds a test to this test suite.  Will delete the test upon
    /// destruction of the TestSuite object.
    pub unsafe fn add_test_info(&self, test_info: Ptr<TestInfo>) {
        self.test_info_list.push_back_copy(test_info);
        self.test_indices.push_back_move(self.test_indices.size() as i32);
    }

    /// Runs every test in this TestSuite.
    pub unsafe fn run(&self) {
        if !self.should_run {
            return;
        }
        UnitTest::get_instance().set_current_test_suite(self.p());
        let repeater = UnitTest::get_instance().listeners().repeater();
        // Ensure our tests are in a deterministic order.
        //
        // We do this by sorting lexicographically on (file, line number), providing
        // an order matching what the user can see in the source code.
        //
        // In the common case the line number comparison shouldn't be necessary,
        // because the registrations made by the TEST macro are executed in order
        // within a translation unit. But this is not true of the manual registration
        // API, and in more exotic scenarios a single file may be part of multiple
        // translation units.
        stable_sort::<_, _, 128>(
            self.test_info_list.begin_mut(),
            self.test_info_list.end_mut(),
            TestSuiteRunClosure { _empty: 0 },
        );
        // Call both legacy and the new API
        repeater.dyn_on_test_suite_start(self.p());
        //  Legacy API is deprecated but still available

        repeater.dyn_on_test_case_start(self.p());
        UnitTest::get_instance().upon_leaving_g_test();
        handle_exceptions_in_method_if_supported(
            self.p(),
            rt::MemberFn::new(Self::run_set_up_test_suite_plain as unsafe fn(*mut Self)),
            c"SetUpTestSuite()".p(),
        );
        let skip_all = self.ad_hoc_test_result().failed() || self.ad_hoc_test_result().skipped();
        self.m().start_timestamp = get_time_in_millis();
        let timer = Timer::new();
        let mut i: i32 = 0;
        while i < self.total_test_count() {
            if skip_all {
                self.get_mutable_test_info(i).skip();
            } else {
                self.get_mutable_test_info(i).run();
            }
            if *FLAGS_GTEST_FAIL_FAST.p() && self.get_mutable_test_info(i).result().failed() {
                let mut j = i + 1;
                while j < self.total_test_count() {
                    self.get_mutable_test_info(j).skip();
                    j += 1;
                }
                break;
            }
            i += 1;
        }
        self.m().elapsed_time = timer.elapsed();
        UnitTest::get_instance().upon_leaving_g_test();
        handle_exceptions_in_method_if_supported(
            self.p(),
            rt::MemberFn::new(Self::run_tear_down_test_suite_plain as unsafe fn(*mut Self)),
            c"TearDownTestSuite()".p(),
        );
        // Call both legacy and the new API
        repeater.dyn_on_test_suite_end(self.p());
        //  Legacy API is deprecated but still available

        repeater.dyn_on_test_case_end(self.p());
        UnitTest::get_instance().set_current_test_suite(Ptr::null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuiteRunClosure {
    pub _empty: u8,
}

impl TestSuiteRunClosure {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<TestInfo>, b: Ptr<TestInfo>) -> bool {
        let result = strcmp(a.file().raw(), b.file().raw());
        if result != 0 {
            return result < 0;
        }
        a.line() < b.line()
    }
}

impl TestSuite {
    /// Skips the execution of tests under this TestSuite
    /// Skips all tests under this TestSuite.
    pub unsafe fn skip(&self) {
        if !self.should_run {
            return;
        }
        UnitTest::get_instance().set_current_test_suite(self.p());
        let repeater = UnitTest::get_instance().listeners().repeater();
        // Call both legacy and the new API
        repeater.dyn_on_test_suite_start(self.p());
        //  Legacy API is deprecated but still available

        repeater.dyn_on_test_case_start(self.p());
        let mut i: i32 = 0;
        while i < self.total_test_count() {
            self.get_mutable_test_info(i).skip();
            i += 1;
        }
        // Call both legacy and the new API
        repeater.dyn_on_test_suite_end(self.p());
        // Legacy API is deprecated but still available

        repeater.dyn_on_test_case_end(self.p());
        UnitTest::get_instance().set_current_test_suite(Ptr::null());
    }

    /// Clears the results of all tests in this test suite.
    pub unsafe fn clear_result(&self) {
        self.ad_hoc_test_result.clear();
        for_each(self.test_info_list.p(), Some(TestInfo::clear_test_result_plain));
    }

    /// Shuffles the tests in this test suite.
    pub unsafe fn shuffle_tests(&self, random: Ptr<Random>) { shuffle(random, self.test_indices.p()); }

    /// Restores the test order to before the first shuffle.
    pub unsafe fn unshuffle_tests(&self) {
        let mut i: usize = 0;
        while i < self.test_indices.size() {
            *self.test_indices.index_mut(i).m() = i as i32;
            i += 1;
        }
    }
}

/// Formats a countable noun.  Depending on its quantity, either the
/// singular form or the plural form is used. e.g.
///
/// format_countable_noun(1, "formula", "formuli") returns "1 formula".
/// format_countable_noun(5, "book", "books") returns "5 books".
pub unsafe fn format_countable_noun(ret: Ptr<string>, count: i32, singular_form: Ptr<i8>, plural_form: Ptr<i8>) {
    rt::object!(string, t = streamable_to_string::<i32, i32>(count.p()));
    rt::object!(string, t_2 = add_string(t, c" ".p()));
    add_string(ret, t_2, if count == 1 { singular_form } else { plural_form });
}

/// Formats the count of tests.
pub unsafe fn format_test_count(ret: Ptr<string>, test_count: i32) {
    format_countable_noun(ret, test_count, c"test".p(), c"tests".p());
}

/// Formats the count of test suites.
pub unsafe fn format_test_suite_count(ret: Ptr<string>, test_suite_count: i32) {
    format_countable_noun(ret, test_suite_count, c"test suite".p(), c"test suites".p());
}

/// Converts a TestPartResult::Type enum to human-friendly string
/// representation.  Both NonFatalFailure and FatalFailure are translated
/// to "Failure", as the user usually doesn't care about the difference
/// between the two when viewing the test result.
pub unsafe fn test_part_result_type_to_string(type_: TestPartResultType) -> Ptr<i8> {
    match type_ {
        TestPartResultType::Skip => c"Skipped\n".p(),
        TestPartResultType::Success => c"Success".p(),
        TestPartResultType::NonFatalFailure | TestPartResultType::FatalFailure => c"Failure\n".p(),
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GTestColor {
    Default,
    Red,
    Green,
    Yellow,
}

/// Prints a TestPartResult to an std::string.
pub unsafe fn print_test_part_result_to_string(ret: Ptr<string>, test_part_result: Ptr<TestPartResult>) {
    rt::object!(t = Message::construct());
    rt::temp!(t_2, string);
    t.shl_string({
        format_file_location(t_2.p(), test_part_result.file_name(), test_part_result.line_number());
        t_2.live()
    })
    .shl_i8_array::<2>(Ptr::new(rt::literal(b" \0")))
    .shl_4(test_part_result_type_to_string(test_part_result.type_()))
    .shl_4(test_part_result.message())
    .get_string(ret);
}

/// Prints a TestPartResult.
pub unsafe fn print_test_part_result(test_part_result: Ptr<TestPartResult>) {
    rt::object!(string, result = print_test_part_result_to_string(test_part_result));
    rt::printf(c"%s\n".p(), rt::va!(result.c_str()));
    fflush((*stdout.p()).raw());
}

/// Returns the ANSI color code for the given color. GTestColor::kDefault is
/// an invalid input.
pub unsafe fn get_ansi_color_code(color: GTestColor) -> Ptr<i8> {
    match color {
        GTestColor::Red => c"1".p(),
        GTestColor::Green => c"2".p(),
        GTestColor::Yellow => c"3".p(),
        _ => c"9".p(),
    }
}

/// Returns true if and only if Google Test should use colors in the output.
pub unsafe fn should_use_color(stdout_is_tty: bool) -> bool {
    rt::scoped!(string, c = string::new_copy(FLAGS_GTEST_COLOR.p()));
    let gtest_color = c.c_str();
    if String::case_insensitive_c_string_equals(gtest_color, c"auto".p()) {
        // On non-Windows platforms, we rely on the TERM variable.
        let term = get_env(c"TERM".p());
        let term_supports_color = !term.is_null()
            && (String::c_string_equals(term, c"xterm".p())
                || String::c_string_equals(term, c"xterm-color".p())
                || String::c_string_equals(term, c"xterm-ghostty".p())
                || String::c_string_equals(term, c"xterm-kitty".p())
                || String::c_string_equals(term, c"alacritty".p())
                || String::c_string_equals(term, c"screen".p())
                || String::c_string_equals(term, c"tmux".p())
                || String::c_string_equals(term, c"rxvt-unicode".p())
                || String::c_string_equals(term, c"linux".p())
                || String::c_string_equals(term, c"cygwin".p())
                || String::ends_with_case_insensitive(
                    Ptr::to(&mut rt::scoped(string::with_value(term, rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"-256color".p(), rt::zeroed!(allocator<i8>))).0),
                ));
        return stdout_is_tty && term_supports_color;
    }
    String::case_insensitive_c_string_equals(gtest_color, c"yes".p())
        || String::case_insensitive_c_string_equals(gtest_color, c"true".p())
        || String::case_insensitive_c_string_equals(gtest_color, c"t".p())
        || String::c_string_equals(gtest_color, c"1".p())
}

// Helpers for printing colored strings to stdout. Note that on Windows, we
// cannot simply emit special characters and have the terminal change colors.
// This routine must actually emit the characters rather than return a string
// that would be colored when printed, as can be done on Linux.

pub unsafe fn colored_printf(color: GTestColor, fmt: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    // We don't condition this on GTEST_HAS_FILE_SYSTEM because we still need
    // to be able to detect terminal I/O regardless.
    if IN_COLOR_MODE_GUARD.begin() {
        *IN_COLOR_MODE.start().m() = should_use_color(is_atty(file_no(*stdout.p())) != 0);
        IN_COLOR_MODE_GUARD.end();
    }
    let use_color = *IN_COLOR_MODE.p() && !matches!(color, GTestColor::Default);
    if !use_color {
        vprintf(fmt.raw(), args.p().raw() as *mut __va_list_tag);
        return;
    }
    rt::printf(c"\x1b[0;3%sm".p(), rt::va!(get_ansi_color_code(color)));
    vprintf(fmt.raw(), args.p().raw() as *mut __va_list_tag);
    rt::printf(c"\x1b[m".p(), rt::va!()); // Resets the terminal to default.
}

pub static IN_COLOR_MODE: rt::Late<bool> = rt::Late::zeroed();

pub static IN_COLOR_MODE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Text printed in Google Test's text output and --gtest_list_tests
/// output to label the type parameter and value parameter for a test.
pub static TYPE_PARAM_LABEL: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"TypeParam"));

pub static VALUE_PARAM_LABEL: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"GetParam()"));

pub unsafe fn print_full_test_comment_if_present(test_info: Ptr<TestInfo>) {
    let type_param = test_info.type_param();
    let value_param = test_info.value_param();
    if !type_param.is_null() || !value_param.is_null() {
        rt::printf(c", where ".p(), rt::va!());
        if !type_param.is_null() {
            rt::printf(c"%s = %s".p(), rt::va!(TYPE_PARAM_LABEL.p().cast::<i8>(), type_param));
            if !value_param.is_null() {
                rt::printf(c" and ".p(), rt::va!());
            }
        }
        if !value_param.is_null() {
            rt::printf(c"%s = %s".p(), rt::va!(VALUE_PARAM_LABEL.p().cast::<i8>(), value_param));
        }
    }
}

/// This class implements the TestEventListener interface.
///
/// Class PrettyUnitTestResultPrinter is copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrettyUnitTestResultPrinter {
    pub base: TestEventListener,
}

rt::derives!(PrettyUnitTestResultPrinter, base: TestEventListener);

impl PrettyUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(&self) { TestEventListener::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.vptr = Ptr::new(rt::table!(PRETTY_UNIT_TEST_RESULT_PRINTER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn print_test_name(test_suite: Ptr<i8>, test: Ptr<i8>) {
        rt::printf(c"%s.%s".p(), rt::va!(test_suite, test));
    }

    /// The following methods override what's in the TestEventListener class.
    #[inline]
    pub unsafe fn on_test_program_start(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_environments_set_up_end(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_end(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_test_program_end(&self, p1: Ptr<UnitTest>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrettyUnitTestResultPrinterVtable {
    pub destroy: unsafe fn(*mut PrettyUnitTestResultPrinter),
    pub delete: unsafe fn(*mut PrettyUnitTestResultPrinter),
    pub on_test_program_start: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub on_test_start: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
}

pub static PRETTY_UNIT_TEST_RESULT_PRINTER_VTABLE: rt::Const<(rt::VTable<PrettyUnitTestResultPrinterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrettyUnitTestResultPrinterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| unsafe { (*p0).on_test_program_start(Ptr::new(p1)) },
            on_test_iteration_start: |p0, p1, p2| unsafe { (*p0).on_test_iteration_start(Ptr::new(p1), p2) },
            on_environments_set_up_start: |p0, p1| unsafe { (*p0).on_environments_set_up_start(Ptr::new(p1)) },
            on_environments_set_up_end: |p0, p1| unsafe { (*p0).on_environments_set_up_end(Ptr::new(p1)) },
            on_test_suite_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TestEventListener).on_test_suite_start(Ptr::new(p1))
            },
            on_test_case_start: |p0, p1| unsafe { (*p0).on_test_case_start(Ptr::new(p1)) },
            on_test_start: |p0, p1| unsafe { (*p0).on_test_start(Ptr::new(p1)) },
            on_test_disabled: |p0, p1| unsafe { (*p0).on_test_disabled(Ptr::new(p1)) },
            on_test_part_result: |p0, p1| unsafe { (*p0).on_test_part_result(Ptr::new(p1)) },
            on_test_end: |p0, p1| unsafe { (*p0).on_test_end(Ptr::new(p1)) },
            on_test_suite_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TestEventListener).on_test_suite_end(Ptr::new(p1))
            },
            on_test_case_end: |p0, p1| unsafe { (*p0).on_test_case_end(Ptr::new(p1)) },
            on_environments_tear_down_start: |p0, p1| unsafe { (*p0).on_environments_tear_down_start(Ptr::new(p1)) },
            on_environments_tear_down_end: |p0, p1| unsafe { (*p0).on_environments_tear_down_end(Ptr::new(p1)) },
            on_test_iteration_end: |p0, p1, p2| unsafe { (*p0).on_test_iteration_end(Ptr::new(p1), p2) },
            on_test_program_end: |p0, p1| unsafe { (*p0).on_test_program_end(Ptr::new(p1)) },
        },
    },));

impl PrettyUnitTestResultPrinter {
    /// Fired before each iteration of tests starts.
    pub unsafe fn on_test_iteration_start(&self, unit_test: Ptr<UnitTest>, iteration: i32) {
        if *FLAGS_GTEST_REPEAT.p() != 1 {
            rt::printf(c"\nRepeating all tests (iteration %d) . . .\n\n".p(), rt::va!(iteration.wrapping_add(1)));
        }
        rt::scoped!(string, f = string::new_copy(FLAGS_GTEST_FILTER.p()));
        let filter = f.c_str();
        // Prints the filter if it's not *.  This reminds the user that some
        // tests may be skipped.
        if !String::c_string_equals(filter, UNIVERSAL_FILTER.p().cast()) {
            colored_printf(GTestColor::Yellow, c"Note: %s filter = %s\n".p(), rt::va!(c"Google Test".p(), filter));
        }
        if should_shard(false) {
            let shard_index = *FLAGS_GTEST_SHARD_INDEX.p();
            colored_printf(
                GTestColor::Yellow,
                c"Note: This is test shard %d of %d.\n".p(),
                rt::va!(shard_index.wrapping_add(1), *FLAGS_GTEST_TOTAL_SHARDS.p()),
            );
        }
        if *FLAGS_GTEST_SHUFFLE.p() {
            colored_printf(
                GTestColor::Yellow,
                c"Note: Randomizing tests' orders with a seed of %d .\n".p(),
                rt::va!(unit_test.random_seed()),
            );
        }
        colored_printf(GTestColor::Green, c"[==========] ".p(), rt::va!());
        {
            rt::object!(string, t = format_test_count(unit_test.test_to_run_count()));
            let a = t.c_str();
            rt::object!(string, t_2 = format_test_suite_count(unit_test.test_suite_to_run_count()));
            rt::printf(c"Running %s from %s.\n".p(), rt::va!(a, t_2.c_str()));
        }
        fflush((*stdout.p()).raw());
    }

    pub unsafe fn on_environments_set_up_start(&self, p1: Ptr<UnitTest>) {
        colored_printf(GTestColor::Green, c"[----------] ".p(), rt::va!());
        rt::printf(c"Global test environment set-up.\n".p(), rt::va!());
        fflush((*stdout.p()).raw());
    }

    pub unsafe fn on_test_case_start(&self, test_case: Ptr<TestSuite>) {
        rt::object!(string, counts = format_countable_noun(test_case.test_to_run_count(), c"test".p(), c"tests".p()));
        colored_printf(GTestColor::Green, c"[----------] ".p(), rt::va!());
        rt::printf(c"%s from %s".p(), rt::va!(counts.c_str(), test_case.name()));
        if test_case.type_param().is_null() {
            rt::printf(c"\n".p(), rt::va!());
        } else {
            rt::printf(c", where %s = %s\n".p(), rt::va!(TYPE_PARAM_LABEL.p().cast::<i8>(), test_case.type_param()));
        }
        fflush((*stdout.p()).raw());
    }

    pub unsafe fn on_test_start(&self, test_info: Ptr<TestInfo>) {
        colored_printf(GTestColor::Green, c"[ RUN      ] ".p(), rt::va!());
        Self::print_test_name(test_info.test_suite_name(), test_info.name());
        rt::printf(c"\n".p(), rt::va!());
        fflush((*stdout.p()).raw());
    }

    pub unsafe fn on_test_disabled(&self, test_info: Ptr<TestInfo>) {
        colored_printf(GTestColor::Yellow, c"[ DISABLED ] ".p(), rt::va!());
        Self::print_test_name(test_info.test_suite_name(), test_info.name());
        rt::printf(c"\n".p(), rt::va!());
        fflush((*stdout.p()).raw());
    }

    /// Called after an assertion failure.
    pub unsafe fn on_test_part_result(&self, result: Ptr<TestPartResult>) {
        match result.type_() {
            // If the test part succeeded, we don't need to do anything.
            TestPartResultType::Success => {}
            _ => {
                // Print failure message from the assertion
                // (e.g. expected this and got that).
                print_test_part_result(result);
                fflush((*stdout.p()).raw());
            }
        }
    }

    pub unsafe fn on_test_end(&self, test_info: Ptr<TestInfo>) {
        if test_info.result().passed() {
            colored_printf(GTestColor::Green, c"[       OK ] ".p(), rt::va!());
        } else if test_info.result().skipped() {
            colored_printf(GTestColor::Green, c"[  SKIPPED ] ".p(), rt::va!());
        } else {
            colored_printf(GTestColor::Red, c"[  FAILED  ] ".p(), rt::va!());
        }
        Self::print_test_name(test_info.test_suite_name(), test_info.name());
        if test_info.result().failed() {
            print_full_test_comment_if_present(test_info);
        }
        if *FLAGS_GTEST_PRINT_TIME.p() {
            let mut t = test_info.result().elapsed_time();
            rt::object!(string, t_2 = streamable_to_string::<isize, isize>(t.p()));
            rt::printf(c" (%s ms)\n".p(), rt::va!(t_2.c_str()));
        } else {
            rt::printf(c"\n".p(), rt::va!());
        }
        fflush((*stdout.p()).raw());
    }

    pub unsafe fn on_test_case_end(&self, test_case: Ptr<TestSuite>) {
        if !*FLAGS_GTEST_PRINT_TIME.p() {
            return;
        }
        rt::object!(string, counts = format_countable_noun(test_case.test_to_run_count(), c"test".p(), c"tests".p()));
        colored_printf(GTestColor::Green, c"[----------] ".p(), rt::va!());
        {
            let a = counts.c_str();
            let a_2 = test_case.name();
            let mut t = test_case.elapsed_time();
            rt::object!(string, t_2 = streamable_to_string::<isize, isize>(t.p()));
            rt::printf(c"%s from %s (%s ms total)\n\n".p(), rt::va!(a, a_2, t_2.c_str()));
        }
        fflush((*stdout.p()).raw());
    }

    pub unsafe fn on_environments_tear_down_start(&self, p1: Ptr<UnitTest>) {
        colored_printf(GTestColor::Green, c"[----------] ".p(), rt::va!());
        rt::printf(c"Global test environment tear-down\n".p(), rt::va!());
        fflush((*stdout.p()).raw());
    }

    /// Internal helper for printing the list of failed tests.
    pub unsafe fn print_failed_tests(unit_test: Ptr<UnitTest>) {
        let failed_test_count = unit_test.failed_test_count();
        colored_printf(GTestColor::Red, c"[  FAILED  ] ".p(), rt::va!());
        {
            rt::object!(string, t = format_test_count(failed_test_count));
            rt::printf(c"%s, listed below:\n".p(), rt::va!(t.c_str()));
        }
        let mut i: i32 = 0;
        while i < unit_test.total_test_suite_count() {
            'next: {
                let test_suite = unit_test.get_test_suite(i);
                if !test_suite.should_run() || test_suite.failed_test_count() == 0 {
                    break 'next;
                }
                let mut j: i32 = 0;
                while j < test_suite.total_test_count() {
                    'next2: {
                        let test_info = test_suite.get_test_info(j);
                        if !test_info.should_run() || !test_info.result().failed() {
                            break 'next2;
                        }
                        colored_printf(GTestColor::Red, c"[  FAILED  ] ".p(), rt::va!());
                        rt::printf(c"%s.%s".p(), rt::va!(test_suite.name(), test_info.name()));
                        print_full_test_comment_if_present(test_info);
                        rt::printf(c"\n".p(), rt::va!());
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        rt::printf(
            c"\n%2d FAILED %s\n".p(),
            rt::va!(failed_test_count, if failed_test_count == 1 { c"TEST".p() } else { c"TESTS".p() }),
        );
    }

    /// Internal helper for printing the list of test suite failures not covered by
    /// print_failed_tests.
    pub unsafe fn print_failed_test_suites(unit_test: Ptr<UnitTest>) {
        let mut suite_failure_count: i32 = 0;
        let mut i: i32 = 0;
        while i < unit_test.total_test_suite_count() {
            'next: {
                let test_suite = unit_test.get_test_suite(i);
                if !test_suite.should_run() {
                    break 'next;
                }
                if test_suite.ad_hoc_test_result().failed() {
                    colored_printf(GTestColor::Red, c"[  FAILED  ] ".p(), rt::va!());
                    rt::printf(c"%s: SetUpTestSuite or TearDownTestSuite\n".p(), rt::va!(test_suite.name()));
                    suite_failure_count = suite_failure_count.wrapping_add(1);
                }
            }
            i += 1;
        }
        if suite_failure_count > 0 {
            rt::printf(
                c"\n%2d FAILED TEST %s\n".p(),
                rt::va!(suite_failure_count, if suite_failure_count == 1 { c"SUITE".p() } else { c"SUITES".p() }),
            );
        }
    }

    /// Internal helper for printing the list of skipped tests.
    pub unsafe fn print_skipped_tests(unit_test: Ptr<UnitTest>) {
        let skipped_test_count = unit_test.skipped_test_count();
        if skipped_test_count == 0 {
            return;
        }
        let mut i: i32 = 0;
        while i < unit_test.total_test_suite_count() {
            'next: {
                let test_suite = unit_test.get_test_suite(i);
                if !test_suite.should_run() || test_suite.skipped_test_count() == 0 {
                    break 'next;
                }
                let mut j: i32 = 0;
                while j < test_suite.total_test_count() {
                    'next2: {
                        let test_info = test_suite.get_test_info(j);
                        if !test_info.should_run() || !test_info.result().skipped() {
                            break 'next2;
                        }
                        colored_printf(GTestColor::Green, c"[  SKIPPED ] ".p(), rt::va!());
                        rt::printf(c"%s.%s".p(), rt::va!(test_suite.name(), test_info.name()));
                        rt::printf(c"\n".p(), rt::va!());
                    }
                    j += 1;
                }
            }
            i += 1;
        }
    }

    pub unsafe fn on_test_iteration_end(&self, unit_test: Ptr<UnitTest>, p2: i32) {
        colored_printf(GTestColor::Green, c"[==========] ".p(), rt::va!());
        {
            rt::object!(string, t = format_test_count(unit_test.test_to_run_count()));
            let a = t.c_str();
            rt::object!(string, t_2 = format_test_suite_count(unit_test.test_suite_to_run_count()));
            rt::printf(c"%s from %s ran.".p(), rt::va!(a, t_2.c_str()));
        }
        if *FLAGS_GTEST_PRINT_TIME.p() {
            let mut t = unit_test.elapsed_time();
            rt::object!(string, t_2 = streamable_to_string::<isize, isize>(t.p()));
            rt::printf(c" (%s ms total)".p(), rt::va!(t_2.c_str()));
        }
        rt::printf(c"\n".p(), rt::va!());
        colored_printf(GTestColor::Green, c"[  PASSED  ] ".p(), rt::va!());
        {
            rt::object!(string, t = format_test_count(unit_test.successful_test_count()));
            rt::printf(c"%s.\n".p(), rt::va!(t.c_str()));
        }
        let skipped_test_count = unit_test.skipped_test_count();
        if skipped_test_count > 0 {
            colored_printf(GTestColor::Green, c"[  SKIPPED ] ".p(), rt::va!());
            {
                rt::object!(string, t = format_test_count(skipped_test_count));
                rt::printf(c"%s, listed below:\n".p(), rt::va!(t.c_str()));
            }
            Self::print_skipped_tests(unit_test);
        }
        if !unit_test.passed() {
            Self::print_failed_tests(unit_test);
            Self::print_failed_test_suites(unit_test);
        }
        let num_disabled = unit_test.reportable_disabled_test_count();
        if num_disabled != 0 && !*FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() {
            if unit_test.passed() {
                rt::printf(c"\n".p(), rt::va!()); // Add a spacer if no FAILURE banner is displayed.
            }
            colored_printf(
                GTestColor::Yellow,
                c"  YOU HAVE %d DISABLED %s\n\n".p(),
                rt::va!(num_disabled, if num_disabled == 1 { c"TEST".p() } else { c"TESTS".p() }),
            );
        }
        // Ensure that Google Test output is printed before, e.g., heapchecker output.
        fflush((*stdout.p()).raw());
    }
}

// End PrettyUnitTestResultPrinter

/// This class implements the TestEventListener interface.
///
/// Class BriefUnitTestResultPrinter is copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BriefUnitTestResultPrinter {
    pub base: TestEventListener,
}

rt::derives!(BriefUnitTestResultPrinter, base: TestEventListener);

impl BriefUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(&self) { TestEventListener::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.vptr = Ptr::new(rt::table!(BRIEF_UNIT_TEST_RESULT_PRINTER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn print_test_name(test_suite: Ptr<i8>, test: Ptr<i8>) {
        rt::printf(c"%s.%s".p(), rt::va!(test_suite, test));
    }

    /// The following methods override what's in the TestEventListener class.
    #[inline]
    pub unsafe fn on_test_program_start(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_test_iteration_start(&self, p1: Ptr<UnitTest>, p2: i32) {}

    #[inline]
    pub unsafe fn on_environments_set_up_start(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_environments_set_up_end(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_test_case_start(&self, p1: Ptr<TestSuite>) {}

    #[inline]
    pub unsafe fn on_test_start(&self, p1: Ptr<TestInfo>) {}

    #[inline]
    pub unsafe fn on_test_disabled(&self, p1: Ptr<TestInfo>) {}

    #[inline]
    pub unsafe fn on_test_case_end(&self, p1: Ptr<TestSuite>) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_start(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_end(&self, p1: Ptr<UnitTest>) {}

    #[inline]
    pub unsafe fn on_test_program_end(&self, p1: Ptr<UnitTest>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BriefUnitTestResultPrinterVtable {
    pub destroy: unsafe fn(*mut BriefUnitTestResultPrinter),
    pub delete: unsafe fn(*mut BriefUnitTestResultPrinter),
    pub on_test_program_start: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub on_test_start: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
}

pub static BRIEF_UNIT_TEST_RESULT_PRINTER_VTABLE: rt::Const<(rt::VTable<BriefUnitTestResultPrinterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BriefUnitTestResultPrinterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| unsafe { (*p0).on_test_program_start(Ptr::new(p1)) },
            on_test_iteration_start: |p0, p1, p2| unsafe { (*p0).on_test_iteration_start(Ptr::new(p1), p2) },
            on_environments_set_up_start: |p0, p1| unsafe { (*p0).on_environments_set_up_start(Ptr::new(p1)) },
            on_environments_set_up_end: |p0, p1| unsafe { (*p0).on_environments_set_up_end(Ptr::new(p1)) },
            on_test_suite_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TestEventListener).on_test_suite_start(Ptr::new(p1))
            },
            on_test_case_start: |p0, p1| unsafe { (*p0).on_test_case_start(Ptr::new(p1)) },
            on_test_start: |p0, p1| unsafe { (*p0).on_test_start(Ptr::new(p1)) },
            on_test_disabled: |p0, p1| unsafe { (*p0).on_test_disabled(Ptr::new(p1)) },
            on_test_part_result: |p0, p1| unsafe { (*p0).on_test_part_result(Ptr::new(p1)) },
            on_test_end: |p0, p1| unsafe { (*p0).on_test_end(Ptr::new(p1)) },
            on_test_suite_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TestEventListener).on_test_suite_end(Ptr::new(p1))
            },
            on_test_case_end: |p0, p1| unsafe { (*p0).on_test_case_end(Ptr::new(p1)) },
            on_environments_tear_down_start: |p0, p1| unsafe { (*p0).on_environments_tear_down_start(Ptr::new(p1)) },
            on_environments_tear_down_end: |p0, p1| unsafe { (*p0).on_environments_tear_down_end(Ptr::new(p1)) },
            on_test_iteration_end: |p0, p1, p2| unsafe { (*p0).on_test_iteration_end(Ptr::new(p1), p2) },
            on_test_program_end: |p0, p1| unsafe { (*p0).on_test_program_end(Ptr::new(p1)) },
        },
    },));

impl BriefUnitTestResultPrinter {
    /// Called after an assertion failure.
    pub unsafe fn on_test_part_result(&self, result: Ptr<TestPartResult>) {
        match result.type_() {
            // If the test part succeeded, we don't need to do anything.
            TestPartResultType::Success => {}
            _ => {
                // Print failure message from the assertion
                // (e.g. expected this and got that).
                print_test_part_result(result);
                fflush((*stdout.p()).raw());
            }
        }
    }

    pub unsafe fn on_test_end(&self, test_info: Ptr<TestInfo>) {
        if test_info.result().failed() {
            colored_printf(GTestColor::Red, c"[  FAILED  ] ".p(), rt::va!());
            Self::print_test_name(test_info.test_suite_name(), test_info.name());
            print_full_test_comment_if_present(test_info);
            if *FLAGS_GTEST_PRINT_TIME.p() {
                let mut t = test_info.result().elapsed_time();
                rt::object!(string, t_2 = streamable_to_string::<isize, isize>(t.p()));
                rt::printf(c" (%s ms)\n".p(), rt::va!(t_2.c_str()));
            } else {
                rt::printf(c"\n".p(), rt::va!());
            }
            fflush((*stdout.p()).raw());
        }
    }

    pub unsafe fn on_test_iteration_end(&self, unit_test: Ptr<UnitTest>, p2: i32) {
        colored_printf(GTestColor::Green, c"[==========] ".p(), rt::va!());
        {
            rt::object!(string, t = format_test_count(unit_test.test_to_run_count()));
            let a = t.c_str();
            rt::object!(string, t_2 = format_test_suite_count(unit_test.test_suite_to_run_count()));
            rt::printf(c"%s from %s ran.".p(), rt::va!(a, t_2.c_str()));
        }
        if *FLAGS_GTEST_PRINT_TIME.p() {
            let mut t = unit_test.elapsed_time();
            rt::object!(string, t_2 = streamable_to_string::<isize, isize>(t.p()));
            rt::printf(c" (%s ms total)".p(), rt::va!(t_2.c_str()));
        }
        rt::printf(c"\n".p(), rt::va!());
        colored_printf(GTestColor::Green, c"[  PASSED  ] ".p(), rt::va!());
        {
            rt::object!(string, t = format_test_count(unit_test.successful_test_count()));
            rt::printf(c"%s.\n".p(), rt::va!(t.c_str()));
        }
        let skipped_test_count = unit_test.skipped_test_count();
        if skipped_test_count > 0 {
            colored_printf(GTestColor::Green, c"[  SKIPPED ] ".p(), rt::va!());
            rt::object!(string, t = format_test_count(skipped_test_count));
            rt::printf(c"%s.\n".p(), rt::va!(t.c_str()));
        }
        let num_disabled = unit_test.reportable_disabled_test_count();
        if num_disabled != 0 && !*FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() {
            if unit_test.passed() {
                rt::printf(c"\n".p(), rt::va!()); // Add a spacer if no FAILURE banner is displayed.
            }
            colored_printf(
                GTestColor::Yellow,
                c"  YOU HAVE %d DISABLED %s\n\n".p(),
                rt::va!(num_disabled, if num_disabled == 1 { c"TEST".p() } else { c"TESTS".p() }),
            );
        }
        // Ensure that Google Test output is printed before, e.g., heapchecker output.
        fflush((*stdout.p()).raw());
    }
}

// End BriefUnitTestResultPrinter

/// class TestEventRepeater
///
/// This class forwards events to other event listeners.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventRepeater {
    pub base: TestEventListener,
    /// Controls whether events will be forwarded to listeners. Set to false
    /// in death test child processes.
    pub forwarding_enabled: bool,
    /// The list of listeners that receive events.
    pub listeners: vector<Ptr<TestEventListener>, allocator<Ptr<TestEventListener>>>,
}

rt::derives!(TestEventRepeater, base: TestEventListener);

impl TestEventRepeater {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new(), forwarding_enabled: true, listeners: vector::new() };
        this.vptr = Ptr::new(rt::table!(TEST_EVENT_REPEATER_VTABLE));
        this
    }

    /// Controls whether events will be forwarded to listeners. Set to false
    /// in death test child processes.
    #[inline]
    pub unsafe fn forwarding_enabled(&self) -> bool { self.forwarding_enabled }

    #[inline]
    pub unsafe fn set_forwarding_enabled(&self, enable: bool) { self.m().forwarding_enabled = enable; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventRepeaterVtable {
    pub destroy: unsafe fn(*mut TestEventRepeater),
    pub delete: unsafe fn(*mut TestEventRepeater),
    pub on_test_program_start: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut TestEventRepeater, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub on_test_start: unsafe fn(*mut TestEventRepeater, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut TestEventRepeater, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut TestEventRepeater, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut TestEventRepeater, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut TestEventRepeater, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut TestEventRepeater, *const UnitTest),
}

pub static TEST_EVENT_REPEATER_VTABLE: rt::Const<(rt::VTable<TestEventRepeaterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestEventRepeaterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| unsafe { (*p0).on_test_program_start(Ptr::new(p1)) },
            on_test_iteration_start: |p0, p1, p2| unsafe { (*p0).on_test_iteration_start(Ptr::new(p1), p2) },
            on_environments_set_up_start: |p0, p1| unsafe { (*p0).on_environments_set_up_start(Ptr::new(p1)) },
            on_environments_set_up_end: |p0, p1| unsafe { (*p0).on_environments_set_up_end(Ptr::new(p1)) },
            on_test_suite_start: |p0, p1| unsafe { (*p0).on_test_suite_start(Ptr::new(p1)) },
            on_test_case_start: |p0, p1| unsafe { (*p0).on_test_case_start(Ptr::new(p1)) },
            on_test_start: |p0, p1| unsafe { (*p0).on_test_start(Ptr::new(p1)) },
            on_test_disabled: |p0, p1| unsafe { (*p0).on_test_disabled(Ptr::new(p1)) },
            on_test_part_result: |p0, p1| unsafe { (*p0).on_test_part_result(Ptr::new(p1)) },
            on_test_end: |p0, p1| unsafe { (*p0).on_test_end(Ptr::new(p1)) },
            on_test_suite_end: |p0, p1| unsafe { (*p0).on_test_suite_end(Ptr::new(p1)) },
            on_test_case_end: |p0, p1| unsafe { (*p0).on_test_case_end(Ptr::new(p1)) },
            on_environments_tear_down_start: |p0, p1| unsafe { (*p0).on_environments_tear_down_start(Ptr::new(p1)) },
            on_environments_tear_down_end: |p0, p1| unsafe { (*p0).on_environments_tear_down_end(Ptr::new(p1)) },
            on_test_iteration_end: |p0, p1, p2| unsafe { (*p0).on_test_iteration_end(Ptr::new(p1), p2) },
            on_test_program_end: |p0, p1| unsafe { (*p0).on_test_program_end(Ptr::new(p1)) },
        },
    },));

impl TestEventRepeater {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestEventRepeaterVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_EVENT_REPEATER_VTABLE));
        for_each(self.listeners.p(), Some(delete_plain_test_event_listener));
        self.listeners.destroy();
        TestEventListener::destroy(self);
    }

    pub unsafe fn append(&self, listener: Ptr<TestEventListener>) { self.listeners.push_back_copy(listener); }

    pub unsafe fn release(&self, listener: Ptr<TestEventListener>) -> Ptr<TestEventListener> {
        let mut i: usize = 0;
        while i < self.listeners.size() {
            if *self.listeners.index_mut(i) == listener {
                self.listeners.erase_ptr(__wrap_iter::from_ptr(self.listeners.begin_mut().add(i as i32 as isize)));
                return listener;
            }
            i += 1;
        }
        Ptr::null()
    }

    pub unsafe fn on_test_program_start(&self, parameter: Ptr<UnitTest>) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).on_test_program_start(parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_environments_set_up_start(&self, parameter: Ptr<UnitTest>) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).on_environments_set_up_start(parameter);
                i += 1;
            }
        }
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn on_test_case_start(&self, parameter: Ptr<TestSuite>) {
        //  Legacy API is deprecated but still available

        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).dyn_on_test_case_start(parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_suite_start(&self, parameter: Ptr<TestSuite>) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).dyn_on_test_suite_start(parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_start(&self, parameter: Ptr<TestInfo>) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).on_test_start(parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_disabled(&self, parameter: Ptr<TestInfo>) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).dyn_on_test_disabled(parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_part_result(&self, parameter: Ptr<TestPartResult>) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).on_test_part_result(parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_environments_tear_down_start(&self, parameter: Ptr<UnitTest>) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).on_environments_tear_down_start(parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_environments_set_up_end(&self, parameter: Ptr<UnitTest>) {
        if self.forwarding_enabled {
            let mut i = self.listeners.size();
            while i != 0 {
                (*self.listeners.index_mut(i - 1)).on_environments_set_up_end(parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_environments_tear_down_end(&self, parameter: Ptr<UnitTest>) {
        if self.forwarding_enabled {
            let mut i = self.listeners.size();
            while i != 0 {
                (*self.listeners.index_mut(i - 1)).on_environments_tear_down_end(parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_end(&self, parameter: Ptr<TestInfo>) {
        if self.forwarding_enabled {
            let mut i = self.listeners.size();
            while i != 0 {
                (*self.listeners.index_mut(i - 1)).on_test_end(parameter);
                i -= 1;
            }
        }
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn on_test_case_end(&self, parameter: Ptr<TestSuite>) {
        //  Legacy API is deprecated but still available

        if self.forwarding_enabled {
            let mut i = self.listeners.size();
            while i != 0 {
                (*self.listeners.index_mut(i - 1)).dyn_on_test_case_end(parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_suite_end(&self, parameter: Ptr<TestSuite>) {
        if self.forwarding_enabled {
            let mut i = self.listeners.size();
            while i != 0 {
                (*self.listeners.index_mut(i - 1)).dyn_on_test_suite_end(parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_program_end(&self, parameter: Ptr<UnitTest>) {
        if self.forwarding_enabled {
            let mut i = self.listeners.size();
            while i != 0 {
                (*self.listeners.index_mut(i - 1)).on_test_program_end(parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_iteration_start(&self, unit_test: Ptr<UnitTest>, iteration: i32) {
        if self.forwarding_enabled {
            let mut i: usize = 0;
            while i < self.listeners.size() {
                (*self.listeners.index_mut(i)).on_test_iteration_start(unit_test, iteration);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_iteration_end(&self, unit_test: Ptr<UnitTest>, iteration: i32) {
        if self.forwarding_enabled {
            let mut i = self.listeners.size();
            while i > 0 {
                (*self.listeners.index_mut(i - 1)).on_test_iteration_end(unit_test, iteration);
                i -= 1;
            }
        }
    }
}

// End TestEventRepeater

/// This class generates an XML output file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct XmlUnitTestResultPrinter {
    pub base: EmptyTestEventListener,
    /// The output file.
    pub output_file: string,
}

rt::derives!(XmlUnitTestResultPrinter, base: EmptyTestEventListener);

impl XmlUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(XML_UNIT_TEST_RESULT_PRINTER_VTABLE));
        self.output_file.destroy();
        EmptyTestEventListener::destroy(self);
    }

    /// Is c a whitespace character that is normalized to a space character
    /// when it appears in an XML attribute value?
    #[inline]
    pub unsafe fn is_normalizable_whitespace(c: u8) -> bool { c == 9 || c == b'\n' || c == 13 }

    /// May c appear in a well-formed XML document?
    /// https://www.w3.org/TR/REC-xml/#charsets
    #[inline]
    pub unsafe fn is_valid_xml_character(c: u8) -> bool { Self::is_normalizable_whitespace(c) || c >= 0x20 }

    /// Convenience wrapper around escape_xml when str is an attribute value.
    #[inline]
    pub unsafe fn escape_xml_attribute(ret: Ptr<string>, str_: Ptr<string>) { Self::escape_xml(ret, str_, true); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XmlUnitTestResultPrinterVtable {
    pub destroy: unsafe fn(*mut XmlUnitTestResultPrinter),
    pub delete: unsafe fn(*mut XmlUnitTestResultPrinter),
    pub on_test_program_start: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub on_test_start: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
}

impl rt::Destroy for XmlUnitTestResultPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut XmlUnitTestResultPrinter) { XmlUnitTestResultPrinter::destroy(&*this) }
}

pub static XML_UNIT_TEST_RESULT_PRINTER_VTABLE: rt::Const<(rt::VTable<XmlUnitTestResultPrinterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: XmlUnitTestResultPrinterVtable {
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
            on_test_iteration_end: |p0, p1, p2| unsafe { (*p0).on_test_iteration_end(Ptr::new(p1), p2) },
            on_test_program_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_program_end(Ptr::new(p1))
            },
        },
    },));

impl XmlUnitTestResultPrinter {
    /// Creates a new XmlUnitTestResultPrinter.
    pub unsafe fn construct(&self, output_file: Ptr<i8>) {
        *self.p().cast::<EmptyTestEventListener>().m() = EmptyTestEventListener::new();
        self.m().vptr = Ptr::new(rt::table!(XML_UNIT_TEST_RESULT_PRINTER_VTABLE));
        self.m().output_file = string::with_value(output_file, rt::zeroed!(allocator<i8>));
        if self.output_file.empty() {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                4082,
            );
            print_str(t.live().get_stream(), c"XML output file may not be null".p());
        }
    }

    /// Called after the unit test ends.
    pub unsafe fn on_test_iteration_end(&self, unit_test: Ptr<UnitTest>, p2: i32) {
        let xmlout = open_file_for_writing(self.output_file.p());
        rt::object!(stream = stringstream::construct());
        Self::print_xml_unit_test(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), unit_test);
        {
            rt::object!(string, t = string_stream_to_string(stream));
            rt::fprintf(xmlout, c"%s".p(), rt::va!(t.c_str()));
        }
        fclose(xmlout.raw());
    }

    pub unsafe fn list_tests_matching_filter(
        &self,
        test_suites: Ptr<vector<Ptr<TestSuite>, allocator<Ptr<TestSuite>>>>,
    ) {
        let xmlout = open_file_for_writing(self.output_file.p());
        rt::object!(stream = stringstream::construct());
        Self::print_xml_tests_list(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), test_suites);
        {
            rt::object!(string, t = string_stream_to_string(stream));
            rt::fprintf(xmlout, c"%s".p(), rt::va!(t.c_str()));
        }
        fclose(xmlout.raw());
    }

    /// Returns an XML-escaped copy of the input string str.  If
    /// is_attribute is true, the text is meant to appear as an attribute
    /// value, and normalizable whitespace is preserved by replacing it
    /// with character references.
    /// Returns an XML-escaped copy of the input string str.  If is_attribute
    /// is true, the text is meant to appear as an attribute value, and
    /// normalizable whitespace is preserved by replacing it with character
    /// references.
    ///
    /// Invalid XML characters in str, if any, are stripped from the output.
    /// It is expected that most, if not all, of the text processed by this
    /// module will consist of ordinary English text.
    /// If this module is ever modified to produce version 1.1 XML output,
    /// most invalid characters can be retained using character references.
    pub unsafe fn escape_xml(ret: Ptr<string>, str_: Ptr<string>, is_attribute: bool) {
        rt::object!(m = Message::construct());
        let mut i: usize = 0;
        while i < str_.size() {
            let ch = *str_.index(i);
            match ch as u8 {
                b'<' => {
                    m.shl_i8_array::<5>(Ptr::new(rt::literal(b"&lt;\0")));
                }
                b'>' => {
                    m.shl_i8_array::<5>(Ptr::new(rt::literal(b"&gt;\0")));
                }
                b'&' => {
                    m.shl_i8_array::<6>(Ptr::new(rt::literal(b"&amp;\0")));
                }
                b'\'' => {
                    if is_attribute {
                        m.shl_i8_array::<7>(Ptr::new(rt::literal(b"&apos;\0")));
                    } else {
                        m.shl_3::<i8, _>(39);
                    }
                }
                b'"' => {
                    if is_attribute {
                        m.shl_i8_array::<7>(Ptr::new(rt::literal(b"&quot;\0")));
                    } else {
                        m.shl_3(b'"' as i8);
                    }
                }
                _ => {
                    if Self::is_valid_xml_character(ch as u8) {
                        if is_attribute && Self::is_normalizable_whitespace(ch as u8) {
                            rt::temp!(t, string);
                            m.shl_i8_array::<4>(Ptr::new(rt::literal(b"&#x\0")))
                                .shl_string({
                                    String::format_byte(t.p(), ch as u8);
                                    t.live()
                                })
                                .shl_i8_array::<2>(Ptr::new(rt::literal(b";\0")));
                        } else {
                            m.shl_3(ch);
                        }
                    }
                }
            }
            i += 1;
        }
        m.get_string(ret);
    }

    /// Returns the given string with all characters invalid in XML removed.
    /// Returns the given string with all characters invalid in XML removed.
    /// Currently invalid characters are dropped from the string. An
    /// alternative is to replace them with certain characters such as . or ?.
    pub unsafe fn remove_invalid_xml_characters(ret: Ptr<string>, str_: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        ret.reserve(str_.size());
        let it = str_.begin();
        while !eq_wrap_iter(it, str_.end()) {
            if Self::is_valid_xml_character(*it.deref() as u8) {
                ret.push_back(*it.deref());
            }
            it.inc();
        }
        core::mem::forget(_output);
    }
}

// The following routines generate an XML representation of a UnitTest
// object.
//
// This is how Google Test concepts map to the DTD:
//
// <testsuites name="AllTests">        <-- corresponds to a UnitTest object
//   <testsuite name="testcase-name">  <-- corresponds to a TestSuite object
//     <testcase name="test-name">     <-- corresponds to a TestInfo object
//       <failure message="...">...</failure>
//       <failure message="...">...</failure>
//       <failure message="...">...</failure>
//                                     <-- individual assertion failures
//     </testcase>
//   </testsuite>
// </testsuites>

/// Formats the given time in milliseconds as seconds.
pub unsafe fn format_time_in_millis_as_seconds(ret: Ptr<string>, ms: isize) {
    rt::object!(ss = stringstream::construct());
    // For the exact N seconds, makes sure output has a trailing decimal point.
    // Sets precision so that we won't have many trailing zeros (e.g., 300 ms
    // will be just 0.3, 410 ms 0.41, and so on)
    print___iom_t5(
        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_2(Some(fixed_plain)),
        setprecision_2(if ms % 1000 == 0 {
            0
        } else if ms % 100 == 0 {
            1
        } else if ms % 10 == 0 {
            2
        } else {
            3
        }),
    )
    .shl_2(Some(showpoint_plain));
    ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_f64(ms as f64 * 1e-3);
    ss.str(ret);
}

pub unsafe fn portable_localtime(mut seconds: isize, out: Ptr<tm>) -> bool {
    !Ptr::new(localtime_r(seconds.p().raw(), out.raw())).is_null()
}

/// Converts the given epoch time in milliseconds to a date string in the ISO
/// 8601 format, without the timezone information.
pub unsafe fn format_epoch_time_in_millis_as_iso8601(ret: Ptr<string>, ms: isize) {
    let mut time_struct = rt::room!(tm);
    if !portable_localtime(ms / 1000, time_struct.p()) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    // YYYY-MM-DDThh:mm:ss.sss
    let mut t = time_struct.tm_year.wrapping_add(1900);
    rt::object!(string, t_12 = streamable_to_string::<i32, i32>(t.p()));
    rt::object!(string, t_11 = add_string(t_12, c"-".p()));
    rt::object!(string, t_13 = String::format_int_width2(time_struct.tm_mon.wrapping_add(1)));
    rt::object!(string, t_10 = add_string_string(t_11, t_13));
    rt::object!(string, t_9 = add_string(t_10, c"-".p()));
    rt::object!(string, t_14 = String::format_int_width2(time_struct.tm_mday));
    rt::object!(string, t_8 = add_string_string(t_9, t_14));
    rt::object!(string, t_7 = add_string(t_8, c"T".p()));
    rt::object!(string, t_15 = String::format_int_width2(time_struct.tm_hour));
    rt::object!(string, t_6 = add_string_string(t_7, t_15));
    rt::object!(string, t_5 = add_string(t_6, c":".p()));
    rt::object!(string, t_16 = String::format_int_width2(time_struct.tm_min));
    rt::object!(string, t_4 = add_string_string(t_5, t_16));
    rt::object!(string, t_3 = add_string(t_4, c":".p()));
    rt::object!(string, t_17 = String::format_int_width2(time_struct.tm_sec));
    rt::object!(string, t_2 = add_string_string(t_3, t_17));
    rt::object!(string, t_19 = add_string(t_2, c".".p()));
    rt::object!(string, t_18 = String::format_int_width_n((ms % 1000) as i32, 3));
    add_string_string(ret, t_19, t_18);
}

impl XmlUnitTestResultPrinter {
    /// Streams an XML CDATA section, escaping invalid CDATA sequences as needed.
    pub unsafe fn output_xml_c_data_section(stream: Ptr<ostream>, data: Ptr<i8>) {
        let mut segment = data;
        print_str(stream, c"<![CDATA[".p());
        loop {
            let next_segment = strstr_str(segment, c"]]>".p());
            if !next_segment.is_null() {
                stream.write(segment, rt::ptr_diff(next_segment, segment));
                print_str(stream, c"]]>]]&gt;<![CDATA[".p());
                segment = next_segment.add(3);
            } else {
                print_str(stream, segment);
                break;
            }
        }
        print_str(stream, c"]]>".p());
    }

    /// Verifies that the given attribute belongs to the given element and
    /// streams the attribute as XML.
    pub unsafe fn output_xml_attribute(
        stream: Ptr<ostream>,
        element_name: Ptr<string>,
        name: Ptr<string>,
        value: Ptr<string>,
    ) {
        rt::object!(vector<string, allocator<string>>, allowed_names = get_reserved_output_attributes_for_element(element_name));
        if !is_true(!eq_wrap_iter(
            find_ptr_wrap_iter_5(allowed_names.begin(), allowed_names.end(), name),
            allowed_names.end(),
        )) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    4264
                )
            );
            print_str(print_string(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".p()), c"Attribute ".p()), name), c" is not allowed for element <".p()), element_name), c">.".p());
        }
        let a = print_str(print_string(print_str(stream, c" ".p()), name), c"=\"".p());
        rt::object!(string, t = Self::escape_xml_attribute(value));
        print_str(print_string(a, t), c"\"".p());
    }

    /// Streams a test suite XML stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_xml_test_suite_for_test_result(stream: Ptr<ostream>, result: Ptr<TestResult>) {
        // Output the boilerplate for a minimal test suite with one test.
        print_str(stream, c"  <testsuite".p());
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"NonTestSuiteFailure".p(), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"1".p(), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"failures".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"1".p(), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"disabled".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"0".p(), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"skipped".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"0".p(), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"errors".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"0".p(), rt::zeroed!(allocator<i8>))).0),
        );
        {
            rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = format_time_in_millis_as_seconds(result.elapsed_time()));
            Self::output_xml_attribute(stream, t.p(), t_2.p(), t_3);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = format_epoch_time_in_millis_as_iso8601(result.start_timestamp()));
            Self::output_xml_attribute(stream, t.p(), t_2.p(), t_3);
        }
        print_str(stream, c">".p());
        Self::output_xml_test_case_for_test_result(stream, result);
        // Complete the test suite.
        print_str(stream, c"  </testsuite>\n".p());
    }

    /// Streams a test case XML stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_xml_test_case_for_test_result(stream: Ptr<ostream>, result: Ptr<TestResult>) {
        // Output the boilerplate for a minimal test case with a single test.
        print_str(stream, c"    <testcase".p());
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"status".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"run".p(), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"completed".p(), rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_attribute(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"classname".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = format_time_in_millis_as_seconds(result.elapsed_time()));
            Self::output_xml_attribute(stream, t.p(), t_2.p(), t_3);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = format_epoch_time_in_millis_as_iso8601(result.start_timestamp()));
            Self::output_xml_attribute(stream, t.p(), t_2.p(), t_3);
        }
        // Output the actual test result.
        Self::output_xml_test_result(stream, result);
    }

    /// Streams an XML representation of a TestInfo object.
    /// Prints an XML representation of a TestInfo object.
    pub unsafe fn output_xml_test_info(stream: Ptr<ostream>, test_suite_name: Ptr<i8>, test_info: Ptr<TestInfo>) {
        let result = test_info.result();
        rt::scoped!(string, testsuite = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
        if test_info.is_in_another_shard() {
            return;
        }
        print_str(stream, c"    <testcase".p());
        Self::output_xml_attribute(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_info.name(), rt::zeroed!(allocator<i8>))).0),
        );
        if !test_info.value_param().is_null() {
            Self::output_xml_attribute(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"value_param".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(test_info.value_param(), rt::zeroed!(allocator<i8>))).0),
            );
        }
        if !test_info.type_param().is_null() {
            Self::output_xml_attribute(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"type_param".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(test_info.type_param(), rt::zeroed!(allocator<i8>))).0),
            );
        }
        Self::output_xml_attribute(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"file".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_info.file(), rt::zeroed!(allocator<i8>))).0),
        );
        {
            rt::scoped!(string, t = string::with_value(c"line".p(), rt::zeroed!(allocator<i8>)));
            let mut t_2 = test_info.line();
            rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
            Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_3);
        }
        if *FLAGS_GTEST_LIST_TESTS.p() {
            print_str(stream, c" />\n".p());
            return;
        }
        Self::output_xml_attribute(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"status".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    if test_info.should_run() { c"run".p() } else { c"notrun".p() },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        Self::output_xml_attribute(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    if test_info.should_run() {
                        if result.skipped() { c"skipped".p() } else { c"completed".p() }
                    } else {
                        c"suppressed".p()
                    },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        {
            rt::scoped!(string, t = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_time_in_millis_as_seconds(result.elapsed_time()));
            Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_2);
        }
        {
            rt::scoped!(string, t = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_epoch_time_in_millis_as_iso8601(result.start_timestamp()));
            Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_2);
        }
        Self::output_xml_attribute(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"classname".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_suite_name, rt::zeroed!(allocator<i8>))).0),
        );
        Self::output_xml_test_result(stream, result);
    }

    /// Streams an XML representation of a TestResult object.
    pub unsafe fn output_xml_test_result(stream: Ptr<ostream>, result: Ptr<TestResult>) {
        let mut failures: i32 = 0;
        let mut skips: i32 = 0;
        let mut i: i32 = 0;
        while i < result.total_part_count() {
            let part = result.get_test_part_result(i);
            if part.failed() {
                failures = failures.wrapping_add(1);
                if failures == 1 && skips == 0 {
                    print_str(stream, c">\n".p());
                }
                rt::object!(
                    string,
                    location = format_compiler_independent_file_location(part.file_name(), part.line_number())
                );
                let mut summary = rt::room!(string);
                {
                    rt::object!(string, t = add_string_copy(location, c"\n".p()));
                    add_string(summary.p(), t, part.summary());
                }
                let _summary = rt::guard(summary.p());
                {
                    let a = print_str(stream, c"      <failure message=\"".p());
                    rt::object!(string, t = Self::escape_xml_attribute(summary.p()));
                    print_str(print_string(a, t), c"\" type=\"\">".p());
                }
                let mut detail = rt::room!(string);
                {
                    rt::object!(string, t = add_string_copy(location, c"\n".p()));
                    add_string(detail.p(), t, part.message());
                }
                let _detail = rt::guard(detail.p());
                {
                    rt::object!(string, t = Self::remove_invalid_xml_characters(detail.p()));
                    Self::output_xml_c_data_section(stream, t.c_str());
                }
                print_str(stream, c"</failure>\n".p());
            } else if part.skipped() {
                skips = skips.wrapping_add(1);
                if skips == 1 && failures == 0 {
                    print_str(stream, c">\n".p());
                }
                rt::object!(
                    string,
                    location = format_compiler_independent_file_location(part.file_name(), part.line_number())
                );
                let mut summary = rt::room!(string);
                {
                    rt::object!(string, t = add_string_copy(location, c"\n".p()));
                    add_string(summary.p(), t, part.summary());
                }
                let _summary = rt::guard(summary.p());
                {
                    let a = print_str(stream, c"      <skipped message=\"".p());
                    rt::object!(string, t = Self::escape_xml_attribute(summary.p()));
                    print_str(print_string(a, t), c"\">".p());
                }
                let mut detail = rt::room!(string);
                {
                    rt::object!(string, t = add_string_copy(location, c"\n".p()));
                    add_string(detail.p(), t, part.message());
                }
                let _detail = rt::guard(detail.p());
                {
                    rt::object!(string, t = Self::remove_invalid_xml_characters(detail.p()));
                    Self::output_xml_c_data_section(stream, t.c_str());
                }
                print_str(stream, c"</skipped>\n".p());
            }
            i += 1;
        }
        if failures == 0 && skips == 0 && result.test_property_count() == 0 {
            print_str(stream, c" />\n".p());
        } else {
            if failures == 0 && skips == 0 {
                print_str(stream, c">\n".p());
            }
            Self::output_xml_test_properties(
                stream,
                result,
                Ptr::to(&mut rt::scoped(string::with_value(/* indent= */ c"      ".p(), rt::zeroed!(allocator<i8>))).0),
            );
            print_str(stream, c"    </testcase>\n".p());
        }
    }

    /// Prints an XML representation of a TestSuite object
    pub unsafe fn print_xml_test_suite(stream: Ptr<ostream>, test_suite: Ptr<TestSuite>) {
        rt::scoped!(string, testsuite = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
        print_string(print_str(stream, c"  <".p()), testsuite.p());
        Self::output_xml_attribute(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_suite.name(), rt::zeroed!(allocator<i8>))).0),
        );
        {
            rt::scoped!(string, t = string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>)));
            let mut t_2 = test_suite.reportable_test_count();
            rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
            Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_3);
        }
        if !*FLAGS_GTEST_LIST_TESTS.p() {
            {
                rt::scoped!(string, t = string::with_value(c"failures".p(), rt::zeroed!(allocator<i8>)));
                let mut t_2 = test_suite.failed_test_count();
                rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
                Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_3);
            }
            {
                rt::scoped!(string, t = string::with_value(c"disabled".p(), rt::zeroed!(allocator<i8>)));
                let mut t_2 = test_suite.reportable_disabled_test_count();
                rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
                Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_3);
            }
            {
                rt::scoped!(string, t = string::with_value(c"skipped".p(), rt::zeroed!(allocator<i8>)));
                let mut t_2 = test_suite.skipped_test_count();
                rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
                Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_3);
            }
            Self::output_xml_attribute(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"errors".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"0".p(), rt::zeroed!(allocator<i8>))).0),
            );
            {
                rt::scoped!(string, t = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_time_in_millis_as_seconds(test_suite.elapsed_time()));
                Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_2);
            }
            rt::scoped!(string, t = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_epoch_time_in_millis_as_iso8601(test_suite.start_timestamp()));
            Self::output_xml_attribute(stream, testsuite.p(), t.p(), t_2);
        }
        print_str(stream, c">\n".p());
        Self::output_xml_test_properties(
            stream,
            test_suite.ad_hoc_test_result(),
            Ptr::to(&mut rt::scoped(string::with_value(/* indent= */ c"    ".p(), rt::zeroed!(allocator<i8>))).0),
        );
        let mut i: i32 = 0;
        while i < test_suite.total_test_count() {
            if test_suite.get_test_info(i).is_reportable() {
                Self::output_xml_test_info(stream, test_suite.name(), test_suite.get_test_info(i));
            }
            i += 1;
        }
        if test_suite.ad_hoc_test_result().failed() {
            Self::output_xml_test_case_for_test_result(stream, test_suite.ad_hoc_test_result());
        }
        print_str(print_string(print_str(stream, c"  </".p()), testsuite.p()), c">\n".p());
    }

    /// Prints an XML summary of unit_test to output stream out.
    pub unsafe fn print_xml_unit_test(stream: Ptr<ostream>, unit_test: Ptr<UnitTest>) {
        rt::scoped!(string, testsuites = string::with_value(c"testsuites".p(), rt::zeroed!(allocator<i8>)));
        print_str(stream, c"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".p());
        print_string(print_str(stream, c"<".p()), testsuites.p());
        {
            rt::scoped!(string, t = string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>)));
            let mut t_2 = unit_test.reportable_test_count();
            rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
            Self::output_xml_attribute(stream, testsuites.p(), t.p(), t_3);
        }
        {
            rt::scoped!(string, t = string::with_value(c"failures".p(), rt::zeroed!(allocator<i8>)));
            let mut t_2 = unit_test.failed_test_count();
            rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
            Self::output_xml_attribute(stream, testsuites.p(), t.p(), t_3);
        }
        {
            rt::scoped!(string, t = string::with_value(c"disabled".p(), rt::zeroed!(allocator<i8>)));
            let mut t_2 = unit_test.reportable_disabled_test_count();
            rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
            Self::output_xml_attribute(stream, testsuites.p(), t.p(), t_3);
        }
        Self::output_xml_attribute(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"errors".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"0".p(), rt::zeroed!(allocator<i8>))).0),
        );
        {
            rt::scoped!(string, t = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_time_in_millis_as_seconds(unit_test.elapsed_time()));
            Self::output_xml_attribute(stream, testsuites.p(), t.p(), t_2);
        }
        {
            rt::scoped!(string, t = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_epoch_time_in_millis_as_iso8601(unit_test.start_timestamp()));
            Self::output_xml_attribute(stream, testsuites.p(), t.p(), t_2);
        }
        if *FLAGS_GTEST_SHUFFLE.p() {
            rt::scoped!(string, t = string::with_value(c"random_seed".p(), rt::zeroed!(allocator<i8>)));
            let mut t_2 = unit_test.random_seed();
            rt::object!(string, t_3 = streamable_to_string::<i32, i32>(t_2.p()));
            Self::output_xml_attribute(stream, testsuites.p(), t.p(), t_3);
        }
        Self::output_xml_attribute(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"AllTests".p(), rt::zeroed!(allocator<i8>))).0),
        );
        print_str(stream, c">\n".p());
        Self::output_xml_test_properties(
            stream,
            unit_test.ad_hoc_test_result(),
            Ptr::to(&mut rt::scoped(string::with_value(/* indent= */ c"  ".p(), rt::zeroed!(allocator<i8>))).0),
        );
        let mut i: i32 = 0;
        while i < unit_test.total_test_suite_count() {
            if unit_test.get_test_suite(i).reportable_test_count() > 0 {
                Self::print_xml_test_suite(stream, unit_test.get_test_suite(i));
            }
            i += 1;
        }
        // If there was a test failure outside of one of the test suites (like in a
        // test environment) include that in the output.
        if unit_test.ad_hoc_test_result().failed() {
            Self::output_xml_test_suite_for_test_result(stream, unit_test.ad_hoc_test_result());
        }
        print_str(print_string(print_str(stream, c"</".p()), testsuites.p()), c">\n".p());
    }

    /// Prints an XML summary of all unit tests.
    pub unsafe fn print_xml_tests_list(
        stream: Ptr<ostream>,
        test_suites: Ptr<vector<Ptr<TestSuite>, allocator<Ptr<TestSuite>>>>,
    ) {
        rt::scoped!(string, testsuites = string::with_value(c"testsuites".p(), rt::zeroed!(allocator<i8>)));
        print_str(stream, c"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".p());
        print_string(print_str(stream, c"<".p()), testsuites.p());
        let mut total_tests: i32 = 0;
        for test_suite in rt::values(test_suites.begin().__i, test_suites.end().__i) {
            total_tests = total_tests.wrapping_add(test_suite.total_test_count());
        }
        {
            rt::scoped!(string, t = string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = streamable_to_string::<i32, i32>(total_tests.p()));
            Self::output_xml_attribute(stream, testsuites.p(), t.p(), t_2);
        }
        Self::output_xml_attribute(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"AllTests".p(), rt::zeroed!(allocator<i8>))).0),
        );
        print_str(stream, c">\n".p());
        for test_suite in rt::values(test_suites.begin().__i, test_suites.end().__i) {
            Self::print_xml_test_suite(stream, test_suite);
        }
        print_str(print_string(print_str(stream, c"</".p()), testsuites.p()), c">\n".p());
    }

    /// Streams an XML representation of the test properties of a TestResult
    /// object.
    pub unsafe fn output_xml_test_properties(stream: Ptr<ostream>, result: Ptr<TestResult>, indent: Ptr<string>) {
        rt::scoped!(string, properties = string::with_value(c"properties".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, property = string::with_value(c"property".p(), rt::zeroed!(allocator<i8>)));
        if result.test_property_count() <= 0 {
            return;
        }
        print_str(print_string(print_str(print_string(stream, indent), c"<".p()), properties.p()), c">\n".p());
        let mut i: i32 = 0;
        while i < result.test_property_count() {
            let property_2 = result.get_test_property(i);
            print_string(print_str(print_string(stream, indent), c"  <".p()), property.p());
            {
                let a = print_str(stream, c" name=\"".p());
                rt::scoped!(string, t = string::with_value(property_2.key(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = Self::escape_xml_attribute(t.p()));
                print_str(print_string(a, t_2), c"\"".p());
            }
            {
                let a = print_str(stream, c" value=\"".p());
                rt::scoped!(string, t = string::with_value(property_2.value(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = Self::escape_xml_attribute(t.p()));
                print_str(print_string(a, t_2), c"\"".p());
            }
            print_str(stream, c"/>\n".p());
            i += 1;
        }
        print_str(print_string(print_str(print_string(stream, indent), c"</".p()), properties.p()), c">\n".p());
    }
}

// End XmlUnitTestResultPrinter

/// This class generates an JSON output file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonUnitTestResultPrinter {
    pub base: EmptyTestEventListener,
    /// The output file.
    pub output_file: string,
}

rt::derives!(JsonUnitTestResultPrinter, base: EmptyTestEventListener);

impl JsonUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JSON_UNIT_TEST_RESULT_PRINTER_VTABLE));
        self.output_file.destroy();
        EmptyTestEventListener::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonUnitTestResultPrinterVtable {
    pub destroy: unsafe fn(*mut JsonUnitTestResultPrinter),
    pub delete: unsafe fn(*mut JsonUnitTestResultPrinter),
    pub on_test_program_start: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub on_test_start: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
}

impl rt::Destroy for JsonUnitTestResultPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonUnitTestResultPrinter) { JsonUnitTestResultPrinter::destroy(&*this) }
}

pub static JSON_UNIT_TEST_RESULT_PRINTER_VTABLE: rt::Const<(rt::VTable<JsonUnitTestResultPrinterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JsonUnitTestResultPrinterVtable {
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
            on_test_iteration_end: |p0, p1, p2| unsafe { (*p0).on_test_iteration_end(Ptr::new(p1), p2) },
            on_test_program_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_program_end(Ptr::new(p1))
            },
        },
    },));

impl JsonUnitTestResultPrinter {
    /// Creates a new JsonUnitTestResultPrinter.
    pub unsafe fn construct(&self, output_file: Ptr<i8>) {
        *self.p().cast::<EmptyTestEventListener>().m() = EmptyTestEventListener::new();
        self.m().vptr = Ptr::new(rt::table!(JSON_UNIT_TEST_RESULT_PRINTER_VTABLE));
        self.m().output_file = string::with_value(output_file, rt::zeroed!(allocator<i8>));
        if self.output_file.empty() {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                4610,
            );
            print_str(t.live().get_stream(), c"JSON output file may not be null".p());
        }
    }

    pub unsafe fn on_test_iteration_end(&self, unit_test: Ptr<UnitTest>, p2: i32) {
        let jsonout = open_file_for_writing(self.output_file.p());
        rt::object!(stream = stringstream::construct());
        Self::print_json_unit_test(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), unit_test);
        {
            rt::object!(string, t = string_stream_to_string(stream));
            rt::fprintf(jsonout, c"%s".p(), rt::va!(t.c_str()));
        }
        fclose(jsonout.raw());
    }

    /// Returns an JSON-escaped copy of the input string str.
    pub unsafe fn escape_json(ret: Ptr<string>, str_: Ptr<string>) {
        rt::object!(m = Message::construct());
        let mut i: usize = 0;
        while i < str_.size() {
            let ch = *str_.index(i);
            match ch as u8 {
                b'\\' | b'"' | b'/' => {
                    m.shl_3::<i8, _>(92).shl_3(ch);
                }
                8 => {
                    m.shl_i8_array::<3>(Ptr::new(rt::literal(b"\\b\0")));
                }
                b'\t' => {
                    m.shl_i8_array::<3>(Ptr::new(rt::literal(b"\\t\0")));
                }
                b'\n' => {
                    m.shl_i8_array::<3>(Ptr::new(rt::literal(b"\\n\0")));
                }
                12 => {
                    m.shl_i8_array::<3>(Ptr::new(rt::literal(b"\\f\0")));
                }
                b'\r' => {
                    m.shl_i8_array::<3>(Ptr::new(rt::literal(b"\\r\0")));
                }
                _ => {
                    if (ch as u8) < b' ' || ch == 127 {
                        rt::temp!(t_2, string);
                        m.shl_i8_array::<5>(Ptr::new(rt::literal(b"\\u00\0"))).shl_string({
                            String::format_byte(t_2.p(), ch as u8);
                            t_2.live()
                        });
                    } else {
                        m.shl_3(ch);
                    }
                }
            }
            i += 1;
        }
        m.get_string(ret);
    }
}

// The following routines generate an JSON representation of a UnitTest
// object.

/// Formats the given time in milliseconds as seconds.
pub unsafe fn format_time_in_millis_as_duration(ret: Ptr<string>, ms: isize) {
    rt::object!(ss = stringstream::construct());
    print_str(
        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_f64(ms as f64 * 1e-3),
        c"s".p(),
    );
    ss.str(ret);
}

/// Converts the given epoch time in milliseconds to a date string in the
/// RFC3339 format, without the timezone information.
pub unsafe fn format_epoch_time_in_millis_as_rfc3339(ret: Ptr<string>, ms: isize) {
    let mut time_struct = rt::room!(tm);
    if !portable_localtime(ms / 1000, time_struct.p()) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    // YYYY-MM-DDThh:mm:ss
    let mut t = time_struct.tm_year.wrapping_add(1900);
    rt::object!(string, t_11 = streamable_to_string::<i32, i32>(t.p()));
    rt::object!(string, t_10 = add_string(t_11, c"-".p()));
    rt::object!(string, t_12 = String::format_int_width2(time_struct.tm_mon.wrapping_add(1)));
    rt::object!(string, t_9 = add_string_string(t_10, t_12));
    rt::object!(string, t_8 = add_string(t_9, c"-".p()));
    rt::object!(string, t_13 = String::format_int_width2(time_struct.tm_mday));
    rt::object!(string, t_7 = add_string_string(t_8, t_13));
    rt::object!(string, t_6 = add_string(t_7, c"T".p()));
    rt::object!(string, t_14 = String::format_int_width2(time_struct.tm_hour));
    rt::object!(string, t_5 = add_string_string(t_6, t_14));
    rt::object!(string, t_4 = add_string(t_5, c":".p()));
    rt::object!(string, t_15 = String::format_int_width2(time_struct.tm_min));
    rt::object!(string, t_3 = add_string_string(t_4, t_15));
    rt::object!(string, t_2 = add_string(t_3, c":".p()));
    rt::object!(string, t_16 = String::format_int_width2(time_struct.tm_sec));
    rt::object!(string, t_17 = add_string_string(t_2, t_16));
    add_string(ret, t_17, c"Z".p());
}

#[inline]
pub unsafe fn indent(ret: Ptr<string>, width: usize) {
    *ret.m() = string::with_n(width, b' ' as i8, rt::zeroed!(allocator<i8>));
}

impl JsonUnitTestResultPrinter {
    /// Verifies that the given attribute belongs to the given element and
    /// streams the attribute as JSON.
    pub unsafe fn output_json_key(
        stream: Ptr<ostream>,
        element_name: Ptr<string>,
        name: Ptr<string>,
        value: Ptr<string>,
        indent: Ptr<string>,
        comma: bool,
    ) {
        rt::object!(vector<string, allocator<string>>, allowed_names = get_reserved_output_attributes_for_element(element_name));
        if !is_true(!eq_wrap_iter(
            find_ptr_wrap_iter_5(allowed_names.begin(), allowed_names.end(), name),
            allowed_names.end(),
        )) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    4702
                )
            );
            print_str(print_string(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".p()), c"Key \"".p()), name), c"\" is not allowed for value \"".p()), element_name), c"\".".p());
        }
        {
            let a = print_str(print_string(print_str(print_string(stream, indent), c"\"".p()), name), c"\": \"".p());
            rt::object!(string, t = Self::escape_json(value));
            print_str(print_string(a, t), c"\"".p());
        }
        if comma {
            print_str(stream, c",\n".p());
        }
    }

    pub unsafe fn output_json_key_i32(
        stream: Ptr<ostream>,
        element_name: Ptr<string>,
        name: Ptr<string>,
        value: i32,
        indent: Ptr<string>,
        comma: bool,
    ) {
        rt::object!(vector<string, allocator<string>>, allowed_names = get_reserved_output_attributes_for_element(element_name));
        if !is_true(!eq_wrap_iter(
            find_ptr_wrap_iter_5(allowed_names.begin(), allowed_names.end(), name),
            allowed_names.end(),
        )) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    4717
                )
            );
            print_str(print_string(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".p()), c"Key \"".p()), name), c"\" is not allowed for value \"".p()), element_name), c"\".".p());
        }
        {
            let a = print_str(print_string(print_str(print_string(stream, indent), c"\"".p()), name), c"\": ".p());
            rt::object!(string, t = streamable_to_string::<i32, i32>(value.p()));
            print_string(a, t);
        }
        if comma {
            print_str(stream, c",\n".p());
        }
    }

    /// Streams a test suite JSON stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_json_test_suite_for_test_result(stream: Ptr<ostream>, result: Ptr<TestResult>) {
        // Output the boilerplate for a new test suite.
        {
            rt::object!(string, t = indent(4));
            print_str(print_string(stream, t), c"{\n".p());
        }
        {
            rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_3 = string::with_value(c"name".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_4 = string::with_value(c"NonTestSuiteFailure".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = indent(6));
            Self::output_json_key(stream, t.p(), t_3.p(), t_4.p(), t_2, true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = indent(6));
            Self::output_json_key_i32(stream, t.p(), t_2.p(), 1, t_3, true);
        }
        if !*FLAGS_GTEST_LIST_TESTS.p() {
            {
                rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
                rt::scoped!(string, t_2 = string::with_value(c"failures".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_3 = indent(6));
                Self::output_json_key_i32(stream, t.p(), t_2.p(), 1, t_3, true);
            }
            {
                rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
                rt::scoped!(string, t_2 = string::with_value(c"disabled".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_3 = indent(6));
                Self::output_json_key_i32(stream, t.p(), t_2.p(), 0, t_3, true);
            }
            {
                rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
                rt::scoped!(string, t_2 = string::with_value(c"skipped".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_3 = indent(6));
                Self::output_json_key_i32(stream, t.p(), t_2.p(), 0, t_3, true);
            }
            {
                rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
                rt::scoped!(string, t_2 = string::with_value(c"errors".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_3 = indent(6));
                Self::output_json_key_i32(stream, t.p(), t_2.p(), 0, t_3, true);
            }
            {
                rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
                rt::scoped!(string, t_2 = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_3 = format_time_in_millis_as_duration(result.elapsed_time()));
                rt::object!(string, t_4 = indent(6));
                Self::output_json_key(stream, t.p(), t_2.p(), t_3, t_4, true);
            }
            rt::scoped!(string, t = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = format_epoch_time_in_millis_as_rfc3339(result.start_timestamp()));
            rt::object!(string, t_4 = indent(6));
            Self::output_json_key(stream, t.p(), t_2.p(), t_3, t_4, true);
        }
        {
            rt::object!(string, t = indent(6));
            print_str(print_string(stream, t), c"\"testsuite\": [\n".p());
        }
        Self::output_json_test_case_for_test_result(stream, result);
        // Finish the test suite.
        let a = print_str(stream, c"\n".p());
        rt::object!(string, t = indent(6));
        let a_2 = print_str(print_string(a, t), c"]\n".p());
        rt::object!(string, t_2 = indent(4));
        print_str(print_string(a_2, t_2), c"}".p());
    }

    /// Streams a test case JSON stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_json_test_case_for_test_result(stream: Ptr<ostream>, result: Ptr<TestResult>) {
        // Output the boilerplate for a new test case.
        {
            rt::object!(string, t = indent(8));
            print_str(print_string(stream, t), c"{\n".p());
        }
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_3 = string::with_value(c"name".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_4 = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = indent(10));
            Self::output_json_key(stream, t.p(), t_3.p(), t_4.p(), t_2, true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"status".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_3 = string::with_value(c"RUN".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_4 = indent(10));
            Self::output_json_key(stream, t.p(), t_2.p(), t_3.p(), t_4, true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"result".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_3 = string::with_value(c"COMPLETED".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_4 = indent(10));
            Self::output_json_key(stream, t.p(), t_2.p(), t_3.p(), t_4, true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = format_epoch_time_in_millis_as_rfc3339(result.start_timestamp()));
            rt::object!(string, t_4 = indent(10));
            Self::output_json_key(stream, t.p(), t_2.p(), t_3, t_4, true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = format_time_in_millis_as_duration(result.elapsed_time()));
            rt::object!(string, t_4 = indent(10));
            Self::output_json_key(stream, t.p(), t_2.p(), t_3, t_4, true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(c"classname".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_3 = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_4 = indent(10));
            Self::output_json_key(stream, t.p(), t_2.p(), t_3.p(), t_4, false);
        }
        {
            rt::object!(string, t = indent(10));
            rt::object!(string, t_2 = Self::test_properties_as_json(result, t));
            print_string(stream, t_2);
        }
        // Output the actual test result.
        Self::output_json_test_result(stream, result);
    }

    /// Streams a JSON representation of a TestInfo object.
    /// Prints a JSON representation of a TestInfo object.
    pub unsafe fn output_json_test_info(stream: Ptr<ostream>, test_suite_name: Ptr<i8>, test_info: Ptr<TestInfo>) {
        let result = test_info.result();
        rt::scoped!(string, testsuite = string::with_value(c"testcase".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, mut indent = self::indent(10));
        {
            rt::object!(string, t = self::indent(8));
            print_str(print_string(stream, t), c"{\n".p());
        }
        Self::output_json_key(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_info.name(), rt::zeroed!(allocator<i8>))).0),
            indent.p(),
            true,
        );
        if !test_info.value_param().is_null() {
            Self::output_json_key(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"value_param".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(test_info.value_param(), rt::zeroed!(allocator<i8>))).0),
                indent.p(),
                true,
            );
        }
        if !test_info.type_param().is_null() {
            Self::output_json_key(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"type_param".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(test_info.type_param(), rt::zeroed!(allocator<i8>))).0),
                indent.p(),
                true,
            );
        }
        Self::output_json_key(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"file".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_info.file(), rt::zeroed!(allocator<i8>))).0),
            indent.p(),
            true,
        );
        Self::output_json_key_i32(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"line".p(), rt::zeroed!(allocator<i8>))).0),
            test_info.line(),
            indent.p(),
            false,
        );
        if *FLAGS_GTEST_LIST_TESTS.p() {
            {
                let a = print_str(stream, c"\n".p());
                rt::object!(string, t = self::indent(8));
                print_str(print_string(a, t), c"}".p());
            }
            return;
        } else {
            print_str(stream, c",\n".p());
        }
        Self::output_json_key(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"status".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    if test_info.should_run() { c"RUN".p() } else { c"NOTRUN".p() },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            indent.p(),
            true,
        );
        Self::output_json_key(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    if test_info.should_run() {
                        if result.skipped() { c"SKIPPED".p() } else { c"COMPLETED".p() }
                    } else {
                        c"SUPPRESSED".p()
                    },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            indent.p(),
            true,
        );
        {
            rt::scoped!(string, t = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_epoch_time_in_millis_as_rfc3339(result.start_timestamp()));
            Self::output_json_key(stream, testsuite.p(), t.p(), t_2, indent.p(), true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_time_in_millis_as_duration(result.elapsed_time()));
            Self::output_json_key(stream, testsuite.p(), t.p(), t_2, indent.p(), true);
        }
        Self::output_json_key(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"classname".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_suite_name, rt::zeroed!(allocator<i8>))).0),
            indent.p(),
            false,
        );
        {
            rt::object!(string, t = Self::test_properties_as_json(result, indent.p()));
            print_string(stream, t);
        }
        Self::output_json_test_result(stream, result);
    }

    /// Streams a JSON representation of a TestResult object.
    pub unsafe fn output_json_test_result(stream: Ptr<ostream>, result: Ptr<TestResult>) {
        rt::object!(string, mut indent = self::indent(10));
        let mut failures: i32 = 0;
        let mut i: i32 = 0;
        while i < result.total_part_count() {
            let part = result.get_test_part_result(i);
            if part.failed() {
                print_str(stream, c",\n".p());
                failures = failures.wrapping_add(1);
                if failures == 1 {
                    print_str(
                        print_str(print_str(print_string(stream, indent.p()), c"\"".p()), c"failures".p()),
                        c"\": [\n".p(),
                    );
                }
                rt::object!(
                    string,
                    location = format_compiler_independent_file_location(part.file_name(), part.line_number())
                );
                rt::local!(message, string);
                {
                    rt::object!(string, t = add_string_copy(location, c"\n".p()));
                    rt::object!(string, t_2 = add_string(t, part.message()));
                    Self::escape_json(message, t_2);
                }
                let _message = rt::guard(message);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_string(
                                                print_str(print_string(stream, indent.p()), c"  {\n".p()),
                                                indent.p(),
                                            ),
                                            c"    \"failure\": \"".p(),
                                        ),
                                        message,
                                    ),
                                    c"\",\n".p(),
                                ),
                                indent.p(),
                            ),
                            c"    \"type\": \"\"\n".p(),
                        ),
                        indent.p(),
                    ),
                    c"  }".p(),
                );
            }
            i += 1;
        }
        if failures > 0 {
            print_str(print_string(print_str(stream, c"\n".p()), indent.p()), c"]".p());
        }
        let mut skipped: i32 = 0;
        let mut i: i32 = 0;
        while i < result.total_part_count() {
            let part = result.get_test_part_result(i);
            if part.skipped() {
                print_str(stream, c",\n".p());
                skipped = skipped.wrapping_add(1);
                if skipped == 1 {
                    print_str(
                        print_str(print_str(print_string(stream, indent.p()), c"\"".p()), c"skipped".p()),
                        c"\": [\n".p(),
                    );
                }
                rt::object!(
                    string,
                    location = format_compiler_independent_file_location(part.file_name(), part.line_number())
                );
                rt::local!(message, string);
                {
                    rt::object!(string, t = add_string_copy(location, c"\n".p()));
                    rt::object!(string, t_2 = add_string(t, part.message()));
                    Self::escape_json(message, t_2);
                }
                let _message = rt::guard(message);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(print_str(print_string(stream, indent.p()), c"  {\n".p()), indent.p()),
                                    c"    \"message\": \"".p(),
                                ),
                                message,
                            ),
                            c"\"\n".p(),
                        ),
                        indent.p(),
                    ),
                    c"  }".p(),
                );
            }
            i += 1;
        }
        if skipped > 0 {
            print_str(print_string(print_str(stream, c"\n".p()), indent.p()), c"]".p());
        }
        let a = print_str(stream, c"\n".p());
        rt::object!(string, t = self::indent(8));
        print_str(print_string(a, t), c"}".p());
    }

    /// Prints a JSON representation of a TestSuite object
    /// Prints an JSON representation of a TestSuite object
    pub unsafe fn print_json_test_suite(stream: Ptr<ostream>, test_suite: Ptr<TestSuite>) {
        rt::scoped!(string, testsuite = string::with_value(c"testsuite".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, mut indent = self::indent(6));
        {
            rt::object!(string, t = self::indent(4));
            print_str(print_string(stream, t), c"{\n".p());
        }
        Self::output_json_key(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(test_suite.name(), rt::zeroed!(allocator<i8>))).0),
            indent.p(),
            true,
        );
        Self::output_json_key_i32(
            stream,
            testsuite.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>))).0),
            test_suite.reportable_test_count(),
            indent.p(),
            true,
        );
        if !*FLAGS_GTEST_LIST_TESTS.p() {
            Self::output_json_key_i32(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"failures".p(), rt::zeroed!(allocator<i8>))).0),
                test_suite.failed_test_count(),
                indent.p(),
                true,
            );
            Self::output_json_key_i32(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"disabled".p(), rt::zeroed!(allocator<i8>))).0),
                test_suite.reportable_disabled_test_count(),
                indent.p(),
                true,
            );
            Self::output_json_key_i32(
                stream,
                testsuite.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"errors".p(), rt::zeroed!(allocator<i8>))).0),
                0,
                indent.p(),
                true,
            );
            {
                rt::scoped!(string, t = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_epoch_time_in_millis_as_rfc3339(test_suite.start_timestamp()));
                Self::output_json_key(stream, testsuite.p(), t.p(), t_2, indent.p(), true);
            }
            {
                rt::scoped!(string, t = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_time_in_millis_as_duration(test_suite.elapsed_time()));
                Self::output_json_key(stream, testsuite.p(), t.p(), t_2, indent.p(), false);
            }
            rt::object!(string, t = Self::test_properties_as_json(test_suite.ad_hoc_test_result(), indent.p()));
            print_str(print_string(stream, t), c",\n".p());
        }
        print_str(print_string(print_str(print_string(stream, indent.p()), c"\"".p()), testsuite.p()), c"\": [\n".p());
        let mut comma = false;
        let mut i: i32 = 0;
        while i < test_suite.total_test_count() {
            if test_suite.get_test_info(i).is_reportable() {
                if comma {
                    print_str(stream, c",\n".p());
                } else {
                    comma = true;
                }
                Self::output_json_test_info(stream, test_suite.name(), test_suite.get_test_info(i));
            }
            i += 1;
        }
        // If there was a failure in the test suite setup or teardown include that in
        // the output.
        if test_suite.ad_hoc_test_result().failed() {
            if comma {
                print_str(stream, c",\n".p());
            }
            Self::output_json_test_case_for_test_result(stream, test_suite.ad_hoc_test_result());
        }
        let a = print_str(print_string(print_str(stream, c"\n".p()), indent.p()), c"]\n".p());
        rt::object!(string, t = self::indent(4));
        print_str(print_string(a, t), c"}".p());
    }

    /// Prints a JSON summary of unit_test to output stream out.
    pub unsafe fn print_json_unit_test(stream: Ptr<ostream>, unit_test: Ptr<UnitTest>) {
        rt::scoped!(string, testsuites = string::with_value(c"testsuites".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, mut indent = self::indent(2));
        print_str(stream, c"{\n".p());
        Self::output_json_key_i32(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>))).0),
            unit_test.reportable_test_count(),
            indent.p(),
            true,
        );
        Self::output_json_key_i32(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"failures".p(), rt::zeroed!(allocator<i8>))).0),
            unit_test.failed_test_count(),
            indent.p(),
            true,
        );
        Self::output_json_key_i32(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"disabled".p(), rt::zeroed!(allocator<i8>))).0),
            unit_test.reportable_disabled_test_count(),
            indent.p(),
            true,
        );
        Self::output_json_key_i32(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"errors".p(), rt::zeroed!(allocator<i8>))).0),
            0,
            indent.p(),
            true,
        );
        if *FLAGS_GTEST_SHUFFLE.p() {
            Self::output_json_key_i32(
                stream,
                testsuites.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"random_seed".p(), rt::zeroed!(allocator<i8>))).0),
                unit_test.random_seed(),
                indent.p(),
                true,
            );
        }
        {
            rt::scoped!(string, t = string::with_value(c"timestamp".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_epoch_time_in_millis_as_rfc3339(unit_test.start_timestamp()));
            Self::output_json_key(stream, testsuites.p(), t.p(), t_2, indent.p(), true);
        }
        {
            rt::scoped!(string, t = string::with_value(c"time".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_time_in_millis_as_duration(unit_test.elapsed_time()));
            Self::output_json_key(stream, testsuites.p(), t.p(), t_2, indent.p(), false);
        }
        {
            rt::object!(string, t = Self::test_properties_as_json(unit_test.ad_hoc_test_result(), indent.p()));
            print_str(print_string(stream, t), c",\n".p());
        }
        Self::output_json_key(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"AllTests".p(), rt::zeroed!(allocator<i8>))).0),
            indent.p(),
            true,
        );
        print_str(print_string(print_str(print_string(stream, indent.p()), c"\"".p()), testsuites.p()), c"\": [\n".p());
        let mut comma = false;
        let mut i: i32 = 0;
        while i < unit_test.total_test_suite_count() {
            if unit_test.get_test_suite(i).reportable_test_count() > 0 {
                if comma {
                    print_str(stream, c",\n".p());
                } else {
                    comma = true;
                }
                Self::print_json_test_suite(stream, unit_test.get_test_suite(i));
            }
            i += 1;
        }
        // If there was a test failure outside of one of the test suites (like in a
        // test environment) include that in the output.
        if unit_test.ad_hoc_test_result().failed() {
            if comma {
                print_str(stream, c",\n".p());
            }
            Self::output_json_test_suite_for_test_result(stream, unit_test.ad_hoc_test_result());
        }
        print_str(print_str(print_string(print_str(stream, c"\n".p()), indent.p()), c"]\n".p()), c"}\n".p());
    }

    /// Prints an JSON summary of all unit tests.
    pub unsafe fn print_json_test_list(
        stream: Ptr<ostream>,
        test_suites: Ptr<vector<Ptr<TestSuite>, allocator<Ptr<TestSuite>>>>,
    ) {
        rt::scoped!(string, testsuites = string::with_value(c"testsuites".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, mut indent = self::indent(2));
        print_str(stream, c"{\n".p());
        let mut total_tests: i32 = 0;
        for test_suite in rt::values(test_suites.begin().__i, test_suites.end().__i) {
            total_tests = total_tests.wrapping_add(test_suite.total_test_count());
        }
        Self::output_json_key_i32(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"tests".p(), rt::zeroed!(allocator<i8>))).0),
            total_tests,
            indent.p(),
            true,
        );
        Self::output_json_key(
            stream,
            testsuites.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"AllTests".p(), rt::zeroed!(allocator<i8>))).0),
            indent.p(),
            true,
        );
        print_str(print_string(print_str(print_string(stream, indent.p()), c"\"".p()), testsuites.p()), c"\": [\n".p());
        let mut i: usize = 0;
        while i < test_suites.size() {
            if i != 0 {
                print_str(stream, c",\n".p());
            }
            Self::print_json_test_suite(stream, *test_suites.index(i));
            i += 1;
        }
        print_str(print_str(print_string(print_str(stream, c"\n".p()), indent.p()), c"]\n".p()), c"}\n".p());
    }

    /// Produces a string representing the test properties in a result as
    /// a JSON dictionary.
    pub unsafe fn test_properties_as_json(ret: Ptr<string>, result: Ptr<TestResult>, indent: Ptr<string>) {
        rt::object!(attributes = Message::construct());
        let mut i: i32 = 0;
        while i < result.test_property_count() {
            {
                let property = result.get_test_property(i);
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                attributes
                    .shl_i8_array::<3>(Ptr::new(rt::literal(b",\n\0")))
                    .shl_string(indent)
                    .shl_i8_array::<2>(Ptr::new(rt::literal(b"\"\0")))
                    .shl_4(property.key())
                    .shl_i8_array::<4>(Ptr::new(rt::literal(b"\": \0")))
                    .shl_i8_array::<2>(Ptr::new(rt::literal(b"\"\0")))
                    .shl_string({
                        *t.p().m() = string::with_value(property.value(), rt::zeroed!(allocator<i8>));
                        Self::escape_json(t_2.p(), t.live());
                        t_2.live()
                    })
                    .shl_i8_array::<2>(Ptr::new(rt::literal(b"\"\0")));
            }
            i += 1;
        }
        attributes.get_string(ret);
    }
}

impl StreamingListener {
    // End JsonUnitTestResultPrinter

    /// Escapes '=', '&', '%', and '\n' characters in str as "%xx".
    /// Checks if str contains '=', '&', '%' or '\n' characters. If yes,
    /// replaces them by "%xx" where xx is their hexadecimal value. For
    /// example, replaces "=" with "%3D".  This algorithm is O(strlen(str))
    /// in both time and space -- important as the input str may contain an
    /// arbitrarily long test failure message and stack trace.
    pub unsafe fn url_encode(ret: Ptr<string>, mut str_: Ptr<i8>) {
        *ret.m() = string::new();
        let _result = rt::guard(ret);
        ret.reserve(rt::strlen(str_).wrapping_add(1));
        let mut ch = *str_;
        while ch != 0 {
            match ch as u8 {
                b'%' | b'=' | b'&' | b'\n' => {
                    ret.push_back(b'%' as i8);
                    rt::object!(string, t = String::format_byte(ch as u8));
                    ret.append(t);
                }
                _ => {
                    ret.push_back(ch);
                }
            }
            str_ = str_.add(1);
            ch = *str_;
        }
        core::mem::forget(_result);
    }
}

impl SocketWriter {
    /// Creates a client socket and connects to the server.
    pub unsafe fn make_connection(&self) {
        if !is_true(self.sockfd == -1) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    5055
                )
            );
            print_str(
                print_str(t.get_stream(), c"Condition sockfd_ == -1 failed. ".p()),
                c"MakeConnection() can't be called when there is already a connection.".p(),
            );
        }
        let mut hints = rt::room!(addrinfo);
        rt::memset_inline(hints.p().cast::<rt::c_void>(), 0i32, size_of::<addrinfo>());
        hints.ai_family = 0; // To allow both IPv4 and IPv6 addresses.
        hints.ai_socktype = SOCK_STREAM as i32;
        let mut servinfo: Ptr<addrinfo> = Ptr::null();
        // Use the getaddrinfo() to get a linked list of IP addresses for
        // the given host name.
        let error_num =
            getaddrinfo(self.host_name.c_str().raw(), self.port_num.c_str().raw(), hints.p().raw(), servinfo.p().raw());
        if error_num != 0 {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_WARNING,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                5069,
            );
            print_str(
                print_str(t.live().get_stream(), c"stream_result_to: getaddrinfo() failed: ".p()),
                Ptr::new(gai_strerror(error_num)),
            );
        }
        // Loop through all the results and connect to the first we can.
        let mut cur_addr = servinfo;
        while self.sockfd == -1 && !cur_addr.is_null() {
            self.m().sockfd = socket(cur_addr.ai_family, cur_addr.ai_socktype, cur_addr.ai_protocol);
            if self.sockfd != -1 {
                // Connect the client socket to the server socket.
                if connect(self.sockfd, cur_addr.ai_addr.raw(), cur_addr.ai_addrlen) == -1 {
                    close(self.sockfd);
                    self.m().sockfd = -1;
                }
            }
            cur_addr = cur_addr.ai_next;
        }
        freeaddrinfo(servinfo.raw()); // all done with this structure
        if self.sockfd == -1 {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_WARNING,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                5090,
            );
            print_string(
                print_str(
                    print_string(
                        print_str(t.live().get_stream(), c"stream_result_to: failed to connect to ".p()),
                        self.host_name.p(),
                    ),
                    c":".p(),
                ),
                self.port_num.p(),
            );
        }
    }
}

// End of class Streaming Listener

// class OsStackTraceGetter

pub static ELIDED_FRAMES_MARKER: rt::Const<Ptr<i8>> =
    rt::Const::new(Ptr::new(c"... Google Test internal frames ...".as_ptr()));

impl OsStackTraceGetter {
    pub unsafe fn current_stack_trace(&self, ret: Ptr<string>, max_depth: i32, skip_count: i32) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
    }

    pub unsafe fn upon_leaving_g_test(&self) {}
}

/// A helper class that creates the premature-exit file in its
/// constructor and deletes the file in its destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrematureExitFile {
    pub premature_exit_filepath: string,
}

impl ScopedPrematureExitFile {
    #[inline]
    pub unsafe fn construct(&self, premature_exit_filepath: Ptr<i8>) {
        self.m().premature_exit_filepath = string::with_value(
            if !premature_exit_filepath.is_null() { premature_exit_filepath } else { Ptr::new(rt::EMPTY.as_ptr()) },
            rt::zeroed!(allocator<i8>),
        );
        // If a path to the premature-exit file is specified...
        if !self.premature_exit_filepath.empty() {
            // create the file with a single "0" character in it.  I/O
            // errors are ignored as there's nothing better we can do and we
            // don't want to fail the test because of this.
            let pfile = f_open(self.premature_exit_filepath.c_str(), c"w".p());
            if !pfile.is_null() {
                fwrite(c"0".as_ptr() as *const rt::c_void, 1, 1, pfile.raw());
                fclose(pfile.raw());
            } else {
                self.premature_exit_filepath.clear();
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.premature_exit_filepath.empty() {
            let retval = remove(self.premature_exit_filepath.c_str().raw());
            if retval != 0 {
                rt::temp!(t, GTestLog);
                t.p().construct(
                    GTestLogSeverity::GTEST_ERROR,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    5192,
                );
                print_str(
                    print_string(
                        print_str(t.live().get_stream(), c"Failed to remove premature exit filepath \"".p()),
                        self.premature_exit_filepath.p(),
                    ),
                    c"\" with error ".p(),
                )
                .shl_i32(retval);
            }
        }
        self.premature_exit_filepath.destroy();
    }
}

impl rt::Destroy for ScopedPrematureExitFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedPrematureExitFile) { ScopedPrematureExitFile::destroy(&*this) }
}

impl TestEventListeners {
    // class TestEventListeners

    pub unsafe fn construct(&self) {
        self.m().repeater = rt::new_at(
            rt::operator_new(size_of::<TestEventRepeater>()).cast::<TestEventRepeater>(),
            TestEventRepeater::new(),
        );
        self.m().default_result_printer = Ptr::null();
        self.m().default_xml_generator = Ptr::null();
    }

    pub unsafe fn destroy(&self) {
        if !self.repeater.is_null() {
            self.repeater.delete();
        }
    }

    /// Appends an event listener to the end of the list. Google Test assumes
    /// the ownership of the listener (i.e. it will delete the listener when
    /// the test program finishes).
    /// Returns the standard listener responsible for the default console
    /// output.  Can be removed from the listeners list to shut down default
    /// console output.  Note that removing this object from the listener list
    /// with Release transfers its ownership to the user.
    pub unsafe fn append(&self, listener: Ptr<TestEventListener>) { self.repeater.append(listener); }

    /// Removes the given event listener from the list and returns it.  It then
    /// becomes the caller's responsibility to delete the listener. Returns
    /// NULL if the listener is not found in the list.
    pub unsafe fn release(&self, listener: Ptr<TestEventListener>) -> Ptr<TestEventListener> {
        if listener == self.default_result_printer {
            self.m().default_result_printer = Ptr::null();
        } else if listener == self.default_xml_generator {
            self.m().default_xml_generator = Ptr::null();
        }
        self.repeater.release(listener)
    }

    /// Returns repeater that broadcasts the TestEventListener events to all
    /// subscribers.
    pub unsafe fn repeater(&self) -> Ptr<TestEventListener> { self.repeater.cast() }

    /// Sets the default_result_printer attribute to the provided listener.
    /// The listener is also added to the listener list and previous
    /// default_result_printer is removed from it and deleted. The listener can
    /// also be NULL in which case it will not be added to the list. Does
    /// nothing if the previous and the current listener objects are the same.
    pub unsafe fn set_default_result_printer(&self, listener: Ptr<TestEventListener>) {
        if self.default_result_printer != listener {
            // It is an error to pass this method a listener that is already in the
            // list.
            let p = self.release(self.default_result_printer);
            if !p.is_null() {
                p.delete();
            }
            self.m().default_result_printer = listener;
            if !listener.is_null() {
                self.append(listener);
            }
        }
    }

    /// Sets the default_xml_generator attribute to the provided listener.  The
    /// listener is also added to the listener list and previous
    /// default_xml_generator is removed from it and deleted. The listener can
    /// also be NULL in which case it will not be added to the list. Does
    /// nothing if the previous and the current listener objects are the same.
    pub unsafe fn set_default_xml_generator(&self, listener: Ptr<TestEventListener>) {
        if self.default_xml_generator != listener {
            // It is an error to pass this method a listener that is already in the
            // list.
            let p = self.release(self.default_xml_generator);
            if !p.is_null() {
                p.delete();
            }
            self.m().default_xml_generator = listener;
            if !listener.is_null() {
                self.append(listener);
            }
        }
    }

    /// Controls whether events will be forwarded by the repeater to the
    /// listeners in the list.
    pub unsafe fn event_forwarding_enabled(&self) -> bool { self.repeater.forwarding_enabled() }

    /// Controls whether events will be forwarded by the repeater to the
    /// listeners in the list.
    pub unsafe fn suppress_event_forwarding(&self, suppress: bool) { self.repeater.set_forwarding_enabled(!suppress); }
}

impl UnitTest {
    // class UnitTest

    /// Gets the singleton UnitTest object.  The first time this method
    /// is called, a UnitTest object is constructed and returned.
    /// Consecutive calls will return the same object.
    /// Gets the singleton UnitTest object.  The first time this method is
    /// called, a UnitTest object is constructed and returned.  Consecutive
    /// calls will return the same object.
    ///
    /// We don't protect this under mutex as a user is not supposed to
    /// call this before main() starts, from which point on the return
    /// value will never change.
    pub unsafe fn get_instance() -> Ptr<Self> {
        if GET_INSTANCE_INSTANCE_GUARD.begin() {
            GET_INSTANCE_INSTANCE.p().construct();
            rt::at_exit!(GET_INSTANCE_INSTANCE.p());
            GET_INSTANCE_INSTANCE_GUARD.end();
        }
        GET_INSTANCE_INSTANCE.p()
    }
}

pub static GET_INSTANCE_INSTANCE: rt::Global<UnitTest> = rt::Global::zeroed();

pub static GET_INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl UnitTest {
    /// Gets the number of successful test suites.
    pub unsafe fn successful_test_suite_count(&self) -> i32 { self.impl_().successful_test_suite_count() }

    /// Gets the number of failed test suites.
    pub unsafe fn failed_test_suite_count(&self) -> i32 { self.impl_().failed_test_suite_count() }

    /// Gets the number of all test suites.
    pub unsafe fn total_test_suite_count(&self) -> i32 { self.impl_().total_test_suite_count() }

    /// Gets the number of all test suites that contain at least one test
    /// that should run.
    pub unsafe fn test_suite_to_run_count(&self) -> i32 { self.impl_().test_suite_to_run_count() }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn successful_test_case_count(&self) -> i32 { self.impl_().successful_test_suite_count() }

    pub unsafe fn failed_test_case_count(&self) -> i32 { self.impl_().failed_test_suite_count() }

    pub unsafe fn total_test_case_count(&self) -> i32 { self.impl_().total_test_suite_count() }

    pub unsafe fn test_case_to_run_count(&self) -> i32 { self.impl_().test_suite_to_run_count() }

    /// Gets the number of successful tests.
    pub unsafe fn successful_test_count(&self) -> i32 { self.impl_().successful_test_count() }

    /// Gets the number of skipped tests.
    pub unsafe fn skipped_test_count(&self) -> i32 { self.impl_().skipped_test_count() }

    /// Gets the number of failed tests.
    pub unsafe fn failed_test_count(&self) -> i32 { self.impl_().failed_test_count() }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(&self) -> i32 { self.impl_().reportable_disabled_test_count() }

    /// Gets the number of disabled tests.
    pub unsafe fn disabled_test_count(&self) -> i32 { self.impl_().disabled_test_count() }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(&self) -> i32 { self.impl_().reportable_test_count() }

    /// Gets the number of all tests.
    pub unsafe fn total_test_count(&self) -> i32 { self.impl_().total_test_count() }

    /// Gets the number of tests that should run.
    pub unsafe fn test_to_run_count(&self) -> i32 { self.impl_().test_to_run_count() }

    /// Gets the time of the test program start, in ms from the start of the
    /// UNIX epoch.
    pub unsafe fn start_timestamp(&self) -> isize { self.impl_().start_timestamp() }

    /// Gets the elapsed time, in milliseconds.
    pub unsafe fn elapsed_time(&self) -> isize { self.impl_().elapsed_time() }

    /// Returns true if and only if the unit test passed (i.e. all test suites
    /// passed).
    pub unsafe fn passed(&self) -> bool { self.impl_().passed() }

    /// Returns true if and only if the unit test failed (i.e. some test suite
    /// failed or something outside of all tests failed).
    pub unsafe fn failed(&self) -> bool { self.impl_().failed() }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_test_suite(&self, i: i32) -> Ptr<TestSuite> { self.impl_().get_test_suite(i) }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn get_test_case(&self, i: i32) -> Ptr<TestSuite> { self.impl_().get_test_case(i) }

    /// Returns the TestResult containing information on test failures and
    /// properties logged outside of individual test suites.
    pub unsafe fn ad_hoc_test_result(&self) -> Ptr<TestResult> { self.impl_().ad_hoc_test_result() }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_mutable_test_suite(&self, i: i32) -> Ptr<TestSuite> { self.impl_mut().get_mutable_suite_case(i) }

    /// Invokes OsStackTrackGetterInterface::upon_leaving_g_test. upon_leaving_g_test()
    /// should be called immediately before Google Test calls user code. It saves
    /// some information about the current stack that current_stack_trace() will use
    /// to find and hide Google Test stack frames.
    pub unsafe fn upon_leaving_g_test(&self) {
        self.impl_mut().os_stack_trace_getter().cast::<OsStackTraceGetter>().upon_leaving_g_test();
    }

    /// Sets the TestSuite object for the test that's currently running.
    pub unsafe fn set_current_test_suite(&self, a_current_test_suite: Ptr<TestSuite>) {
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        self.impl_.set_current_test_suite(a_current_test_suite);
    }

    /// Sets the TestInfo object for the test that's currently running.
    pub unsafe fn set_current_test_info(&self, a_current_test_info: Ptr<TestInfo>) {
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        self.impl_.set_current_test_info(a_current_test_info);
    }

    /// Returns the list of event listeners that can be used to track events
    /// inside Google Test.
    pub unsafe fn listeners(&self) -> Ptr<TestEventListeners> { self.impl_mut().listeners() }

    /// Registers and returns a global test environment.  When a test
    /// program is run, all global test environments will be set-up in
    /// the order they were registered.  After all tests in the program
    /// have finished, all global test environments will be torn-down in
    /// the *reverse* order they were registered.
    ///
    /// The UnitTest object takes ownership of the given environment.
    ///
    /// This method can only be called from the main thread.
    /// Registers and returns a global test environment.  When a test
    /// program is run, all global test environments will be set-up in the
    /// order they were registered.  After all tests in the program have
    /// finished, all global test environments will be torn-down in the
    /// *reverse* order they were registered.
    ///
    /// The UnitTest object takes ownership of the given environment.
    ///
    /// We don't protect this under mutex, as we only support calling it
    /// from the main thread.
    pub unsafe fn add_environment(&self, env: Ptr<Environment>) -> Ptr<Environment> {
        if env.is_null() {
            return Ptr::null();
        }
        self.impl_.environments().push_back_copy(env);
        env
    }

    /// Adds a TestPartResult to the current TestResult object.  All
    /// Google Test assertion macros (e.g. ASSERT_TRUE, EXPECT_EQ, etc)
    /// eventually call this to report their results.  The user code
    /// should use the assertion macros instead of calling this directly.
    /// Adds a TestPartResult to the current TestResult object.  All Google Test
    /// assertion macros (e.g. ASSERT_TRUE, EXPECT_EQ, etc) eventually call
    /// this to report their results.  The user code should use the
    /// assertion macros instead of calling this directly.
    pub unsafe fn add_test_part_result(
        &self,
        result_type: TestPartResultType,
        file_name: string_view,
        line_number: i32,
        message: Ptr<string>,
        os_stack_trace: Ptr<string>,
    ) {
        rt::object!(msg = Message::construct());
        msg.shl_string(message);
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        if !self.impl_.gtest_trace_stack().empty() {
            msg.shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
                .shl_i8_array::<12>(Ptr::new(rt::literal(b"Google Test\0")))
                .shl_i8_array::<8>(Ptr::new(rt::literal(b" trace:\0")));
            let mut i = self.impl_.gtest_trace_stack().size();
            while i > 0 {
                {
                    let trace = self.impl_.gtest_trace_stack().index_mut(i - 1);
                    rt::temp!(t, string);
                    msg.shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
                        .shl_string({
                            format_file_location(t.p(), trace.file, trace.line);
                            t.live()
                        })
                        .shl_i8_array::<2>(Ptr::new(rt::literal(b" \0")))
                        .shl_string(trace.message.p());
                }
                i -= 1;
            }
        }
        if !os_stack_trace.c_str().is_null() && !os_stack_trace.empty() {
            msg.shl_i8_array::<15>(STACK_TRACE_MARKER.p()).shl_string(os_stack_trace);
        } else {
            msg.shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")));
        }
        rt::scoped!(
            TestPartResult,
            result = {
                rt::object!(string, t = msg.get_string());
                TestPartResult::new(result_type, file_name, line_number, string_view::from_value(t.c_str()))
            }
        );
        self.impl_.get_test_part_result_reporter_for_current_thread().report_test_part_result(result.p());
        if !matches!(result_type, TestPartResultType::Success | TestPartResultType::Skip) {
            // gtest_break_on_failure takes precedence over
            // gtest_throw_on_failure.  This allows a user to set the latter
            // in the code (perhaps in order to use Google Test assertions
            // with another testing framework) and specify the former on the
            // command line for debugging.
            if *FLAGS_GTEST_BREAK_ON_FAILURE.p() {
                // with clang/gcc we can achieve the same effect on x86 by invoking int3
                rt::debug_break();
            } else if *FLAGS_GTEST_THROW_ON_FAILURE.p() {
                // We cannot call abort() as it generates a pop-up in debug mode
                // that cannot be suppressed in VC 7.1 or below.
                exit(1);
            }
        }
    }

    /// Adds a TestProperty to the current TestResult object when invoked from
    /// inside a test, to current TestSuite's ad_hoc_test_result when invoked
    /// from set_up_test_suite or tear_down_test_suite, or to the global property set
    /// when invoked elsewhere.  If the result already contains a property with
    /// the same key, the value will be updated.
    pub unsafe fn record_property(&self, key: string_view, value: string_view) {
        self.impl_.record_property(Ptr::to(&mut rt::scoped(TestProperty::new(key, value)).0));
    }

    /// Runs all tests in this UnitTest object and prints the result.
    /// Returns 0 if successful, or 1 otherwise.
    ///
    /// This method can only be called from the main thread.
    ///
    /// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
    /// Runs all tests in this UnitTest object and prints the result.
    /// Returns 0 if successful, or 1 otherwise.
    ///
    /// We don't protect this under mutex, as we only support calling it
    /// from the main thread.
    pub unsafe fn run(&self) -> i32 {
        let in_death_test_child_process = !FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p().empty();
        // Google Test implements this protocol for catching that a test
        // program exits before returning control to Google Test:
        //
        //   1. Upon start, Google Test creates a file whose absolute path
        //      is specified by the environment variable
        //      TEST_PREMATURE_EXIT_FILE.
        //   2. When Google Test has finished its work, it deletes the file.
        //
        // This allows a test runner to set TEST_PREMATURE_EXIT_FILE before
        // running a Google-Test-based test program and check the existence
        // of the file at the end of the test execution to see if it has
        // exited prematurely.

        // If we are in the child process of a death test, don't
        // create/delete the premature exit file, as doing so is unnecessary
        // and will confuse the parent process.  Otherwise, create/delete
        // the file upon entering/leaving this function.  If the program
        // somehow exits before this function has a chance to return, the
        // premature-exit file will be left undeleted, causing a test runner
        // that understands the premature-exit-file protocol to report the
        // test as having failed.
        rt::object!(
            premature_exit_file = ScopedPrematureExitFile::construct(if in_death_test_child_process {
                Ptr::null()
            } else {
                get_env(c"TEST_PREMATURE_EXIT_FILE".p())
            })
        );
        // Captures the value of GTEST_FLAG(catch_exceptions).  This value will be
        // used for the duration of the program.
        self.impl_mut().set_catch_exceptions(*FLAGS_GTEST_CATCH_EXCEPTIONS.p());
        if handle_exceptions_in_method_if_supported_unit_test_impl(
            self.impl_mut(),
            rt::MemberFn::new(UnitTestImpl::run_all_tests_plain as unsafe fn(*mut UnitTestImpl) -> bool),
            c"auxiliary test code (environments or event listeners)".p(),
        ) {
            0
        } else {
            1
        }
    }

    /// Returns the working directory when the first TEST() or TEST_F()
    /// was executed.  The UnitTest object owns the string.
    /// Returns the working directory when the first TEST() or TEST_F() was
    /// executed.
    pub unsafe fn original_working_dir(&self) -> Ptr<i8> { self.impl_.original_working_dir.c_str() }

    /// Returns the TestSuite object for the test that's currently running,
    /// or NULL if no test is running.
    pub unsafe fn current_test_suite(&self) -> Ptr<TestSuite> {
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        self.impl_.current_test_suite()
    }

    // Legacy API is still available but deprecated

    // Legacy API is still available but deprecated

    pub unsafe fn current_test_case(&self) -> Ptr<TestSuite> {
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        self.impl_.current_test_suite()
    }

    /// Returns the TestInfo object for the test that's currently running,
    /// or NULL if no test is running.
    pub unsafe fn current_test_info(&self) -> Ptr<TestInfo> {
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        self.impl_.current_test_info_mut()
    }

    /// Returns the random seed used at the start of the current test run.
    pub unsafe fn random_seed(&self) -> i32 { self.impl_.random_seed() }

    /// Returns the ParameterizedTestSuiteRegistry object used to keep track of
    /// value-parameterized tests and instantiate and register them.
    ///
    /// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
    /// Returns ParameterizedTestSuiteRegistry object used to keep track of
    /// value-parameterized tests and instantiate and register them.
    pub unsafe fn parameterized_test_registry(&self) -> Ptr<ParameterizedTestSuiteRegistry> {
        self.impl_.parameterized_test_registry()
    }

    /// Creates an empty UnitTest.
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNIT_TEST_VTABLE));
        self.mutex.construct();
        let p = rt::operator_new(size_of::<UnitTestImpl>()).cast::<UnitTestImpl>();
        p.construct(self.p());
        self.m().impl_ = p;
    }

    /// D'tor
    /// Destructor of UnitTest.
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNIT_TEST_VTABLE));
        if !self.impl_.is_null() {
            self.impl_.delete();
        }
        self.mutex.destroy();
    }

    /// Pushes a trace defined by SCOPED_TRACE() on to the per-thread
    /// Google Test trace stack.
    pub unsafe fn push_g_test_trace(&self, trace: Ptr<TraceInfo>) {
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        self.impl_.gtest_trace_stack().push_back_copy_2(trace);
    }

    /// Pops a trace from the per-thread Google Test trace stack.
    pub unsafe fn pop_g_test_trace(&self) {
        rt::object!(lock = GTestMutexLock::construct(self.mutex.base.p()));
        self.impl_.gtest_trace_stack().pop_back_2();
    }
}

impl UnitTestImpl {
    pub unsafe fn construct(&self, parent: Ptr<UnitTest>) {
        self.m().vptr = Ptr::new(rt::table!(UNIT_TEST_IMPL_VTABLE));
        self.m().parent = parent;
        self.m().original_working_dir = FilePath::new();
        self.default_global_test_part_result_reporter.construct(self.p());
        self.default_per_thread_test_part_result_reporter.construct(self.p());
        self.m().global_test_part_result_reporter = self.default_global_test_part_result_reporter.p().cast();
        self.global_test_part_result_reporter_mutex.construct();
        self.m().per_thread_test_part_result_reporter = ThreadLocal::<Ptr<TestPartResultReporterInterface>>::with_value(
            Ptr::to(&mut self.default_per_thread_test_part_result_reporter.p().cast()),
        );
        self.m().environments = vector::<Ptr<Environment>, allocator<Ptr<Environment>>>::new();
        self.m().test_suites = vector::<Ptr<TestSuite>, allocator<Ptr<TestSuite>>>::new();
        self.m().test_suites_by_name = UnorderedMapTestSuite::new();
        self.m().test_suite_indices = vector::<i32, allocator<i32>>::new();
        self.m().parameterized_test_registry = ParameterizedTestSuiteRegistry::new();
        self.type_parameterized_test_registry.construct();
        self.ignored_parameterized_test_suites.construct();
        self.m().parameterized_tests_registered = false;
        self.m().last_death_test_suite = -1;
        self.m().current_test_suite = Ptr::null();
        self.m().current_test_info = Ptr::null();
        self.ad_hoc_test_result.construct();
        self.listeners.construct();
        self.m().os_stack_trace_getter = Ptr::null();
        self.m().post_flag_parse_init_performed = false;
        self.m().random_seed = 0;
        self.m().random = Random::new(0);
        self.m().start_timestamp = 0;
        self.m().elapsed_time = 0;
        self.m().internal_run_death_test_flag =
            unique_ptr::<InternalRunDeathTestFlag, default_delete<InternalRunDeathTestFlag>>::new();
        self.m().death_test_factory = unique_ptr::<DeathTestFactory, default_delete<DeathTestFactory>>::with_ptr(
            rt::new_at(
                rt::operator_new(size_of::<DefaultDeathTestFactory>()).cast::<DefaultDeathTestFactory>(),
                DefaultDeathTestFactory::new(),
            )
            .cast(),
        );
        self.m().gtest_trace_stack = ThreadLocal::<vector<TraceInfo, allocator<TraceInfo>>>::new();
        self.m().catch_exceptions = false;
        self.listeners().set_default_result_printer(
            rt::new_at(
                rt::operator_new(size_of::<PrettyUnitTestResultPrinter>()).cast::<PrettyUnitTestResultPrinter>(),
                PrettyUnitTestResultPrinter::new(),
            )
            .cast(),
        );
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UnitTestImplVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNIT_TEST_IMPL_VTABLE));
        // Deletes every TestSuite.
        for_each(self.test_suites.p(), Some(delete_plain_test_suite));
        // Deletes every Environment.
        for_each(self.environments.p(), Some(delete_plain_environment));
        if !self.os_stack_trace_getter.is_null() {
            self.os_stack_trace_getter.delete();
        }
        self.gtest_trace_stack.destroy();
        self.death_test_factory.destroy::<(), (), (), ()>();
        self.internal_run_death_test_flag.destroy::<(), (), (), ()>();
        self.listeners.destroy();
        self.ad_hoc_test_result.destroy();
        self.ignored_parameterized_test_suites.destroy_3();
        self.type_parameterized_test_registry.destroy();
        self.parameterized_test_registry.destroy();
        self.test_suite_indices.destroy();
        self.test_suites_by_name.destroy();
        self.test_suites.destroy();
        self.environments.destroy();
        self.per_thread_test_part_result_reporter.destroy();
        self.global_test_part_result_reporter_mutex.destroy();
        self.default_per_thread_test_part_result_reporter.destroy();
        self.default_global_test_part_result_reporter.destroy();
        self.original_working_dir.destroy();
    }

    /// Adds a TestProperty to the current TestResult object when invoked in a
    /// context of a test or a test suite, or to the global property set. If the
    /// result already contains a property with the same key, the value will be
    /// updated.
    /// Adds a TestProperty to the current TestResult object when invoked in a
    /// context of a test, to current test suite's ad_hoc_test_result when invoke
    /// from SetUpTestSuite/TearDownTestSuite, or to the global property set
    /// otherwise.  If the result already contains a property with the same key,
    /// the value will be updated.
    pub unsafe fn record_property(&self, test_property: Ptr<TestProperty>) {
        rt::scoped!(string, xml_element = string::new());
        let test_result: Ptr<TestResult> = if !self.current_test_info.is_null() {
            xml_element.assign_str_2(c"testcase".p());
            self.current_test_info.result.p()
        } else if !self.current_test_suite.is_null() {
            xml_element.assign_str_2(c"testsuite".p());
            self.current_test_suite.ad_hoc_test_result.p()
        } else {
            xml_element.assign_str_2(c"testsuites".p());
            self.ad_hoc_test_result.p()
        }; // TestResult appropriate for property recording.
        test_result.record_property(xml_element.p(), test_property);
    }

    /// Disables event forwarding if the control is currently in a death test
    /// subprocess. Must not be called before InitGoogleTest.
    pub unsafe fn suppress_test_events_if_in_subprocess(&self) {
        if !eq_unique_ptr(self.internal_run_death_test_flag, Ptr::null()) {
            self.listeners().suppress_event_forwarding(true);
        }
    }

    /// Initializes the event listener performing XML output as specified by
    /// UnitTestOptions. Must not be called before InitGoogleTest.
    /// Initializes event listeners performing XML output as specified by
    /// UnitTestOptions. Must not be called before InitGoogleTest.
    pub unsafe fn configure_xml_output(&self) {
        rt::object!(string, output_format = UnitTestOptions::get_output_format());
        if eq_str(output_format, c"xml".p()) {
            rt::temp!(t, string);
            self.listeners().set_default_xml_generator(
                ({
                    let p = rt::operator_new(size_of::<XmlUnitTestResultPrinter>()).cast::<XmlUnitTestResultPrinter>();
                    UnitTestOptions::get_absolute_path_to_output_file(t.p());
                    p.construct(t.live().c_str());
                    p
                })
                .base
                .base
                .p(),
            );
        } else if eq_str(output_format, c"json".p()) {
            rt::temp!(t, string);
            self.listeners().set_default_xml_generator(
                ({
                    let p =
                        rt::operator_new(size_of::<JsonUnitTestResultPrinter>()).cast::<JsonUnitTestResultPrinter>();
                    UnitTestOptions::get_absolute_path_to_output_file(t.p());
                    p.construct(t.live().c_str());
                    p
                })
                .base
                .base
                .p(),
            );
        } else if !output_format.empty() {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_WARNING,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                5779,
            );
            print_str(
                print_string(
                    print_str(t.live().get_stream(), c"WARNING: unrecognized output format \"".p()),
                    output_format,
                ),
                c"\" ignored.".p(),
            );
        }
    }

    /// Initializes the event listener for streaming test results to a socket.
    /// Must not be called before InitGoogleTest.
    /// Initializes event listeners for streaming test results in string form.
    /// Must not be called before InitGoogleTest.
    pub unsafe fn configure_streaming_output(&self) {
        let target: Ptr<string> = FLAGS_GTEST_STREAM_RESULT_TO.p();
        if !target.empty() {
            let pos = target.find_2(b':' as i8, 0);
            if pos != usize::MAX {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                self.listeners().append(
                    rt::new_at(
                        rt::operator_new(size_of::<StreamingListener>()).cast::<StreamingListener>(),
                        StreamingListener::new(
                            {
                                target.substr(t.p(), 0, pos);
                                t.live()
                            },
                            {
                                target.substr(t_2.p(), pos.wrapping_add(1), usize::MAX);
                                t_2.live()
                            },
                        ),
                    )
                    .base
                    .base
                    .p(),
                );
            } else {
                rt::temp!(t, GTestLog);
                t.p().construct(
                    GTestLogSeverity::GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
                    5801,
                );
                print_str(
                    print_string(print_str(t.live().get_stream(), c"unrecognized streaming target \"".p()), target),
                    c"\" ignored.".p(),
                );
            }
        }
    }

    /// Performs initialization dependent upon flag values obtained in
    /// ParseGoogleTestFlagsOnly.  Is called from InitGoogleTest after the call to
    /// ParseGoogleTestFlagsOnly.  In case a user neglects to call InitGoogleTest
    /// this function is also called from run_all_tests.  Since this function can be
    /// called more than once, it has to be idempotent.
    pub unsafe fn post_flag_parsing_init(&self) {
        // Ensures that this function does not execute more than once.
        if !self.post_flag_parse_init_performed {
            self.m().post_flag_parse_init_performed = true;
            self.init_death_test_subprocess_control_info();
            self.suppress_test_events_if_in_subprocess();
            // Registers parameterized tests. This makes parameterized tests
            // available to the UnitTest reflection API without running
            // RUN_ALL_TESTS.
            self.register_parameterized_tests();
            // Configures listeners for XML output. This makes it possible for users
            // to shut down the default XML output before invoking RUN_ALL_TESTS.
            self.configure_xml_output();
            if *FLAGS_GTEST_BRIEF.p() {
                self.listeners().set_default_result_printer(
                    rt::new_at(
                        rt::operator_new(size_of::<BriefUnitTestResultPrinter>()).cast::<BriefUnitTestResultPrinter>(),
                        BriefUnitTestResultPrinter::new(),
                    )
                    .cast(),
                );
            }
            // Configures listeners for streaming test results to the specified server.
            self.configure_streaming_output();
        }
    }

    /// Finds and returns a TestSuite with the given name.  If one doesn't
    /// exist, creates one and returns it.
    ///
    /// Arguments:
    ///
    ///   test_suite_name: name of the test suite
    ///   type_param:      the name of the test's type parameter, or NULL if
    ///                    this is not a typed or a type-parameterized test.
    ///   set_up_tc:       pointer to the function that sets up the test suite
    ///   tear_down_tc:    pointer to the function that tears down the test suite
    /// Finds and returns a TestSuite with the given name.  If one doesn't
    /// exist, creates one and returns it.  It's the CALLER'S
    /// RESPONSIBILITY to ensure that this function is only called WHEN THE
    /// TESTS ARE NOT SHUFFLED.
    ///
    /// Arguments:
    ///
    ///   test_suite_name: name of the test suite
    ///   type_param:      the name of the test suite's type parameter, or NULL if
    ///                    this is not a typed or a type-parameterized test suite.
    ///   set_up_tc:       pointer to the function that sets up the test suite
    ///   tear_down_tc:    pointer to the function that tears down the test suite
    pub unsafe fn get_test_suite_string(
        &self,
        test_suite_name: Ptr<string>,
        type_param: Ptr<i8>,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
    ) -> Ptr<TestSuite> {
        // During initialization, all TestInfos for a given suite are added in
        // sequence. To optimize this case, see if the most recently added suite is
        // the one being requested now.
        if !self.test_suites.empty() && eq((*self.test_suites.rbegin_mut().deref()).name.p(), test_suite_name) {
            return *self.test_suites.rbegin_mut().deref();
        }
        // Fall back to searching the collection.
        let item_it = self.test_suites_by_name.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.test_suites_by_name.end_mut()) {
            return item_it.second;
        }
        // Not found. Create a new instance.
        let new_test_suite = rt::operator_new(size_of::<TestSuite>()).cast::<TestSuite>();
        new_test_suite.construct(test_suite_name, type_param, set_up_tc, tear_down_tc);
        self.test_suites_by_name.emplace_string(test_suite_name, new_test_suite.p());
        rt::object!(
            death_test_suite_filter = UnitTestFilter::construct(Ptr::to(
                &mut rt::scoped(string::with_value(DEATH_TEST_SUITE_FILTER.p().cast(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        // Is this a death test suite?
        if death_test_suite_filter.matches_name(test_suite_name) {
            // Yes.  Inserts the test suite after the last death test suite
            // defined so far.  This only works when the test suites haven't
            // been shuffled.  Otherwise we may end up running a death test
            // after a non-death test.
            self.m().last_death_test_suite = self.last_death_test_suite.wrapping_add(1);
            self.test_suites.insert_copy(
                __wrap_iter::from_ptr(self.test_suites.begin_mut().add(self.last_death_test_suite as isize)),
                new_test_suite.p(),
            );
        } else {
            // No.  Appends to the end of the list.
            self.test_suites.push_back_copy(new_test_suite);
        }
        self.test_suite_indices.push_back_move(self.test_suite_indices.size() as i32);
        new_test_suite
    }
}

/// Helpers for setting up / tearing down the given environment.  They
/// are for use in the ForEach() function.
pub unsafe fn set_up_environment(env: Ptr<Environment>) { env.dyn_set_up(); }

pub unsafe fn set_up_environment_plain(p0: *mut Environment) { set_up_environment(Ptr::new(p0)) }

pub unsafe fn tear_down_environment(env: Ptr<Environment>) { env.dyn_tear_down(); }

pub unsafe fn tear_down_environment_plain(p0: *mut Environment) { tear_down_environment(Ptr::new(p0)) }

// If the environment variable TEST_WARNINGS_OUTPUT_FILE was provided, appends
// `str` to the file, creating the file if necessary.

pub unsafe fn append_to_test_warnings_output_file(str_: Ptr<string>) {
    let filename = get_env(TEST_WARNINGS_OUTPUT_FILE.p().cast());
    if filename.is_null() {
        return;
    }
    let file = f_open(filename, c"a".p());
    if file.is_null() {
        return;
    }
    gtest_check_!(
        fwrite(str_.data().raw() as *const rt::c_void, 1, str_.size(), file.raw()) == str_.size(),
        c"../../third_party/googletest/src/googletest/src/gtest.cc",
        5926,
        c"Condition fwrite(str.data(), 1, str.size(), file) == str.size() failed. "
    );
    gtest_check_!(
        f_close(file) == 0,
        c"../../third_party/googletest/src/googletest/src/gtest.cc",
        5927,
        c"Condition posix::FClose(file) == 0 failed. "
    );
}

impl UnitTestImpl {
    /// Runs all tests in this UnitTest object, prints the result, and
    /// returns true if all tests are successful.  If any exception is
    /// thrown during a test, this test is considered to be failed, but
    /// the rest of the tests will still be run.
    /// Runs all tests in this UnitTest object, prints the result, and
    /// returns true if all tests are successful.  If any exception is
    /// thrown during a test, the test is considered to be failed, but the
    /// rest of the tests will still be run.
    ///
    /// When parameterized tests are enabled, it expands and registers
    /// parameterized tests first in register_parameterized_tests().
    /// All other functions called from run_all_tests() may safely assume that
    /// parameterized tests are ready to be counted and run.
    pub unsafe fn run_all_tests(&self) -> bool {
        // True if and only if Google Test is initialized before RUN_ALL_TESTS() is
        // called.
        let gtest_is_initialized_before_run_all_tests = g_test_is_initialized();
        // Do not run any test if the --help flag was specified.
        if *G_HELP_FLAG.p() {
            return true;
        }
        // Repeats the call to the post-flag parsing initialization in case the
        // user didn't call InitGoogleTest.
        self.post_flag_parsing_init();
        // Handle the case where the program has no tests linked.
        // Sometimes this is a programmer mistake, but sometimes it is intended.
        if self.total_test_count() == 0 {
            let fail_if_no_test_linked = *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p();
            colored_printf(
                GTestColor::Red,
                c"%s %s\n".p(),
                rt::va!(
                    NO_TEST_LINKED_MESSAGE.p().cast::<i8>(),
                    if fail_if_no_test_linked {
                        NO_TEST_LINKED_FATAL.p().cast::<i8>()
                    } else {
                        NO_TEST_LINKED_WARNING.p().cast::<i8>()
                    }
                ),
            );
            if fail_if_no_test_linked {
                return false;
            }
            rt::scoped!(string, t = string::with_value(NO_TEST_LINKED_MESSAGE.p().cast(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = add(t.p(), b' ' as i8));
            rt::object!(string, t_2 = add_string(t_3, NO_TEST_LINKED_WARNING.p().cast()));
            rt::object!(string, t_4 = add(t_2, b'\n' as i8));
            append_to_test_warnings_output_file(t_4);
        }
        // Even if sharding is not on, test runners may want to use the
        // GTEST_SHARD_STATUS_FILE to query whether the test supports the sharding
        // protocol.
        write_to_shard_status_file_if_needed();
        // True if and only if we are in a subprocess for running a thread-safe-style
        // death test.
        let in_subprocess_for_death_test = !eq_unique_ptr(self.internal_run_death_test_flag, Ptr::null());
        let should_shard = self::should_shard(in_subprocess_for_death_test);
        // Compares the full test names with the filter to decide which
        // tests to run.
        let has_tests_to_run = self.filter_tests(if should_shard {
            ReactionToSharding::HONOR_SHARDING_PROTOCOL
        } else {
            ReactionToSharding::IGNORE_SHARDING_PROTOCOL
        }) > 0;
        // Lists the tests and exits if the --gtest_list_tests flag was specified.
        if *FLAGS_GTEST_LIST_TESTS.p() {
            // This must be called *after* filter_tests() has been called.
            self.list_tests_matching_filter();
            return true;
        }
        self.m().random_seed = get_random_seed_from_flag(*FLAGS_GTEST_RANDOM_SEED.p());
        // True if and only if at least one test has failed.
        let mut failed = false;
        let repeater = self.listeners().repeater();
        self.m().start_timestamp = get_time_in_millis();
        repeater.on_test_program_start(self.parent);
        // How many times to repeat the tests?  We don't want to repeat them
        // when we are inside the subprocess of a death test.
        let repeat: i32 = if in_subprocess_for_death_test { 1 } else { *FLAGS_GTEST_REPEAT.p() };
        // Repeats forever if the repeat count is negative.
        let gtest_repeat_forever = repeat < 0;
        // Should test environments be set up and torn down for each repeat, or only
        // set up on the first and torn down on the last iteration? If there is no
        // "last" iteration because the tests will repeat forever, always recreate the
        // environments to avoid leaks in case one of the environments is using
        // resources that are external to this process. Without this check there would
        // be no way to clean up those external resources automatically.
        let recreate_environments_when_repeating =
            *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p() || gtest_repeat_forever;
        let mut i: i32 = 0;
        while gtest_repeat_forever || i != repeat {
            // We want to preserve failures generated by ad-hoc test
            // assertions executed before RUN_ALL_TESTS().
            self.clear_non_ad_hoc_test_result();
            let timer = Timer::new();
            // Shuffles test suites and tests if requested.
            if has_tests_to_run && *FLAGS_GTEST_SHUFFLE.p() {
                self.random().reseed(self.random_seed as u32);
                // This should be done before calling on_test_iteration_start(),
                // such that a test event listener can see the actual test order
                // in the event.
                self.shuffle_tests();
            }
            // Tells the unit test event listeners that the tests are about to start.
            repeater.on_test_iteration_start(self.parent, i);
            // Runs each test suite if there is at least one test to run.
            if has_tests_to_run {
                // Sets up all environments beforehand. If test environments aren't
                // recreated for each iteration, only do so on the first iteration.
                if i == 0 || recreate_environments_when_repeating {
                    repeater.on_environments_set_up_start(self.parent);
                    for_each(self.environments.p(), Some(set_up_environment_plain));
                    repeater.on_environments_set_up_end(self.parent);
                }
                // Runs the tests only if there was no fatal failure or skip triggered
                // during global set-up.
                if Test::is_skipped() {
                    // Emit diagnostics when global set-up calls skip, as it will not be
                    // emitted by default.
                    let test_result = get_unit_test_impl().current_test_result();
                    let mut j: i32 = 0;
                    while j < test_result.total_part_count() {
                        let test_part_result = test_result.get_test_part_result(j);
                        if matches!(test_part_result.type_(), TestPartResultType::Skip) {
                            rt::scoped!(
                                string,
                                result = string::with_value(test_part_result.message(), rt::zeroed!(allocator<i8>))
                            );
                            rt::printf(c"%s\n".p(), rt::va!(result.c_str()));
                        }
                        j += 1;
                    }
                    fflush((*stdout.p()).raw());
                } else if !Test::has_fatal_failure() {
                    let mut test_index: i32 = 0;
                    while test_index < self.total_test_suite_count() {
                        self.get_mutable_suite_case(test_index).run();
                        if *FLAGS_GTEST_FAIL_FAST.p() && self.get_mutable_suite_case(test_index).failed() {
                            let mut j = test_index + 1;
                            while j < self.total_test_suite_count() {
                                self.get_mutable_suite_case(j).skip();
                                j += 1;
                            }
                            break;
                        }
                        test_index += 1;
                    }
                } else if Test::has_fatal_failure() {
                    // If there was a fatal failure during the global setup then we know we
                    // aren't going to run any tests. Explicitly mark all of the tests as
                    // skipped to make this obvious in the output.
                    let mut test_index: i32 = 0;
                    while test_index < self.total_test_suite_count() {
                        self.get_mutable_suite_case(test_index).skip();
                        test_index += 1;
                    }
                }
                // Tears down all environments in reverse order afterwards. If test
                // environments aren't recreated for each iteration, only do so on the
                // last iteration.
                if i == repeat.wrapping_sub(1) || recreate_environments_when_repeating {
                    repeater.on_environments_tear_down_start(self.parent);
                    algorithm::for_each::<_, Option<unsafe fn(*mut Environment)>>(
                        self.environments.rbegin_mut(),
                        self.environments.rend_mut(),
                        Some(tear_down_environment_plain),
                    );
                    repeater.on_environments_tear_down_end(self.parent);
                }
            } else if *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p() {
                // If there were no tests to run, bail if we were requested to be
                // strict.
                colored_printf(GTestColor::Red, c"%s\n".p(), rt::va!(NO_TESTS_SELECTED_MESSAGE.p().cast::<i8>()));
                return false;
            }
            self.m().elapsed_time = timer.elapsed();
            // Tells the unit test event listener that the tests have just finished.
            repeater.on_test_iteration_end(self.parent, i);
            // Gets the result and clears it.
            if !self.passed() {
                failed = true;
            }
            // Restores the original test order after the iteration.  This
            // allows the user to quickly repro a failure that happens in the
            // N-th iteration without repeating the first (N - 1) iterations.
            // This is not enclosed in "if (GTEST_FLAG(shuffle)) { ... }", in
            // case the user somehow changes the value of the flag somewhere
            // (it's always safe to unshuffle the tests).
            self.unshuffle_tests();
            if *FLAGS_GTEST_SHUFFLE.p() {
                // Picks a new random seed for each iteration.
                self.m().random_seed = get_next_random_seed(self.random_seed);
            }
            i = i.wrapping_add(1);
        }
        repeater.on_test_program_end(self.parent);
        // Destroy environments in normal code, not in static teardown.
        let delete_environment_on_teardown = true;
        if delete_environment_on_teardown {
            for_each(self.environments.p(), Some(delete_plain_environment));
            self.environments.clear();
        }
        // Try to warn the user if no tests matched the test filter.
        if self.should_warn_if_no_tests_match_filter() {
            let mut filter_warning = rt::room!(string);
            {
                rt::scoped!(string, t = string::with_value(c"filter \"".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = add_string_string_copy(t.p(), FLAGS_GTEST_FILTER.p()));
                add_string(filter_warning.p(), t_2, c"\" did not match any test; no tests were run\n".p());
            }
            let _filter_warning = rt::guard(filter_warning.p());
            colored_printf(GTestColor::Red, c"WARNING: %s".p(), rt::va!(filter_warning.c_str()));
            append_to_test_warnings_output_file(filter_warning.p());
        }
        if !gtest_is_initialized_before_run_all_tests {
            colored_printf(GTestColor::Red, c"\nIMPORTANT NOTICE - DO NOT IGNORE:\nThis test program did NOT call testing::InitGoogleTest() before calling RUN_ALL_TESTS(). This is INVALID. Soon Google Test will start to enforce the valid usage. Please fix it ASAP, or IT WILL START TO FAIL.\n".p(), rt::va!()); // NOLINT
        }
        !failed
    }
}

pub static NO_TEST_LINKED_MESSAGE: rt::Const<[i8; 50]> =
    rt::Const::new(rt::chars(b"This test program does NOT link in any test case."));

pub static NO_TEST_LINKED_FATAL: rt::Const<[i8; 69]> =
    rt::Const::new(rt::chars(b"This is INVALID. Please make sure to link in at least one test case."));

pub static NO_TEST_LINKED_WARNING: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Please make sure this is intended."));

/// If there were no tests to run, bail if we were requested to be
/// strict.
pub static NO_TESTS_SELECTED_MESSAGE: rt::Const<[i8; 345]> = rt::Const::new(rt::chars(b"No tests ran. Check that tests exist and are not disabled or filtered out.\n\nFor sharded runs, this error indicates an empty shard. This can happen if you have more shards than tests, or if --gtest_filter leaves a shard with no tests.\n\nTo permit empty shards (e.g., when debugging with a filter), specify \n--gtest_fail_if_no_test_selected=false."));

/// Reads the GTEST_SHARD_STATUS_FILE environment variable, and creates the file
/// if the variable is present. If a file already exists at this location, this
/// function will write over it. If the variable is present, but the file cannot
/// be created, prints an error and exits.
pub unsafe fn write_to_shard_status_file_if_needed() {
    let test_shard_file = get_env(TEST_SHARD_STATUS_FILE.p().cast());
    if !test_shard_file.is_null() {
        let file = f_open(test_shard_file, c"w".p());
        if file.is_null() {
            colored_printf(
                GTestColor::Red,
                c"Could not write to the test shard status file \"%s\" specified by the %s environment variable.\n".p(),
                rt::va!(test_shard_file, TEST_SHARD_STATUS_FILE.p().cast::<i8>()),
            );
            fflush((*stdout.p()).raw());
            exit(1);
        }
        fclose(file.raw());
    }
}

/// Checks whether sharding is enabled by examining the relevant command line
/// arguments. If the arguments are present, but inconsistent
/// (i.e., shard_index >= total_shards), prints an error and exits.
/// If in_subprocess_for_death_test, sharding is disabled because it must only
/// be applied to the original test process. Otherwise, we could filter out death
/// tests we intended to execute.
pub unsafe fn should_shard(in_subprocess_for_death_test: bool) -> bool {
    if in_subprocess_for_death_test {
        return false;
    }
    let total_shards = *FLAGS_GTEST_TOTAL_SHARDS.p();
    let shard_index = *FLAGS_GTEST_SHARD_INDEX.p();
    if total_shards == -1 && shard_index == -1 {
        return false;
    } else if total_shards == -1 && shard_index != -1 {
        rt::scoped!(
            Message,
            msg = {
                rt::object!(t = Message::construct());
                Message::new_copy(
                    t.shl_i8_array::<28>(Ptr::new(rt::literal(b"Invalid sharding: you have \0")))
                        .shl_i8_array::<18>(TEST_SHARD_INDEX.p())
                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                        .shl(shard_index)
                        .shl_i8_array::<17>(Ptr::new(rt::literal(b", but have left \0")))
                        .shl_i8_array::<19>(TEST_TOTAL_SHARDS.p())
                        .shl_i8_array::<9>(Ptr::new(rt::literal(b" unset.\n\0"))),
                )
            }
        );
        {
            rt::object!(string, t = msg.get_string());
            colored_printf(GTestColor::Red, c"%s".p(), rt::va!(t.c_str()));
        }
        fflush((*stdout.p()).raw());
        exit(1);
    } else if total_shards != -1 && shard_index == -1 {
        rt::scoped!(
            Message,
            msg = {
                rt::object!(t = Message::construct());
                Message::new_copy(
                    t.shl_i8_array::<28>(Ptr::new(rt::literal(b"Invalid sharding: you have \0")))
                        .shl_i8_array::<19>(TEST_TOTAL_SHARDS.p())
                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                        .shl(total_shards)
                        .shl_i8_array::<17>(Ptr::new(rt::literal(b", but have left \0")))
                        .shl_i8_array::<18>(TEST_SHARD_INDEX.p())
                        .shl_i8_array::<9>(Ptr::new(rt::literal(b" unset.\n\0"))),
                )
            }
        );
        {
            rt::object!(string, t = msg.get_string());
            colored_printf(GTestColor::Red, c"%s".p(), rt::va!(t.c_str()));
        }
        fflush((*stdout.p()).raw());
        exit(1);
    } else if shard_index < 0 || shard_index >= total_shards {
        rt::scoped!(
            Message,
            msg = {
                rt::object!(t = Message::construct());
                Message::new_copy(
                    t.shl_i8_array::<35>(Ptr::new(rt::literal(b"Invalid sharding: we require 0 <= \0")))
                        .shl_i8_array::<18>(TEST_SHARD_INDEX.p())
                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" < \0")))
                        .shl_i8_array::<19>(TEST_TOTAL_SHARDS.p())
                        .shl_i8_array::<16>(Ptr::new(rt::literal(b", but you have \0")))
                        .shl_i8_array::<18>(TEST_SHARD_INDEX.p())
                        .shl_i8_array::<2>(Ptr::new(rt::literal(b"=\0")))
                        .shl(shard_index)
                        .shl_i8_array::<3>(Ptr::new(rt::literal(b", \0")))
                        .shl_i8_array::<19>(TEST_TOTAL_SHARDS.p())
                        .shl_i8_array::<2>(Ptr::new(rt::literal(b"=\0")))
                        .shl(total_shards)
                        .shl_i8_array::<3>(Ptr::new(rt::literal(b".\n\0"))),
                )
            }
        );
        {
            rt::object!(string, t = msg.get_string());
            colored_printf(GTestColor::Red, c"%s".p(), rt::va!(t.c_str()));
        }
        fflush((*stdout.p()).raw());
        exit(1);
    }
    total_shards > 1
}

/// Parses the environment variable var as an Int32. If it is unset,
/// returns default_val. If it is not an Int32, prints an error
/// and aborts.
pub unsafe fn int32_from_env_or_die(var: Ptr<i8>, default_val: i32) -> i32 {
    let str_val = get_env(var);
    if str_val.is_null() {
        return default_val;
    }
    let mut result: i32 = 0;
    if {
        rt::object!(t = Message::construct());
        !parse_int32(
            t.shl_i8_array::<35>(Ptr::new(rt::literal(b"The value of environment variable \0"))).shl_4(var),
            str_val,
            result.p(),
        )
    } {
        exit(1);
    }
    result
}

/// Given the total number of shards, the shard index, and the test id,
/// returns true if and only if the test should be run on this shard. The test id
/// is some arbitrary but unique non-negative integer assigned to each test
/// method. Assumes that 0 <= shard_index < total_shards.
pub unsafe fn should_run_test_on_shard(total_shards: i32, shard_index: i32, test_id: i32) -> bool {
    rt::rem(test_id, total_shards) == shard_index
}

impl UnitTestImpl {
    /// Matches the full name of each test against the user-specified
    /// filter to decide whether the test should run, then records the
    /// result in each TestSuite and TestInfo object.
    /// If shard_tests == HONOR_SHARDING_PROTOCOL, further filters tests
    /// based on sharding variables in the environment.
    /// Returns the number of tests that should run.
    /// Compares the name of each test with the user-specified filter to
    /// decide whether the test should be run, then records the result in
    /// each TestSuite and TestInfo object.
    /// If shard_tests == true, further filters tests based on sharding
    /// variables in the environment - see
    /// https://github.com/google/googletest/blob/main/docs/advanced.md
    /// . Returns the number of tests that should run.
    pub unsafe fn filter_tests(&self, shard_tests: ReactionToSharding) -> i32 {
        let total_shards: i32 = if matches!(shard_tests, ReactionToSharding::HONOR_SHARDING_PROTOCOL) {
            *FLAGS_GTEST_TOTAL_SHARDS.p()
        } else {
            -1
        };
        let shard_index: i32 = if matches!(shard_tests, ReactionToSharding::HONOR_SHARDING_PROTOCOL) {
            *FLAGS_GTEST_SHARD_INDEX.p()
        } else {
            -1
        };
        rt::object!(gtest_flag_filter = PositiveAndNegativeUnitTestFilter::construct(FLAGS_GTEST_FILTER.p()));
        rt::object!(
            disable_test_filter = UnitTestFilter::construct(Ptr::to(
                &mut rt::scoped(string::with_value(DISABLE_TEST_FILTER.p().cast(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        // num_runnable_tests are the number of tests that will
        // run across all shards (i.e., match filter and are not disabled).
        // num_selected_tests are the number of tests to be run on
        // this shard.
        let mut num_runnable_tests: i32 = 0;
        let mut num_selected_tests: i32 = 0;
        for test_suite in rt::values(self.test_suites.begin_mut().__i, self.test_suites.end_mut().__i) {
            let test_suite_name = test_suite.name.p();
            test_suite.set_should_run(false);
            let range = test_suite.test_info_list_mut();
            for test_info in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let test_name = test_info.name.p();
                // A test is disabled if test suite name or test name matches
                // DISABLE_TEST_FILTER.
                let is_disabled =
                    disable_test_filter.matches_name(test_suite_name) || disable_test_filter.matches_name(test_name);
                test_info.m().is_disabled = is_disabled;
                let matches_filter = gtest_flag_filter.matches_test(test_suite_name, test_name);
                test_info.m().matches_filter = matches_filter;
                let is_runnable = (*FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() || !is_disabled) && matches_filter;
                let is_in_another_shard = !matches!(shard_tests, ReactionToSharding::IGNORE_SHARDING_PROTOCOL)
                    && !should_run_test_on_shard(total_shards, shard_index, num_runnable_tests);
                test_info.m().is_in_another_shard = is_in_another_shard;
                let is_selected = is_runnable && !is_in_another_shard;
                num_runnable_tests = num_runnable_tests.wrapping_add(is_runnable as i32);
                num_selected_tests = num_selected_tests.wrapping_add(is_selected as i32);
                test_info.m().should_run = is_selected;
                test_suite.set_should_run(test_suite.should_run() || is_selected);
            }
        }
        num_selected_tests
    }

    /// Returns true if a warning should be issued if no tests match the test
    /// filter flag.
    /// Returns true if a warning should be issued if no tests match the test filter
    /// flag. We can't simply count the number of tests that ran because, for
    /// instance, test sharding and death tests might mean no tests are expected to
    /// run in this process, but will run in another process.
    pub unsafe fn should_warn_if_no_tests_match_filter(&self) -> bool {
        if self.total_test_count() == 0 {
            // No tests were linked in to program.
            // This case is handled by a different warning.
            return false;
        }
        rt::object!(gtest_flag_filter = PositiveAndNegativeUnitTestFilter::construct(FLAGS_GTEST_FILTER.p()));
        for test_suite in rt::values(self.test_suites.begin().__i, self.test_suites.end().__i) {
            let test_suite_name = test_suite.name.p();
            let range = test_suite.test_info_list_mut();
            for test_info in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let test_name = test_info.name.p();
                if gtest_flag_filter.matches_test(test_suite_name, test_name) {
                    return false;
                }
            }
        }
        true
    }
}

/// Prints the given C-string on a single line by replacing all '\n'
/// characters with string "\\n".  If the output takes more than
/// max_length characters, only prints the first max_length characters
/// and "...".
pub unsafe fn print_on_one_line(mut str_: Ptr<i8>, max_length: i32) {
    if !str_.is_null() {
        let mut i: i32 = 0;
        while *str_ != 0 {
            if i >= max_length {
                rt::printf(c"...".p(), rt::va!());
                break;
            }
            if *str_ as u8 == b'\n' {
                rt::printf(c"\\n".p(), rt::va!());
                i = i.wrapping_add(2);
            } else {
                rt::printf(c"%c".p(), rt::va!(*str_ as i32));
                i = i.wrapping_add(1);
            }
            str_ = str_.add(1);
        }
    }
}

impl UnitTestImpl {
    /// Prints the names of the tests matching the user-specified filter flag.
    pub unsafe fn list_tests_matching_filter(&self) {
        // Print at most this many characters for each type/value parameter.
        let max_param_length: i32 = 250;
        for test_suite in rt::values(self.test_suites.begin_mut().__i, self.test_suites.end_mut().__i) {
            let mut printed_test_suite_name = false;
            let mut j: usize = 0;
            while j < test_suite.test_info_list_mut().size() {
                let test_info = *test_suite.test_info_list_mut().index_mut(j);
                if test_info.matches_filter {
                    if !printed_test_suite_name {
                        printed_test_suite_name = true;
                        rt::printf(c"%s.".p(), rt::va!(test_suite.name()));
                        if !test_suite.type_param().is_null() {
                            rt::printf(c"  # %s = ".p(), rt::va!(TYPE_PARAM_LABEL.p().cast::<i8>()));
                            // We print the type parameter on a single line to make
                            // the output easy to parse by a program.
                            print_on_one_line(test_suite.type_param(), max_param_length);
                        }
                        rt::printf(c"\n".p(), rt::va!());
                    }
                    rt::printf(c"  %s".p(), rt::va!(test_info.name()));
                    if !test_info.value_param().is_null() {
                        rt::printf(c"  # %s = ".p(), rt::va!(VALUE_PARAM_LABEL.p().cast::<i8>()));
                        // We print the value parameter on a single line to make the
                        // output easy to parse by a program.
                        print_on_one_line(test_info.value_param(), max_param_length);
                    }
                    rt::printf(c"\n".p(), rt::va!());
                }
                j += 1;
            }
        }
        fflush((*stdout.p()).raw());
        rt::object!(string, output_format = UnitTestOptions::get_output_format());
        if eq_str(output_format, c"xml".p()) || eq_str(output_format, c"json".p()) {
            let fileout: Ptr<IOFILE> = {
                rt::object!(string, t = UnitTestOptions::get_absolute_path_to_output_file());
                open_file_for_writing(t)
            };
            rt::object!(stream = stringstream::construct());
            if eq_str(output_format, c"xml".p()) {
                rt::temp!(t, string);
                rt::temp!(t_2, XmlUnitTestResultPrinter);
                {
                    UnitTestOptions::get_absolute_path_to_output_file(t.p());
                    t_2.p().construct(t.live().c_str());
                    t_2.live();
                }
                XmlUnitTestResultPrinter::print_xml_tests_list(
                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    self.test_suites.p(),
                );
            } else if eq_str(output_format, c"json".p()) {
                rt::temp!(t, string);
                rt::temp!(t_2, JsonUnitTestResultPrinter);
                {
                    UnitTestOptions::get_absolute_path_to_output_file(t.p());
                    t_2.p().construct(t.live().c_str());
                    t_2.live();
                }
                JsonUnitTestResultPrinter::print_json_test_list(
                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    self.test_suites.p(),
                );
            }
            {
                rt::object!(string, t = string_stream_to_string(stream));
                rt::fprintf(fileout, c"%s".p(), rt::va!(t.c_str()));
            }
            fclose(fileout.raw());
        }
    }

    /// Sets the OS stack trace getter.
    ///
    /// Does nothing if the input and the current OS stack trace getter
    /// are the same; otherwise, deletes the old getter and makes the
    /// input the current getter.
    /// Sets the OS stack trace getter.
    ///
    /// Does nothing if the input and the current OS stack trace getter are
    /// the same; otherwise, deletes the old getter and makes the input the
    /// current getter.
    pub unsafe fn set_os_stack_trace_getter(&self, getter: Ptr<OsStackTraceGetterInterface>) {
        if self.os_stack_trace_getter != getter {
            if !self.os_stack_trace_getter.is_null() {
                self.os_stack_trace_getter.delete();
            }
            self.m().os_stack_trace_getter = getter;
        }
    }

    /// Returns the current OS stack trace getter if it is not NULL;
    /// otherwise, creates an OsStackTraceGetter, makes it the current
    /// getter, and returns it.
    pub unsafe fn os_stack_trace_getter(&self) -> Ptr<OsStackTraceGetterInterface> {
        if self.os_stack_trace_getter.is_null() {
            self.m().os_stack_trace_getter = rt::new_at(
                rt::operator_new(size_of::<OsStackTraceGetter>()).cast::<OsStackTraceGetter>(),
                OsStackTraceGetter::new(),
            )
            .cast();
        }
        self.os_stack_trace_getter
    }

    /// Returns the TestResult for the test that's currently running, or
    /// the TestResult for the ad hoc test if no test is running.
    /// Returns the most specific TestResult currently running.
    pub unsafe fn current_test_result(&self) -> Ptr<TestResult> {
        if !self.current_test_info.is_null() {
            return self.current_test_info.result.p();
        }
        if !self.current_test_suite.is_null() {
            return self.current_test_suite.ad_hoc_test_result.p();
        }
        self.ad_hoc_test_result.p()
    }

    /// Shuffles all test suites, and the tests within each test suite,
    /// making sure that death tests are still run first.
    pub unsafe fn shuffle_tests(&self) {
        // Shuffles the death test suites.
        shuffle_range(self.random(), 0, self.last_death_test_suite.wrapping_add(1), self.test_suite_indices.p());
        // Shuffles the non-death test suites.
        shuffle_range(
            self.random(),
            self.last_death_test_suite.wrapping_add(1),
            self.test_suites.size() as i32,
            self.test_suite_indices.p(),
        );
        // Shuffles the tests inside each test suite.
        for test_suite in rt::each(self.test_suites.begin_mut().__i, self.test_suites.end_mut().__i) {
            (*test_suite).shuffle_tests(self.random());
        }
    }

    /// Restores the test suites and tests to their order before the first shuffle.
    pub unsafe fn unshuffle_tests(&self) {
        let mut i: usize = 0;
        while i < self.test_suites.size() {
            // Unshuffles the tests in each test suite.
            (*self.test_suites.index_mut(i)).unshuffle_tests();
            // Resets the index of each test suite.
            *self.test_suite_indices.index_mut(i).m() = i as i32;
            i += 1;
        }
    }
}

/// Returns the current OS stack trace as an std::string.
///
/// The maximum number of stack frames to be included is specified by
/// the gtest_stack_trace_depth flag.  The skip_count parameter
/// specifies the number of top frames to be skipped, which doesn't
/// count against the number of frames to be included.
///
/// For example, if Foo() calls bar(), which in turn calls
/// get_current_os_stack_trace_except_top(..., 1), Foo() will be included in
/// the trace but bar() and get_current_os_stack_trace_except_top() won't.
#[inline(never)]
pub unsafe fn get_current_os_stack_trace_except_top(ret: Ptr<string>, skip_count: i32) {
    // We pass skip_count + 1 to skip this wrapper function in addition
    // to what the user really wants to skip.
    get_unit_test_impl().current_os_stack_trace_except_top(ret, skip_count.wrapping_add(1));
}

pub unsafe fn is_true(condition: bool) -> bool { condition }

pub unsafe fn always_true() -> bool { true }

/// If *pstr starts with the given prefix, modifies *pstr to be right
/// past the prefix and returns true; otherwise leaves *pstr unchanged
/// and returns false.  None of pstr, *pstr, and prefix can be NULL.
pub unsafe fn skip_prefix(prefix: Ptr<i8>, pstr: Ptr<Ptr<i8>>) -> bool {
    let prefix_len: usize = rt::strlen(prefix);
    if strncmp((*pstr).raw(), prefix.raw(), prefix_len) == 0 {
        *pstr.m() = (*pstr).add(prefix_len);
        return true;
    }
    false
}

/// Parses a string as a command line flag.  The string should have
/// the format "--flag=value".  When def_optional is true, the "=value"
/// part can be omitted.
///
/// Returns the value of the flag, or NULL if the parsing failed.
pub unsafe fn parse_flag_value(str_: Ptr<i8>, flag_name: Ptr<i8>, def_optional: bool) -> Ptr<i8> {
    // str and flag must not be NULL.
    if str_.is_null() || flag_name.is_null() {
        return Ptr::null();
    }
    // The flag must start with "--" followed by GTEST_FLAG_PREFIX_.
    let mut flag_str = rt::room!(string);
    {
        rt::scoped!(string, t = string::with_value(c"--".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), c"gtest_".p()));
        add_string(flag_str.p(), t_2, flag_name);
    }
    let _flag_str = rt::guard(flag_str.p());
    let flag_len = flag_str.length();
    if strncmp(str_.raw(), flag_str.c_str().raw(), flag_len) != 0 {
        return Ptr::null();
    }
    // Skips the flag name.
    let flag_end = str_.add(flag_len);
    // When def_optional is true, it's OK to not have a "=value" part.
    if def_optional && *flag_end.add(0) == 0 {
        return flag_end;
    }
    // If def_optional is true and there are more characters after the
    // flag name, or if def_optional is false, there must be a '=' after
    // the flag name.
    if *flag_end.add(0) as u8 != b'=' {
        return Ptr::null();
    }
    // Returns the string after "=".
    flag_end.add(1)
}

/// Parses a string for a bool flag, in the form of either
/// "--flag=value" or "--flag".
///
/// In the former case, the value is taken as true as long as it does
/// not start with '0', 'f', or 'F'.
///
/// In the latter case, the value is taken as true.
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn parse_flag(str_: Ptr<i8>, flag_name: Ptr<i8>, value: Ptr<bool>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag_name, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    *value.m() = !(*value_str as u8 == b'0' || *value_str as u8 == b'f' || *value_str as u8 == b'F');
    true
}

/// Parses a string for an int32_t flag, in the form of "--flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn parse_flag_i32(str_: Ptr<i8>, flag_name: Ptr<i8>, value: Ptr<i32>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    rt::object!(t = Message::construct());
    parse_int32(
        t.shl_i8_array::<21>(Ptr::new(rt::literal(b"The value of flag --\0"))).shl_4(flag_name),
        value_str,
        value,
    )
}

/// Parses a string for a string flag, in the form of "--flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn parse_flag_string(str_: Ptr<i8>, flag_name: Ptr<i8>, value: Ptr<string>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    value.assign_str_2(value_str);
    true
}

/// Determines whether a string has a prefix that Google Test uses for its
/// flags, i.e., starts with GTEST_FLAG_PREFIX_ or GTEST_FLAG_PREFIX_DASH_.
/// If Google Test detects that a command line flag has its prefix but is not
/// recognized, it will print its help message. Flags starting with
/// GTEST_INTERNAL_PREFIX_ followed by "internal_" are considered Google Test
/// internal flags and do not trigger the help message.
pub unsafe fn has_google_test_flag_prefix(mut str_: Ptr<i8>) -> bool {
    (skip_prefix(c"--".p(), str_.p()) || skip_prefix(c"-".p(), str_.p()) || skip_prefix(c"/".p(), str_.p()))
        && !skip_prefix(c"gtest_internal_".p(), str_.p())
        && (skip_prefix(c"gtest_".p(), str_.p()) || skip_prefix(c"gtest-".p(), str_.p()))
}

/// Prints a string containing code-encoded text.  The following escape
/// sequences can be used in the string to control the text color:
///
///   @@    prints a single '@' character.
///   @R    changes the color to red.
///   @G    changes the color to green.
///   @Y    changes the color to yellow.
///   @D    changes to the default terminal text color.
pub unsafe fn print_color_encoded(mut str_: Ptr<i8>) {
    let mut color = GTestColor::Default; // The current color.
    // Conceptually, we split the string into segments divided by escape
    // sequences.  Then we print one segment at a time.  At the end of
    // each iteration, the str pointer advances to the beginning of the
    // next segment.
    loop {
        let p = strchr_str(str_, b'@' as i32);
        if p.is_null() {
            colored_printf(color, c"%s".p(), rt::va!(str_));
            return;
        }
        colored_printf(
            color,
            c"%s".p(),
            rt::va!(rt::scoped(string::with_first_str(str_, p, rt::zeroed!(allocator<i8>))).0.c_str()),
        );
        let ch = *p.add(1);
        str_ = p.add(2);
        if ch as u8 == b'@' {
            colored_printf(color, c"@".p(), rt::va!());
        } else if ch as u8 == b'D' {
            color = GTestColor::Default;
        } else if ch as u8 == b'R' {
            color = GTestColor::Red;
        } else if ch as u8 == b'G' {
            color = GTestColor::Green;
        } else if ch as u8 == b'Y' {
            color = GTestColor::Yellow;
        } else {
            str_ = str_.sub(1);
        }
    }
}

pub static COLOR_ENCODED_HELP_MESSAGE: rt::Const<[i8; 3184]> = rt::Const::new(rt::chars(b"This program contains tests written using Google Test. You can use the\nfollowing command line flags to control its behavior:\n\nTest Selection:\n  @G--gtest_list_tests@D\n      List the names of all tests instead of running them. The name of\n      TEST(Foo, Bar) is \"Foo.Bar\".\n  @G--gtest_filter=@YPOSITIVE_PATTERNS[@G-@YNEGATIVE_PATTERNS]@D\n      Run only the tests whose name matches one of the positive patterns but\n      none of the negative patterns. '?' matches any single character; '*'\n      matches any substring; ':' separates two patterns.\n  @G--gtest_also_run_disabled_tests@D\n      Run all disabled tests too.\n\nTest Execution:\n  @G--gtest_repeat=@Y[COUNT]@D\n      Run the tests repeatedly; use a negative count to repeat forever.\n  @G--gtest_shuffle@D\n      Randomize tests' orders on every iteration.\n  @G--gtest_random_seed=@Y[NUMBER]@D\n      Random number seed to use for shuffling test orders (between 1 and\n      99999, or 0 to use a seed based on the current time).\n  @G--gtest_recreate_environments_when_repeating@D\n      Sets up and tears down the global test environment on each repeat\n      of the test.\n  @G--gtest_fail_fast@D\n      Stop running tests after the first failure.\n  @G--gtest_fail_if_no_test_linked@D\n      Fail if no test is linked into the test program.\n\nTest Output:\n  @G--gtest_color=@Y(@Gyes@Y|@Gno@Y|@Gauto@Y)@D\n      Enable/disable colored output. The default is @Gauto@D.\n  @G--gtest_brief=1@D\n      Only print test failures.\n  @G--gtest_print_time=0@D\n      Don't print the elapsed time of each test.\n  @G--gtest_print_utf8=0@D\n      Don't print UTF-8 characters as text.\n  @G--gtest_output=@Y(@Gjson@Y|@Gxml@Y)[@G:@YDIRECTORY_PATH@G/@Y|@G:@YFILE_PATH]@D\n      Generate a JSON or XML report in the given directory or with the given\n      file name. @YFILE_PATH@D defaults to @Gtest_detail.xml@D.\n  @G--gtest_stream_result_to=@YHOST@G:@YPORT@D\n      Stream test results to the given server.\n\nAssertion Behavior:\n  @G--gtest_death_test_style=@Y(@Gfast@Y|@Gthreadsafe@Y)@D\n      Set the default death test style.\n  @G--gtest_death_test_use_fork@D\n      Use fork() instead of clone() to spawn death test child processes.\n  @G--gtest_break_on_failure@D\n      Turn assertion failures into debugger break-points.\n  @G--gtest_throw_on_failure@D\n      Turn assertion failures into C++ exceptions for use by an external\n      test framework.\n  @G--gtest_catch_exceptions=0@D\n      Do not report exceptions as test failures. Instead, allow them\n      to crash the program or throw a pop-up (on Windows).\n  @G--gtest_stack_trace_depth=@Y[NUMBER]@D\n      Maximum number of stack frames to print when an assertion fails.\n\nExcept for @G--gtest_list_tests@D, you can alternatively set the corresponding\nenvironment variable of a flag (all letters in upper-case). For example, to\ndisable colored text output, you can either specify @G--gtest_color=no@D or set\nthe @GGTEST_COLOR@D environment variable to @Gno@D.\n\nFor more information, please read the Google Test documentation at\n@Ghttps://github.com/google/googletest/@D. If you find a bug in Google Test\n(not one in your own code or tests), please report it to\n@G<googletestframework@@googlegroups.com>@D.\n"));

pub unsafe fn parse_google_test_flag(arg: Ptr<i8>) -> bool {
    let mut value = *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p();
    if parse_flag(arg, c"also_run_disabled_tests".p(), value.p()) {
        *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_BREAK_ON_FAILURE.p();
    if parse_flag(arg, c"break_on_failure".p(), value.p()) {
        *FLAGS_GTEST_BREAK_ON_FAILURE.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_CATCH_EXCEPTIONS.p();
    if parse_flag(arg, c"catch_exceptions".p(), value.p()) {
        *FLAGS_GTEST_CATCH_EXCEPTIONS.p().m() = value;
        return true;
    }
    {
        rt::scoped!(string, value = string::new_copy(FLAGS_GTEST_COLOR.p()));
        if parse_flag_string(arg, c"color".p(), value.p()) {
            FLAGS_GTEST_COLOR.p().assign_str_str_2(value.p());
            return true;
        }
    }
    {
        rt::scoped!(string, value = string::new_copy(FLAGS_GTEST_DEATH_TEST_STYLE.p()));
        if parse_flag_string(arg, c"death_test_style".p(), value.p()) {
            FLAGS_GTEST_DEATH_TEST_STYLE.p().assign_str_str_2(value.p());
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_DEATH_TEST_USE_FORK.p();
    if parse_flag(arg, c"death_test_use_fork".p(), value.p()) {
        *FLAGS_GTEST_DEATH_TEST_USE_FORK.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_FAIL_FAST.p();
    if parse_flag(arg, c"fail_fast".p(), value.p()) {
        *FLAGS_GTEST_FAIL_FAST.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p();
    if parse_flag(arg, c"fail_if_no_test_linked".p(), value.p()) {
        *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p();
    if parse_flag(arg, c"fail_if_no_test_selected".p(), value.p()) {
        *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p().m() = value;
        return true;
    }
    {
        rt::scoped!(string, value = string::new_copy(FLAGS_GTEST_FILTER.p()));
        if parse_flag_string(arg, c"filter".p(), value.p()) {
            FLAGS_GTEST_FILTER.p().assign_str_str_2(value.p());
            return true;
        }
    }
    {
        rt::scoped!(string, value = string::new_copy(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p()));
        if parse_flag_string(arg, c"internal_run_death_test".p(), value.p()) {
            FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p().assign_str_str_2(value.p());
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_LIST_TESTS.p();
    if parse_flag(arg, c"list_tests".p(), value.p()) {
        *FLAGS_GTEST_LIST_TESTS.p().m() = value;
        return true;
    }
    {
        rt::scoped!(string, value = string::new_copy(FLAGS_GTEST_OUTPUT.p()));
        if parse_flag_string(arg, c"output".p(), value.p()) {
            FLAGS_GTEST_OUTPUT.p().assign_str_str_2(value.p());
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_BRIEF.p();
    if parse_flag(arg, c"brief".p(), value.p()) {
        *FLAGS_GTEST_BRIEF.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_PRINT_TIME.p();
    if parse_flag(arg, c"print_time".p(), value.p()) {
        *FLAGS_GTEST_PRINT_TIME.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_PRINT_UTF8.p();
    if parse_flag(arg, c"print_utf8".p(), value.p()) {
        *FLAGS_GTEST_PRINT_UTF8.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_RANDOM_SEED.p();
    if parse_flag_i32(arg, c"random_seed".p(), value.p()) {
        *FLAGS_GTEST_RANDOM_SEED.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_REPEAT.p();
    if parse_flag_i32(arg, c"repeat".p(), value.p()) {
        *FLAGS_GTEST_REPEAT.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_SHARD_INDEX.p();
    if parse_flag_i32(arg, c"shard_index".p(), value.p()) {
        *FLAGS_GTEST_SHARD_INDEX.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_TOTAL_SHARDS.p();
    if parse_flag_i32(arg, c"total_shards".p(), value.p()) {
        *FLAGS_GTEST_TOTAL_SHARDS.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p();
    if parse_flag(arg, c"recreate_environments_when_repeating".p(), value.p()) {
        *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_SHUFFLE.p();
    if parse_flag(arg, c"shuffle".p(), value.p()) {
        *FLAGS_GTEST_SHUFFLE.p().m() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_STACK_TRACE_DEPTH.p();
    if parse_flag_i32(arg, c"stack_trace_depth".p(), value.p()) {
        *FLAGS_GTEST_STACK_TRACE_DEPTH.p().m() = value;
        return true;
    }
    {
        rt::scoped!(string, value = string::new_copy(FLAGS_GTEST_STREAM_RESULT_TO.p()));
        if parse_flag_string(arg, c"stream_result_to".p(), value.p()) {
            FLAGS_GTEST_STREAM_RESULT_TO.p().assign_str_str_2(value.p());
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_THROW_ON_FAILURE.p();
    if parse_flag(arg, c"throw_on_failure".p(), value.p()) {
        *FLAGS_GTEST_THROW_ON_FAILURE.p().m() = value;
        return true;
    }
    false
}

pub unsafe fn load_flags_from_file(path: Ptr<string>) {
    let flagfile = f_open(path.c_str(), c"r".p());
    if flagfile.is_null() {
        rt::temp!(t, GTestLog);
        t.p().construct(
            GTestLogSeverity::GTEST_FATAL,
            c"../../third_party/googletest/src/googletest/src/gtest.cc".p(),
            6847,
        );
        print_str(
            print_string(print_str(t.live().get_stream(), c"Unable to open file \"".p()), FLAGS_GTEST_FLAGFILE.p()),
            c"\"".p(),
        );
    }
    rt::object!(string, contents = read_entire_file(flagfile));
    f_close(flagfile);
    rt::scoped!(vector<string, allocator<string>>, lines = vector::<string, allocator<string>>::new());
    split_string(contents, b'\n' as i8, lines.p());
    let mut i: usize = 0;
    while i < lines.size() {
        'next: {
            if lines.index_mut(i).empty() {
                break 'next;
            }
            if !parse_google_test_flag(lines.index_mut(i).c_str()) {
                *G_HELP_FLAG.p().m() = true;
            }
        }
        i += 1;
    }
}

pub unsafe fn parse_flag_file_flag(arg: Ptr<i8>) -> bool {
    rt::scoped!(string, flagfile_value = string::new());
    if !parse_flag_string(arg, c"flagfile".p(), flagfile_value.p()) {
        return false;
    }
    FLAGS_GTEST_FLAGFILE.p().assign_str_str_2(flagfile_value.p());
    load_flags_from_file(flagfile_value.p());
    true
}

/// Parses the command line for Google Test flags, without initializing
/// other parts of Google Test.  The type parameter CharType can be
/// instantiated to either char or wchar_t.
pub unsafe fn parse_google_test_flags_only_impl<CharType: Copy>(argc: Ptr<i32>, argv: Ptr<Ptr<CharType>>)
where
    Ptr<string>: StreamableToString<Ptr<CharType>>,
{
    let mut i: i32 = 1;
    while i < *argc {
        {
            rt::object!(string, mut arg_string = <Ptr<string> as StreamableToString<Ptr<CharType>>>::streamable_to_string(argv.offset(i as isize)));
            let arg = arg_string.c_str();
            let mut remove_flag = false;
            if parse_google_test_flag(arg) {
                remove_flag = true;
            } else if parse_flag_file_flag(arg) {
                remove_flag = true;
            } else if eq_str(arg_string.p(), c"--help".p()) || has_google_test_flag_prefix(arg) {
                // Both help flag and unrecognized Google Test flags (excluding
                // internal ones) trigger help display.
                *G_HELP_FLAG.p().m() = true;
            }
            if remove_flag {
                // Shift the remainder of the argv list left by one.
                let mut j = i.wrapping_add(1);
                while j < *argc {
                    *argv.offset(j.wrapping_sub(1) as isize).m() = *argv.offset(j as isize);
                    j += 1;
                }
                // Decrements the argument count.
                *argc.m() = (*argc).wrapping_sub(1);
                // Terminate the array with nullptr.
                *argv.offset(*argc as isize).m() = Ptr::null();
                // We also need to decrement the iterator as we just removed
                // an element.
                i = i.wrapping_sub(1);
            }
        }
        i = i.wrapping_add(1);
    }
    if *G_HELP_FLAG.p() {
        // We print the help here instead of in RUN_ALL_TESTS(), as the
        // latter may not be called at all if the user is using Google
        // Test with another testing framework.
        print_color_encoded(COLOR_ENCODED_HELP_MESSAGE.p().cast());
    }
}

/// Parses the command line for Google Test flags, without initializing
/// other parts of Google Test. This function updates argc and argv by removing
/// flags that are known to GoogleTest (including other user flags defined using
/// ABSL_FLAG if GoogleTest is built with GTEST_USE_ABSL). Other arguments
/// remain in place. Unrecognized flags are not reported and do not cause the
/// program to exit.
pub unsafe fn parse_google_test_flags_only(argc: Ptr<i32>, argv: Ptr<Ptr<i8>>) {
    parse_google_test_flags_only_impl(argc, argv);
}

rt::forward!(Ptr<i32> as ParseGoogleTestFlagsOnly<i8>: parse_google_test_flags_only(argc: Self, argv: Ptr<Ptr<i8>>) = parse_google_test_flags_only);

pub unsafe fn parse_google_test_flags_only_i32(argc: Ptr<i32>, argv: Ptr<Ptr<i32>>) {
    parse_google_test_flags_only_impl(argc, argv);
}

rt::forward!(Ptr<i32> as ParseGoogleTestFlagsOnly<i32>: parse_google_test_flags_only(argc: Self, argv: Ptr<Ptr<i32>>) = parse_google_test_flags_only_i32);

pub trait ParseGoogleTestFlagsOnly<T>: Sized {
    unsafe fn parse_google_test_flags_only(argc: Ptr<i32>, argv: Ptr<Ptr<T>>);
}

/// The internal implementation of InitGoogleTest().
///
/// The type parameter CharType can be instantiated to either char or
/// wchar_t.
pub unsafe fn init_google_test_impl<CharType: Copy>(argc: Ptr<i32>, argv: Ptr<Ptr<CharType>>)
where
    Ptr<string>: StreamableToString<Ptr<CharType>>,
    Ptr<i32>: ParseGoogleTestFlagsOnly<CharType>,
{
    // We don't want to run the initialization code twice.
    if g_test_is_initialized() {
        return;
    }
    if *argc <= 0 {
        return;
    }
    G_ARGVS.p().clear_2();
    let mut i: i32 = 0;
    while i != *argc {
        {
            rt::object!(
                string,
                t = <Ptr<string> as StreamableToString<Ptr<CharType>>>::streamable_to_string(argv.offset(i as isize))
            );
            G_ARGVS.p().push_back(t);
        }
        i = i.wrapping_add(1);
    }
    <Ptr<i32> as ParseGoogleTestFlagsOnly<CharType>>::parse_google_test_flags_only(argc, argv);
    get_unit_test_impl().post_flag_parsing_init();
}

/// Initializes Google Test.  This must be called before calling
/// RUN_ALL_TESTS().  In particular, it parses a command line for the
/// flags that Google Test recognizes.  Whenever a Google Test flag is
/// seen, it is removed from argv, and *argc is decremented.
///
/// No value is returned.  Instead, the Google Test flag variables are
/// updated.
///
/// Calling the function for the second time has no user-visible effect.
pub unsafe fn init_google_test_with_argc(argc: Ptr<i32>, argv: Ptr<Ptr<i8>>) { init_google_test_impl(argc, argv); }

rt::forward!(Ptr<i32> as InitGoogleTest<i8>: init_google_test(argc: Self, argv: Ptr<Ptr<i8>>) = init_google_test_with_argc);

/// This overloaded version can be used in Windows programs compiled in
/// UNICODE mode.
pub unsafe fn init_google_test_with_argc_i32(argc: Ptr<i32>, argv: Ptr<Ptr<i32>>) { init_google_test_impl(argc, argv); }

rt::forward!(Ptr<i32> as InitGoogleTest<i32>: init_google_test(argc: Self, argv: Ptr<Ptr<i32>>) = init_google_test_with_argc_i32);

/// This overloaded version can be used on Arduino/embedded platforms where
/// there is no argc/argv.
pub unsafe fn init_google_test() {
    // Since Arduino doesn't have a command line, fake out the argc/argv arguments
    let mut argc: i32 = 1;
    let arg0 = c"dummy".p();
    let mut argv0 = arg0;
    let argv = argv0.p();
    init_google_test_impl(argc.p(), argv);
}

/// Returns the value of the first environment variable that is set and contains
/// a non-empty string. If there are none, returns the "fallback" string. Adds
/// the director-separator character as a suffix if not provided in the
/// environment variable value.
pub unsafe fn get_dir_from_env(
    ret: Ptr<string>,
    environment_variables: initializer_list<Ptr<i8>>,
    fallback: Ptr<i8>,
    separator: i8,
) {
    for variable_name in rt::values(environment_variables.begin(), environment_variables.end()) {
        let value = get_env(variable_name);
        if !value.is_null() && *value.add(0) != 0 {
            if *value.add(rt::strlen(value).wrapping_sub(1)) != separator {
                *ret.m() = {
                    string::new_copy(
                        Ptr::to(&mut rt::scoped(string::with_value(value, rt::zeroed!(allocator<i8>))).0)
                            .append_usize(1, separator),
                    )
                };
                return;
            }
            *ret.m() = string::with_value(value, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    *ret.m() = string::with_value(fallback, rt::zeroed!(allocator<i8>));
}

pub unsafe fn temp_dir(ret: Ptr<string>) {
    get_dir_from_env(ret, initializer_list::of(&[c"TEST_TMPDIR".p(), c"TMPDIR".p()]), c"/tmp/".p(), b'/' as i8);
}

/// Returns the directory path (including terminating separator) of the current
/// executable as derived from argv[0].
pub unsafe fn get_current_executable_directory(ret: Ptr<string>) {
    rt::local!(argv_0, FilePath);
    {
        rt::object!(vector<string, allocator<string>>, t = get_argvs());
        rt::scoped!(string, t_2 = string::new_copy(t.index_mut(0)));
        argv_0.construct(t_2.p());
    }
    let _argv_0 = rt::guard(argv_0);
    *ret.m() = {
        rt::object!(FilePath, t = argv_0.remove_file_name());
        string::new_copy(t.string())
    };
}

pub unsafe fn src_dir(ret: Ptr<string>) {
    rt::temp!(t, string);
    get_dir_from_env(
        ret,
        initializer_list::of(&[c"TEST_SRCDIR".p()]),
        ({
            get_current_executable_directory(t.p());
            t.live()
        })
        .c_str(),
        b'/' as i8,
    );
}

impl ScopedTrace {
    // Class ScopedTrace

    /// Pushes the given source file location and message onto a per-thread
    /// trace stack maintained by Google Test.
    pub unsafe fn push_trace(&self, file: Ptr<i8>, line: i32, message: Ptr<string>) {
        rt::scoped!(TraceInfo, trace = TraceInfo::new());
        trace.file = file;
        trace.line = line;
        trace.message.swap(message);
        UnitTest::get_instance().push_g_test_trace(trace.p());
    }

    /// The d'tor pops the info pushed by the c'tor.
    ///
    /// Note that the d'tor is not virtual in order to be efficient.
    /// Don't inherit from ScopedTrace!
    /// Pops the info pushed by the c'tor.
    pub unsafe fn destroy(&self) { UnitTest::get_instance().pop_g_test_trace(); }
}
