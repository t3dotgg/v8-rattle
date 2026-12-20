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

use crate::builtin::__va_list_tag;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::engine::fuzzer;
use crate::imports::{
    close, connect, cout, exit, fclose, fflush, freeaddrinfo, from_time_t, fwrite, gai_strerror, getaddrinfo,
    localtime_r, nextafter, now_2, now_3, remove, socket, stdout, strcmp, strncmp, wcscasecmp, wcscmp, wcslen_with_s,
    wcsstr,
};
use crate::lib::{algorithm, iomanip, unordered_map};
use crate::lib::algorithm::{find_if_ptr___wrap_iter_2, find_ptr___wrap_iter, move_, partition, reverse, stable_sort};
use crate::lib::chrono::{
    DurationI64Nano, duration_cast_milliseconds, steady_clock, sub_time_point, system_clock, time_point,
};
use crate::lib::hash_table::{HashNodeI8CharTraits, __hash_const_iterator, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t5, print___iom_t6, setfill, setprecision_2, setw};
use crate::lib::ios::{fixed, hex, showpoint, uppercase};
use crate::lib::iterator::{
    InsertIteratorString, __wrap_iter, distance_4, eq_wrap_iter, eq_wrap_iter_wrap_iter, insert_iterator, inserter,
    reverse_iterator, sub_wrap_iter,
};
use crate::lib::list::{ListConstIteratorI8, ListI8PairAllocator, ne_list_const_iterator};
use crate::lib::map::{MapTypeParameterizedTestSuiteInfo, MapUsizeString, __map_iterator, ne};
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::{
    ConstUniquePtr, UniquePtrDeathTestFactory, UniquePtrGTestFlagSaver, UniquePtrInternalRunDeathTestFlag,
    UniquePtrStringValueTypeTreeNodeTypeParameterizedTestSuiteInfo, UniquePtrStringstream, allocator, default_delete,
    eq_unique_ptr,
};
use crate::lib::netdb::addrinfo;
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{
    BasicStringI32, BasicStringShortI32, BasicStringShortI8, CharTraitsI32, CharTraitsI8, GetShortPointer,
    GetShortSize, IsLong, StrFind, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string,
    basic_string, eq, eq_str, strchr_str, strstr_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeIteratorTypeParameterizedTestSuiteInfo, TreeIteratorUsizeString, TreeNodeI8CharTraitsString, __tree_node,
    ne_tree_const_iterator,
};
use crate::lib::unordered_map::UnorderedMapTestSuite;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{
    PairStringBasicStringConstTypeParameterizedTestSuiteInfo, PairStringBasicStringConstUsize, make_pair, pair,
};
use crate::lib::vector::{
    VectorEditTypeAllocator, VectorEditTypeVectorAllocator, VectorElementOfImplCorpusTypeAllocator, VectorEnvironment,
    VectorF64Allocator, VectorF64VectorAllocator, VectorI32Allocator, VectorStringAllocator, VectorTestEventListener,
    VectorTestInfoPtrAllocator_2, VectorTestPartResult, VectorTestProperty, VectorTestSuite, VectorTraceInfo,
};
use crate::lib::x86_64_linux_gnu::bits::socket_type::SOCK_STREAM;
use crate::lib::x86_64_linux_gnu::bits::stdio::vprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::opaque::{ValueTypeTypeParameterizedTestSuiteInfo, ValueTypeUsize};
use crate::src::copies::lib::math::signbit_f64;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::string::{add_string, add_string_move};
use crate::test_::common::copies::lib::algorithm::any_of;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, AssertHelperData, EmptyTestEventListener, Environment, EnvironmentVtable, MAX_STACK_TRACE_DEPTH,
    ScopedTrace, TEST_SUITE_VTABLE, TEST_VTABLE, Test, TestEventListener, TestEventListenerVtable, TestEventListeners,
    TestInfo, TestProperty, TestResult, TestSetupShouldBeSpelledSetUp, TestSuite, UNIT_TEST_VTABLE, UnitTest,
    register_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{AssertionResult, Shl, Shl_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{
    Message, StreamableToString, streamable_to_string,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalTersePrinterI32, UniversalTersePrinterStr, print_to_string_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_spi::{
    InterceptMode, SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE, ScopedFakeTestPartResultReporter, SingleFailureChecker,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResultArray, TestPartResultReporterInterface, TestPartResultReporterInterfaceVtable,
    TestPartResultType,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, DefaultDeathTestFactory, InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_filepath::FilePath;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, EditType, FloatingPoint, Random, TestFactoryBase, TestFactoryBaseVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    MarkAsIgnored, ParameterizedTestSuiteRegistry, TypeParameterizedTestSuiteInfo, TypeParameterizedTestSuiteRegistry,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, GTestMutexLock, InstanceValueHolderFactory, Mutex, ThreadLocal, abort, f_close, f_open,
    file_no, get_env, is_atty, str_case_cmp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    FLAGS_GTEST_DEATH_TEST_STYLE, FLAGS_GTEST_DEATH_TEST_USE_FORK, FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST,
};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    DEFAULT_GLOBAL_TEST_PART_RESULT_REPORTER_VTABLE, DEFAULT_PER_THREAD_TEST_PART_RESULT_REPORTER_VTABLE,
    DefaultGlobalTestPartResultReporter, DefaultPerThreadTestPartResultReporter, GTestFlagSaver, OsStackTraceGetter,
    OsStackTraceGetterInterface, OsStackTraceGetterInterfaceVtable, ReactionToSharding, SocketWriter,
    StreamingListener, TestPropertyKeyIs, TraceInfo, UNIT_TEST_IMPL_VTABLE, UnitTestImpl, UnitTestImplVtable,
    UnitTestOptions, count_if, count_if_test_part_result, delete_environment, delete_test_event_listener,
    delete_test_info, delete_test_suite, for_each, get_element_or, get_next_random_seed, get_random_seed_from_flag,
    get_unit_test_impl, shuffle, shuffle_range,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::{
    bool_from_g_test_env, format_compiler_independent_file_location, format_file_location, int32_from_g_test_env,
    output_flag_also_check_env_var, parse_int32, read_entire_file, string_from_g_test_env,
};
use rt::offset_of;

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
pub unsafe fn open_file_for_writing(output_file: *const basic_string<i8>) -> *mut IOFILE {
    let mut fileout: *mut IOFILE = std::ptr::null_mut::<IOFILE>();
    rt::local!(output_file_path, FilePath);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_copy(t.p(), output_file);
        FilePath::construct_with_pathname(output_file_path, t.live());
    }
    let _output_file_path = rt::guard(output_file_path);
    rt::object!(output_dir = FilePath::remove_file_name(output_file_path));
    if FilePath::create_directories_recursively(output_dir) {
        fileout = f_open(<basic_string<i8>>::c_str(output_file), c"w".as_ptr());
    }
    if fileout.is_null() {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                229,
            );
            print_str(
                print_string(
                    print_str(GTestLog::get_stream(t.live()), c"Unable to open file \"".as_ptr()),
                    output_file,
                ),
                c"\"".as_ptr(),
            );
        }
    }
    fileout
}

/// Bazel passes in the argument to '--test_filter' via the TESTBRIDGE_TEST_ONLY
/// environment variable.
pub unsafe fn get_default_filter() -> *const i8 {
    let testbridge_test_only = get_env(c"TESTBRIDGE_TEST_ONLY".as_ptr());
    if !testbridge_test_only.is_null() {
        return testbridge_test_only;
    }
    UNIVERSAL_FILTER.p() as *const i8
}

/// Bazel passes in the argument to '--test_runner_fail_fast' via the
/// TESTBRIDGE_TEST_RUNNER_FAIL_FAST environment variable.
pub unsafe fn get_default_fail_fast() -> bool {
    let testbridge_test_runner_fail_fast = get_env(c"TESTBRIDGE_TEST_RUNNER_FAIL_FAST".as_ptr());
    if !testbridge_test_runner_fail_fast.is_null() {
        return strcmp(testbridge_test_runner_fail_fast, c"1".as_ptr()) == 0;
    }
    false
}

pub static FLAGS_GTEST_FAIL_FAST: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_fail_fast() {
    *FLAGS_GTEST_FAIL_FAST.p() = bool_from_g_test_env(c"fail_fast".as_ptr(), get_default_fail_fast());
}

pub static FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_fail_if_no_test_linked() {
    *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p() = bool_from_g_test_env(c"fail_if_no_test_linked".as_ptr(), false);
}

pub static FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_fail_if_no_test_selected() {
    *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p() = bool_from_g_test_env(c"fail_if_no_test_selected".as_ptr(), false);
}

pub static FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_also_run_disabled_tests() {
    *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() = bool_from_g_test_env(c"also_run_disabled_tests".as_ptr(), false);
}

pub static FLAGS_GTEST_BREAK_ON_FAILURE: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_break_on_failure() {
    *FLAGS_GTEST_BREAK_ON_FAILURE.p() = bool_from_g_test_env(c"break_on_failure".as_ptr(), false);
}

pub static FLAGS_GTEST_CATCH_EXCEPTIONS: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_catch_exceptions() {
    *FLAGS_GTEST_CATCH_EXCEPTIONS.p() = bool_from_g_test_env(c"catch_exceptions".as_ptr(), true);
}

pub static FLAGS_GTEST_COLOR: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_color() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_GTEST_COLOR.p(),
        string_from_g_test_env(c"color".as_ptr(), c"auto".as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_GTEST_COLOR.p());
}

pub static FLAGS_GTEST_FILTER: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_filter() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_GTEST_FILTER.p(),
        string_from_g_test_env(c"filter".as_ptr(), get_default_filter()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_GTEST_FILTER.p());
}

pub static FLAGS_GTEST_INSTALL_FAILURE_SIGNAL_HANDLER: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_install_failure_signal_handler() {
    *FLAGS_GTEST_INSTALL_FAILURE_SIGNAL_HANDLER.p() =
        bool_from_g_test_env(c"install_failure_signal_handler".as_ptr(), false);
}

pub static FLAGS_GTEST_LIST_TESTS: rt::Global<bool> = rt::Global::new(false);

/// The net priority order after flag processing is thus:
///   --gtest_output command line flag
///   GTEST_OUTPUT environment variable
///   XML_OUTPUT_FILE environment variable
///   ''
pub static FLAGS_GTEST_OUTPUT: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_output() {
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            FLAGS_GTEST_OUTPUT.p(),
            string_from_g_test_env(
                c"output".as_ptr(),
                <basic_string<i8>>::c_str({
                    output_flag_also_check_env_var(t.p());
                    t.live()
                }),
            ),
            rt::zeroed!(allocator<i8>),
        );
    }
    rt::at_exit!(FLAGS_GTEST_OUTPUT.p());
}

pub static FLAGS_GTEST_BRIEF: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_brief() { *FLAGS_GTEST_BRIEF.p() = bool_from_g_test_env(c"brief".as_ptr(), false); }

pub static FLAGS_GTEST_PRINT_TIME: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_print_time() {
    *FLAGS_GTEST_PRINT_TIME.p() = bool_from_g_test_env(c"print_time".as_ptr(), true);
}

pub static FLAGS_GTEST_PRINT_UTF8: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_print_utf8() {
    *FLAGS_GTEST_PRINT_UTF8.p() = bool_from_g_test_env(c"print_utf8".as_ptr(), true);
}

pub static FLAGS_GTEST_RANDOM_SEED: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_random_seed() {
    *FLAGS_GTEST_RANDOM_SEED.p() = int32_from_g_test_env(c"random_seed".as_ptr(), 0);
}

pub static FLAGS_GTEST_REPEAT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_repeat() { *FLAGS_GTEST_REPEAT.p() = int32_from_g_test_env(c"repeat".as_ptr(), 1); }

pub static FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_recreate_environments_when_repeating() {
    *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p() =
        bool_from_g_test_env(c"recreate_environments_when_repeating".as_ptr(), false);
}

pub static FLAGS_GTEST_SHOW_INTERNAL_STACK_FRAMES: rt::Global<bool> = rt::Global::new(false);

pub static FLAGS_GTEST_SHUFFLE: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_shuffle() {
    *FLAGS_GTEST_SHUFFLE.p() = bool_from_g_test_env(c"shuffle".as_ptr(), false);
}

pub static FLAGS_GTEST_STACK_TRACE_DEPTH: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_stack_trace_depth() {
    *FLAGS_GTEST_STACK_TRACE_DEPTH.p() = int32_from_g_test_env(c"stack_trace_depth".as_ptr(), MAX_STACK_TRACE_DEPTH);
}

pub static FLAGS_GTEST_STREAM_RESULT_TO: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_stream_result_to() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_GTEST_STREAM_RESULT_TO.p(),
        string_from_g_test_env(c"stream_result_to".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_GTEST_STREAM_RESULT_TO.p());
}

pub static FLAGS_GTEST_THROW_ON_FAILURE: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_throw_on_failure() {
    *FLAGS_GTEST_THROW_ON_FAILURE.p() = bool_from_g_test_env(c"throw_on_failure".as_ptr(), false);
}

pub static FLAGS_GTEST_SHARD_INDEX: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_shard_index() {
    *FLAGS_GTEST_SHARD_INDEX.p() = int32_from_env_or_die(TEST_SHARD_INDEX.p() as *const i8, -1);
}

pub static FLAGS_GTEST_TOTAL_SHARDS: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_total_shards() {
    *FLAGS_GTEST_TOTAL_SHARDS.p() = int32_from_env_or_die(TEST_TOTAL_SHARDS.p() as *const i8, -1);
}

pub static FLAGS_GTEST_FLAGFILE: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_flagfile() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_GTEST_FLAGFILE.p(),
        string_from_g_test_env(c"flagfile".as_ptr(), rt::EMPTY.as_ptr()),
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
    pub unsafe fn generate(this: *mut Self, range: u32) -> u32 {
        // These constants are the same as are used in glibc's rand(3).
        // Use wider types than necessary to prevent unsigned overflow diagnostics.
        (*this).state = (1103515245 * (*this).state as u64 + 12345) as u32 % Self::MAX_RANGE;
        if !is_true(range > 0) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    441,
                );
                print_str(
                    print_str(GTestLog::get_stream(t.live()), c"Condition range > 0 failed. ".as_ptr()),
                    c"Cannot generate a number in the range [0, 0).".as_ptr(),
                );
            }
        }
        if !is_true(range <= Self::MAX_RANGE) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    442,
                );
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_str(
                                basic_ostream::shl_u32(
                                    print_str(
                                        print_str(
                                            GTestLog::get_stream(t.live()),
                                            c"Condition range <= kMaxRange failed. ".as_ptr(),
                                        ),
                                        c"Generation of a number in [0, ".as_ptr(),
                                    ),
                                    range,
                                ),
                                c") was requested, ".as_ptr(),
                            ),
                            c"but this can only generate numbers in [0, ".as_ptr(),
                        ),
                        Self::MAX_RANGE,
                    ),
                    c").".as_ptr(),
                );
            }
        }
        // Converting via modulus introduces a bit of downward bias, but
        // it's simple, and a linear congruential generator isn't too good
        // to begin with.
        rt::rem((*this).state, range)
    }
}

/// g_test_is_initialized() returns true if and only if the user has initialized
/// Google Test.  Useful for catching the user mistake of not initializing
/// Google Test before calling RUN_ALL_TESTS().
pub unsafe fn g_test_is_initialized() -> bool {
    rt::temp!(t, VectorStringAllocator);
    get_argvs(t.p());
    !VectorStringAllocator::empty(t.live())
}

/// Iterates over a vector of TestSuites, keeping a running sum of the
/// results of calling a given int-returning method on each.
/// Returns the sum.
pub unsafe fn sum_over_test_suite_list(case_list: *const VectorTestSuite, method: rt::MemberFn) -> i32 {
    let mut sum: i32 = 0;
    let mut i: usize = 0;
    while i < VectorTestSuite::size(case_list) {
        sum = sum.wrapping_add({
            let object = *VectorTestSuite::index_const(case_list, i);
            method.get::<unsafe fn(*const TestSuite) -> i32, _>(object)(method.adjust(object))
        });
        i += 1;
    }
    sum
}

/// Returns true if and only if the test suite passed.
pub unsafe fn test_suite_passed(test_suite: *const TestSuite) -> bool {
    TestSuite::should_run(test_suite) && TestSuite::passed(test_suite)
}

/// Returns true if and only if the test suite failed.
pub unsafe fn test_suite_failed(test_suite: *const TestSuite) -> bool {
    TestSuite::should_run(test_suite) && TestSuite::failed(test_suite)
}

/// Returns true if and only if test_suite contains at least one test that
/// should run.
pub unsafe fn should_run_test_suite(test_suite: *const TestSuite) -> bool { TestSuite::should_run(test_suite) }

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
    pub unsafe fn construct(
        this: *mut Self,
        type_: TestPartResultType,
        file: *const i8,
        line: i32,
        message: *const i8,
    ) {
        Self::construct_string_view(
            this,
            type_,
            if file.is_null() {
                basic_string_view::<i8, CharTraitsI8>::new()
            } else {
                basic_string_view::<i8, CharTraitsI8>::from_s(file)
            },
            line,
            if message.is_null() {
                basic_string_view::<i8, CharTraitsI8>::new()
            } else {
                basic_string_view::<i8, CharTraitsI8>::from_s(message)
            },
        );
    }

    pub unsafe fn construct_string_view(
        this: *mut Self,
        type_: TestPartResultType,
        file: basic_string_view<i8, CharTraitsI8>,
        line: i32,
        message: basic_string_view<i8, CharTraitsI8>,
    ) {
        let p = rt::operator_new(size_of::<AssertHelperData>()) as *mut AssertHelperData;
        AssertHelperData::construct(p, type_, file, line, message);
        (*this).data = p;
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).data.is_null() {
            AssertHelperData::destroy((*this).data);
            rt::operator_delete((*this).data as *mut rt::c_void);
        }
    }

    /// Message assignment is a semantic trick to enable assertion
    /// streaming; see the GTEST_MESSAGE_ macro below.
    /// Message assignment, for assertion streaming support.
    pub unsafe fn assign(this: *const Self, message: *const Message) {
        // Skips the stack frame for this function itself.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            UnitTest::add_test_part_result(
                UnitTest::get_instance(),
                (*(*this).data).type_,
                (*(*this).data).file,
                (*(*this).data).line,
                {
                    append_user_message(t.p(), &raw const (*(*this).data).message, message);
                    t.live()
                },
                {
                    if should_emit_stack_trace_for_result_type((*(*this).data).type_) {
                        UnitTestImpl::current_os_stack_trace_except_top(
                            t_2.p(),
                            UnitTest::impl_(UnitTest::get_instance()),
                            1,
                        );
                    } else {
                        <basic_string<i8>>::construct_with_s(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    }
                    t_2.live()
                },
            );
        } // NOLINT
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
    pub error_message: basic_string<i8>,
    pub as_error: bool,
}

impl FailureTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const FAILURE_TEST_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).error_message);
        CodeLocation::destroy(&raw mut (*this).loc);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        loc: *const CodeLocation,
        error_message: *mut basic_string<i8>,
        as_error: bool,
    ) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FAILURE_TEST_VTABLE.0.0.slots as *const rt::Table;
        CodeLocation::construct_copy(&raw mut (*this).loc, loc);
        <basic_string<i8>>::construct_move(&raw mut (*this).error_message, error_message);
        (*this).as_error = as_error;
    }

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {
        if (*this).as_error {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_string(t.live(), &raw const (*this).error_message) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    <basic_string<i8>>::c_str(&raw const (*this).loc.file),
                    (*this).loc.line,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        } else {
            basic_ostream::shl(print_string(cout.p(), &raw const (*this).error_message), Some(endl));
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
    type_info: std::ptr::null(),
    slots: FailureTestVtable {
        destroy: FailureTest::destroy,
        delete: |p0| unsafe {
            FailureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FailureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_ignored_parameterized_test_suites() -> *mut SetStringString {
    UnitTestImpl::ignored_parameterized_test_suites(UnitTest::impl_(UnitTest::get_instance()))
}

impl MarkAsIgnored {
    /// Add a given test_suit to the list of them allow to go un-instantiated.
    pub unsafe fn construct(this: *mut Self, test_suite: *const i8) {
        {
            rt::temp!(t, basic_string<i8>);
            SetStringString::insert_move(get_ignored_parameterized_test_suites(), {
                <basic_string<i8>>::construct_with_s(t.p(), test_suite, rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

/// If this parameterized test suite has no instantiations (and that
/// has not been marked as okay), emit a test case reporting that.
pub unsafe fn insert_synthetic_test_case(name: *const basic_string<i8>, location: *mut CodeLocation, has_test_p: bool) {
    let ignored = get_ignored_parameterized_test_suites() as *const SetStringString;
    if ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
        SetStringString::find_const::<TreeNodeI8CharTraitsString, (), ()>(ignored, name),
        SetStringString::end_const(ignored),
    ) {
        return;
    }
    let mut message = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        add_move(
            t_4.p(),
            {
                add_move_str(t_2.p(), {
                add_move_str(t_3.p(), {
                    add_str(t.p(), c"Parameterized test suite ".as_ptr(), name);
                    t.live()
                }, if has_test_p { MISSING_INSTANTIATION.p() as *const i8 } else { MISSING_TEST_CASE.p() as *const i8 });
                t_3.live()
            }, c"\n\nTo suppress this error for this test suite, insert the following line (in a non-header) in the namespace it is defined in:\n\nGTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(".as_ptr());
                t_2.live()
            },
            name,
        );
        add_move_str(&raw mut message, t_4.live(), c");".as_ptr());
    }
    let _message = rt::guard(&raw mut message);
    let mut full_name = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        add_str(t.p(), c"UninstantiatedParameterizedTestSuite<".as_ptr(), name);
        add_move_str(&raw mut full_name, t.live(), c">".as_ptr());
    }
    let _full_name = rt::guard(&raw mut full_name);
    //
    {
        rt::temp!(t, InsertSyntheticTestCaseClosure);
        register_test::<InsertSyntheticTestCaseClosure>(
            c"GoogleTestVerification".as_ptr(),
            <basic_string<i8>>::c_str(&raw const full_name),
            /* No type parameter. */ std::ptr::null::<i8>(),
            /* No value parameter. */ std::ptr::null::<i8>(),
            <basic_string<i8>>::c_str(&raw const (*location).file),
            (*location).line,
            {
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).message, &raw const message);
                CodeLocation::construct_copy(&raw mut (*v).location, location);
                t.live()
            },
        );
    }
}

pub static MISSING_INSTANTIATION: rt::Const<[i8; 378]> = rt::Const::new(rt::chars(b" is defined via TEST_P, but never instantiated. None of the test cases will run. Either no INSTANTIATE_TEST_SUITE_P is provided or the only ones provided expand to nothing.\n\nIdeally, TEST_P definitions should only ever be included as part of binaries that intend to use them. (As opposed to, for example, being placed in a library that may be linked in to get other utilities.)"));

pub static MISSING_TEST_CASE: rt::Const<[i8; 348]> = rt::Const::new(rt::chars(b" is instantiated via INSTANTIATE_TEST_SUITE_P, but no tests are defined via TEST_P . No test cases will run.\n\nIdeally, INSTANTIATE_TEST_SUITE_P should only ever be invoked from code that always depend on code that provides TEST_P. Failing to do so is often an indication of dead code, e.g. the last TEST_P was removed but the rest got left behind."));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertSyntheticTestCaseClosure {
    pub message: basic_string<i8>,
    pub location: CodeLocation,
}

impl InsertSyntheticTestCaseClosure {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).message, &raw mut (*p1).message);
        CodeLocation::construct_move(&raw mut (*this).location, &raw mut (*p1).location);
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut FailureTest {
        rt::temp!(t, basic_string<i8>);
        let p = rt::operator_new(size_of::<FailureTest>()) as *mut FailureTest;
        <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).message);
        FailureTest::construct(p, &raw const (*this).location, t.live(), ERROR_ON_UNINSTANTIATED_PARAMETERIZED_TEST);
        p
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeLocation::destroy(&raw mut (*this).location);
        <basic_string<i8>>::destroy(&raw mut (*this).message);
    }
}

impl rt::Destroy for InsertSyntheticTestCaseClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut InsertSyntheticTestCaseClosure) { InsertSyntheticTestCaseClosure::destroy(this) }
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, p1: *mut Self);
}

impl ConstructMove for InsertSyntheticTestCaseClosure {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        InsertSyntheticTestCaseClosure::construct_move(this, p1)
    }
}

pub unsafe fn register_type_parameterized_test_suite(test_suite_name: *const i8, code_location: *mut CodeLocation) {
    {
        rt::temp!(t, CodeLocation);
        TypeParameterizedTestSuiteRegistry::register_test_suite(
            UnitTestImpl::type_parameterized_test_registry(get_unit_test_impl()),
            test_suite_name,
            {
                CodeLocation::construct_move(t.p(), code_location);
                t.live()
            },
        );
    }
}

pub unsafe fn register_type_parameterized_test_suite_instantiation(case_name: *const i8) {
    TypeParameterizedTestSuiteRegistry::register_instantiation(
        UnitTestImpl::type_parameterized_test_registry(get_unit_test_impl()),
        case_name,
    );
}

impl TypeParameterizedTestSuiteRegistry {
    /// Add a suite definition
    pub unsafe fn register_test_suite(this: *mut Self, test_suite_name: *const i8, code_location: *mut CodeLocation) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, CodeLocation);
            rt::temp!(t_2, TypeParameterizedTestSuiteInfo);
            <basic_string<i8>>::construct_with_s(t.p(), test_suite_name, rt::zeroed!(allocator<i8>));
            MapTypeParameterizedTestSuiteInfo::emplace::<
                *mut basic_string<i8>,
                *mut TypeParameterizedTestSuiteInfo,
                __tree_node<
                    ValueTypeTypeParameterizedTestSuiteInfo,
                    PairStringBasicStringConstTypeParameterizedTestSuiteInfo,
                >,
                basic_string<i8>,
                TypeParameterizedTestSuiteInfo,
                (),
                (),
                UniquePtrStringValueTypeTreeNodeTypeParameterizedTestSuiteInfo,
            >(&raw mut (*this).suites, t.live(), {
                TypeParameterizedTestSuiteInfo::construct(t_2.p(), {
                    CodeLocation::construct_move(t_3.p(), code_location);
                    t_3.live()
                });
                t_2.live()
            });
        }
    }

    /// Add an instantiation of a suit.
    pub unsafe fn register_instantiation(this: *mut Self, test_suite_name: *const i8) {
        let it: __map_iterator<TreeIteratorTypeParameterizedTestSuiteInfo> = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), test_suite_name, rt::zeroed!(allocator<i8>));
            MapTypeParameterizedTestSuiteInfo::find(&raw mut (*this).suites, t.live())
        };
        if ne::<
            basic_string<i8>,
            TypeParameterizedTestSuiteInfo,
            __tree_node<
                ValueTypeTypeParameterizedTestSuiteInfo,
                PairStringBasicStringConstTypeParameterizedTestSuiteInfo,
            >,
        >(it, MapTypeParameterizedTestSuiteInfo::end(&raw mut (*this).suites))
        {
            (*__map_iterator::<TreeIteratorTypeParameterizedTestSuiteInfo>::arrow(&raw const it)).second.instantiated =
                true;
        } else {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_ERROR,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    641,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Unknown type parameterized test suit '".as_ptr()),
                        test_suite_name,
                    ),
                    c"'".as_ptr(),
                );
            }
        }
    }

    /// For each suit repored as defined but not reported as instantiation,
    /// emit a test that reports that fact (configurably, as an error).
    pub unsafe fn check_for_instantiations(this: *mut Self) {
        let ignored = get_ignored_parameterized_test_suites() as *const SetStringString;
        let mut begin = MapTypeParameterizedTestSuiteInfo::begin(&raw mut (*this).suites);
        let end = MapTypeParameterizedTestSuiteInfo::end(&raw mut (*this).suites);
        while ne::<
            basic_string<i8>,
            TypeParameterizedTestSuiteInfo,
            __tree_node<
                ValueTypeTypeParameterizedTestSuiteInfo,
                PairStringBasicStringConstTypeParameterizedTestSuiteInfo,
            >,
        >(begin, end)
        {
            'next: {
                let testcase = __map_iterator::<TreeIteratorTypeParameterizedTestSuiteInfo>::deref(&raw const begin)
                    as *const PairStringBasicStringConstTypeParameterizedTestSuiteInfo;
                if (*testcase).second.instantiated {
                    break 'next;
                }
                if ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                    SetStringString::find_const::<TreeNodeI8CharTraitsString, (), ()>(
                        ignored,
                        &raw const (*testcase).first,
                    ),
                    SetStringString::end_const(ignored),
                ) {
                    break 'next;
                }
                let mut message = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(t_2.p(), {
                            add_str(t.p(), c"Type parameterized test suite ".as_ptr(), &raw const (*testcase).first);
                            t.live()
                        }, c" is defined via REGISTER_TYPED_TEST_SUITE_P, but never instantiated via INSTANTIATE_TYPED_TEST_SUITE_P. None of the test cases will run.\n\nIdeally, TYPED_TEST_P definitions should only ever be included as part of binaries that intend to use them. (As opposed to, for example, being placed in a library that may be linked in to get other utilities.)\n\nTo suppress this error for this test suite, insert the following line (in a non-header) in the namespace it is defined in:\n\nGTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(".as_ptr());
                            t_2.live()
                        },
                        &raw const (*testcase).first,
                    );
                    add_move_str(&raw mut message, t_3.live(), c");".as_ptr());
                }
                let _message = rt::guard(&raw mut message);
                let mut full_name = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(t.p(), c"UninstantiatedTypeParameterizedTestSuite<".as_ptr(), &raw const (*testcase).first);
                    add_move_str(&raw mut full_name, t.live(), c">".as_ptr());
                }
                let _full_name = rt::guard(&raw mut full_name);
                //
                {
                    rt::temp!(t, CheckForInstantiationsClosure);
                    register_test::<CheckForInstantiationsClosure>(
                        c"GoogleTestVerification".as_ptr(),
                        <basic_string<i8>>::c_str(&raw const full_name),
                        /* No type parameter. */ std::ptr::null::<i8>(),
                        /* No value parameter. */ std::ptr::null::<i8>(),
                        <basic_string<i8>>::c_str(&raw const (*testcase).second.code_location.file),
                        (*testcase).second.code_location.line,
                        {
                            let v = t.p();
                            <basic_string<i8>>::construct_copy(&raw mut (*v).message, &raw const message);
                            PairStringBasicStringConstTypeParameterizedTestSuiteInfo::construct_copy(
                                &raw mut (*v).testcase,
                                testcase,
                            );
                            t.live()
                        },
                    );
                }
            }
            __map_iterator::<TreeIteratorTypeParameterizedTestSuiteInfo>::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckForInstantiationsClosure {
    pub message: basic_string<i8>,
    pub testcase: PairStringBasicStringConstTypeParameterizedTestSuiteInfo,
}

impl CheckForInstantiationsClosure {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).message, &raw mut (*p1).message);
        PairStringBasicStringConstTypeParameterizedTestSuiteInfo::construct_copy(
            &raw mut (*this).testcase,
            &raw const (*p1).testcase,
        );
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut FailureTest {
        rt::temp!(t, basic_string<i8>);
        let p = rt::operator_new(size_of::<FailureTest>()) as *mut FailureTest;
        <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).message);
        FailureTest::construct(
            p,
            &raw const (*this).testcase.second.code_location,
            t.live(),
            ERROR_ON_UNINSTANTIATED_TYPE_PARAMETERIZED_TEST,
        );
        p
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PairStringBasicStringConstTypeParameterizedTestSuiteInfo::destroy_6(&raw mut (*this).testcase);
        <basic_string<i8>>::destroy(&raw mut (*this).message);
    }
}

impl rt::Destroy for CheckForInstantiationsClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckForInstantiationsClosure) { CheckForInstantiationsClosure::destroy(this) }
}

impl ConstructMove for CheckForInstantiationsClosure {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { CheckForInstantiationsClosure::construct_move(this, p1) }
}

/// A copy of all command line arguments.  Set by InitGoogleTest().
pub static G_ARGVS: rt::Global<VectorStringAllocator> = rt::Global::zeroed();

pub unsafe fn start_g_argvs() {
    rt::at_exit!(G_ARGVS.p());
}

pub unsafe fn get_argvs(ret: *mut VectorStringAllocator) {
    VectorStringAllocator::construct_copy_string(ret, G_ARGVS.p());
}

/// Returns the current application's name, removing directory path if that
/// is present.
pub unsafe fn get_current_executable_name(ret: *mut FilePath) {
    rt::object!(result = FilePath::construct());
    rt::object!(VectorStringAllocator, args = get_argvs());
    if !VectorStringAllocator::empty(args) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, FilePath);
            FilePath::construct_with_pathname(t_2.p(), {
                <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::index(args, 0));
                t.live()
            });
            FilePath::set(result, t_2.live());
        }
    }
    FilePath::remove_directory_name(ret, result);
}

impl UnitTestOptions {
    // Functions for processing the gtest_output flag.

    // Functions for processing the gtest_output flag.

    /// Returns the output format, or "" for normal printed output.
    pub unsafe fn get_output_format(ret: *mut basic_string<i8>) {
        rt::object!(basic_string<i8>, s = <basic_string<i8>>::construct_copy(FLAGS_GTEST_OUTPUT.p()));
        let gtest_output_flag = <basic_string<i8>>::c_str(s);
        let colon = strchr_str(gtest_output_flag, b':' as i32);
        if colon.is_null() {
            <basic_string<i8>>::construct_with_s(ret, gtest_output_flag, rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::construct_with_s_and_n(
                ret,
                gtest_output_flag,
                rt::ptr_diff(colon, gtest_output_flag) as usize,
                rt::zeroed!(allocator<i8>),
            );
        }
    }

    /// Returns the absolute path of the requested output file, or the
    /// default (test_detail.xml in the original working directory) if
    /// none was explicitly specified.
    /// Returns the name of the requested output file, or the default if none
    /// was explicitly specified.
    pub unsafe fn get_absolute_path_to_output_file(ret: *mut basic_string<i8>) {
        rt::object!(basic_string<i8>, s = <basic_string<i8>>::construct_copy(FLAGS_GTEST_OUTPUT.p()));
        let gtest_output_flag = <basic_string<i8>>::c_str(s);
        rt::object!(basic_string<i8>, format = Self::get_output_format());
        if <basic_string<i8>>::empty(format) {
            <basic_string<i8>>::assign_str_2(format, DEFAULT_OUTPUT_FORMAT.p() as *const i8);
        }
        let colon = strchr_str(gtest_output_flag, b':' as i32);
        if colon.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, FilePath);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, FilePath);
                rt::temp!(t_5, FilePath);
                FilePath::make_file_name(
                    t_5.p(),
                    {
                        FilePath::construct_with_pathname(t_2.p(), {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                UnitTest::original_working_dir(UnitTest::get_instance()),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                    {
                        FilePath::construct_with_pathname(t_4.p(), {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                DEFAULT_OUTPUT_FILE.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        });
                        t_4.live()
                    },
                    0,
                    <basic_string<i8>>::c_str(format),
                );
                <basic_string<i8>>::construct_copy(ret, FilePath::string(t_5.live()));
            }
            return;
        }
        rt::local!(output_name, FilePath);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), colon.add(1), rt::zeroed!(allocator<i8>));
            FilePath::construct_with_pathname(output_name, t.live());
        }
        let _output_name = rt::guard(output_name);
        if !FilePath::is_absolute_path(output_name) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, FilePath);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, FilePath);
                rt::temp!(t_5, FilePath);
                FilePath::concat_paths(
                    t_5.p(),
                    {
                        FilePath::construct_with_pathname(t_2.p(), {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                UnitTest::original_working_dir(UnitTest::get_instance()),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                    {
                        FilePath::construct_with_pathname(t_4.p(), {
                            <basic_string<i8>>::construct_with_s(t_3.p(), colon.add(1), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        });
                        t_4.live()
                    },
                );
                FilePath::assign_move(output_name, t_5.live());
            }
        }
        if !FilePath::is_directory(output_name) {
            <basic_string<i8>>::construct_copy(ret, FilePath::string(output_name));
            return;
        }
        rt::local!(result, FilePath);
        {
            rt::temp!(t, FilePath);
            rt::temp!(t_2, basic_string<i8>);
            get_current_executable_name(t.p());
            FilePath::generate_unique_file_name(
                result,
                output_name,
                t.live(),
                <basic_string<i8>>::c_str({
                    Self::get_output_format(t_2.p());
                    t_2.live()
                }),
            );
        }
        let _result = rt::guard(result);
        <basic_string<i8>>::construct_copy(ret, FilePath::string(result));
    }
}

/// Returns true if and only if the wildcard pattern matches the string. Each
/// pattern consists of regular characters, single-character wildcards (?), and
/// multi-character wildcards (*).
///
/// This function implements a linear-time string globbing algorithm based on
/// https://research.swtch.com/glob.
pub unsafe fn pattern_matches_string(
    name_str: *const basic_string<i8>,
    mut pattern: *const i8,
    pattern_end: *const i8,
) -> bool {
    let mut name = <basic_string<i8>>::c_str(name_str);
    let name_begin = name;
    let name_end = name.add(<basic_string<i8>>::size(name_str));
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

pub unsafe fn is_glob_pattern(pattern: *const basic_string<i8>) -> bool {
    any_of(
        <basic_string<i8>>::begin_const(pattern),
        <basic_string<i8>>::end_const(pattern),
        IsGlobPatternClosure { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsGlobPatternClosure {
    pub _empty: u8,
}

impl IsGlobPatternClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 == b'?' || c as u8 == b'*' }
}

impl Call<i8, bool, 0, (), 0> for IsGlobPatternClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: i8) -> bool { IsGlobPatternClosure::call(this, c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestFilter {
    pub glob_patterns: VectorStringAllocator,
    pub exact_match_patterns: UnorderedSetString,
}

impl UnitTestFilter {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorStringAllocator::assign_move_move(&raw mut (*this).glob_patterns, &raw mut (*p1).glob_patterns);
        UnorderedSetString::assign_move(&raw mut (*this).exact_match_patterns, &raw mut (*p1).exact_match_patterns);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetString::destroy_3(&raw mut (*this).exact_match_patterns);
        VectorStringAllocator::destroy_2(&raw mut (*this).glob_patterns);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { glob_patterns: VectorStringAllocator::new(), exact_match_patterns: UnorderedSetString::new() }
    }

    /// Constructs a filter from a string of patterns separated by `:`.
    #[inline]
    pub unsafe fn construct(this: *mut Self, filter: *const basic_string<i8>) {
        (*this).glob_patterns = VectorStringAllocator::new();
        (*this).exact_match_patterns = UnorderedSetString::new();
        // By design "" filter matches "" string.
        rt::scoped!(VectorStringAllocator, all_patterns = VectorStringAllocator::new());
        split_string(filter, b':' as i8, &raw mut all_patterns);
        let exact_match_patterns_begin =
            partition::<__wrap_iter<*mut basic_string<i8>>, Option<unsafe fn(*const basic_string<i8>) -> bool>>(
                VectorStringAllocator::begin(&raw mut all_patterns),
                VectorStringAllocator::end(&raw mut all_patterns),
                Some(is_glob_pattern),
            );
        VectorStringAllocator::reserve(
            &raw mut (*this).glob_patterns,
            distance_4::<__wrap_iter<*mut basic_string<i8>>, *mut basic_string<i8>>(
                VectorStringAllocator::begin(&raw mut all_patterns),
                exact_match_patterns_begin,
            ) as usize,
        );
        move_::<__wrap_iter<*mut basic_string<i8>>, insert_iterator<VectorStringAllocator>, 0>(
            VectorStringAllocator::begin(&raw mut all_patterns),
            exact_match_patterns_begin,
            inserter::<VectorStringAllocator, __wrap_iter<*mut basic_string<i8>>>(
                &raw mut (*this).glob_patterns,
                VectorStringAllocator::begin(&raw mut (*this).glob_patterns),
            ),
        );
        move_::<__wrap_iter<*mut basic_string<i8>>, InsertIteratorString, 0>(
            exact_match_patterns_begin,
            VectorStringAllocator::end(&raw mut all_patterns),
            inserter::<UnorderedSetString, __hash_const_iterator<*mut HashNodeI8CharTraits>>(
                &raw mut (*this).exact_match_patterns,
                UnorderedSetString::begin(&raw mut (*this).exact_match_patterns),
            ),
        );
    }

    /// Returns true if and only if name matches at least one of the patterns in
    /// the filter.
    #[inline]
    pub unsafe fn matches_name(this: *const Self, name: *const basic_string<i8>) -> bool {
        ne_hash_const_iterator::<basic_string<i8>, basic_string<i8>>(
            UnorderedSetString::find_const(&raw const (*this).exact_match_patterns, name),
            UnorderedSetString::end_const(&raw const (*this).exact_match_patterns),
        ) || algorithm::any_of::<__wrap_iter<*const basic_string<i8>>, MatchesNameClosure>(
            VectorStringAllocator::begin_const(&raw const (*this).glob_patterns),
            VectorStringAllocator::end_const(&raw const (*this).glob_patterns),
            MatchesNameClosure { name },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchesNameClosure {
    pub name: *const basic_string<i8>,
}

impl MatchesNameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pattern: *const basic_string<i8>) -> bool {
        pattern_matches_string(
            (*this).name,
            <basic_string<i8>>::c_str(pattern),
            <basic_string<i8>>::c_str(pattern).add(<basic_string<i8>>::size(pattern)),
        )
    }
}

impl rt::Destroy for UnitTestFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnitTestFilter) { UnitTestFilter::destroy(this) }
}

impl Call<*const basic_string<i8>, bool, 0, (), 0> for MatchesNameClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pattern: *const basic_string<i8>) -> bool {
        MatchesNameClosure::call(this, pattern)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositiveAndNegativeUnitTestFilter {
    pub positive_filter: UnitTestFilter,
    pub negative_filter: UnitTestFilter,
}

impl PositiveAndNegativeUnitTestFilter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnitTestFilter::destroy(&raw mut (*this).negative_filter);
        UnitTestFilter::destroy(&raw mut (*this).positive_filter);
    }

    /// Constructs a positive and a negative filter from a string. The string
    /// contains a positive filter optionally followed by a '-' character and a
    /// negative filter. In case only a negative filter is provided the positive
    /// filter will be assumed "*".
    /// A filter is a list of patterns separated by ':'.
    #[inline]
    pub unsafe fn construct(this: *mut Self, filter: *const basic_string<i8>) {
        (*this).positive_filter = UnitTestFilter::new();
        (*this).negative_filter = UnitTestFilter::new();
        rt::scoped!(VectorStringAllocator, positive_and_negative_filters = VectorStringAllocator::new());
        // NOTE: `split_string` always returns a non-empty container.
        split_string(filter, b'-' as i8, &raw mut positive_and_negative_filters);
        let positive_filter =
            VectorStringAllocator::front(&raw mut positive_and_negative_filters) as *const basic_string<i8>;
        if VectorStringAllocator::size(&raw const positive_and_negative_filters) > 1 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, UnitTestFilter);
                UnitTestFilter::construct(t_2.p(), {
                    if <basic_string<i8>>::empty(positive_filter) {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UNIVERSAL_FILTER.p() as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                    } else {
                        <basic_string<i8>>::construct_copy(t.p(), positive_filter);
                    }
                    t.live()
                });
                UnitTestFilter::assign_move(&raw mut (*this).positive_filter, t_2.live());
            }
            // TODO(b/214626361): Fail on multiple '-' characters
            // For the moment to preserve old behavior we concatenate the rest of the
            // string parts with `-` as separator to generate the negative filter.
            rt::object!(
                basic_string<i8>,
                negative_filter_string = <basic_string<i8>>::construct_copy(VectorStringAllocator::index(
                    &raw mut positive_and_negative_filters,
                    1
                ))
            );
            let mut i: usize = 2;
            while i < VectorStringAllocator::size(&raw const positive_and_negative_filters) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move(
                        t_2.p(),
                        {
                            add_string(t.p(), negative_filter_string, b'-' as i8);
                            t.live()
                        },
                        VectorStringAllocator::index(&raw mut positive_and_negative_filters, i),
                    );
                    <basic_string<i8>>::assign_move(negative_filter_string, t_2.live());
                }
                i += 1;
            }
            {
                rt::temp!(t, UnitTestFilter);
                UnitTestFilter::construct(t.p(), negative_filter_string);
                UnitTestFilter::assign_move(&raw mut (*this).negative_filter, t.live());
            }
        } else {
            // In case we don't have a negative filter and positive filter is ""
            // we do not use UNIVERSAL_FILTER by design as opposed to when we have a
            // negative filter.
            {
                rt::temp!(t, UnitTestFilter);
                UnitTestFilter::construct(t.p(), positive_filter);
                UnitTestFilter::assign_move(&raw mut (*this).positive_filter, t.live());
            }
        }
    }

    /// Returns true if and only if test name (this is generated by appending test
    /// suit name and test name via a '.' character) matches the positive filter
    /// and does not match the negative filter.
    #[inline]
    pub unsafe fn matches_test(
        this: *const Self,
        test_suite_name: *const basic_string<i8>,
        test_name: *const basic_string<i8>,
    ) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move(
            t_2.p(),
            {
                add_str_string(t.p(), test_suite_name, c".".as_ptr());
                t.live()
            },
            test_name,
        );
        Self::matches_name(this, t_2.live())
    }

    /// Returns true if and only if name matches the positive filter and does not
    /// match the negative filter.
    #[inline]
    pub unsafe fn matches_name(this: *const Self, name: *const basic_string<i8>) -> bool {
        UnitTestFilter::matches_name(&raw const (*this).positive_filter, name)
            && !UnitTestFilter::matches_name(&raw const (*this).negative_filter, name)
    }
}

impl rt::Destroy for PositiveAndNegativeUnitTestFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut PositiveAndNegativeUnitTestFilter) { PositiveAndNegativeUnitTestFilter::destroy(this) }
}

impl UnitTestOptions {
    /// Returns true if "name" matches the ':' separated list of glob-style
    /// filters in "filter".
    pub unsafe fn matches_filter(name_str: *const basic_string<i8>, filter: *const i8) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, UnitTestFilter);
        UnitTestFilter::construct(t_2.p(), {
            <basic_string<i8>>::construct_with_s(t.p(), filter, rt::zeroed!(allocator<i8>));
            t.live()
        });
        UnitTestFilter::matches_name(t_2.live(), name_str)
    }

    // Functions for processing the gtest_filter flag.

    /// Returns true if and only if the user-specified filter matches the test
    /// suite name and the test name.
    pub unsafe fn filter_matches_test(
        test_suite_name: *const basic_string<i8>,
        test_name: *const basic_string<i8>,
    ) -> bool {
        // Split --gtest_filter at '-', if there is one, to separate into
        // positive filter and negative filter portions
        rt::temp!(t, PositiveAndNegativeUnitTestFilter);
        PositiveAndNegativeUnitTestFilter::construct(t.p(), FLAGS_GTEST_FILTER.p());
        PositiveAndNegativeUnitTestFilter::matches_test(t.live(), test_suite_name, test_name)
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
    pub unsafe fn construct(this: *mut Self, result: *mut TestPartResultArray) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).intercept_mode = InterceptMode::INTERCEPT_ONLY_CURRENT_THREAD;
        (*this).result = result;
        Self::init(this);
    }

    /// Same as above, but you can choose the interception scope of this object.
    /// The c'tor sets this object as the test part result reporter used by
    /// Google Test.  The 'result' parameter specifies where to report the
    /// results.
    pub unsafe fn construct_with_intercept_mode(
        this: *mut Self,
        intercept_mode: InterceptMode,
        result: *mut TestPartResultArray,
    ) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).intercept_mode = intercept_mode;
        (*this).result = result;
        Self::init(this);
    }

    pub unsafe fn init(this: *mut Self) {
        let impl_ = get_unit_test_impl();
        if matches!((*this).intercept_mode, InterceptMode::INTERCEPT_ALL_THREADS) {
            (*this).old_reporter = UnitTestImpl::get_global_test_part_result_reporter(impl_);
            UnitTestImpl::set_global_test_part_result_reporter(impl_, this as *mut TestPartResultReporterInterface);
        } else {
            (*this).old_reporter = UnitTestImpl::get_test_part_result_reporter_for_current_thread(impl_);
            UnitTestImpl::set_test_part_result_reporter_for_current_thread(
                impl_,
                this as *mut TestPartResultReporterInterface,
            );
        }
    }

    /// The d'tor restores the previous test part result reporter.
    /// The d'tor restores the test part result reporter used by Google Test
    /// before.
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        let impl_ = get_unit_test_impl();
        if matches!((*this).intercept_mode, InterceptMode::INTERCEPT_ALL_THREADS) {
            UnitTestImpl::set_global_test_part_result_reporter(impl_, (*this).old_reporter);
        } else {
            UnitTestImpl::set_test_part_result_reporter_for_current_thread(impl_, (*this).old_reporter);
        }
        TestPartResultReporterInterface::destroy(this as *mut TestPartResultReporterInterface);
    }

    /// Appends the TestPartResult object to the TestPartResultArray
    /// received in the constructor.
    ///
    /// This method is from the TestPartResultReporterInterface
    /// interface.
    /// Increments the test part result count and remembers the result.
    /// This method is from the TestPartResultReporterInterface interface.
    pub unsafe fn report_test_part_result(this: *mut Self, result: *const TestPartResult) {
        TestPartResultArray::append((*this).result, result);
    }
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
pub unsafe fn get_test_type_id() -> *const rt::c_void { get_type_id_test() }

/// The value of get_test_type_id() as seen from within the Google Test
/// library.  This is solely for testing get_test_type_id().
pub static TEST_TYPE_ID_IN_GOOGLE_TEST: rt::Late<*const rt::c_void> = rt::Late::zeroed();

pub unsafe fn start_test_type_id_in_google_test() { *TEST_TYPE_ID_IN_GOOGLE_TEST.start() = get_test_type_id(); }

/// This predicate-formatter checks that 'results' contains a test part
/// failure of the given type and that the failure message contains the
/// given substring.
pub unsafe fn has_one_failure(
    ret: *mut AssertionResult,
    p1: *const i8,
    p2: *const i8,
    p3: *const i8,
    results: *const TestPartResultArray,
    type_: TestPartResultType,
    substr: *const basic_string<i8>,
) {
    rt::object!(
        basic_string<i8>,
        expected = <basic_string<i8>>::construct_with_s(
            if matches!(type_, TestPartResultType::FatalFailure) {
                c"1 fatal failure".as_ptr()
            } else {
                c"1 non-fatal failure".as_ptr()
            },
            rt::zeroed!(allocator<i8>)
        )
    );
    rt::object!(msg = Message::construct());
    if TestPartResultArray::size(results) != 1 {
        Message::shl_i8_array::<10>(
            Message::shl::<i32>(
                Message::shl_i8_array::<11>(
                    Message::shl_i8_array::<2>(
                        Message::shl_string(Message::shl_i8_array::<11>(msg, rt::literal(b"Expected: \0")), expected),
                        rt::literal(b"\n\0"),
                    ),
                    rt::literal(b"  Actual: \0"),
                ),
                TestPartResultArray::size(results),
            ),
            rt::literal(b" failures\0"),
        );
        let mut i: i32 = 0;
        while i < TestPartResultArray::size(results) {
            Message::shl_3::<*const TestPartResult>(
                Message::shl_i8_array::<2>(msg, rt::literal(b"\n\0")),
                TestPartResultArray::get_test_part_result(results, i),
            );
            i += 1;
        }
        {
            rt::temp!(t, AssertionResult);
            assertion_failure(t.p());
            AssertionResult::construct_copy(ret, AssertionResult::shl_2::<Message>(t.live(), msg));
        }
        return;
    }
    let r = TestPartResultArray::get_test_part_result(results, 0);
    if TestPartResult::type_(r) != type_ {
        {
            rt::temp!(t, AssertionResult);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl_2::<TestPartResult>(
                    AssertionResult::shl::<[i8; 11]>(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 11]>(t.live(), rt::literal(b"Expected: \0")),
                                expected,
                            ),
                            rt::literal(b"\n\0"),
                        ),
                        rt::literal(b"  Actual:\n\0"),
                    ),
                    r,
                ),
            );
        }
        return;
    }
    if strstr_str(TestPartResult::message(r), <basic_string<i8>>::c_str(substr)).is_null() {
        {
            rt::temp!(t, AssertionResult);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl_2::<TestPartResult>(
                    AssertionResult::shl::<[i8; 11]>(
                        AssertionResult::shl::<[i8; 3]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 14]>(
                                    AssertionResult::shl::<basic_string<i8>>(
                                        AssertionResult::shl::<[i8; 11]>(t.live(), rt::literal(b"Expected: \0")),
                                        expected,
                                    ),
                                    rt::literal(b" containing \"\0"),
                                ),
                                substr,
                            ),
                            rt::literal(b"\"\n\0"),
                        ),
                        rt::literal(b"  Actual:\n\0"),
                    ),
                    r,
                ),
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
    pub unsafe fn construct(
        this: *mut Self,
        results: *const TestPartResultArray,
        type_: TestPartResultType,
        substr: *const basic_string<i8>,
    ) {
        (*this).results = results;
        (*this).type_ = type_;
        <basic_string<i8>>::construct_copy(&raw mut (*this).substr, substr);
    }

    /// The destructor of SingleFailureChecker verifies that the given
    /// TestPartResultArray contains exactly one failure that has the given
    /// type and contains the given substring.  If that's not the case, a
    /// non-fatal failure will be generated.
    pub unsafe fn destroy(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            has_one_failure(
                &raw mut gtest_ar,
                c"*results_".as_ptr(),
                c"type_".as_ptr(),
                c"substr_".as_ptr(),
                (*this).results,
                (*this).type_,
                &raw const (*this).substr,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        1090,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        <basic_string<i8>>::destroy(&raw mut (*this).substr);
    }
}

impl DefaultGlobalTestPartResultReporter {
    pub unsafe fn construct(this: *mut Self, unit_test: *mut UnitTestImpl) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const DEFAULT_GLOBAL_TEST_PART_RESULT_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).unit_test = unit_test;
    }

    /// Implements the TestPartResultReporterInterface. Reports the test part
    /// result in the current test.
    pub unsafe fn report_test_part_result(this: *mut Self, result: *const TestPartResult) {
        TestResult::add_test_part_result(UnitTestImpl::current_test_result((*this).unit_test), result);
        let object = TestEventListeners::repeater(UnitTestImpl::listeners((*this).unit_test));
        ((**(object as *const *const TestEventListenerVtable)).on_test_part_result)(object, result);
    }
}

impl DefaultPerThreadTestPartResultReporter {
    pub unsafe fn construct(this: *mut Self, unit_test: *mut UnitTestImpl) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr =
            &raw const DEFAULT_PER_THREAD_TEST_PART_RESULT_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).unit_test = unit_test;
    }

    /// Implements the TestPartResultReporterInterface. The implementation just
    /// delegates to the current global test part result reporter of *unit_test.
    pub unsafe fn report_test_part_result(this: *mut Self, result: *const TestPartResult) {
        let object = UnitTestImpl::get_global_test_part_result_reporter((*this).unit_test);
        ((**(object as *const *const TestPartResultReporterInterfaceVtable)).report_test_part_result)(object, result);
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
    pub unsafe fn get_global_test_part_result_reporter(this: *mut Self) -> *mut TestPartResultReporterInterface {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).global_test_part_result_reporter_mutex.base));
        (*this).global_test_part_result_reporter
    }

    /// Sets the global test part result reporter.
    pub unsafe fn set_global_test_part_result_reporter(
        this: *mut Self,
        reporter: *mut TestPartResultReporterInterface,
    ) {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).global_test_part_result_reporter_mutex.base));
        (*this).global_test_part_result_reporter = reporter;
    }

    /// Returns the test part result reporter for the current thread.
    pub unsafe fn get_test_part_result_reporter_for_current_thread(
        this: *mut Self,
    ) -> *mut TestPartResultReporterInterface {
        *ThreadLocal::<*mut TestPartResultReporterInterface>::get::<InstanceValueHolderFactory>(
            &raw const (*this).per_thread_test_part_result_reporter,
        )
    }

    /// Sets the test part result reporter for the current thread.
    pub unsafe fn set_test_part_result_reporter_for_current_thread(
        this: *mut Self,
        reporter: *mut TestPartResultReporterInterface,
    ) {
        ThreadLocal::<*mut TestPartResultReporterInterface>::set::<InstanceValueHolderFactory>(
            &raw mut (*this).per_thread_test_part_result_reporter,
            reporter,
        );
    }

    /// Gets the number of successful test suites.
    pub unsafe fn successful_test_suite_count(this: *const Self) -> i32 {
        count_if::<TestSuite>(&raw const (*this).test_suites, Some(test_suite_passed))
    }

    /// Gets the number of failed test suites.
    pub unsafe fn failed_test_suite_count(this: *const Self) -> i32 {
        count_if::<TestSuite>(&raw const (*this).test_suites, Some(test_suite_failed))
    }

    /// Gets the number of all test suites.
    pub unsafe fn total_test_suite_count(this: *const Self) -> i32 {
        VectorTestSuite::size(&raw const (*this).test_suites) as i32
    }

    /// Gets the number of all test suites that contain at least one test
    /// that should run.
    pub unsafe fn test_suite_to_run_count(this: *const Self) -> i32 {
        count_if::<TestSuite>(&raw const (*this).test_suites, Some(should_run_test_suite))
    }

    /// Gets the number of successful tests.
    pub unsafe fn successful_test_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::successful_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of skipped tests.
    pub unsafe fn skipped_test_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::skipped_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of failed tests.
    pub unsafe fn failed_test_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::failed_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::reportable_disabled_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of disabled tests.
    pub unsafe fn disabled_test_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::disabled_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::reportable_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of all tests.
    pub unsafe fn total_test_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::total_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of tests that should run.
    pub unsafe fn test_to_run_count(this: *const Self) -> i32 {
        sum_over_test_suite_list(
            &raw const (*this).test_suites,
            rt::MemberFn::new(TestSuite::test_to_run_count as unsafe fn(*const TestSuite) -> i32),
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
    pub unsafe fn current_os_stack_trace_except_top(ret: *mut basic_string<i8>, this: *mut Self, skip_count: i32) {
        // Skips the user-specified number of frames plus this function
        // itself.
        // NOLINT
        let object = Self::os_stack_trace_getter(this);
        OsStackTraceGetter::current_stack_trace(
            ret,
            object as *mut OsStackTraceGetter,
            *FLAGS_GTEST_STACK_TRACE_DEPTH.p(),
            skip_count.wrapping_add(1),
        );
    }
}

/// A helper class for measuring elapsed times.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Timer {
    pub start: time_point<steady_clock, DurationI64Nano>,
}

impl Timer {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: rt::same_bytes(now_2()) } }

    /// Return time elapsed in milliseconds since the timer was created.
    #[inline]
    pub unsafe fn elapsed(this: *mut Self) -> isize {
        duration_cast_milliseconds::<1000000000, 1000000, 1000000>(sub_time_point::<steady_clock, 1000000000>(
            rt::same_bytes(now_2()),
            (*this).start,
        ))
        .count() as isize
    }
}

/// Returns a timestamp as milliseconds since the epoch. Note this time may jump
/// around subject to adjustments by the system, to measure elapsed time use
/// Timer instead.
pub unsafe fn get_time_in_millis() -> isize {
    duration_cast_milliseconds::<1000000, 1000, 1000>(sub_time_point::<system_clock, 1000000>(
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
    pub unsafe fn c_string_equals(lhs: *const i8, rhs: *const i8) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        strcmp(lhs, rhs) == 0
    }
}

/// Converts an array of wide chars to a narrow string using the UTF-8
/// encoding, and streams the result to the given Message object.
pub unsafe fn stream_wide_chars_to_message(wstr: *const i32, length: usize, msg: *mut Message) {
    let mut i: usize = 0;
    while i != length {
        // NOLINT
        if *wstr.add(i) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                wide_string_to_utf8(t.p(), wstr.add(i), length.wrapping_sub(i) as i32);
                Message::shl_string(msg, t.live());
            }
            while i != length && *wstr.add(i) != 0 {
                i = i.wrapping_add(1);
            }
        } else {
            Message::shl_2::<i8, CharTraitsI8>(msg, 0);
            i = i.wrapping_add(1);
        }
    }
}

/// Splits a given string on a given delimiter, populating a given
/// vector with the fields.
pub unsafe fn split_string(str_: *const basic_string<i8>, delimiter: i8, dest: *mut VectorStringAllocator) {
    rt::scoped!(VectorStringAllocator, parsed = VectorStringAllocator::new());
    let mut pos: usize = 0;
    while always_true() {
        let colon = <basic_string<i8>>::find_2(str_, delimiter, pos);
        if colon == usize::MAX {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), str_, pos, usize::MAX);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut parsed, t.live());
            }
            break;
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), str_, pos, colon.wrapping_sub(pos));
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut parsed, t.live());
            }
            pos = colon + 1;
        }
    }
    VectorStringAllocator::swap(dest, &raw mut parsed);
}

impl Message {
    /// Constructs an empty Message.
    /// Constructs an empty Message.
    /// We allocate the stringstream separately because otherwise each use of
    /// ASSERT/EXPECT in a procedure adds over 200 bytes to the procedure's
    /// stack frame leading to huge stack frames in some cases; gcc does not reuse
    /// the stack space.
    pub unsafe fn construct(this: *mut Self) {
        let p = rt::operator_new(size_of::<basic_stringstream>()) as *mut basic_stringstream;
        basic_stringstream::construct(p);
        (*this).ss = UniquePtrStringstream::with_p(p);
        // By default, we want there to be enough precision when printing
        // a double to a Message.
        print___iom_t5(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            setprecision_2(15 + 2),
        );
    }

    /// These two overloads allow streaming a wide C string to a Message
    /// using the UTF-8 encoding.
    pub unsafe fn shl_i32(this: *mut Self, wide_c_str: *const i32) -> *mut Self {
        rt::temp!(t, basic_string<i8>);
        String::show_wide_c_string(t.p(), wide_c_str);
        Self::shl_string(this, t.live())
    }

    pub unsafe fn shl_i32_2(this: *mut Self, wide_c_str: *mut i32) -> *mut Self {
        rt::temp!(t, basic_string<i8>);
        String::show_wide_c_string(t.p(), wide_c_str);
        Self::shl_string(this, t.live())
    }

    /// Converts the given wide string to a narrow string using the UTF-8
    /// encoding, and streams the result to this Message object.
    pub unsafe fn shl_wstring(this: *mut Self, wstr: *const BasicStringI32) -> *mut Self {
        stream_wide_chars_to_message(BasicStringI32::c_str(wstr), BasicStringI32::length(wstr), this);
        this
    }

    /// Gets the text streamed to this object so far as an std::string.
    /// Each '\0' character in the buffer is replaced with "\\0".
    ///
    /// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
    pub unsafe fn get_string(ret: *mut basic_string<i8>, this: *const Self) {
        string_stream_to_string(ret, (*this).ss.get());
    }
}

pub unsafe fn calculate_optimal_edits(
    ret: *mut VectorEditTypeAllocator,
    left: *const VectorElementOfImplCorpusTypeAllocator,
    right: *const VectorElementOfImplCorpusTypeAllocator,
) {
    rt::local!(costs, VectorF64VectorAllocator);
    {
        rt::temp!(t, VectorF64Allocator);
        VectorF64VectorAllocator::construct_with_x_vector(
            costs,
            VectorElementOfImplCorpusTypeAllocator::size(left).wrapping_add(1),
            {
                VectorF64Allocator::construct(
                    t.p(),
                    VectorElementOfImplCorpusTypeAllocator::size(right).wrapping_add(1),
                );
                t.live()
            },
        );
    }
    let _costs = rt::guard(costs);
    rt::local!(best_move, VectorEditTypeVectorAllocator);
    {
        rt::temp!(t, VectorEditTypeAllocator);
        VectorEditTypeVectorAllocator::construct_with_x_vector(
            best_move,
            VectorElementOfImplCorpusTypeAllocator::size(left).wrapping_add(1),
            {
                VectorEditTypeAllocator::construct(
                    t.p(),
                    VectorElementOfImplCorpusTypeAllocator::size(right).wrapping_add(1),
                );
                t.live()
            },
        );
    }
    let _best_move = rt::guard(best_move);
    // Populate for empty right.
    let mut l_i: usize = 0;
    while l_i < VectorF64VectorAllocator::size(costs) {
        *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i), 0) = l_i as f64;
        *VectorEditTypeAllocator::index(VectorEditTypeVectorAllocator::index(best_move, l_i), 0) = EditType::Remove;
        l_i += 1;
    }
    // Populate for empty left.
    let mut r_i: usize = 1;
    while r_i < VectorF64Allocator::size(VectorF64VectorAllocator::index(costs, 0)) {
        *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, 0), r_i) = r_i as f64;
        *VectorEditTypeAllocator::index(VectorEditTypeVectorAllocator::index(best_move, 0), r_i) = EditType::Add;
        r_i += 1;
    }
    let mut l_i: usize = 0;
    while l_i < VectorElementOfImplCorpusTypeAllocator::size(left) {
        let mut r_i: usize = 0;
        while r_i < VectorElementOfImplCorpusTypeAllocator::size(right) {
            'next: {
                if *VectorElementOfImplCorpusTypeAllocator::index_const(left, l_i)
                    == *VectorElementOfImplCorpusTypeAllocator::index_const(right, r_i)
                {
                    // Found a match. Consume it.
                    *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i + 1), r_i + 1) =
                        *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i), r_i);
                    *VectorEditTypeAllocator::index(
                        VectorEditTypeVectorAllocator::index(best_move, l_i + 1),
                        r_i + 1,
                    ) = EditType::Match;
                    break 'next;
                }
                let add = *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i + 1), r_i);
                let remove = *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i), r_i + 1);
                let replace = *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i), r_i);
                if add < remove && add < replace {
                    *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i + 1), r_i + 1) = add + 1.0;
                    *VectorEditTypeAllocator::index(
                        VectorEditTypeVectorAllocator::index(best_move, l_i + 1),
                        r_i + 1,
                    ) = EditType::Add;
                } else if remove < add && remove < replace {
                    *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i + 1), r_i + 1) = remove + 1.0;
                    *VectorEditTypeAllocator::index(
                        VectorEditTypeVectorAllocator::index(best_move, l_i + 1),
                        r_i + 1,
                    ) = EditType::Remove;
                } else {
                    // We make replace a little more expensive than add/remove to lower
                    // their priority.
                    *VectorF64Allocator::index(VectorF64VectorAllocator::index(costs, l_i + 1), r_i + 1) =
                        replace + 1.00001;
                    *VectorEditTypeAllocator::index(
                        VectorEditTypeVectorAllocator::index(best_move, l_i + 1),
                        r_i + 1,
                    ) = EditType::Replace;
                }
            }
            r_i += 1;
        }
        l_i += 1;
    }
    // Reconstruct the best path. We do it in reverse order.
    *ret = VectorEditTypeAllocator::new();
    let _best_path = rt::guard(ret);
    let mut l_i = VectorElementOfImplCorpusTypeAllocator::size(left);
    let mut r_i = VectorElementOfImplCorpusTypeAllocator::size(right);
    while l_i > 0 || r_i > 0 {
        let move_ = *VectorEditTypeAllocator::index(VectorEditTypeVectorAllocator::index(best_move, l_i), r_i);
        VectorEditTypeAllocator::push_back(ret, move_);
        l_i = l_i.wrapping_sub(!matches!(move_, EditType::Add) as usize);
        r_i = r_i.wrapping_sub(!matches!(move_, EditType::Remove) as usize);
    }
    reverse::<__wrap_iter<*mut EditType>, 0>(VectorEditTypeAllocator::begin(ret), VectorEditTypeAllocator::end(ret));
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
    pub unsafe fn construct(this: *mut Self) { MapUsizeString::construct(&raw mut (*this).ids); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MapUsizeString::destroy_7(&raw mut (*this).ids); }

    #[inline]
    pub unsafe fn get_id(this: *mut Self, str_: *const basic_string<i8>) -> usize {
        let it = MapUsizeString::find(&raw mut (*this).ids, str_);
        if ne::<basic_string<i8>, usize, __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>>(
            it,
            MapUsizeString::end(&raw mut (*this).ids),
        ) {
            return (*__map_iterator::<TreeIteratorUsizeString>::arrow(&raw const it)).second;
        }
        let id = MapUsizeString::size(&raw const (*this).ids);
        let p = MapUsizeString::index(&raw mut (*this).ids, str_);
        *p = id;
        *p
    }
}

impl rt::Destroy for InternalStrings {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalStrings) { InternalStrings::destroy(this) }
}

pub unsafe fn calculate_optimal_edits_string(
    ret: *mut VectorEditTypeAllocator,
    left: *const VectorStringAllocator,
    right: *const VectorStringAllocator,
) {
    rt::scoped!(VectorElementOfImplCorpusTypeAllocator, left_ids = VectorElementOfImplCorpusTypeAllocator::new());
    rt::scoped!(VectorElementOfImplCorpusTypeAllocator, right_ids = VectorElementOfImplCorpusTypeAllocator::new());
    {
        rt::object!(intern_table = InternalStrings::construct());
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(left) {
            VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                &raw mut left_ids,
                InternalStrings::get_id(intern_table, VectorStringAllocator::index_const(left, i)),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(right) {
            VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                &raw mut right_ids,
                InternalStrings::get_id(intern_table, VectorStringAllocator::index_const(right, i)),
            );
            i += 1;
        }
    }
    calculate_optimal_edits(ret, &raw const left_ids, &raw const right_ids);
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
    pub hunk: ListI8PairAllocator,
    pub hunk_adds: ListI8PairAllocator,
    pub hunk_removes: ListI8PairAllocator,
}

impl Hunk {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ListI8PairAllocator::destroy(&raw mut (*this).hunk_removes);
        ListI8PairAllocator::destroy(&raw mut (*this).hunk_adds);
        ListI8PairAllocator::destroy(&raw mut (*this).hunk);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, left_start: usize, right_start: usize) {
        (*this).left_start = left_start;
        (*this).right_start = right_start;
        (*this).adds = 0;
        (*this).removes = 0;
        (*this).common = 0;
        ListI8PairAllocator::construct(&raw mut (*this).hunk);
        ListI8PairAllocator::construct(&raw mut (*this).hunk_adds);
        ListI8PairAllocator::construct(&raw mut (*this).hunk_removes);
    }

    #[inline]
    pub unsafe fn push_line(this: *mut Self, edit: i8, line: *const i8) {
        match edit as u8 {
            b' ' => {
                (*this).common = (*this).common.wrapping_add(1);
                Self::flush_edits(this);
                ListI8PairAllocator::push_back_move_move(
                    &raw mut (*this).hunk,
                    &mut make_pair::<i8, *const i8>(b' ' as i8, line),
                );
            }
            b'-' => {
                (*this).removes = (*this).removes.wrapping_add(1);
                ListI8PairAllocator::push_back_move_move(
                    &raw mut (*this).hunk_removes,
                    &mut make_pair::<i8, *const i8>(b'-' as i8, line),
                );
            }
            b'+' => {
                (*this).adds = (*this).adds.wrapping_add(1);
                ListI8PairAllocator::push_back_move_move(
                    &raw mut (*this).hunk_adds,
                    &mut make_pair::<i8, *const i8>(b'+' as i8, line),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn print_to(this: *mut Self, os: *mut basic_ostream) {
        Self::print_header(this, os);
        Self::flush_edits(this);
        let mut it = ListConstIteratorI8::from___list_iterator(ListI8PairAllocator::begin(&raw mut (*this).hunk));
        while ne_list_const_iterator::<pair<i8, *const i8>>(
            it,
            ListConstIteratorI8::from___list_iterator(ListI8PairAllocator::end(&raw mut (*this).hunk)),
        ) {
            print_str(print_str(print_i8(os, (*it.arrow()).first), (*it.arrow()).second), c"\n".as_ptr());
            ListConstIteratorI8::inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn has_edits(this: *const Self) -> bool { (*this).adds != 0 || (*this).removes != 0 }

    #[inline]
    pub unsafe fn flush_edits(this: *mut Self) {
        ListI8PairAllocator::splice(
            &raw mut (*this).hunk,
            ListConstIteratorI8::from___list_iterator(ListI8PairAllocator::end(&raw mut (*this).hunk)),
            &raw mut (*this).hunk_removes,
        );
        ListI8PairAllocator::splice(
            &raw mut (*this).hunk,
            ListConstIteratorI8::from___list_iterator(ListI8PairAllocator::end(&raw mut (*this).hunk)),
            &raw mut (*this).hunk_adds,
        );
    }

    /// Print a unified diff header for one hunk.
    /// The format is
    ///   "@@ -<left_start>,<left_length> +<right_start>,<right_length> @@"
    /// where the left/right lengths are omitted if unnecessary.
    #[inline]
    pub unsafe fn print_header(this: *const Self, ss: *mut basic_ostream) {
        let left_length = (*this).removes.wrapping_add((*this).common);
        let right_length = (*this).adds.wrapping_add((*this).common);
        basic_ostream::shl_usize(print_str(print_str(ss, c"@@ ".as_ptr()), c"-".as_ptr()), (*this).left_start);
        if left_length != 1 {
            basic_ostream::shl_usize(print_str(ss, c",".as_ptr()), left_length);
        }
        basic_ostream::shl_usize(print_str(print_str(ss, c" ".as_ptr()), c"+".as_ptr()), (*this).right_start);
        if right_length != 1 {
            basic_ostream::shl_usize(print_str(ss, c",".as_ptr()), right_length);
        }
        print_str(ss, c" @@\n".as_ptr());
    }
}

impl rt::Destroy for Hunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut Hunk) { Hunk::destroy(this) }
}

/// Create a list of diff hunks in Unified diff format.
/// Each hunk has a header generated by print_header above plus a body with
/// lines prefixed with ' ' for no change, '-' for deletion and '+' for
/// addition.
/// 'context' represents the desired unchanged prefix/suffix around the diff.
/// If two hunks are close enough that their contexts overlap, then they are
/// joined into one hunk.
pub unsafe fn create_unified_diff(
    ret: *mut basic_string<i8>,
    left: *const VectorStringAllocator,
    right: *const VectorStringAllocator,
    context: usize,
) {
    rt::object!(VectorEditTypeAllocator, edits = calculate_optimal_edits_string(left, right));
    let mut l_i: usize = 0;
    let mut r_i: usize = 0;
    let mut edit_i: usize = 0;
    rt::object!(ss = basic_stringstream::construct());
    while edit_i < VectorEditTypeAllocator::size(edits) {
        // Find first edit.
        while edit_i < VectorEditTypeAllocator::size(edits)
            && matches!(*VectorEditTypeAllocator::index_const(edits, edit_i), EditType::Match)
        {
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
            Hunk::push_line(
                hunk,
                b' ' as i8,
                <basic_string<i8>>::c_str(VectorStringAllocator::index_const(left, l_i.wrapping_sub(i))),
            );
            i -= 1;
        }
        // Iterate the edits until we found enough suffix for the hunk or the input
        // is over.
        let mut n_suffix: usize = 0;
        while edit_i < VectorEditTypeAllocator::size(edits) {
            if n_suffix >= context {
                // Continue only if the next hunk is very close.
                let mut it = VectorEditTypeAllocator::begin_const(edits).add(edit_i as i32 as isize);
                while !eq_wrap_iter_wrap_iter::<EditType>(it, VectorEditTypeAllocator::end_const(edits))
                    && matches!(*it.deref(), EditType::Match)
                {
                    __wrap_iter::<*const EditType>::inc(&raw mut it);
                }
                if eq_wrap_iter_wrap_iter::<EditType>(it, VectorEditTypeAllocator::end_const(edits))
                    || (sub_wrap_iter::<EditType>(it, VectorEditTypeAllocator::begin_const(edits)) as usize)
                        .wrapping_sub(edit_i)
                        >= context
                {
                    // There is no next edit or it is too far away.
                    break;
                }
            }
            let edit = *VectorEditTypeAllocator::index_const(edits, edit_i);
            // Reset count when a non match is found.
            n_suffix = if matches!(edit, EditType::Match) { n_suffix.wrapping_add(1) } else { 0 };
            if matches!(edit, EditType::Match | EditType::Remove | EditType::Replace) {
                Hunk::push_line(
                    hunk,
                    if matches!(edit, EditType::Match) { b' ' as i8 } else { b'-' as i8 },
                    <basic_string<i8>>::c_str(VectorStringAllocator::index_const(left, l_i)),
                );
            }
            if matches!(edit, EditType::Add | EditType::Replace) {
                Hunk::push_line(
                    hunk,
                    b'+' as i8,
                    <basic_string<i8>>::c_str(VectorStringAllocator::index_const(right, r_i)),
                );
            }
            // Advance indices, depending on edit type.
            l_i = l_i.wrapping_add(!matches!(edit, EditType::Add) as usize);
            r_i = r_i.wrapping_add(!matches!(edit, EditType::Remove) as usize);
            edit_i += 1;
        }
        if !Hunk::has_edits(hunk) {
            // We are done. We don't want this hunk.
            break;
        }
        Hunk::print_to(hunk, (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream);
    }
    basic_stringstream::str(ret, ss);
}

/// The string representation of the values received in eq_failure() are already
/// escaped. Split them on escaped '\n' boundaries. Leave all other escaped
/// characters the same.
pub unsafe fn split_escaped_string(ret: *mut VectorStringAllocator, str_: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    let mut end = <basic_string<i8>>::size(str_);
    if end > 2
        && *<basic_string<i8>>::index(str_, 0) as u8 == b'"'
        && *<basic_string<i8>>::index(str_, end - 1) as u8 == b'"'
    {
        start = start.wrapping_add(1);
        end -= 1;
    }
    let mut escaped = false;
    let mut i = start;
    while i.wrapping_add(1) < end {
        if escaped {
            escaped = false;
            if *<basic_string<i8>>::index(str_, i) as u8 == b'n' {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::substr(t.p(), str_, start, i.wrapping_sub(start).wrapping_sub(1));
                    VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
                }
                start = i.wrapping_add(1);
            }
        } else {
            escaped = *<basic_string<i8>>::index(str_, i) == 92;
        }
        i = i.wrapping_add(1);
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::substr(t.p(), str_, start, end.wrapping_sub(start));
        VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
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
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs_value: *const basic_string<i8>,
    rhs_value: *const basic_string<i8>,
    ignoring_case: bool,
) {
    rt::object!(msg = Message::construct());
    Message::shl_i8_array::<35>(msg, rt::literal(b"Expected equality of these values:\0"));
    Message::shl_i8_const(Message::shl_i8_array::<4>(msg, rt::literal(b"\n  \0")), lhs_expression);
    if !eq_str(lhs_value, lhs_expression) {
        Message::shl_string(Message::shl_i8_array::<16>(msg, rt::literal(b"\n    Which is: \0")), lhs_value);
    }
    Message::shl_i8_const(Message::shl_i8_array::<4>(msg, rt::literal(b"\n  \0")), rhs_expression);
    if !eq_str(rhs_value, rhs_expression) {
        Message::shl_string(Message::shl_i8_array::<16>(msg, rt::literal(b"\n    Which is: \0")), rhs_value);
    }
    if ignoring_case {
        Message::shl_i8_array::<15>(msg, rt::literal(b"\nIgnoring case\0"));
    }
    if !<basic_string<i8>>::empty(lhs_value) && !<basic_string<i8>>::empty(rhs_value) {
        rt::object!(VectorStringAllocator, lhs_lines = split_escaped_string(lhs_value));
        rt::object!(VectorStringAllocator, rhs_lines = split_escaped_string(rhs_value));
        if VectorStringAllocator::size(lhs_lines) > 1 || VectorStringAllocator::size(rhs_lines) > 1 {
            {
                rt::temp!(t, basic_string<i8>);
                Message::shl_string(Message::shl_i8_array::<13>(msg, rt::literal(b"\nWith diff:\n\0")), {
                    create_unified_diff(t.p(), lhs_lines, rhs_lines, 2);
                    t.live()
                });
            }
        }
    }
    {
        rt::temp!(t, AssertionResult);
        assertion_failure(t.p());
        AssertionResult::construct_copy(ret, AssertionResult::shl_2::<Message>(t.live(), msg));
    }
}

/// Constructs a failure message for Boolean assertions such as EXPECT_TRUE.
pub unsafe fn get_bool_assertion_failure_message(
    ret: *mut basic_string<i8>,
    assertion_result: *const AssertionResult,
    expression_text: *const i8,
    actual_predicate_value: *const i8,
    expected_predicate_value: *const i8,
) {
    let actual_message = AssertionResult::message(assertion_result);
    rt::object!(msg = Message::construct());
    Message::shl_i8_const(
        Message::shl_i8_array::<12>(
            Message::shl_i8_const(Message::shl_i8_array::<11>(msg, rt::literal(b"Value of: \0")), expression_text),
            rt::literal(b"\n  Actual: \0"),
        ),
        actual_predicate_value,
    );
    if *actual_message.add(0) != 0 {
        Message::shl_i8_array::<2>(
            Message::shl_i8_const(Message::shl_i8_array::<3>(msg, rt::literal(b" (\0")), actual_message),
            rt::literal(b")\0"),
        );
    }
    Message::shl_i8_const(Message::shl_i8_array::<12>(msg, rt::literal(b"\nExpected: \0")), expected_predicate_value);
    Message::get_string(ret, msg);
}

/// Helper function for implementing ASSERT_NEAR. Treats infinity as a specific
/// value, such that comparing infinity to infinity is equal, the distance
/// between -infinity and +infinity is infinity, and infinity <= infinity is
/// true.
pub unsafe fn double_near_pred_format(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    abs_error_expr: *const i8,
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
            rt::temp!(t, AssertionResult);
            assertion_failure(t.p());
            AssertionResult::construct_copy(ret, AssertionResult::shl::<[i8; 106]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 100]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 15]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 27]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 15]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 3]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 15]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 9]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 5]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 6]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 24]>(t.live(), rt::literal(b"The difference between \0")), &raw const expr1), rt::literal(b" and \0")), &raw const expr2), rt::literal(b" is \0")), &raw const diff), rt::literal(b", where\n\0")), &raw const expr1), rt::literal(b" evaluates to \0")), &raw const val1), rt::literal(b",\n\0")), &raw const expr2), rt::literal(b" evaluates to \0")), &raw const val2), rt::literal(b".\nThe abs_error parameter \0")), &raw const abs_error_expr), rt::literal(b" evaluates to \0")), &raw const abs_error), rt::literal(b" which is smaller than the minimum distance between doubles for numbers of this magnitude which is \0")), &raw const epsilon), rt::literal(b", thus making this EXPECT_NEAR check equivalent to EXPECT_EQUAL. Consider using EXPECT_DOUBLE_EQ instead.\0")));
        }
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        assertion_failure(t.p());
        AssertionResult::construct_copy(ret, AssertionResult::shl::<[i8; 2]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 15]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 7]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 15]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 3]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 15]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 9]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 17]>(AssertionResult::shl_f64(AssertionResult::shl::<[i8; 5]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 6]>(AssertionResult::shl_str(AssertionResult::shl::<[i8; 24]>(t.live(), rt::literal(b"The difference between \0")), &raw const expr1), rt::literal(b" and \0")), &raw const expr2), rt::literal(b" is \0")), &raw const diff), rt::literal(b", which exceeds \0")), &raw const abs_error_expr), rt::literal(b", where\n\0")), &raw const expr1), rt::literal(b" evaluates to \0")), &raw const val1), rt::literal(b",\n\0")), &raw const expr2), rt::literal(b" evaluates to \0")), &raw const val2), rt::literal(b", and\n\0")), &raw const abs_error_expr), rt::literal(b" evaluates to \0")), &raw const abs_error), rt::literal(b".\0")));
    }
}

/// Helper template for implementing float_le() and double_le().
pub unsafe fn floating_point_le_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: f64,
    val2: f64,
) {
    // Returns success if val1 is less than val2,
    if val1 < val2 {
        assertion_success(ret);
        return;
    }
    // or if val1 is almost equal to val2.
    let lhs = FloatingPoint::<f64, usize>::new(val1);
    let rhs = FloatingPoint::<f64, usize>::new(val2);
    if lhs.almost_equals(&raw const rhs) {
        assertion_success(ret);
        return;
    }
    // Note that the above two checks will both fail if either val1 or
    // val2 is NaN, as the IEEE floating-point standard requires that
    // any predicate involving a NaN must return false.

    rt::object!(val1_ss = basic_stringstream::construct());
    basic_ostream::shl_f64(
        print___iom_t5(
            (val1_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            setprecision_2(15 + 2),
        ),
        val1,
    );
    rt::object!(val2_ss = basic_stringstream::construct());
    basic_ostream::shl_f64(
        print___iom_t5(
            (val2_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            setprecision_2(15 + 2),
        ),
        val2,
    );
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
                        AssertionResult::shl::<[i8; 11]>(
                            AssertionResult::shl::<[i8; 3]>(
                                AssertionResult::shl_str(
                                    AssertionResult::shl::<[i8; 7]>(
                                        AssertionResult::shl_str(
                                            AssertionResult::shl::<[i8; 12]>(t.live(), rt::literal(b"Expected: (\0")),
                                            &raw const expr1,
                                        ),
                                        rt::literal(b") <= (\0"),
                                    ),
                                    &raw const expr2,
                                ),
                                rt::literal(b")\n\0"),
                            ),
                            rt::literal(b"  Actual: \0"),
                        ),
                        {
                            string_stream_to_string(t_2.p(), val1_ss);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    string_stream_to_string(t_3.p(), val2_ss);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn floating_point_le_f32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: f32,
    val2: f32,
) {
    // Returns success if val1 is less than val2,
    if val1 < val2 {
        assertion_success(ret);
        return;
    }
    // or if val1 is almost equal to val2.
    let lhs = <FloatingPoint<f32>>::new(val1);
    let rhs = <FloatingPoint<f32>>::new(val2);
    if lhs.almost_equals(&raw const rhs) {
        assertion_success(ret);
        return;
    }
    // Note that the above two checks will both fail if either val1 or
    // val2 is NaN, as the IEEE floating-point standard requires that
    // any predicate involving a NaN must return false.

    rt::object!(val1_ss = basic_stringstream::construct());
    basic_ostream::shl_f32(
        print___iom_t5(
            (val1_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            setprecision_2(6 + 2),
        ),
        val1,
    );
    rt::object!(val2_ss = basic_stringstream::construct());
    basic_ostream::shl_f32(
        print___iom_t5(
            (val2_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            setprecision_2(6 + 2),
        ),
        val2,
    );
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
                        AssertionResult::shl::<[i8; 11]>(
                            AssertionResult::shl::<[i8; 3]>(
                                AssertionResult::shl_str(
                                    AssertionResult::shl::<[i8; 7]>(
                                        AssertionResult::shl_str(
                                            AssertionResult::shl::<[i8; 12]>(t.live(), rt::literal(b"Expected: (\0")),
                                            &raw const expr1,
                                        ),
                                        rt::literal(b") <= (\0"),
                                    ),
                                    &raw const expr2,
                                ),
                                rt::literal(b")\n\0"),
                            ),
                            rt::literal(b"  Actual: \0"),
                        ),
                        {
                            string_stream_to_string(t_2.p(), val1_ss);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    string_stream_to_string(t_3.p(), val2_ss);
                    t_3.live()
                },
            ),
        );
    }
}

/// Asserts that val1 is less than, or almost equal to, val2.  Fails
/// otherwise.  In particular, it fails if either val1 or val2 is NaN.
pub unsafe fn float_le(ret: *mut AssertionResult, expr1: *const i8, expr2: *const i8, val1: f32, val2: f32) {
    floating_point_le_f32(ret, expr1, expr2, val1, val2);
}

/// Asserts that val1 is less than, or almost equal to, val2.  Fails
/// otherwise.  In particular, it fails if either val1 or val2 is NaN.
pub unsafe fn double_le(ret: *mut AssertionResult, expr1: *const i8, expr2: *const i8, val1: f64, val2: f64) {
    floating_point_le_f64(ret, expr1, expr2, val1, val2);
}

/// The helper function for {ASSERT|EXPECT}_STREQ.
pub unsafe fn cmp_helper_streq(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if String::c_string_equals(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        print_to_string_3::<*const i8, UniversalTersePrinterStr, ()>(t.p(), &raw const lhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                print_to_string_3::<*const i8, UniversalTersePrinterStr, ()>(t_2.p(), &raw const rhs);
                t_2.live()
            },
            false,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_STRCASEEQ.
pub unsafe fn cmp_helper_strcaseeq(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if String::case_insensitive_c_string_equals(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        print_to_string_3::<*const i8, UniversalTersePrinterStr, ()>(t.p(), &raw const lhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                print_to_string_3::<*const i8, UniversalTersePrinterStr, ()>(t_2.p(), &raw const rhs);
                t_2.live()
            },
            true,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_STRNE.
pub unsafe fn cmp_helper_strne(
    ret: *mut AssertionResult,
    s1_expression: *const i8,
    s2_expression: *const i8,
    s1: *const i8,
    s2: *const i8,
) {
    if !String::c_string_equals(s1, s2) {
        assertion_success(ret);
    } else {
        {
            rt::temp!(t, AssertionResult);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<[i8; 2]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 7]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 13]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 7]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const s1_expression,
                                            ),
                                            rt::literal(b") != (\0"),
                                        ),
                                        &raw const s2_expression,
                                    ),
                                    rt::literal(b"), actual: \"\0"),
                                ),
                                &raw const s1,
                            ),
                            rt::literal(b"\" vs \"\0"),
                        ),
                        &raw const s2,
                    ),
                    rt::literal(b"\"\0"),
                ),
            );
        }
    }
}

/// The helper function for {ASSERT|EXPECT}_STRCASENE.
pub unsafe fn cmp_helper_strcasene(
    ret: *mut AssertionResult,
    s1_expression: *const i8,
    s2_expression: *const i8,
    s1: *const i8,
    s2: *const i8,
) {
    if !String::case_insensitive_c_string_equals(s1, s2) {
        assertion_success(ret);
    } else {
        {
            rt::temp!(t, AssertionResult);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<[i8; 2]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 7]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 29]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 7]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const s1_expression,
                                            ),
                                            rt::literal(b") != (\0"),
                                        ),
                                        &raw const s2_expression,
                                    ),
                                    rt::literal(b") (ignoring case), actual: \"\0"),
                                ),
                                &raw const s1,
                            ),
                            rt::literal(b"\" vs \"\0"),
                        ),
                        &raw const s2,
                    ),
                    rt::literal(b"\"\0"),
                ),
            );
        }
    }
}

pub trait IsSubstringPred: Sized {
    unsafe fn is_substring_pred(needle: Self, haystack: Self) -> bool;
}

// Helper functions for implementing IsSubString() and is_not_substring().

// This group of overloaded functions return true if and only if needle
// is a substring of haystack.  NULL is considered a substring of
// itself only.

pub unsafe fn is_substring_pred(needle: *const i8, haystack: *const i8) -> bool {
    if needle.is_null() || haystack.is_null() {
        return needle == haystack;
    }
    !strstr_str(haystack, needle).is_null()
}

impl IsSubstringPred for *const i8 {
    #[inline(always)]
    unsafe fn is_substring_pred(needle: Self, haystack: Self) -> bool { is_substring_pred(needle, haystack) }
}

pub unsafe fn is_substring_pred_i32(needle: *const i32, haystack: *const i32) -> bool {
    if needle.is_null() || haystack.is_null() {
        return needle == haystack;
    }
    !wcsstr(haystack, needle).is_null()
}

impl IsSubstringPred for *const i32 {
    #[inline(always)]
    unsafe fn is_substring_pred(needle: Self, haystack: Self) -> bool { is_substring_pred_i32(needle, haystack) }
}

/// StringType here can be either ::std::string or ::std::wstring.
pub unsafe fn is_substring_pred_needle<T: Copy, U: Copy, V: Copy>(
    needle: *const basic_string<T, U, V>,
    haystack: *const basic_string<T, U, V>,
) -> bool
where
    *const T: StrFind<U>,
    basic_string<T, U, V>: IsLong + GetShortPointer<T> + GetShortSize,
{
    basic_string::<T, U, V>::find(haystack, needle, 0) != usize::MAX
}

/// This function implements either is_substring() or is_not_substring(),
/// depending on the value of the expected_to_be_substring parameter.
/// StringType here can be const char*, const wchar_t*, ::std::string,
/// or ::std::wstring.
pub unsafe fn is_substring_impl<T: Copy>(
    ret: *mut AssertionResult,
    expected_to_be_substring: bool,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const *const T,
    haystack: *const *const T,
) where
    *const T: IsSubstringPred,
    AssertionResult: Shl_2<T, *const T>,
{
    if <*const T as IsSubstringPred>::is_substring_pred(*needle, *haystack) == expected_to_be_substring {
        assertion_success(ret);
        return;
    }
    let is_wide_string = size_of::<T>() > 1;
    let begin_string_quote: *const i8 = if is_wide_string { c"L\"".as_ptr() } else { c"\"".as_ptr() };
    {
        rt::temp!(t, AssertionResult);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<[i8; 2]>(
                <AssertionResult as Shl_2<T, *const T>>::shl(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 11]>(
                            AssertionResult::shl::<[i8; 2]>(
                                AssertionResult::shl_str(
                                    AssertionResult::shl::<[i8; 16]>(
                                        AssertionResult::shl_str(
                                            AssertionResult::shl::<[i8; 11]>(
                                                AssertionResult::shl::<[i8; 3]>(
                                                    <AssertionResult as Shl_2<T, *const T>>::shl(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 11]>(
                                                                AssertionResult::shl::<[i8; 2]>(
                                                                    AssertionResult::shl_str(
                                                                        AssertionResult::shl::<[i8; 11]>(
                                                                            t.live(),
                                                                            rt::literal(b"Value of: \0"),
                                                                        ),
                                                                        &raw const needle_expr,
                                                                    ),
                                                                    rt::literal(b"\n\0"),
                                                                ),
                                                                rt::literal(b"  Actual: \0"),
                                                            ),
                                                            &raw const begin_string_quote,
                                                        ),
                                                        needle,
                                                    ),
                                                    rt::literal(b"\"\n\0"),
                                                ),
                                                rt::literal(b"Expected: \0"),
                                            ),
                                            &if expected_to_be_substring {
                                                rt::EMPTY.as_ptr()
                                            } else {
                                                c"not ".as_ptr()
                                            },
                                        ),
                                        rt::literal(b"a substring of \0"),
                                    ),
                                    &raw const haystack_expr,
                                ),
                                rt::literal(b"\n\0"),
                            ),
                            rt::literal(b"Which is: \0"),
                        ),
                        &raw const begin_string_quote,
                    ),
                    haystack,
                ),
                rt::literal(b"\"\0"),
            ),
        );
    }
}

pub unsafe fn is_substring_impl_basic_string<T: Copy, U: Copy, V: Copy>(
    ret: *mut AssertionResult,
    expected_to_be_substring: bool,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const basic_string<T, U, V>,
    haystack: *const basic_string<T, U, V>,
) where
    *const T: StrFind<U>,
    basic_string<T, U, V>: IsLong + GetShortPointer<T> + GetShortSize,
    AssertionResult: Shl<basic_string<T, U, V>>,
{
    if is_substring_pred_needle::<T, U, V>(needle, haystack) == expected_to_be_substring {
        assertion_success(ret);
        return;
    }
    let is_wide_string = size_of::<T>() > 1;
    let begin_string_quote: *const i8 = if is_wide_string { c"L\"".as_ptr() } else { c"\"".as_ptr() };
    {
        rt::temp!(t, AssertionResult);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<[i8; 2]>(
                <AssertionResult as Shl<basic_string<T, U, V>>>::shl(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 11]>(
                            AssertionResult::shl::<[i8; 2]>(
                                AssertionResult::shl_str(
                                    AssertionResult::shl::<[i8; 16]>(
                                        AssertionResult::shl_str(
                                            AssertionResult::shl::<[i8; 11]>(
                                                AssertionResult::shl::<[i8; 3]>(
                                                    <AssertionResult as Shl<basic_string<T, U, V>>>::shl(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 11]>(
                                                                AssertionResult::shl::<[i8; 2]>(
                                                                    AssertionResult::shl_str(
                                                                        AssertionResult::shl::<[i8; 11]>(
                                                                            t.live(),
                                                                            rt::literal(b"Value of: \0"),
                                                                        ),
                                                                        &raw const needle_expr,
                                                                    ),
                                                                    rt::literal(b"\n\0"),
                                                                ),
                                                                rt::literal(b"  Actual: \0"),
                                                            ),
                                                            &raw const begin_string_quote,
                                                        ),
                                                        needle,
                                                    ),
                                                    rt::literal(b"\"\n\0"),
                                                ),
                                                rt::literal(b"Expected: \0"),
                                            ),
                                            &if expected_to_be_substring {
                                                rt::EMPTY.as_ptr()
                                            } else {
                                                c"not ".as_ptr()
                                            },
                                        ),
                                        rt::literal(b"a substring of \0"),
                                    ),
                                    &raw const haystack_expr,
                                ),
                                rt::literal(b"\n\0"),
                            ),
                            rt::literal(b"Which is: \0"),
                        ),
                        &raw const begin_string_quote,
                    ),
                    haystack,
                ),
                rt::literal(b"\"\0"),
            ),
        );
    }
}

// is_substring() and is_not_substring() check whether needle is a
// substring of haystack (NULL is considered a substring of itself
// only), and return an appropriate error message when they fail.

pub unsafe fn is_substring(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i8,
    haystack: *const i8,
) {
    is_substring_impl::<i8>(ret, true, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn is_not_substring(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i8,
    haystack: *const i8,
) {
    is_substring_impl::<i8>(ret, false, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn is_substring_string(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const basic_string<i8>,
    haystack: *const basic_string<i8>,
) {
    is_substring_impl_basic_string::<i8, CharTraitsI8, BasicStringShortI8>(
        ret,
        true,
        needle_expr,
        haystack_expr,
        needle,
        haystack,
    );
}

pub unsafe fn is_not_substring_string(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const basic_string<i8>,
    haystack: *const basic_string<i8>,
) {
    is_substring_impl_basic_string::<i8, CharTraitsI8, BasicStringShortI8>(
        ret,
        false,
        needle_expr,
        haystack_expr,
        needle,
        haystack,
    );
}

pub unsafe fn is_substring_i32(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i32,
    haystack: *const i32,
) {
    is_substring_impl::<i32>(ret, true, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn is_not_substring_i32(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i32,
    haystack: *const i32,
) {
    is_substring_impl::<i32>(ret, false, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn is_substring_wstring(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const BasicStringI32,
    haystack: *const BasicStringI32,
) {
    is_substring_impl_basic_string::<i32, CharTraitsI32, BasicStringShortI32>(
        ret,
        true,
        needle_expr,
        haystack_expr,
        needle,
        haystack,
    );
}

pub unsafe fn is_not_substring_wstring(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const BasicStringI32,
    haystack: *const BasicStringI32,
) {
    is_substring_impl_basic_string::<i32, CharTraitsI32, BasicStringShortI32>(
        ret,
        false,
        needle_expr,
        haystack_expr,
        needle,
        haystack,
    );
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
pub unsafe fn chop_low_bits(bits: *mut u32, n: i32) -> u32 {
    let low_bits = *bits & 1u32.wrapping_shl(n as u32).wrapping_sub(1);
    *bits = (*bits).wrapping_shr(n as u32);
    low_bits
}

/// Converts a Unicode code point to a narrow string in UTF-8 encoding.
/// code_point parameter is of type uint32_t because wchar_t may not be
/// wide enough to contain a code point.
/// If the code_point is not a valid Unicode code point
/// (i.e. outside of Unicode range U+0 to U+10FFFF) it will be converted
/// to "(Invalid Unicode 0xXXXXXXXX)".
pub unsafe fn code_point_to_utf8(ret: *mut basic_string<i8>, mut code_point: u32) {
    if code_point > MAX_CODE_POINT4 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"(Invalid Unicode 0x".as_ptr(), {
                String::format_hex_uint32(t.p(), code_point);
                t.live()
            });
            add_move_str(ret, t_2.live(), c")".as_ptr());
        }
        return;
    }
    rt::local!(str_, [i8; 5]); // Big enough for the largest valid code point.
    if code_point <= MAX_CODE_POINT1 {
        (*str_)[1] = 0;
        (*str_)[0] = code_point as i8; // 0xxxxxxx
    } else if code_point <= MAX_CODE_POINT2 {
        (*str_)[2] = 0;
        (*str_)[1] = (0x80 | chop_low_bits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[0] = (0xC0 | code_point) as i8; // 110xxxxx
    } else if code_point <= MAX_CODE_POINT3 {
        (*str_)[3] = 0;
        (*str_)[2] = (0x80 | chop_low_bits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[1] = (0x80 | chop_low_bits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[0] = (0xE0 | code_point) as i8; // 1110xxxx
    } else {
        // code_point <= MAX_CODE_POINT4
        (*str_)[4] = 0;
        (*str_)[3] = (0x80 | chop_low_bits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[2] = (0x80 | chop_low_bits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[1] = (0x80 | chop_low_bits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[0] = (0xF0 | code_point) as i8; // 11110xxx
    }
    <basic_string<i8>>::construct_with_s(ret, str_ as *const i8, rt::zeroed!(allocator<i8>));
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
pub unsafe fn wide_string_to_utf8(ret: *mut basic_string<i8>, str_: *const i32, mut num_chars: i32) {
    if num_chars == -1 {
        num_chars = wcslen_with_s(str_) as i32;
    }
    rt::object!(stream = basic_stringstream::construct());
    let mut i: i32 = 0;
    while i < num_chars {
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
        {
            rt::temp!(t, basic_string<i8>);
            print_string((stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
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
    pub unsafe fn show_wide_c_string(ret: *mut basic_string<i8>, wide_c_str: *const i32) {
        if wide_c_str.is_null() {
            <basic_string<i8>>::construct_with_s(ret, c"(null)".as_ptr(), rt::zeroed!(allocator<i8>));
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
    pub unsafe fn wide_c_string_equals(lhs: *const i32, rhs: *const i32) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        wcscmp(lhs, rhs) == 0
    }
}

/// Helper function for *_STREQ on wide strings.
pub unsafe fn cmp_helper_streq_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i32,
) {
    if String::wide_c_string_equals(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        print_to_string_3::<*const i32, UniversalTersePrinterI32, ()>(t.p(), &raw const lhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                print_to_string_3::<*const i32, UniversalTersePrinterI32, ()>(t_2.p(), &raw const rhs);
                t_2.live()
            },
            false,
        );
    }
}

/// Helper function for *_STRNE on wide strings.
pub unsafe fn cmp_helper_strne_i32(
    ret: *mut AssertionResult,
    s1_expression: *const i8,
    s2_expression: *const i8,
    s1: *const i32,
    s2: *const i32,
) {
    if !String::wide_c_string_equals(s1, s2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 7]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 12]>(t.live(), rt::literal(b"Expected: (\0")),
                                        &raw const s1_expression,
                                    ),
                                    rt::literal(b") != (\0"),
                                ),
                                &raw const s2_expression,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            print_to_string_3::<*const i32, UniversalTersePrinterI32, ()>(t_2.p(), &raw const s1);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    print_to_string_3::<*const i32, UniversalTersePrinterI32, ()>(t_3.p(), &raw const s2);
                    t_3.live()
                },
            ),
        );
    }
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
    pub unsafe fn case_insensitive_c_string_equals(lhs: *const i8, rhs: *const i8) -> bool {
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
    pub unsafe fn case_insensitive_wide_c_string_equals(lhs: *const i32, rhs: *const i32) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        wcscasecmp(lhs, rhs) == 0
    }

    /// Returns true if and only if the given string ends with the given suffix,
    /// ignoring case. Any string is considered to end with an empty suffix.
    /// Returns true if and only if str ends with the given suffix, ignoring case.
    /// Any string is considered to end with an empty suffix.
    pub unsafe fn ends_with_case_insensitive(str_: *const basic_string<i8>, suffix: *const basic_string<i8>) -> bool {
        let str_len = <basic_string<i8>>::length(str_);
        let suffix_len = <basic_string<i8>>::length(suffix);
        str_len >= suffix_len
            && Self::case_insensitive_c_string_equals(
                <basic_string<i8>>::c_str(str_).add(str_len).offset((suffix_len as isize).wrapping_neg()),
                <basic_string<i8>>::c_str(suffix),
            )
    }

    /// Formats an int value as "%02d".
    /// "%02d" for width == 2
    pub unsafe fn format_int_width2(ret: *mut basic_string<i8>, value: i32) { Self::format_int_width_n(ret, value, 2); }

    /// Formats an int value to given width with leading zeros.
    pub unsafe fn format_int_width_n(ret: *mut basic_string<i8>, value: i32, width: i32) {
        rt::object!(ss = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print___iom_t6(
                iomanip::print_i8(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    setfill(b'0' as i8),
                ),
                setw(width),
            ),
            value,
        );
        basic_stringstream::str(ret, ss);
    }

    /// Formats an int value as "%X".
    pub unsafe fn format_hex_uint32(ret: *mut basic_string<i8>, value: u32) {
        rt::object!(ss = basic_stringstream::construct());
        basic_ostream::shl_u32(
            basic_ostream::shl_2(
                basic_ostream::shl_2(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    Some(hex),
                ),
                Some(uppercase),
            ),
            value,
        );
        basic_stringstream::str(ret, ss);
    }

    /// Formats an int value as "%X".
    pub unsafe fn format_hex_int(ret: *mut basic_string<i8>, value: i32) { Self::format_hex_uint32(ret, value as u32); }

    /// Formats a byte as "%02X".
    pub unsafe fn format_byte(ret: *mut basic_string<i8>, value: u8) {
        rt::object!(ss = basic_stringstream::construct());
        basic_ostream::shl_u32(
            basic_ostream::shl_2(
                basic_ostream::shl_2(
                    print___iom_t6(
                        iomanip::print_i8(
                            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            setfill(b'0' as i8),
                        ),
                        setw(2),
                    ),
                    Some(hex),
                ),
                Some(uppercase),
            ),
            value as u32,
        );
        basic_stringstream::str(ret, ss);
    }
}

/// Converts the buffer in a stringstream to an std::string, converting NUL
/// bytes to "\\0" along the way.
pub unsafe fn string_stream_to_string(ret: *mut basic_string<i8>, ss: *mut basic_stringstream) {
    let mut str_ = rt::room!(basic_string<i8>);
    basic_stringstream::str(&raw mut str_, ss);
    let _str = rt::guard(&raw mut str_);
    let start = <basic_string<i8>>::c_str(&raw const str_);
    let end = start.add(<basic_string<i8>>::length(&raw const str_));
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    <basic_string<i8>>::reserve(ret, 2isize.wrapping_mul(rt::ptr_diff(end, start)) as usize);
    let mut ch = start;
    while ch != end {
        if *ch == 0 {
            <basic_string<i8>>::add_assign_2(ret, c"\\0".as_ptr()); // Replaces NUL with "\\0";
        } else {
            <basic_string<i8>>::add_assign_i8(ret, *ch);
        }
        ch = ch.add(1);
    }
    core::mem::forget(_result);
}

/// Appends the user-supplied message to the Google-Test-generated message.
pub unsafe fn append_user_message(
    ret: *mut basic_string<i8>,
    gtest_msg: *const basic_string<i8>,
    user_msg: *const Message,
) {
    // Appends the user message if it's non-empty.
    rt::object!(basic_string<i8>, user_msg_string = Message::get_string(user_msg));
    if <basic_string<i8>>::empty(user_msg_string) {
        <basic_string<i8>>::construct_copy(ret, gtest_msg);
        return;
    }
    if <basic_string<i8>>::empty(gtest_msg) {
        <basic_string<i8>>::construct_copy(ret, user_msg_string);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        add_str_string(t.p(), gtest_msg, c"\n".as_ptr());
        add_move(ret, t.live(), user_msg_string);
    }
}

impl TestResult {
    // class TestResult

    /// Creates an empty TestResult.
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).test_properties_mutex);
        (*this).test_part_results = VectorTestPartResult::new();
        (*this).test_properties = VectorTestProperty::new();
        (*this).death_test_count = 0;
        (*this).start_timestamp = 0;
        (*this).elapsed_time = 0;
    }

    /// D'tor.  Do not inherit from TestResult.
    pub unsafe fn destroy(this: *mut Self) {
        VectorTestProperty::destroy_2(&raw mut (*this).test_properties);
        VectorTestPartResult::destroy_2(&raw mut (*this).test_part_results);
        Mutex::destroy(&raw mut (*this).test_properties_mutex);
    }

    /// Returns the i-th test part result among all the results. i can range from 0
    /// to total_part_count() - 1. If i is not in that range, aborts the program.
    /// Returns the i-th test part result among all the results. i can
    /// range from 0 to total_part_count() - 1. If i is not in that range,
    /// aborts the program.
    pub unsafe fn get_test_part_result(this: *const Self, i: i32) -> *const TestPartResult {
        if i < 0 || i >= Self::total_part_count(this) {
            abort();
        }
        VectorTestPartResult::at_const(&raw const (*this).test_part_results, i as usize)
    }

    /// Returns the i-th test property. i can range from 0 to
    /// test_property_count() - 1. If i is not in that range, aborts the
    /// program.
    pub unsafe fn get_test_property(this: *const Self, i: i32) -> *const TestProperty {
        if i < 0 || i >= Self::test_property_count(this) {
            abort();
        }
        VectorTestProperty::at_const(&raw const (*this).test_properties, i as usize)
    }

    /// Clears the test part results.
    pub unsafe fn clear_test_part_results(this: *mut Self) {
        VectorTestPartResult::clear_2(&raw mut (*this).test_part_results);
    }

    /// Adds a test part result to the list.
    pub unsafe fn add_test_part_result(this: *mut Self, test_part_result: *const TestPartResult) {
        VectorTestPartResult::push_back_2(&raw mut (*this).test_part_results, test_part_result);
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
    pub unsafe fn record_property(
        this: *mut Self,
        xml_element: *const basic_string<i8>,
        test_property: *const TestProperty,
    ) {
        if !Self::validate_test_property(xml_element, test_property) {
            return;
        }
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).test_properties_mutex.base));
        let property_with_matching_key: __wrap_iter<*mut TestProperty> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, TestPropertyKeyIs);
            find_if_ptr___wrap_iter_2::<TestProperty, TestPropertyKeyIs>(
                VectorTestProperty::begin(&raw mut (*this).test_properties),
                VectorTestProperty::end(&raw mut (*this).test_properties),
                {
                    TestPropertyKeyIs::construct(t_2.p(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            TestProperty::key(test_property),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    t_2.live()
                },
            )
        };
        if eq_wrap_iter::<TestProperty>(
            property_with_matching_key,
            VectorTestProperty::end(&raw mut (*this).test_properties),
        ) {
            VectorTestProperty::push_back_2(&raw mut (*this).test_properties, test_property);
            return;
        }
        TestProperty::set_value(
            property_with_matching_key.arrow(),
            basic_string_view::<i8, CharTraitsI8>::from_s(TestProperty::value(test_property)),
        );
    }
}

/// The list of reserved attributes used in the <testsuites> element of XML
/// output.
pub static RESERVED_TEST_SUITES_ATTRIBUTES: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"disabled".as_ptr(),
    c"errors".as_ptr(),
    c"failures".as_ptr(),
    c"name".as_ptr(),
    c"random_seed".as_ptr(),
    c"tests".as_ptr(),
    c"time".as_ptr(),
    c"timestamp".as_ptr(),
]);

/// The list of reserved attributes used in the <testsuite> element of XML
/// output.
pub static RESERVED_TEST_SUITE_ATTRIBUTES: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"disabled".as_ptr(),
    c"errors".as_ptr(),
    c"failures".as_ptr(),
    c"name".as_ptr(),
    c"tests".as_ptr(),
    c"time".as_ptr(),
    c"timestamp".as_ptr(),
    c"skipped".as_ptr(),
]);

/// The list of reserved attributes used in the <testcase> element of XML output.
pub static RESERVED_TEST_CASE_ATTRIBUTES: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"classname".as_ptr(),
    c"name".as_ptr(),
    c"status".as_ptr(),
    c"time".as_ptr(),
    c"type_param".as_ptr(),
    c"value_param".as_ptr(),
    c"file".as_ptr(),
    c"line".as_ptr(),
]);

/// Use a slightly different set for allowed output to ensure existing tests can
/// still record_property("result") or record_property("timestamp")
pub static RESERVED_OUTPUT_TEST_CASE_ATTRIBUTES: rt::Const<[*const i8; 10]> = rt::Const::new([
    c"classname".as_ptr(),
    c"name".as_ptr(),
    c"status".as_ptr(),
    c"time".as_ptr(),
    c"type_param".as_ptr(),
    c"value_param".as_ptr(),
    c"file".as_ptr(),
    c"line".as_ptr(),
    c"result".as_ptr(),
    c"timestamp".as_ptr(),
]);

pub unsafe fn array_as_vector<const SIZE: usize>(ret: *mut VectorStringAllocator, array: *const [*const i8; SIZE]) {
    VectorStringAllocator::construct_with_first_first_4::<*const *const i8, *const i8>(
        ret,
        array as *const *const i8,
        (array as *const *const i8).add(SIZE),
    );
}

pub unsafe fn get_reserved_attributes_for_element(
    ret: *mut VectorStringAllocator,
    xml_element: *const basic_string<i8>,
) {
    if eq_str(xml_element, c"testsuites".as_ptr()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITES_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testsuite".as_ptr()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITE_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testcase".as_ptr()) {
        array_as_vector::<8>(ret, RESERVED_TEST_CASE_ATTRIBUTES.p());
        return;
    } else if !is_true(false) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                2428,
            );
            print_string(
                print_str(
                    print_str(GTestLog::get_stream(t.live()), c"Condition false failed. ".as_ptr()),
                    c"Unrecognized xml_element provided: ".as_ptr(),
                ),
                xml_element,
            );
        }
    }
    // This code is unreachable but some compilers may not realizes that.
    *ret = VectorStringAllocator::new();
}

/// TODO(jdesprez): Merge the two getReserved attributes once skip is improved
/// This function is only used when file systems are enabled.
pub unsafe fn get_reserved_output_attributes_for_element(
    ret: *mut VectorStringAllocator,
    xml_element: *const basic_string<i8>,
) {
    if eq_str(xml_element, c"testsuites".as_ptr()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITES_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testsuite".as_ptr()) {
        array_as_vector::<8>(ret, RESERVED_TEST_SUITE_ATTRIBUTES.p());
        return;
    } else if eq_str(xml_element, c"testcase".as_ptr()) {
        array_as_vector::<10>(ret, RESERVED_OUTPUT_TEST_CASE_ATTRIBUTES.p());
        return;
    } else if !is_true(false) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                2446,
            );
            print_string(
                print_str(
                    print_str(GTestLog::get_stream(t.live()), c"Condition false failed. ".as_ptr()),
                    c"Unrecognized xml_element provided: ".as_ptr(),
                ),
                xml_element,
            );
        }
    }
    // This code is unreachable but some compilers may not realizes that.
    *ret = VectorStringAllocator::new();
}

pub unsafe fn format_word_list(ret: *mut basic_string<i8>, words: *const VectorStringAllocator) {
    rt::object!(word_list = Message::construct());
    let mut i: usize = 0;
    while i < VectorStringAllocator::size(words) {
        if i > 0 && VectorStringAllocator::size(words) > 2 {
            Message::shl_i8_array::<3>(word_list, rt::literal(b", \0"));
        }
        if i == VectorStringAllocator::size(words).wrapping_sub(1) {
            Message::shl_i8_array::<5>(word_list, rt::literal(b"and \0"));
        }
        Message::shl_i8_array::<2>(
            Message::shl_string(
                Message::shl_i8_array::<2>(word_list, rt::literal(b"'\0")),
                VectorStringAllocator::index_const(words, i),
            ),
            rt::literal(b"'\0"),
        );
        i += 1;
    }
    Message::get_string(ret, word_list);
}

pub unsafe fn validate_test_property_name(
    property_name: *const basic_string<i8>,
    reserved_names: *const VectorStringAllocator,
) -> bool {
    if !eq_wrap_iter_wrap_iter::<basic_string<i8>>(
        find_ptr___wrap_iter::<*const basic_string<i8>, basic_string<i8>>(
            VectorStringAllocator::begin_const(reserved_names),
            VectorStringAllocator::end_const(reserved_names),
            property_name,
        ),
        VectorStringAllocator::end_const(reserved_names),
    ) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, AssertHelper);
            Message::construct(t.p());
            let a = Message::shl_i8_array::<2>(
                Message::shl_i8_array::<12>(
                    Message::shl_i8_array::<18>(
                        Message::shl_string(
                            Message::shl_i8_array::<3>(
                                Message::shl_string(
                                    Message::shl_i8_array::<40>(
                                        t.live(),
                                        rt::literal(b"Reserved key used in RecordProperty(): \0"),
                                    ),
                                    property_name,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                format_word_list(t_2.p(), reserved_names);
                                t_2.live()
                            },
                        ),
                        rt::literal(b" are reserved by \0"),
                    ),
                    rt::literal(b"Google Test\0"),
                ),
                rt::literal(b")\0"),
            ) as *const Message;
            AssertHelper::construct(
                t_3.p(),
                TestPartResultType::NonFatalFailure,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                2472,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_3.live(), a);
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
    pub unsafe fn validate_test_property(
        xml_element: *const basic_string<i8>,
        test_property: *const TestProperty,
    ) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, VectorStringAllocator);
        <basic_string<i8>>::construct_with_s(t.p(), TestProperty::key(test_property), rt::zeroed!(allocator<i8>));
        validate_test_property_name(t.live(), {
            get_reserved_attributes_for_element(t_2.p(), xml_element);
            t_2.live()
        })
    }

    /// Clears the object.
    pub unsafe fn clear(this: *mut Self) {
        VectorTestPartResult::clear_2(&raw mut (*this).test_part_results);
        VectorTestProperty::clear_2(&raw mut (*this).test_properties);
        (*this).death_test_count = 0;
        (*this).elapsed_time = 0;
    }
}

/// Returns true off the test part was skipped.
pub unsafe fn test_part_skipped(result: *const TestPartResult) -> bool { TestPartResult::skipped(result) }

impl TestResult {
    /// Returns true if and only if the test was skipped.
    pub unsafe fn skipped(this: *const Self) -> bool {
        !Self::failed(this)
            && count_if_test_part_result(&raw const (*this).test_part_results, Some(test_part_skipped)) > 0
    }

    /// Returns true if and only if the test failed.
    pub unsafe fn failed(this: *const Self) -> bool {
        let mut i: i32 = 0;
        while i < Self::total_part_count(this) {
            if TestPartResult::failed(Self::get_test_part_result(this, i)) {
                return true;
            }
            i += 1;
        }
        false
    }
}

/// Returns true if and only if the test part fatally failed.
pub unsafe fn test_part_fatally_failed(result: *const TestPartResult) -> bool { TestPartResult::fatally_failed(result) }

impl TestResult {
    /// Returns true if and only if the test fatally failed.
    pub unsafe fn has_fatal_failure(this: *const Self) -> bool {
        count_if_test_part_result(&raw const (*this).test_part_results, Some(test_part_fatally_failed)) > 0
    }
}

/// Returns true if and only if the test part non-fatally failed.
pub unsafe fn test_part_nonfatally_failed(result: *const TestPartResult) -> bool {
    TestPartResult::nonfatally_failed(result)
}

impl TestResult {
    /// Returns true if and only if the test has a non-fatal failure.
    pub unsafe fn has_nonfatal_failure(this: *const Self) -> bool {
        count_if_test_part_result(&raw const (*this).test_part_results, Some(test_part_nonfatally_failed)) > 0
    }

    /// Gets the number of all test parts.  This is the sum of the number
    /// of successful test parts and the number of failed test parts.
    pub unsafe fn total_part_count(this: *const Self) -> i32 {
        VectorTestPartResult::size(&raw const (*this).test_part_results) as i32
    }

    /// Returns the number of the test properties.
    pub unsafe fn test_property_count(this: *const Self) -> i32 {
        VectorTestProperty::size(&raw const (*this).test_properties) as i32
    }
}

impl Test {
    // class Test

    // Creates a Test object.

    /// Creates a Test object.
    /// The c'tor saves the states of all flags.
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const TEST_VTABLE.0.0.slots as *const rt::Table;
        let p = rt::operator_new(size_of::<GTestFlagSaver>()) as *mut GTestFlagSaver;
        GTestFlagSaver::construct(p);
        (*this).gtest_flag_saver = UniquePtrGTestFlagSaver::with_p(p);
    }

    /// The d'tor is virtual as we intend to inherit from Test.
    /// The d'tor restores the states of all flags.  The actual work is
    /// done by the d'tor of the gtest_flag_saver field, and thus not
    /// visible here.
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrGTestFlagSaver::destroy_2::<()>(&raw mut (*this).gtest_flag_saver);
    }

    /// Sets up the test fixture.
    /// Sets up the test fixture.
    ///
    /// A sub-class may override this.
    pub unsafe fn set_up(this: *mut Self) {}

    /// Tears down the test fixture.
    /// Tears down the test fixture.
    ///
    /// A sub-class may override this.
    pub unsafe fn tear_down(this: *mut Self) {}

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
    pub unsafe fn record_property(
        key: basic_string_view<i8, CharTraitsI8>,
        value: basic_string_view<i8, CharTraitsI8>,
    ) {
        UnitTest::record_property(UnitTest::get_instance(), key, value);
    }
}

pub unsafe fn report_failure_in_unknown_location(result_type: TestPartResultType, message: *const basic_string<i8>) {
    // This function is a friend of UnitTest and as such has access to
    // add_test_part_result.
    {
        rt::temp!(t, basic_string<i8>);
        UnitTest::add_test_part_result(
            UnitTest::get_instance(),
            result_type,
            /* No info about the source file where the exception occurred. */
            basic_string_view::<i8, CharTraitsI8>::new(),
            /* We have no info on which line caused the exception. */ -1,
            message,
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    } // No stack trace, either.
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
        let test_suite = UnitTestImpl::current_test_suite(impl_);
        // Info about the first test in the current test suite.
        let first_test_info = *VectorTestInfoPtrAllocator_2::index_const(TestSuite::test_info_list_const(test_suite), 0)
            as *const TestInfo;
        let first_fixture_id = (*first_test_info).fixture_class_id;
        let first_test_name = TestInfo::name(first_test_info);
        // Info about the current test.
        let this_test_info = UnitTestImpl::current_test_info(impl_) as *const TestInfo;
        let this_fixture_id = (*this_test_info).fixture_class_id;
        let this_test_name = TestInfo::name(this_test_info);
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
                let test_name: *const i8 = if first_is_test { first_test_name } else { this_test_name };
                let test_f_name: *const i8 = if first_is_test { this_test_name } else { first_test_name };
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<6>(Message::shl_i8_array::<62>(Message::shl_i8_array::<39>(Message::shl_i8_const(Message::shl_i8_array::<6>(Message::shl_i8_array::<30>(Message::shl_i8_const(Message::shl_i8_array::<6>(Message::shl_i8_array::<3>(Message::shl_i8_const(Message::shl_i8_array::<25>(Message::shl_i8_array::<60>(Message::shl_i8_array::<65>(t.live(), rt::literal(b"All tests in the same test suite must use the same test fixture\n\0")), rt::literal(b"class, so mixing TEST_F and TEST in the same test suite is\n\0")), rt::literal(b"illegal.  In test suite \0")), TestInfo::test_suite_name(this_test_info)), rt::literal(b",\n\0")), rt::literal(b"test \0")), test_f_name), rt::literal(b" is defined using TEST_F but\n\0")), rt::literal(b"test \0")), test_name), rt::literal(b" is defined using TEST.  You probably\n\0")), rt::literal(b"want to change the TEST to TEST_F or move it to another test\n\0")), rt::literal(b"case.\0")) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        2626,
                        c"Failed".as_ptr(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            } else {
                // Two fixture classes with the same name appear in two different
                // namespaces, which is not allowed. Tell the user how to fix this.
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<60>(Message::shl_i8_array::<63>(Message::shl_i8_array::<62>(Message::shl_i8_array::<63>(Message::shl_i8_array::<2>(Message::shl_i8_const(Message::shl_i8_array::<11>(Message::shl_i8_const(Message::shl_i8_array::<18>(Message::shl_i8_array::<3>(Message::shl_i8_const(Message::shl_i8_array::<32>(Message::shl_i8_array::<65>(t.live(), rt::literal(b"All tests in the same test suite must use the same test fixture\n\0")), rt::literal(b"class.  However, in test suite \0")), TestInfo::test_suite_name(this_test_info)), rt::literal(b",\n\0")), rt::literal(b"you defined test \0")), first_test_name), rt::literal(b" and test \0")), this_test_name), rt::literal(b"\n\0")), rt::literal(b"using two different test fixture classes.  This can happen if\n\0")), rt::literal(b"the two classes are from different namespaces or translation\n\0")), rt::literal(b"units and have the same name.  You should probably rename one\n\0")), rt::literal(b"of the classes to put the tests into different test suites.\0")) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        2638,
                        c"Failed".as_ptr(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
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
pub unsafe fn handle_seh_exceptions_in_method_if_supported_void<T: Copy>(
    object: *mut T,
    method: rt::MemberFn,
    location: *const i8,
) {
    method.get::<unsafe fn(*mut T), _>(object)(method.adjust(object));
}

pub unsafe fn handle_seh_exceptions_in_method_if_supported<T: Copy, Result_: Copy>(
    object: *mut T,
    method: rt::MemberFn,
    location: *const i8,
) -> Result_ {
    method.get::<unsafe fn(*mut T) -> Result_, _>(object)(method.adjust(object))
}

/// Runs the given method and catches and reports C++ and/or SEH-style
/// exceptions, if they are supported; returns the default-value for type
/// Result in case of an SEH exception.
pub unsafe fn handle_exceptions_in_method_if_supported_void<T: Copy>(
    object: *mut T,
    method: rt::MemberFn,
    location: *const i8,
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
    if UnitTestImpl::catch_exceptions(get_unit_test_impl()) {
        handle_seh_exceptions_in_method_if_supported_void::<T>(object, method, location);
    } else {
        method.get::<unsafe fn(*mut T), _>(object)(method.adjust(object));
    }
}

pub unsafe fn handle_exceptions_in_method_if_supported<T: Copy, Result_: Copy>(
    object: *mut T,
    method: rt::MemberFn,
    location: *const i8,
) -> Result_ {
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
    if UnitTestImpl::catch_exceptions(get_unit_test_impl()) {
        handle_seh_exceptions_in_method_if_supported::<T, Result_>(object, method, location)
    } else {
        method.get::<unsafe fn(*mut T) -> Result_, _>(object)(method.adjust(object))
    }
}

impl Test {
    /// Sets up, executes, and tears down the test.
    /// Runs the test and updates the test result.
    pub unsafe fn run(this: *mut Self) {
        if !Self::has_same_fixture_class() {
            return;
        }
        let impl_ = get_unit_test_impl();
        let object = UnitTestImpl::os_stack_trace_getter(impl_);
        OsStackTraceGetter::upon_leaving_g_test(object as *mut OsStackTraceGetter);
        handle_exceptions_in_method_if_supported_void::<Self>(
            this,
            rt::MemberFn::new(Self::set_up_by_pointer as unsafe fn(*mut Self)),
            c"SetUp()".as_ptr(),
        );
        // We will run the test only if set_up() was successful and didn't call
        // GTEST_SKIP().
        if !Self::has_fatal_failure() && !Self::is_skipped() {
            let object_2 = UnitTestImpl::os_stack_trace_getter(impl_);
            OsStackTraceGetter::upon_leaving_g_test(object_2 as *mut OsStackTraceGetter);
            handle_exceptions_in_method_if_supported_void::<Self>(
                this,
                rt::MemberFn::new(Self::test_body_by_pointer as unsafe fn(*mut Self)),
                c"the test body".as_ptr(),
            );
        }
        // However, we want to clean up as much as possible.  Hence we will
        // always call tear_down(), even if set_up() or the test body has
        // failed.
        let object_2 = UnitTestImpl::os_stack_trace_getter(impl_);
        OsStackTraceGetter::upon_leaving_g_test(object_2 as *mut OsStackTraceGetter);
        handle_exceptions_in_method_if_supported_void::<Self>(
            this,
            rt::MemberFn::new(Self::tear_down_by_pointer as unsafe fn(*mut Self)),
            c"TearDown()".as_ptr(),
        );
    }

    /// Returns true if and only if the current test has a fatal failure.
    pub unsafe fn has_fatal_failure() -> bool {
        TestResult::has_fatal_failure(UnitTestImpl::current_test_result(get_unit_test_impl()))
    }

    /// Returns true if and only if the current test has a non-fatal failure.
    pub unsafe fn has_nonfatal_failure() -> bool {
        TestResult::has_nonfatal_failure(UnitTestImpl::current_test_result(get_unit_test_impl()))
    }

    /// Returns true if and only if the current test was skipped.
    pub unsafe fn is_skipped() -> bool { TestResult::skipped(UnitTestImpl::current_test_result(get_unit_test_impl())) }
}

impl TestInfo {
    // class TestInfo

    /// Constructs a TestInfo object. The newly constructed instance assumes
    /// ownership of the factory object.
    /// Constructs a TestInfo object. It assumes ownership of the test factory
    /// object.
    pub unsafe fn construct(
        this: *mut Self,
        a_test_suite_name: *mut basic_string<i8>,
        a_name: *mut basic_string<i8>,
        a_type_param: *const i8,
        a_value_param: *const i8,
        a_code_location: *mut CodeLocation,
        fixture_class_id: *const rt::c_void,
        factory: *mut TestFactoryBase,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).test_suite_name, a_test_suite_name);
        <basic_string<i8>>::construct_move(&raw mut (*this).name, a_name);
        (*this).type_param = ConstUniquePtr::<basic_string<i8>>::with_p(if !a_type_param.is_null() {
            let p = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(p, a_type_param, rt::zeroed!(allocator<i8>));
            p
        } else {
            std::ptr::null_mut::<basic_string<i8>>()
        });
        (*this).value_param = ConstUniquePtr::<basic_string<i8>>::with_p(if !a_value_param.is_null() {
            let p = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(p, a_value_param, rt::zeroed!(allocator<i8>));
            p
        } else {
            std::ptr::null_mut::<basic_string<i8>>()
        });
        CodeLocation::construct_move(&raw mut (*this).location, a_code_location);
        (*this).fixture_class_id = fixture_class_id;
        (*this).should_run = false;
        (*this).is_disabled = false;
        (*this).matches_filter = false;
        (*this).is_in_another_shard = false;
        (*this).factory = factory;
        TestResult::construct(&raw mut (*this).result);
    }

    /// Destructs a TestInfo object.  This function is not virtual, so
    /// don't inherit from TestInfo.
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).factory.is_null() {
            ((**((*this).factory as *const *const TestFactoryBaseVtable)).delete)((*this).factory);
        }
        TestResult::destroy(&raw mut (*this).result);
        CodeLocation::destroy(&raw mut (*this).location);
        ConstUniquePtr::<basic_string<i8>>::destroy_3(&raw mut (*this).value_param);
        ConstUniquePtr::<basic_string<i8>>::destroy_3(&raw mut (*this).type_param);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        <basic_string<i8>>::destroy(&raw mut (*this).test_suite_name);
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
    test_suite_name: *mut basic_string<i8>,
    name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    code_location: *mut CodeLocation,
    fixture_class_id: *const rt::c_void,
    set_up_tc: Option<unsafe fn()>,
    tear_down_tc: Option<unsafe fn()>,
    factory: *mut TestFactoryBase,
) -> *mut TestInfo {
    let test_info: *mut TestInfo = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, CodeLocation);
        let p = rt::operator_new(size_of::<TestInfo>()) as *mut TestInfo;
        <basic_string<i8>>::construct_move(t.p(), test_suite_name);
        TestInfo::construct(
            p,
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), name, rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            type_param,
            value_param,
            {
                CodeLocation::construct_move(t_3.p(), code_location);
                t_3.live()
            },
            fixture_class_id,
            factory,
        );
        p
    };
    UnitTestImpl::add_test_info(get_unit_test_impl(), set_up_tc, tear_down_tc, test_info);
    test_info
}

pub unsafe fn report_invalid_test_suite_type(test_suite_name: *const i8, code_location: *const CodeLocation) {
    rt::object!(errors = Message::construct());
    Message::shl_i8_array::<13>(
        Message::shl_i8_array::<68>(
            Message::shl_i8_array::<62>(
                Message::shl_i8_array::<62>(
                    Message::shl_i8_array::<63>(
                        Message::shl_i8_array::<13>(
                            Message::shl_i8_const(
                                Message::shl_i8_array::<32>(
                                    Message::shl_i8_array::<65>(
                                        Message::shl_i8_array::<3>(
                                            Message::shl_i8_const(
                                                Message::shl_i8_array::<38>(
                                                    errors,
                                                    rt::literal(b"Attempted redefinition of test suite \0"),
                                                ),
                                                test_suite_name,
                                            ),
                                            rt::literal(b".\n\0"),
                                        ),
                                        rt::literal(
                                            b"All tests in the same test suite must use the same test fixture\n\0",
                                        ),
                                    ),
                                    rt::literal(b"class.  However, in test suite \0"),
                                ),
                                test_suite_name,
                            ),
                            rt::literal(b", you tried\n\0"),
                        ),
                        rt::literal(b"to define a test using a fixture class different from the one\n\0"),
                    ),
                    rt::literal(b"used earlier. This can happen if the two fixture classes are\n\0"),
                ),
                rt::literal(b"from different namespaces and have the same name. You should\n\0"),
            ),
            rt::literal(b"probably rename one of the classes to put the tests into different\n\0"),
        ),
        rt::literal(b"test suites.\0"),
    );
    {
        rt::temp!(t, GTestLog);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        GTestLog::construct(
            t.p(),
            GTestLogSeverity::GTEST_ERROR,
            c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
            2876,
        );
        print_string(
            print_str(
                print_string(GTestLog::get_stream(t.live()), {
                    format_file_location(
                        t_2.p(),
                        <basic_string<i8>>::c_str(&raw const (*code_location).file),
                        (*code_location).line,
                    );
                    t_2.live()
                }),
                c" ".as_ptr(),
            ),
            {
                Message::get_string(t_3.p(), errors);
                t_3.live()
            },
        );
    }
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
    pub unsafe fn register_parameterized_tests(this: *mut Self) {
        if !(*this).parameterized_tests_registered {
            ParameterizedTestSuiteRegistry::register_tests(&raw mut (*this).parameterized_test_registry);
            TypeParameterizedTestSuiteRegistry::check_for_instantiations(
                &raw mut (*this).type_parameterized_test_registry,
            );
            (*this).parameterized_tests_registered = true;
        }
    }
}

impl TestInfo {
    /// Creates the test object, runs it, records its result, and then
    /// deletes it.
    pub unsafe fn run(this: *mut Self) {
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::get_instance()));
        if !(*this).should_run {
            if (*this).is_disabled && (*this).matches_filter {
                ((**(repeater as *const *const TestEventListenerVtable)).on_test_disabled)(repeater, this);
            }
            return;
        }
        // Tells UnitTest where to store test result.
        UnitTest::set_current_test_info(UnitTest::get_instance(), this);
        // Notifies the unit test event listeners that a test is about to start.
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_start)(repeater, this);
        TestResult::set_start_timestamp(&raw mut (*this).result, get_time_in_millis());
        let mut timer = Timer::new();
        UnitTest::upon_leaving_g_test(UnitTest::get_instance());
        // Creates the test object.
        let test = handle_exceptions_in_method_if_supported::<TestFactoryBase, *mut Test>(
            (*this).factory,
            rt::MemberFn::new(TestFactoryBase::create_test_by_pointer as unsafe fn(*mut TestFactoryBase) -> *mut Test),
            c"the test fixture's constructor".as_ptr(),
        );
        // Runs the test if the constructor didn't generate a fatal failure or invoke
        // GTEST_SKIP().
        // Note that the object will not be null
        if !Test::has_fatal_failure() && !Test::is_skipped() {
            // This doesn't throw as all user code that can throw are wrapped into
            // exception handling code.
            Test::run(test);
        }
        if !test.is_null() {
            // Deletes the test object.
            UnitTest::upon_leaving_g_test(UnitTest::get_instance());
            handle_exceptions_in_method_if_supported_void::<Test>(
                test,
                rt::MemberFn::new(Test::delete_self_ as unsafe fn(*mut Test)),
                c"the test fixture's destructor".as_ptr(),
            );
        }
        TestResult::set_elapsed_time(&raw mut (*this).result, Timer::elapsed(&raw mut timer));
        // Notifies the unit test event listener that a test has just finished.
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_end)(repeater, this);
        // Tells UnitTest to stop associating assertion results to this
        // test.
        UnitTest::set_current_test_info(UnitTest::get_instance(), std::ptr::null_mut::<Self>());
    }

    /// Skip and records the test result for this object.
    /// Skip and records a skipped test result for this object.
    pub unsafe fn skip(this: *mut Self) {
        if !(*this).should_run {
            return;
        }
        UnitTest::set_current_test_info(UnitTest::get_instance(), this);
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::get_instance()));
        // Notifies the unit test event listeners that a test is about to start.
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_start)(repeater, this);
        rt::object!(
            test_part_result = TestPartResult::construct(
                TestPartResultType::Skip,
                basic_string_view::<i8, CharTraitsI8>::from_s(Self::file(this)),
                Self::line(this),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData
                }
            )
        );
        let object = UnitTestImpl::get_test_part_result_reporter_for_current_thread(get_unit_test_impl());
        ((**(object as *const *const TestPartResultReporterInterfaceVtable)).report_test_part_result)(
            object,
            test_part_result,
        );
        // Notifies the unit test event listener that a test has just finished.
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_end)(repeater, this);
        UnitTest::set_current_test_info(UnitTest::get_instance(), std::ptr::null_mut::<Self>());
    }
}

impl TestSuite {
    // class TestSuite

    /// Gets the number of successful tests in this test suite.
    pub unsafe fn successful_test_count(this: *const Self) -> i32 {
        count_if::<TestInfo>(&raw const (*this).test_info_list, Some(Self::test_passed))
    }

    /// Gets the number of skipped tests in this test suite.
    /// Gets the number of successful tests in this test suite.
    pub unsafe fn skipped_test_count(this: *const Self) -> i32 {
        count_if::<TestInfo>(&raw const (*this).test_info_list, Some(Self::test_skipped))
    }

    /// Gets the number of failed tests in this test suite.
    pub unsafe fn failed_test_count(this: *const Self) -> i32 {
        count_if::<TestInfo>(&raw const (*this).test_info_list, Some(Self::test_failed))
    }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(this: *const Self) -> i32 {
        count_if::<TestInfo>(&raw const (*this).test_info_list, Some(Self::test_reportable_disabled))
    }

    /// Gets the number of disabled tests in this test suite.
    pub unsafe fn disabled_test_count(this: *const Self) -> i32 {
        count_if::<TestInfo>(&raw const (*this).test_info_list, Some(Self::test_disabled))
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(this: *const Self) -> i32 {
        count_if::<TestInfo>(&raw const (*this).test_info_list, Some(Self::test_reportable))
    }

    /// Get the number of tests in this test suite that should run.
    pub unsafe fn test_to_run_count(this: *const Self) -> i32 {
        count_if::<TestInfo>(&raw const (*this).test_info_list, Some(Self::should_run_test))
    }

    /// Gets the number of all tests in this test suite.
    /// Gets the number of all tests.
    pub unsafe fn total_test_count(this: *const Self) -> i32 {
        VectorTestInfoPtrAllocator_2::size(&raw const (*this).test_info_list) as i32
    }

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
        this: *mut Self,
        a_name: *const basic_string<i8>,
        a_type_param: *const i8,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
    ) {
        (*this).vptr = &raw const TEST_SUITE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, a_name);
        (*this).type_param = ConstUniquePtr::<basic_string<i8>>::with_p(if !a_type_param.is_null() {
            let p = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(p, a_type_param, rt::zeroed!(allocator<i8>));
            p
        } else {
            std::ptr::null_mut::<basic_string<i8>>()
        });
        (*this).test_info_list = VectorTestInfoPtrAllocator_2::new();
        (*this).test_indices = VectorI32Allocator::new();
        (*this).set_up_tc = set_up_tc;
        (*this).tear_down_tc = tear_down_tc;
        (*this).should_run = false;
        (*this).start_timestamp = 0;
        (*this).elapsed_time = 0;
        TestResult::construct(&raw mut (*this).ad_hoc_test_result);
    }

    /// Destructor of TestSuite.
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const TEST_SUITE_VTABLE.0.0.slots as *const rt::Table;
        // Deletes every Test in the collection.
        for_each::<TestInfo>(&raw const (*this).test_info_list, Some(delete_test_info));
        TestResult::destroy(&raw mut (*this).ad_hoc_test_result);
        VectorI32Allocator::destroy(&raw mut (*this).test_indices);
        VectorTestInfoPtrAllocator_2::destroy(&raw mut (*this).test_info_list);
        ConstUniquePtr::<basic_string<i8>>::destroy_3(&raw mut (*this).type_param);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }

    /// Returns the i-th test among all the tests. i can range from 0 to
    /// total_test_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_test_info(this: *const Self, i: i32) -> *const TestInfo {
        let index = get_element_or(&raw const (*this).test_indices, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestInfo>()
        } else {
            *VectorTestInfoPtrAllocator_2::index_const(&raw const (*this).test_info_list, index as usize)
        }
    }

    /// Returns the i-th test among all the tests. i can range from 0 to
    /// total_test_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_mutable_test_info(this: *mut Self, i: i32) -> *mut TestInfo {
        let index = get_element_or(&raw const (*this).test_indices, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestInfo>()
        } else {
            *VectorTestInfoPtrAllocator_2::index(&raw mut (*this).test_info_list, index as usize)
        }
    }

    /// Adds a TestInfo to this test suite.  Will delete the TestInfo upon
    /// destruction of the TestSuite object.
    /// Adds a test to this test suite.  Will delete the test upon
    /// destruction of the TestSuite object.
    pub unsafe fn add_test_info(this: *mut Self, test_info: *mut TestInfo) {
        VectorTestInfoPtrAllocator_2::push_back(&raw mut (*this).test_info_list, test_info);
        VectorI32Allocator::push_back_move_move(
            &raw mut (*this).test_indices,
            VectorI32Allocator::size(&raw const (*this).test_indices) as i32,
        );
    }

    /// Runs every test in this TestSuite.
    pub unsafe fn run(this: *mut Self) {
        if !(*this).should_run {
            return;
        }
        UnitTest::set_current_test_suite(UnitTest::get_instance(), this);
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::get_instance()));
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
        stable_sort::<__wrap_iter<*mut *mut TestInfo>, TestSuiteRunClosure, 128>(
            VectorTestInfoPtrAllocator_2::begin(&raw mut (*this).test_info_list),
            VectorTestInfoPtrAllocator_2::end(&raw mut (*this).test_info_list),
            TestSuiteRunClosure { _empty: 0 },
        );
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_suite_start)(repeater, this);
        //  Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListenerVtable)).on_test_case_start)(repeater, this);
        UnitTest::upon_leaving_g_test(UnitTest::get_instance());
        handle_exceptions_in_method_if_supported_void::<Self>(
            this,
            rt::MemberFn::new(Self::run_set_up_test_suite as unsafe fn(*mut Self)),
            c"SetUpTestSuite()".as_ptr(),
        );
        let skip_all =
            TestResult::failed(Self::ad_hoc_test_result(this)) || TestResult::skipped(Self::ad_hoc_test_result(this));
        (*this).start_timestamp = get_time_in_millis();
        let mut timer = Timer::new();
        let mut i: i32 = 0;
        while i < Self::total_test_count(this) {
            if skip_all {
                TestInfo::skip(Self::get_mutable_test_info(this, i));
            } else {
                TestInfo::run(Self::get_mutable_test_info(this, i));
            }
            if *FLAGS_GTEST_FAIL_FAST.p() && TestResult::failed(TestInfo::result(Self::get_mutable_test_info(this, i)))
            {
                let mut j = i + 1;
                while j < Self::total_test_count(this) {
                    TestInfo::skip(Self::get_mutable_test_info(this, j));
                    j += 1;
                }
                break;
            }
            i += 1;
        }
        (*this).elapsed_time = Timer::elapsed(&raw mut timer);
        UnitTest::upon_leaving_g_test(UnitTest::get_instance());
        handle_exceptions_in_method_if_supported_void::<Self>(
            this,
            rt::MemberFn::new(Self::run_tear_down_test_suite as unsafe fn(*mut Self)),
            c"TearDownTestSuite()".as_ptr(),
        );
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_suite_end)(repeater, this);
        //  Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListenerVtable)).on_test_case_end)(repeater, this);
        UnitTest::set_current_test_suite(UnitTest::get_instance(), std::ptr::null_mut::<Self>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuiteRunClosure {
    pub _empty: u8,
}

impl TestSuiteRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const TestInfo, b: *const TestInfo) -> bool {
        let result = strcmp(TestInfo::file(a), TestInfo::file(b));
        if result != 0 {
            return result < 0;
        }
        TestInfo::line(a) < TestInfo::line(b)
    }
}

impl fuzzer::Call<TestInfo> for TestSuiteRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const TestInfo, b: *const TestInfo) -> bool {
        TestSuiteRunClosure::call(this, a, b)
    }
}

impl TestSuite {
    /// Skips the execution of tests under this TestSuite
    /// Skips all tests under this TestSuite.
    pub unsafe fn skip(this: *mut Self) {
        if !(*this).should_run {
            return;
        }
        UnitTest::set_current_test_suite(UnitTest::get_instance(), this);
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::get_instance()));
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_suite_start)(repeater, this);
        //  Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListenerVtable)).on_test_case_start)(repeater, this);
        let mut i: i32 = 0;
        while i < Self::total_test_count(this) {
            TestInfo::skip(Self::get_mutable_test_info(this, i));
            i += 1;
        }
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_suite_end)(repeater, this);
        // Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListenerVtable)).on_test_case_end)(repeater, this);
        UnitTest::set_current_test_suite(UnitTest::get_instance(), std::ptr::null_mut::<Self>());
    }

    /// Clears the results of all tests in this test suite.
    pub unsafe fn clear_result(this: *mut Self) {
        TestResult::clear(&raw mut (*this).ad_hoc_test_result);
        for_each::<TestInfo>(&raw const (*this).test_info_list, Some(TestInfo::clear_test_result));
    }

    /// Shuffles the tests in this test suite.
    pub unsafe fn shuffle_tests(this: *mut Self, random: *mut Random) {
        shuffle(random, &raw mut (*this).test_indices);
    }

    /// Restores the test order to before the first shuffle.
    pub unsafe fn unshuffle_tests(this: *mut Self) {
        let mut i: usize = 0;
        while i < VectorI32Allocator::size(&raw const (*this).test_indices) {
            *VectorI32Allocator::index(&raw mut (*this).test_indices, i) = i as i32;
            i += 1;
        }
    }
}

/// Formats a countable noun.  Depending on its quantity, either the
/// singular form or the plural form is used. e.g.
///
/// format_countable_noun(1, "formula", "formuli") returns "1 formula".
/// format_countable_noun(5, "book", "books") returns "5 books".
pub unsafe fn format_countable_noun(
    ret: *mut basic_string<i8>,
    count: i32,
    singular_form: *const i8,
    plural_form: *const i8,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                streamable_to_string::<i32>(t.p(), &raw const count);
                t.live()
            },
            c" ".as_ptr(),
        );
        add_move_str(ret, t_2.live(), if count == 1 { singular_form } else { plural_form });
    }
}

/// Formats the count of tests.
pub unsafe fn format_test_count(ret: *mut basic_string<i8>, test_count: i32) {
    format_countable_noun(ret, test_count, c"test".as_ptr(), c"tests".as_ptr());
}

/// Formats the count of test suites.
pub unsafe fn format_test_suite_count(ret: *mut basic_string<i8>, test_suite_count: i32) {
    format_countable_noun(ret, test_suite_count, c"test suite".as_ptr(), c"test suites".as_ptr());
}

/// Converts a TestPartResult::Type enum to human-friendly string
/// representation.  Both NonFatalFailure and FatalFailure are translated
/// to "Failure", as the user usually doesn't care about the difference
/// between the two when viewing the test result.
pub unsafe fn test_part_result_type_to_string(type_: TestPartResultType) -> *const i8 {
    match type_ {
        TestPartResultType::Skip => c"Skipped\n".as_ptr(),
        TestPartResultType::Success => c"Success".as_ptr(),
        TestPartResultType::NonFatalFailure | TestPartResultType::FatalFailure => c"Failure\n".as_ptr(),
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
pub unsafe fn print_test_part_result_to_string(ret: *mut basic_string<i8>, test_part_result: *const TestPartResult) {
    {
        rt::temp!(t, Message);
        rt::temp!(t_2, basic_string<i8>);
        Message::construct(t.p());
        Message::get_string(
            ret,
            Message::shl_i8_const(
                Message::shl_i8_const(
                    Message::shl_i8_array::<2>(
                        Message::shl_string(t.live(), {
                            format_file_location(
                                t_2.p(),
                                TestPartResult::file_name(test_part_result),
                                TestPartResult::line_number(test_part_result),
                            );
                            t_2.live()
                        }),
                        rt::literal(b" \0"),
                    ),
                    test_part_result_type_to_string(TestPartResult::type_(test_part_result)),
                ),
                TestPartResult::message(test_part_result),
            ),
        );
    }
}

/// Prints a TestPartResult.
pub unsafe fn print_test_part_result(test_part_result: *const TestPartResult) {
    rt::object!(basic_string<i8>, result = print_test_part_result_to_string(test_part_result));
    rt::printf(c"%s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(result)));
    fflush(*stdout.p());
}

/// Returns the ANSI color code for the given color. GTestColor::kDefault is
/// an invalid input.
pub unsafe fn get_ansi_color_code(color: GTestColor) -> *const i8 {
    match color {
        GTestColor::Red => c"1".as_ptr(),
        GTestColor::Green => c"2".as_ptr(),
        GTestColor::Yellow => c"3".as_ptr(),
        _ => c"9".as_ptr(),
    }
}

/// Returns true if and only if Google Test should use colors in the output.
pub unsafe fn should_use_color(stdout_is_tty: bool) -> bool {
    rt::object!(basic_string<i8>, c = <basic_string<i8>>::construct_copy(FLAGS_GTEST_COLOR.p()));
    let gtest_color = <basic_string<i8>>::c_str(c);
    if String::case_insensitive_c_string_equals(gtest_color, c"auto".as_ptr()) {
        // On non-Windows platforms, we rely on the TERM variable.
        let term = get_env(c"TERM".as_ptr());
        let term_supports_color: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            !term.is_null()
                && (String::c_string_equals(term, c"xterm".as_ptr())
                    || String::c_string_equals(term, c"xterm-color".as_ptr())
                    || String::c_string_equals(term, c"xterm-ghostty".as_ptr())
                    || String::c_string_equals(term, c"xterm-kitty".as_ptr())
                    || String::c_string_equals(term, c"alacritty".as_ptr())
                    || String::c_string_equals(term, c"screen".as_ptr())
                    || String::c_string_equals(term, c"tmux".as_ptr())
                    || String::c_string_equals(term, c"rxvt-unicode".as_ptr())
                    || String::c_string_equals(term, c"linux".as_ptr())
                    || String::c_string_equals(term, c"cygwin".as_ptr())
                    || String::ends_with_case_insensitive(
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), term, rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                c"-256color".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    ))
        };
        return stdout_is_tty && term_supports_color;
    }
    String::case_insensitive_c_string_equals(gtest_color, c"yes".as_ptr())
        || String::case_insensitive_c_string_equals(gtest_color, c"true".as_ptr())
        || String::case_insensitive_c_string_equals(gtest_color, c"t".as_ptr())
        || String::c_string_equals(gtest_color, c"1".as_ptr())
}

// Helpers for printing colored strings to stdout. Note that on Windows, we
// cannot simply emit special characters and have the terminal change colors.
// This routine must actually emit the characters rather than return a string
// that would be colored when printed, as can be done on Linux.

pub unsafe fn colored_printf(color: GTestColor, fmt: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    // We don't condition this on GTEST_HAS_FILE_SYSTEM because we still need
    // to be able to detect terminal I/O regardless.
    if IN_COLOR_MODE_GUARD.begin() {
        *IN_COLOR_MODE.start() = should_use_color(is_atty(file_no(*stdout.p())) != 0);
        IN_COLOR_MODE_GUARD.end();
    }
    let use_color = *IN_COLOR_MODE.p() && !matches!(color, GTestColor::Default);
    if !use_color {
        vprintf(fmt, &raw mut args as *mut __va_list_tag);
        return;
    }
    rt::printf(c"\x1b[0;3%sm".as_ptr(), rt::va!(get_ansi_color_code(color)));
    vprintf(fmt, &raw mut args as *mut __va_list_tag);
    rt::printf(c"\x1b[m".as_ptr(), rt::va!()); // Resets the terminal to default.
}

pub static IN_COLOR_MODE: rt::Late<bool> = rt::Late::zeroed();

pub static IN_COLOR_MODE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Text printed in Google Test's text output and --gtest_list_tests
/// output to label the type parameter and value parameter for a test.
pub static TYPE_PARAM_LABEL: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"TypeParam"));

pub static VALUE_PARAM_LABEL: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"GetParam()"));

pub unsafe fn print_full_test_comment_if_present(test_info: *const TestInfo) {
    let type_param = TestInfo::type_param(test_info);
    let value_param = TestInfo::value_param(test_info);
    if !type_param.is_null() || !value_param.is_null() {
        rt::printf(c", where ".as_ptr(), rt::va!());
        if !type_param.is_null() {
            rt::printf(c"%s = %s".as_ptr(), rt::va!(TYPE_PARAM_LABEL.p() as *const i8, type_param));
            if !value_param.is_null() {
                rt::printf(c" and ".as_ptr(), rt::va!());
            }
        }
        if !value_param.is_null() {
            rt::printf(c"%s = %s".as_ptr(), rt::va!(VALUE_PARAM_LABEL.p() as *const i8, value_param));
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

impl PrettyUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestEventListener::destroy(this as *mut TestEventListener); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.base.vptr = &raw const PRETTY_UNIT_TEST_RESULT_PRINTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn print_test_name(test_suite: *const i8, test: *const i8) {
        rt::printf(c"%s.%s".as_ptr(), rt::va!(test_suite, test));
    }

    /// The following methods override what's in the TestEventListener class.
    #[inline]
    pub unsafe fn on_test_program_start(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_environments_set_up_end(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_end(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_test_program_end(this: *mut Self, p1: *const UnitTest) {}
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
        type_info: std::ptr::null(),
        slots: PrettyUnitTestResultPrinterVtable {
            destroy: PrettyUnitTestResultPrinter::destroy,
            delete: |p0| unsafe {
                PrettyUnitTestResultPrinter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: PrettyUnitTestResultPrinter::on_test_program_start,
            on_test_iteration_start: PrettyUnitTestResultPrinter::on_test_iteration_start,
            on_environments_set_up_start: PrettyUnitTestResultPrinter::on_environments_set_up_start,
            on_environments_set_up_end: PrettyUnitTestResultPrinter::on_environments_set_up_end,
            on_test_suite_start: |p0, p1| unsafe {
                TestEventListener::on_test_suite_start(p0 as *mut TestEventListener, p1)
            },
            on_test_case_start: PrettyUnitTestResultPrinter::on_test_case_start,
            on_test_start: PrettyUnitTestResultPrinter::on_test_start,
            on_test_disabled: PrettyUnitTestResultPrinter::on_test_disabled,
            on_test_part_result: PrettyUnitTestResultPrinter::on_test_part_result,
            on_test_end: PrettyUnitTestResultPrinter::on_test_end,
            on_test_suite_end: |p0, p1| unsafe {
                TestEventListener::on_test_suite_end(p0 as *mut TestEventListener, p1)
            },
            on_test_case_end: PrettyUnitTestResultPrinter::on_test_case_end,
            on_environments_tear_down_start: PrettyUnitTestResultPrinter::on_environments_tear_down_start,
            on_environments_tear_down_end: PrettyUnitTestResultPrinter::on_environments_tear_down_end,
            on_test_iteration_end: PrettyUnitTestResultPrinter::on_test_iteration_end,
            on_test_program_end: PrettyUnitTestResultPrinter::on_test_program_end,
        },
    },));

impl PrettyUnitTestResultPrinter {
    /// Fired before each iteration of tests starts.
    pub unsafe fn on_test_iteration_start(this: *mut Self, unit_test: *const UnitTest, iteration: i32) {
        if *FLAGS_GTEST_REPEAT.p() != 1 {
            rt::printf(c"\nRepeating all tests (iteration %d) . . .\n\n".as_ptr(), rt::va!(iteration.wrapping_add(1)));
        }
        rt::object!(basic_string<i8>, f = <basic_string<i8>>::construct_copy(FLAGS_GTEST_FILTER.p()));
        let filter = <basic_string<i8>>::c_str(f);
        // Prints the filter if it's not *.  This reminds the user that some
        // tests may be skipped.
        if !String::c_string_equals(filter, UNIVERSAL_FILTER.p() as *const i8) {
            colored_printf(
                GTestColor::Yellow,
                c"Note: %s filter = %s\n".as_ptr(),
                rt::va!(c"Google Test".as_ptr(), filter),
            );
        }
        if should_shard(false) {
            let shard_index = *FLAGS_GTEST_SHARD_INDEX.p();
            colored_printf(
                GTestColor::Yellow,
                c"Note: This is test shard %d of %d.\n".as_ptr(),
                rt::va!(shard_index.wrapping_add(1), *FLAGS_GTEST_TOTAL_SHARDS.p()),
            );
        }
        if *FLAGS_GTEST_SHUFFLE.p() {
            colored_printf(
                GTestColor::Yellow,
                c"Note: Randomizing tests' orders with a seed of %d .\n".as_ptr(),
                rt::va!(UnitTest::random_seed(unit_test)),
            );
        }
        colored_printf(GTestColor::Green, c"[==========] ".as_ptr(), rt::va!());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"Running %s from %s.\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str({
                        format_test_count(t.p(), UnitTest::test_to_run_count(unit_test));
                        t.live()
                    }),
                    <basic_string<i8>>::c_str({
                        format_test_suite_count(t_2.p(), UnitTest::test_suite_to_run_count(unit_test));
                        t_2.live()
                    })
                ),
            );
        }
        fflush(*stdout.p());
    }

    pub unsafe fn on_environments_set_up_start(this: *mut Self, p1: *const UnitTest) {
        colored_printf(GTestColor::Green, c"[----------] ".as_ptr(), rt::va!());
        rt::printf(c"Global test environment set-up.\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    pub unsafe fn on_test_case_start(this: *mut Self, test_case: *const TestSuite) {
        rt::object!(
            basic_string<i8>,
            counts =
                format_countable_noun(TestSuite::test_to_run_count(test_case), c"test".as_ptr(), c"tests".as_ptr())
        );
        colored_printf(GTestColor::Green, c"[----------] ".as_ptr(), rt::va!());
        rt::printf(c"%s from %s".as_ptr(), rt::va!(<basic_string<i8>>::c_str(counts), TestSuite::name(test_case)));
        if TestSuite::type_param(test_case).is_null() {
            rt::printf(c"\n".as_ptr(), rt::va!());
        } else {
            rt::printf(
                c", where %s = %s\n".as_ptr(),
                rt::va!(TYPE_PARAM_LABEL.p() as *const i8, TestSuite::type_param(test_case)),
            );
        }
        fflush(*stdout.p());
    }

    pub unsafe fn on_test_start(this: *mut Self, test_info: *const TestInfo) {
        colored_printf(GTestColor::Green, c"[ RUN      ] ".as_ptr(), rt::va!());
        Self::print_test_name(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
        rt::printf(c"\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    pub unsafe fn on_test_disabled(this: *mut Self, test_info: *const TestInfo) {
        colored_printf(GTestColor::Yellow, c"[ DISABLED ] ".as_ptr(), rt::va!());
        Self::print_test_name(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
        rt::printf(c"\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    /// Called after an assertion failure.
    pub unsafe fn on_test_part_result(this: *mut Self, result: *const TestPartResult) {
        match TestPartResult::type_(result) {
            // If the test part succeeded, we don't need to do anything.
            TestPartResultType::Success => {}
            _ => {
                // Print failure message from the assertion
                // (e.g. expected this and got that).
                print_test_part_result(result);
                fflush(*stdout.p());
            }
        }
    }

    pub unsafe fn on_test_end(this: *mut Self, test_info: *const TestInfo) {
        if TestResult::passed(TestInfo::result(test_info)) {
            colored_printf(GTestColor::Green, c"[       OK ] ".as_ptr(), rt::va!());
        } else if TestResult::skipped(TestInfo::result(test_info)) {
            colored_printf(GTestColor::Green, c"[  SKIPPED ] ".as_ptr(), rt::va!());
        } else {
            colored_printf(GTestColor::Red, c"[  FAILED  ] ".as_ptr(), rt::va!());
        }
        Self::print_test_name(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
        if TestResult::failed(TestInfo::result(test_info)) {
            print_full_test_comment_if_present(test_info);
        }
        if *FLAGS_GTEST_PRINT_TIME.p() {
            {
                let mut t = rt::room!(isize);
                rt::temp!(t_2, basic_string<i8>);
                rt::printf(
                    c" (%s ms)\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str({
                        streamable_to_string::<isize>(t_2.p(), {
                            t = TestResult::elapsed_time(TestInfo::result(test_info));
                            &raw const t
                        });
                        t_2.live()
                    })),
                );
            }
        } else {
            rt::printf(c"\n".as_ptr(), rt::va!());
        }
        fflush(*stdout.p());
    }

    pub unsafe fn on_test_case_end(this: *mut Self, test_case: *const TestSuite) {
        if !*FLAGS_GTEST_PRINT_TIME.p() {
            return;
        }
        rt::object!(
            basic_string<i8>,
            counts =
                format_countable_noun(TestSuite::test_to_run_count(test_case), c"test".as_ptr(), c"tests".as_ptr())
        );
        colored_printf(GTestColor::Green, c"[----------] ".as_ptr(), rt::va!());
        {
            let mut t = rt::room!(isize);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"%s from %s (%s ms total)\n\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(counts),
                    TestSuite::name(test_case),
                    <basic_string<i8>>::c_str({
                        streamable_to_string::<isize>(t_2.p(), {
                            t = TestSuite::elapsed_time(test_case);
                            &raw const t
                        });
                        t_2.live()
                    })
                ),
            );
        }
        fflush(*stdout.p());
    }

    pub unsafe fn on_environments_tear_down_start(this: *mut Self, p1: *const UnitTest) {
        colored_printf(GTestColor::Green, c"[----------] ".as_ptr(), rt::va!());
        rt::printf(c"Global test environment tear-down\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    /// Internal helper for printing the list of failed tests.
    pub unsafe fn print_failed_tests(unit_test: *const UnitTest) {
        let failed_test_count = UnitTest::failed_test_count(unit_test);
        colored_printf(GTestColor::Red, c"[  FAILED  ] ".as_ptr(), rt::va!());
        {
            rt::temp!(t, basic_string<i8>);
            rt::printf(
                c"%s, listed below:\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    format_test_count(t.p(), failed_test_count);
                    t.live()
                })),
            );
        }
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            'next: {
                let test_suite = UnitTest::get_test_suite(unit_test, i);
                if !TestSuite::should_run(test_suite) || TestSuite::failed_test_count(test_suite) == 0 {
                    break 'next;
                }
                let mut j: i32 = 0;
                while j < TestSuite::total_test_count(test_suite) {
                    'next2: {
                        let test_info = TestSuite::get_test_info(test_suite, j);
                        if !TestInfo::should_run(test_info) || !TestResult::failed(TestInfo::result(test_info)) {
                            break 'next2;
                        }
                        colored_printf(GTestColor::Red, c"[  FAILED  ] ".as_ptr(), rt::va!());
                        rt::printf(c"%s.%s".as_ptr(), rt::va!(TestSuite::name(test_suite), TestInfo::name(test_info)));
                        print_full_test_comment_if_present(test_info);
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        rt::printf(
            c"\n%2d FAILED %s\n".as_ptr(),
            rt::va!(failed_test_count, if failed_test_count == 1 { c"TEST".as_ptr() } else { c"TESTS".as_ptr() }),
        );
    }

    /// Internal helper for printing the list of test suite failures not covered by
    /// print_failed_tests.
    pub unsafe fn print_failed_test_suites(unit_test: *const UnitTest) {
        let mut suite_failure_count: i32 = 0;
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            'next: {
                let test_suite = UnitTest::get_test_suite(unit_test, i);
                if !TestSuite::should_run(test_suite) {
                    break 'next;
                }
                if TestResult::failed(TestSuite::ad_hoc_test_result(test_suite)) {
                    colored_printf(GTestColor::Red, c"[  FAILED  ] ".as_ptr(), rt::va!());
                    rt::printf(
                        c"%s: SetUpTestSuite or TearDownTestSuite\n".as_ptr(),
                        rt::va!(TestSuite::name(test_suite)),
                    );
                    suite_failure_count = suite_failure_count.wrapping_add(1);
                }
            }
            i += 1;
        }
        if suite_failure_count > 0 {
            rt::printf(
                c"\n%2d FAILED TEST %s\n".as_ptr(),
                rt::va!(
                    suite_failure_count,
                    if suite_failure_count == 1 { c"SUITE".as_ptr() } else { c"SUITES".as_ptr() }
                ),
            );
        }
    }

    /// Internal helper for printing the list of skipped tests.
    pub unsafe fn print_skipped_tests(unit_test: *const UnitTest) {
        let skipped_test_count = UnitTest::skipped_test_count(unit_test);
        if skipped_test_count == 0 {
            return;
        }
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            'next: {
                let test_suite = UnitTest::get_test_suite(unit_test, i);
                if !TestSuite::should_run(test_suite) || TestSuite::skipped_test_count(test_suite) == 0 {
                    break 'next;
                }
                let mut j: i32 = 0;
                while j < TestSuite::total_test_count(test_suite) {
                    'next2: {
                        let test_info = TestSuite::get_test_info(test_suite, j);
                        if !TestInfo::should_run(test_info) || !TestResult::skipped(TestInfo::result(test_info)) {
                            break 'next2;
                        }
                        colored_printf(GTestColor::Green, c"[  SKIPPED ] ".as_ptr(), rt::va!());
                        rt::printf(c"%s.%s".as_ptr(), rt::va!(TestSuite::name(test_suite), TestInfo::name(test_info)));
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                    j += 1;
                }
            }
            i += 1;
        }
    }

    pub unsafe fn on_test_iteration_end(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        colored_printf(GTestColor::Green, c"[==========] ".as_ptr(), rt::va!());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"%s from %s ran.".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str({
                        format_test_count(t.p(), UnitTest::test_to_run_count(unit_test));
                        t.live()
                    }),
                    <basic_string<i8>>::c_str({
                        format_test_suite_count(t_2.p(), UnitTest::test_suite_to_run_count(unit_test));
                        t_2.live()
                    })
                ),
            );
        }
        if *FLAGS_GTEST_PRINT_TIME.p() {
            {
                let mut t = rt::room!(isize);
                rt::temp!(t_2, basic_string<i8>);
                rt::printf(
                    c" (%s ms total)".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str({
                        streamable_to_string::<isize>(t_2.p(), {
                            t = UnitTest::elapsed_time(unit_test);
                            &raw const t
                        });
                        t_2.live()
                    })),
                );
            }
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        colored_printf(GTestColor::Green, c"[  PASSED  ] ".as_ptr(), rt::va!());
        {
            rt::temp!(t, basic_string<i8>);
            rt::printf(
                c"%s.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    format_test_count(t.p(), UnitTest::successful_test_count(unit_test));
                    t.live()
                })),
            );
        }
        let skipped_test_count = UnitTest::skipped_test_count(unit_test);
        if skipped_test_count > 0 {
            colored_printf(GTestColor::Green, c"[  SKIPPED ] ".as_ptr(), rt::va!());
            {
                rt::temp!(t, basic_string<i8>);
                rt::printf(
                    c"%s, listed below:\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str({
                        format_test_count(t.p(), skipped_test_count);
                        t.live()
                    })),
                );
            }
            Self::print_skipped_tests(unit_test);
        }
        if !UnitTest::passed(unit_test) {
            Self::print_failed_tests(unit_test);
            Self::print_failed_test_suites(unit_test);
        }
        let num_disabled = UnitTest::reportable_disabled_test_count(unit_test);
        if num_disabled != 0 && !*FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() {
            if UnitTest::passed(unit_test) {
                rt::printf(c"\n".as_ptr(), rt::va!()); // Add a spacer if no FAILURE banner is displayed.
            }
            colored_printf(
                GTestColor::Yellow,
                c"  YOU HAVE %d DISABLED %s\n\n".as_ptr(),
                rt::va!(num_disabled, if num_disabled == 1 { c"TEST".as_ptr() } else { c"TESTS".as_ptr() }),
            );
        }
        // Ensure that Google Test output is printed before, e.g., heapchecker output.
        fflush(*stdout.p());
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

impl BriefUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestEventListener::destroy(this as *mut TestEventListener); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.base.vptr = &raw const BRIEF_UNIT_TEST_RESULT_PRINTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn print_test_name(test_suite: *const i8, test: *const i8) {
        rt::printf(c"%s.%s".as_ptr(), rt::va!(test_suite, test));
    }

    /// The following methods override what's in the TestEventListener class.
    #[inline]
    pub unsafe fn on_test_program_start(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_test_iteration_start(this: *mut Self, p1: *const UnitTest, p2: i32) {}

    #[inline]
    pub unsafe fn on_environments_set_up_start(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_environments_set_up_end(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_test_case_start(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn on_test_start(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn on_test_disabled(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn on_test_case_end(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_start(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_end(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_test_program_end(this: *mut Self, p1: *const UnitTest) {}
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
        type_info: std::ptr::null(),
        slots: BriefUnitTestResultPrinterVtable {
            destroy: BriefUnitTestResultPrinter::destroy,
            delete: |p0| unsafe {
                BriefUnitTestResultPrinter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: BriefUnitTestResultPrinter::on_test_program_start,
            on_test_iteration_start: BriefUnitTestResultPrinter::on_test_iteration_start,
            on_environments_set_up_start: BriefUnitTestResultPrinter::on_environments_set_up_start,
            on_environments_set_up_end: BriefUnitTestResultPrinter::on_environments_set_up_end,
            on_test_suite_start: |p0, p1| unsafe {
                TestEventListener::on_test_suite_start(p0 as *mut TestEventListener, p1)
            },
            on_test_case_start: BriefUnitTestResultPrinter::on_test_case_start,
            on_test_start: BriefUnitTestResultPrinter::on_test_start,
            on_test_disabled: BriefUnitTestResultPrinter::on_test_disabled,
            on_test_part_result: BriefUnitTestResultPrinter::on_test_part_result,
            on_test_end: BriefUnitTestResultPrinter::on_test_end,
            on_test_suite_end: |p0, p1| unsafe {
                TestEventListener::on_test_suite_end(p0 as *mut TestEventListener, p1)
            },
            on_test_case_end: BriefUnitTestResultPrinter::on_test_case_end,
            on_environments_tear_down_start: BriefUnitTestResultPrinter::on_environments_tear_down_start,
            on_environments_tear_down_end: BriefUnitTestResultPrinter::on_environments_tear_down_end,
            on_test_iteration_end: BriefUnitTestResultPrinter::on_test_iteration_end,
            on_test_program_end: BriefUnitTestResultPrinter::on_test_program_end,
        },
    },));

impl BriefUnitTestResultPrinter {
    /// Called after an assertion failure.
    pub unsafe fn on_test_part_result(this: *mut Self, result: *const TestPartResult) {
        match TestPartResult::type_(result) {
            // If the test part succeeded, we don't need to do anything.
            TestPartResultType::Success => {}
            _ => {
                // Print failure message from the assertion
                // (e.g. expected this and got that).
                print_test_part_result(result);
                fflush(*stdout.p());
            }
        }
    }

    pub unsafe fn on_test_end(this: *mut Self, test_info: *const TestInfo) {
        if TestResult::failed(TestInfo::result(test_info)) {
            colored_printf(GTestColor::Red, c"[  FAILED  ] ".as_ptr(), rt::va!());
            Self::print_test_name(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
            print_full_test_comment_if_present(test_info);
            if *FLAGS_GTEST_PRINT_TIME.p() {
                {
                    let mut t = rt::room!(isize);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::printf(
                        c" (%s ms)\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
                            streamable_to_string::<isize>(t_2.p(), {
                                t = TestResult::elapsed_time(TestInfo::result(test_info));
                                &raw const t
                            });
                            t_2.live()
                        })),
                    );
                }
            } else {
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
            fflush(*stdout.p());
        }
    }

    pub unsafe fn on_test_iteration_end(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        colored_printf(GTestColor::Green, c"[==========] ".as_ptr(), rt::va!());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"%s from %s ran.".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str({
                        format_test_count(t.p(), UnitTest::test_to_run_count(unit_test));
                        t.live()
                    }),
                    <basic_string<i8>>::c_str({
                        format_test_suite_count(t_2.p(), UnitTest::test_suite_to_run_count(unit_test));
                        t_2.live()
                    })
                ),
            );
        }
        if *FLAGS_GTEST_PRINT_TIME.p() {
            {
                let mut t = rt::room!(isize);
                rt::temp!(t_2, basic_string<i8>);
                rt::printf(
                    c" (%s ms total)".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str({
                        streamable_to_string::<isize>(t_2.p(), {
                            t = UnitTest::elapsed_time(unit_test);
                            &raw const t
                        });
                        t_2.live()
                    })),
                );
            }
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        colored_printf(GTestColor::Green, c"[  PASSED  ] ".as_ptr(), rt::va!());
        {
            rt::temp!(t, basic_string<i8>);
            rt::printf(
                c"%s.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    format_test_count(t.p(), UnitTest::successful_test_count(unit_test));
                    t.live()
                })),
            );
        }
        let skipped_test_count = UnitTest::skipped_test_count(unit_test);
        if skipped_test_count > 0 {
            colored_printf(GTestColor::Green, c"[  SKIPPED ] ".as_ptr(), rt::va!());
            {
                rt::temp!(t, basic_string<i8>);
                rt::printf(
                    c"%s.\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str({
                        format_test_count(t.p(), skipped_test_count);
                        t.live()
                    })),
                );
            }
        }
        let num_disabled = UnitTest::reportable_disabled_test_count(unit_test);
        if num_disabled != 0 && !*FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() {
            if UnitTest::passed(unit_test) {
                rt::printf(c"\n".as_ptr(), rt::va!()); // Add a spacer if no FAILURE banner is displayed.
            }
            colored_printf(
                GTestColor::Yellow,
                c"  YOU HAVE %d DISABLED %s\n\n".as_ptr(),
                rt::va!(num_disabled, if num_disabled == 1 { c"TEST".as_ptr() } else { c"TESTS".as_ptr() }),
            );
        }
        // Ensure that Google Test output is printed before, e.g., heapchecker output.
        fflush(*stdout.p());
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
    pub listeners: VectorTestEventListener,
}

impl TestEventRepeater {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestEventListener::new(),
            forwarding_enabled: true,
            listeners: VectorTestEventListener::new(),
        };
        this.base.vptr = &raw const TEST_EVENT_REPEATER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Controls whether events will be forwarded to listeners. Set to false
    /// in death test child processes.
    #[inline]
    pub unsafe fn forwarding_enabled(this: *const Self) -> bool { (*this).forwarding_enabled }

    #[inline]
    pub unsafe fn set_forwarding_enabled(this: *mut Self, enable: bool) { (*this).forwarding_enabled = enable; }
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
        type_info: std::ptr::null(),
        slots: TestEventRepeaterVtable {
            destroy: TestEventRepeater::destroy,
            delete: |p0| unsafe {
                TestEventRepeater::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: TestEventRepeater::on_test_program_start,
            on_test_iteration_start: TestEventRepeater::on_test_iteration_start,
            on_environments_set_up_start: TestEventRepeater::on_environments_set_up_start,
            on_environments_set_up_end: TestEventRepeater::on_environments_set_up_end,
            on_test_suite_start: TestEventRepeater::on_test_suite_start,
            on_test_case_start: TestEventRepeater::on_test_case_start,
            on_test_start: TestEventRepeater::on_test_start,
            on_test_disabled: TestEventRepeater::on_test_disabled,
            on_test_part_result: TestEventRepeater::on_test_part_result,
            on_test_end: TestEventRepeater::on_test_end,
            on_test_suite_end: TestEventRepeater::on_test_suite_end,
            on_test_case_end: TestEventRepeater::on_test_case_end,
            on_environments_tear_down_start: TestEventRepeater::on_environments_tear_down_start,
            on_environments_tear_down_end: TestEventRepeater::on_environments_tear_down_end,
            on_test_iteration_end: TestEventRepeater::on_test_iteration_end,
            on_test_program_end: TestEventRepeater::on_test_program_end,
        },
    },));

impl TestEventRepeater {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_EVENT_REPEATER_VTABLE.0.0.slots as *const rt::Table;
        for_each::<TestEventListener>(&raw const (*this).listeners, Some(delete_test_event_listener));
        VectorTestEventListener::destroy(&raw mut (*this).listeners);
        TestEventListener::destroy(this as *mut TestEventListener);
    }

    pub unsafe fn append(this: *mut Self, listener: *mut TestEventListener) {
        VectorTestEventListener::push_back(&raw mut (*this).listeners, listener);
    }

    pub unsafe fn release(this: *mut Self, listener: *mut TestEventListener) -> *mut TestEventListener {
        let mut i: usize = 0;
        while i < VectorTestEventListener::size(&raw const (*this).listeners) {
            if *VectorTestEventListener::index(&raw mut (*this).listeners, i) == listener {
                VectorTestEventListener::erase_ptr___wrap_iter(
                    &raw mut (*this).listeners,
                    __wrap_iter::<*const *mut TestEventListener>::from_ptr(
                        VectorTestEventListener::begin(&raw mut (*this).listeners).add(i as i32 as isize),
                    ),
                );
                return listener;
            }
            i += 1;
        }
        std::ptr::null_mut::<TestEventListener>()
    }

    pub unsafe fn on_test_program_start(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_test_program_start)(object, parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_environments_set_up_start(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_environments_set_up_start)(object, parameter);
                i += 1;
            }
        }
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn on_test_case_start(this: *mut Self, parameter: *const TestSuite) {
        //  Legacy API is deprecated but still available

        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_test_case_start)(object, parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_suite_start(this: *mut Self, parameter: *const TestSuite) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_test_suite_start)(object, parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_start(this: *mut Self, parameter: *const TestInfo) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_test_start)(object, parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_disabled(this: *mut Self, parameter: *const TestInfo) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_test_disabled)(object, parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_part_result(this: *mut Self, parameter: *const TestPartResult) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_test_part_result)(object, parameter);
                i += 1;
            }
        }
    }

    pub unsafe fn on_environments_tear_down_start(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_environments_tear_down_start)(
                    object, parameter,
                );
                i += 1;
            }
        }
    }

    pub unsafe fn on_environments_set_up_end(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled {
            let mut i = VectorTestEventListener::size(&raw const (*this).listeners);
            while i != 0 {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i - 1);
                ((**(object as *const *const TestEventListenerVtable)).on_environments_set_up_end)(object, parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_environments_tear_down_end(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled {
            let mut i = VectorTestEventListener::size(&raw const (*this).listeners);
            while i != 0 {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i - 1);
                ((**(object as *const *const TestEventListenerVtable)).on_environments_tear_down_end)(
                    object, parameter,
                );
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_end(this: *mut Self, parameter: *const TestInfo) {
        if (*this).forwarding_enabled {
            let mut i = VectorTestEventListener::size(&raw const (*this).listeners);
            while i != 0 {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i - 1);
                ((**(object as *const *const TestEventListenerVtable)).on_test_end)(object, parameter);
                i -= 1;
            }
        }
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn on_test_case_end(this: *mut Self, parameter: *const TestSuite) {
        //  Legacy API is deprecated but still available

        if (*this).forwarding_enabled {
            let mut i = VectorTestEventListener::size(&raw const (*this).listeners);
            while i != 0 {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i - 1);
                ((**(object as *const *const TestEventListenerVtable)).on_test_case_end)(object, parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_suite_end(this: *mut Self, parameter: *const TestSuite) {
        if (*this).forwarding_enabled {
            let mut i = VectorTestEventListener::size(&raw const (*this).listeners);
            while i != 0 {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i - 1);
                ((**(object as *const *const TestEventListenerVtable)).on_test_suite_end)(object, parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_program_end(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled {
            let mut i = VectorTestEventListener::size(&raw const (*this).listeners);
            while i != 0 {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i - 1);
                ((**(object as *const *const TestEventListenerVtable)).on_test_program_end)(object, parameter);
                i -= 1;
            }
        }
    }

    pub unsafe fn on_test_iteration_start(this: *mut Self, unit_test: *const UnitTest, iteration: i32) {
        if (*this).forwarding_enabled {
            let mut i: usize = 0;
            while i < VectorTestEventListener::size(&raw const (*this).listeners) {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i);
                ((**(object as *const *const TestEventListenerVtable)).on_test_iteration_start)(
                    object, unit_test, iteration,
                );
                i += 1;
            }
        }
    }

    pub unsafe fn on_test_iteration_end(this: *mut Self, unit_test: *const UnitTest, iteration: i32) {
        if (*this).forwarding_enabled {
            let mut i = VectorTestEventListener::size(&raw const (*this).listeners);
            while i > 0 {
                let object = *VectorTestEventListener::index(&raw mut (*this).listeners, i - 1);
                ((**(object as *const *const TestEventListenerVtable)).on_test_iteration_end)(
                    object, unit_test, iteration,
                );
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
    pub output_file: basic_string<i8>,
}

impl XmlUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const XML_UNIT_TEST_RESULT_PRINTER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).output_file);
        EmptyTestEventListener::destroy(this as *mut EmptyTestEventListener);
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
    pub unsafe fn escape_xml_attribute(ret: *mut basic_string<i8>, str_: *const basic_string<i8>) {
        Self::escape_xml(ret, str_, true);
    }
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
    unsafe fn destroy(this: *mut XmlUnitTestResultPrinter) { XmlUnitTestResultPrinter::destroy(this) }
}

pub static XML_UNIT_TEST_RESULT_PRINTER_VTABLE: rt::Const<(rt::VTable<XmlUnitTestResultPrinterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: XmlUnitTestResultPrinterVtable {
            destroy: XmlUnitTestResultPrinter::destroy,
            delete: |p0| unsafe {
                XmlUnitTestResultPrinter::destroy(p0);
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
            on_test_iteration_end: XmlUnitTestResultPrinter::on_test_iteration_end,
            on_test_program_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_program_end(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl XmlUnitTestResultPrinter {
    /// Creates a new XmlUnitTestResultPrinter.
    pub unsafe fn construct(this: *mut Self, output_file: *const i8) {
        *(this as *mut EmptyTestEventListener) = EmptyTestEventListener::new();
        (*this).base.base.vptr = &raw const XML_UNIT_TEST_RESULT_PRINTER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_with_s(&raw mut (*this).output_file, output_file, rt::zeroed!(allocator<i8>));
        if <basic_string<i8>>::empty(&raw const (*this).output_file) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4082,
                );
                print_str(GTestLog::get_stream(t.live()), c"XML output file may not be null".as_ptr());
            }
        }
    }

    /// Called after the unit test ends.
    pub unsafe fn on_test_iteration_end(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        let xmlout = open_file_for_writing(&raw const (*this).output_file);
        rt::object!(stream = basic_stringstream::construct());
        Self::print_xml_unit_test(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            unit_test,
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::fprintf(
                xmlout,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    string_stream_to_string(t.p(), stream);
                    t.live()
                })),
            );
        }
        fclose(xmlout);
    }

    pub unsafe fn list_tests_matching_filter(this: *mut Self, test_suites: *const VectorTestSuite) {
        let xmlout = open_file_for_writing(&raw const (*this).output_file);
        rt::object!(stream = basic_stringstream::construct());
        Self::print_xml_tests_list(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            test_suites,
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::fprintf(
                xmlout,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    string_stream_to_string(t.p(), stream);
                    t.live()
                })),
            );
        }
        fclose(xmlout);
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
    pub unsafe fn escape_xml(ret: *mut basic_string<i8>, str_: *const basic_string<i8>, is_attribute: bool) {
        rt::object!(m = Message::construct());
        let mut i: usize = 0;
        while i < <basic_string<i8>>::size(str_) {
            let ch = *<basic_string<i8>>::index(str_, i);
            match ch as u8 {
                b'<' => {
                    Message::shl_i8_array::<5>(m, rt::literal(b"&lt;\0"));
                }
                b'>' => {
                    Message::shl_i8_array::<5>(m, rt::literal(b"&gt;\0"));
                }
                b'&' => {
                    Message::shl_i8_array::<6>(m, rt::literal(b"&amp;\0"));
                }
                b'\'' => {
                    if is_attribute {
                        Message::shl_i8_array::<7>(m, rt::literal(b"&apos;\0"));
                    } else {
                        Message::shl_2::<i8, CharTraitsI8>(m, 39);
                    }
                }
                b'"' => {
                    if is_attribute {
                        Message::shl_i8_array::<7>(m, rt::literal(b"&quot;\0"));
                    } else {
                        Message::shl_2::<i8, CharTraitsI8>(m, b'"' as i8);
                    }
                }
                _ => {
                    if Self::is_valid_xml_character(ch as u8) {
                        if is_attribute && Self::is_normalizable_whitespace(ch as u8) {
                            {
                                rt::temp!(t, basic_string<i8>);
                                Message::shl_i8_array::<2>(
                                    Message::shl_string(Message::shl_i8_array::<4>(m, rt::literal(b"&#x\0")), {
                                        String::format_byte(t.p(), ch as u8);
                                        t.live()
                                    }),
                                    rt::literal(b";\0"),
                                );
                            }
                        } else {
                            Message::shl_2::<i8, CharTraitsI8>(m, ch);
                        }
                    }
                }
            }
            i += 1;
        }
        Message::get_string(ret, m);
    }

    /// Returns the given string with all characters invalid in XML removed.
    /// Returns the given string with all characters invalid in XML removed.
    /// Currently invalid characters are dropped from the string. An
    /// alternative is to replace them with certain characters such as . or ?.
    pub unsafe fn remove_invalid_xml_characters(ret: *mut basic_string<i8>, str_: *const basic_string<i8>) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        <basic_string<i8>>::reserve(ret, <basic_string<i8>>::size(str_));
        let mut it = <basic_string<i8>>::begin_const(str_);
        while !eq_wrap_iter_wrap_iter::<i8>(it, <basic_string<i8>>::end_const(str_)) {
            if Self::is_valid_xml_character(*it.deref() as u8) {
                <basic_string<i8>>::push_back(ret, *it.deref());
            }
            __wrap_iter::<*const i8>::inc(&raw mut it);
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
pub unsafe fn format_time_in_millis_as_seconds(ret: *mut basic_string<i8>, ms: isize) {
    rt::object!(ss = basic_stringstream::construct());
    // For the exact N seconds, makes sure output has a trailing decimal point.
    // Sets precision so that we won't have many trailing zeros (e.g., 300 ms
    // will be just 0.3, 410 ms 0.41, and so on)
    basic_ostream::shl_2(
        print___iom_t5(
            basic_ostream::shl_2(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                Some(fixed),
            ),
            setprecision_2(if ms % 1000 == 0 {
                0
            } else if ms % 100 == 0 {
                1
            } else if ms % 10 == 0 {
                2
            } else {
                3
            }),
        ),
        Some(showpoint),
    );
    basic_ostream::shl_f64(
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        ms as f64 * 1e-3,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn portable_localtime(seconds: isize, out: *mut tm) -> bool {
    !localtime_r(&raw const seconds, out).is_null()
}

/// Converts the given epoch time in milliseconds to a date string in the ISO
/// 8601 format, without the timezone information.
pub unsafe fn format_epoch_time_in_millis_as_iso8601(ret: *mut basic_string<i8>, ms: isize) {
    let mut time_struct = rt::room!(tm);
    if !portable_localtime(ms / 1000, &raw mut time_struct) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    // YYYY-MM-DDThh:mm:ss.sss
    {
        let mut t = rt::room!(i32);
        rt::temp!(t_12, basic_string<i8>);
        rt::temp!(t_11, basic_string<i8>);
        rt::temp!(t_13, basic_string<i8>);
        rt::temp!(t_10, basic_string<i8>);
        rt::temp!(t_9, basic_string<i8>);
        rt::temp!(t_14, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_15, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_16, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_17, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_19, basic_string<i8>);
        rt::temp!(t_18, basic_string<i8>);
        add_move_str(
            t_19.p(),
            {
                add_move_move(
                    t_2.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_move_move(
                                    t_4.p(),
                                    {
                                        add_move_str(
                                            t_5.p(),
                                            {
                                                add_move_move(
                                                    t_6.p(),
                                                    {
                                                        add_move_str(
                                                            t_7.p(),
                                                            {
                                                                add_move_move(
                                                                    t_8.p(),
                                                                    {
                                                                        add_move_str(
                                                                            t_9.p(),
                                                                            {
                                                                                add_move_move(
                                                                                    t_10.p(),
                                                                                    {
                                                                                        add_move_str(
                                                                                            t_11.p(),
                                                                                            {
                                                                                                streamable_to_string::<
                                                                                                    i32,
                                                                                                >(
                                                                                                    t_12.p(),
                                                                                                    {
                                                                                                        t = time_struct.tm_year.wrapping_add(1900);
                                                                                                        &raw const t
                                                                                                    },
                                                                                                );
                                                                                                t_12.live()
                                                                                            },
                                                                                            c"-".as_ptr(),
                                                                                        );
                                                                                        t_11.live()
                                                                                    },
                                                                                    {
                                                                                        String::format_int_width2(
                                                                                            t_13.p(),
                                                                                            time_struct
                                                                                                .tm_mon
                                                                                                .wrapping_add(1),
                                                                                        );
                                                                                        t_13.live()
                                                                                    },
                                                                                );
                                                                                t_10.live()
                                                                            },
                                                                            c"-".as_ptr(),
                                                                        );
                                                                        t_9.live()
                                                                    },
                                                                    {
                                                                        String::format_int_width2(
                                                                            t_14.p(),
                                                                            time_struct.tm_mday,
                                                                        );
                                                                        t_14.live()
                                                                    },
                                                                );
                                                                t_8.live()
                                                            },
                                                            c"T".as_ptr(),
                                                        );
                                                        t_7.live()
                                                    },
                                                    {
                                                        String::format_int_width2(t_15.p(), time_struct.tm_hour);
                                                        t_15.live()
                                                    },
                                                );
                                                t_6.live()
                                            },
                                            c":".as_ptr(),
                                        );
                                        t_5.live()
                                    },
                                    {
                                        String::format_int_width2(t_16.p(), time_struct.tm_min);
                                        t_16.live()
                                    },
                                );
                                t_4.live()
                            },
                            c":".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        String::format_int_width2(t_17.p(), time_struct.tm_sec);
                        t_17.live()
                    },
                );
                t_2.live()
            },
            c".".as_ptr(),
        );
        add_move_move(ret, t_19.live(), {
            String::format_int_width_n(t_18.p(), (ms % 1000) as i32, 3);
            t_18.live()
        });
    }
}

impl XmlUnitTestResultPrinter {
    /// Streams an XML CDATA section, escaping invalid CDATA sequences as needed.
    pub unsafe fn output_xml_c_data_section(stream: *mut basic_ostream, data: *const i8) {
        let mut segment = data;
        print_str(stream, c"<![CDATA[".as_ptr());
        loop {
            let next_segment = strstr_str(segment, c"]]>".as_ptr());
            if !next_segment.is_null() {
                basic_ostream::write(stream, segment, rt::ptr_diff(next_segment, segment));
                print_str(stream, c"]]>]]&gt;<![CDATA[".as_ptr());
                segment = next_segment.add(3);
            } else {
                print_str(stream, segment);
                break;
            }
        }
        print_str(stream, c"]]>".as_ptr());
    }

    /// Verifies that the given attribute belongs to the given element and
    /// streams the attribute as XML.
    pub unsafe fn output_xml_attribute(
        stream: *mut basic_ostream,
        element_name: *const basic_string<i8>,
        name: *const basic_string<i8>,
        value: *const basic_string<i8>,
    ) {
        rt::object!(VectorStringAllocator, allowed_names = get_reserved_output_attributes_for_element(element_name));
        if !is_true(!eq_wrap_iter_wrap_iter::<basic_string<i8>>(
            find_ptr___wrap_iter::<*const basic_string<i8>, basic_string<i8>>(
                VectorStringAllocator::begin_const(allowed_names),
                VectorStringAllocator::end_const(allowed_names),
                name,
            ),
            VectorStringAllocator::end_const(allowed_names),
        )) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4264,
                );
                print_str(print_string(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".as_ptr()), c"Attribute ".as_ptr()), name), c" is not allowed for element <".as_ptr()), element_name), c">.".as_ptr());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(print_string(print_str(stream, c" ".as_ptr()), name), c"=\"".as_ptr()), {
                    Self::escape_xml_attribute(t.p(), value);
                    t.live()
                }),
                c"\"".as_ptr(),
            );
        }
    }

    /// Streams a test suite XML stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_xml_test_suite_for_test_result(stream: *mut basic_ostream, result: *const TestResult) {
        // Output the boilerplate for a minimal test suite with one test.
        print_str(stream, c"  <testsuite".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_3.p(),
                        c"NonTestSuiteFailure".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    format_time_in_millis_as_seconds(t_3.p(), TestResult::elapsed_time(result));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    format_epoch_time_in_millis_as_iso8601(t_3.p(), TestResult::start_timestamp(result));
                    t_3.live()
                },
            );
        }
        print_str(stream, c">".as_ptr());
        Self::output_xml_test_case_for_test_result(stream, result);
        // Complete the test suite.
        print_str(stream, c"  </testsuite>\n".as_ptr());
    }

    /// Streams a test case XML stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_xml_test_case_for_test_result(stream: *mut basic_ostream, result: *const TestResult) {
        // Output the boilerplate for a minimal test case with a single test.
        print_str(stream, c"    <testcase".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"run".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"completed".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    format_time_in_millis_as_seconds(t_3.p(), TestResult::elapsed_time(result));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    format_epoch_time_in_millis_as_iso8601(t_3.p(), TestResult::start_timestamp(result));
                    t_3.live()
                },
            );
        }
        // Output the actual test result.
        Self::output_xml_test_result(stream, result);
    }

    /// Streams an XML representation of a TestInfo object.
    /// Prints an XML representation of a TestInfo object.
    pub unsafe fn output_xml_test_info(
        stream: *mut basic_ostream,
        test_suite_name: *const i8,
        test_info: *const TestInfo,
    ) {
        let result = TestInfo::result(test_info);
        rt::object!(
            basic_string<i8>,
            testsuite = <basic_string<i8>>::construct_with_s(c"testcase".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        if TestInfo::is_in_another_shard(test_info) {
            return;
        }
        print_str(stream, c"    <testcase".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), TestInfo::name(test_info), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        if !TestInfo::value_param(test_info).is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"value_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        TestInfo::value_param(test_info),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                });
            }
        }
        if !TestInfo::type_param(test_info).is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"type_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        TestInfo::type_param(test_info),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"file".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), TestInfo::file(test_info), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!(i32);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"line".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                streamable_to_string::<i32>(t_3.p(), {
                    t_2 = TestInfo::line(test_info);
                    &raw const t_2
                });
                t_3.live()
            });
        }
        if *FLAGS_GTEST_LIST_TESTS.p() {
            print_str(stream, c" />\n".as_ptr());
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    if TestInfo::should_run(test_info) { c"run".as_ptr() } else { c"notrun".as_ptr() },
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    if TestInfo::should_run(test_info) {
                        if TestResult::skipped(result) { c"skipped".as_ptr() } else { c"completed".as_ptr() }
                    } else {
                        c"suppressed".as_ptr()
                    },
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                format_time_in_millis_as_seconds(t_2.p(), TestResult::elapsed_time(result));
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                format_epoch_time_in_millis_as_iso8601(t_2.p(), TestResult::start_timestamp(result));
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), test_suite_name, rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        Self::output_xml_test_result(stream, result);
    }

    /// Streams an XML representation of a TestResult object.
    pub unsafe fn output_xml_test_result(stream: *mut basic_ostream, result: *const TestResult) {
        let mut failures: i32 = 0;
        let mut skips: i32 = 0;
        let mut i: i32 = 0;
        while i < TestResult::total_part_count(result) {
            let part = TestResult::get_test_part_result(result, i);
            if TestPartResult::failed(part) {
                failures = failures.wrapping_add(1);
                if failures == 1 && skips == 0 {
                    print_str(stream, c">\n".as_ptr());
                }
                rt::object!(
                    basic_string<i8>,
                    location = format_compiler_independent_file_location(
                        TestPartResult::file_name(part),
                        TestPartResult::line_number(part)
                    )
                );
                let mut summary = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_string(t.p(), location, c"\n".as_ptr());
                    add_move_str(&raw mut summary, t.live(), TestPartResult::summary(part));
                }
                let _summary = rt::guard(&raw mut summary);
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(print_str(stream, c"      <failure message=\"".as_ptr()), {
                            Self::escape_xml_attribute(t.p(), &raw const summary);
                            t.live()
                        }),
                        c"\" type=\"\">".as_ptr(),
                    );
                }
                let mut detail = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_string(t.p(), location, c"\n".as_ptr());
                    add_move_str(&raw mut detail, t.live(), TestPartResult::message(part));
                }
                let _detail = rt::guard(&raw mut detail);
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::remove_invalid_xml_characters(t.p(), &raw const detail);
                    Self::output_xml_c_data_section(stream, <basic_string<i8>>::c_str(t.live()));
                }
                print_str(stream, c"</failure>\n".as_ptr());
            } else if TestPartResult::skipped(part) {
                skips = skips.wrapping_add(1);
                if skips == 1 && failures == 0 {
                    print_str(stream, c">\n".as_ptr());
                }
                rt::object!(
                    basic_string<i8>,
                    location = format_compiler_independent_file_location(
                        TestPartResult::file_name(part),
                        TestPartResult::line_number(part)
                    )
                );
                let mut summary = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_string(t.p(), location, c"\n".as_ptr());
                    add_move_str(&raw mut summary, t.live(), TestPartResult::summary(part));
                }
                let _summary = rt::guard(&raw mut summary);
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(print_str(stream, c"      <skipped message=\"".as_ptr()), {
                            Self::escape_xml_attribute(t.p(), &raw const summary);
                            t.live()
                        }),
                        c"\">".as_ptr(),
                    );
                }
                let mut detail = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_string(t.p(), location, c"\n".as_ptr());
                    add_move_str(&raw mut detail, t.live(), TestPartResult::message(part));
                }
                let _detail = rt::guard(&raw mut detail);
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::remove_invalid_xml_characters(t.p(), &raw const detail);
                    Self::output_xml_c_data_section(stream, <basic_string<i8>>::c_str(t.live()));
                }
                print_str(stream, c"</skipped>\n".as_ptr());
            }
            i += 1;
        }
        if failures == 0 && skips == 0 && TestResult::test_property_count(result) == 0 {
            print_str(stream, c" />\n".as_ptr());
        } else {
            if failures == 0 && skips == 0 {
                print_str(stream, c">\n".as_ptr());
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    /* indent= */ c"      ".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::output_xml_test_properties(stream, result, t.live());
            }
            print_str(stream, c"    </testcase>\n".as_ptr());
        }
    }

    /// Prints an XML representation of a TestSuite object
    pub unsafe fn print_xml_test_suite(stream: *mut basic_ostream, test_suite: *const TestSuite) {
        rt::object!(
            basic_string<i8>,
            testsuite = <basic_string<i8>>::construct_with_s(c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        print_string(print_str(stream, c"  <".as_ptr()), testsuite);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), TestSuite::name(test_suite), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!(i32);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuite, t.live(), {
                streamable_to_string::<i32>(t_3.p(), {
                    t_2 = TestSuite::reportable_test_count(test_suite);
                    &raw const t_2
                });
                t_3.live()
            });
        }
        if !*FLAGS_GTEST_LIST_TESTS.p() {
            {
                rt::temp!(t, basic_string<i8>);
                let mut t_2 = rt::room!(i32);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    streamable_to_string::<i32>(t_3.p(), {
                        t_2 = TestSuite::failed_test_count(test_suite);
                        &raw const t_2
                    });
                    t_3.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                let mut t_2 = rt::room!(i32);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    streamable_to_string::<i32>(t_3.p(), {
                        t_2 = TestSuite::reportable_disabled_test_count(test_suite);
                        &raw const t_2
                    });
                    t_3.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                let mut t_2 = rt::room!(i32);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    streamable_to_string::<i32>(t_3.p(), {
                        t_2 = TestSuite::skipped_test_count(test_suite);
                        &raw const t_2
                    });
                    t_3.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    format_time_in_millis_as_seconds(t_2.p(), TestSuite::elapsed_time(test_suite));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuite, t.live(), {
                    format_epoch_time_in_millis_as_iso8601(t_2.p(), TestSuite::start_timestamp(test_suite));
                    t_2.live()
                });
            }
        }
        print_str(stream, c">\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            Self::output_xml_test_properties(stream, TestSuite::ad_hoc_test_result(test_suite), {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    /* indent= */ c"    ".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        let mut i: i32 = 0;
        while i < TestSuite::total_test_count(test_suite) {
            if TestInfo::is_reportable(TestSuite::get_test_info(test_suite, i)) {
                Self::output_xml_test_info(
                    stream,
                    TestSuite::name(test_suite),
                    TestSuite::get_test_info(test_suite, i),
                );
            }
            i += 1;
        }
        if TestResult::failed(TestSuite::ad_hoc_test_result(test_suite)) {
            Self::output_xml_test_case_for_test_result(stream, TestSuite::ad_hoc_test_result(test_suite));
        }
        print_str(print_string(print_str(stream, c"  </".as_ptr()), testsuite), c">\n".as_ptr());
    }

    /// Prints an XML summary of unit_test to output stream out.
    pub unsafe fn print_xml_unit_test(stream: *mut basic_ostream, unit_test: *const UnitTest) {
        rt::object!(
            basic_string<i8>,
            testsuites = <basic_string<i8>>::construct_with_s(c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        print_str(stream, c"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".as_ptr());
        print_string(print_str(stream, c"<".as_ptr()), testsuites);
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_3 = rt::room!(i32);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                streamable_to_string::<i32>(t_2.p(), {
                    t_3 = UnitTest::reportable_test_count(unit_test);
                    &raw const t_3
                });
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!(i32);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                streamable_to_string::<i32>(t_3.p(), {
                    t_2 = UnitTest::failed_test_count(unit_test);
                    &raw const t_2
                });
                t_3.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!(i32);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                streamable_to_string::<i32>(t_3.p(), {
                    t_2 = UnitTest::reportable_disabled_test_count(unit_test);
                    &raw const t_2
                });
                t_3.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                format_time_in_millis_as_seconds(t_2.p(), UnitTest::elapsed_time(unit_test));
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                format_epoch_time_in_millis_as_iso8601(t_2.p(), UnitTest::start_timestamp(unit_test));
                t_2.live()
            });
        }
        if *FLAGS_GTEST_SHUFFLE.p() {
            {
                rt::temp!(t, basic_string<i8>);
                let mut t_2 = rt::room!(i32);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"random_seed".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_xml_attribute(stream, testsuites, t.live(), {
                    streamable_to_string::<i32>(t_3.p(), {
                        t_2 = UnitTest::random_seed(unit_test);
                        &raw const t_2
                    });
                    t_3.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        print_str(stream, c">\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            Self::output_xml_test_properties(stream, UnitTest::ad_hoc_test_result(unit_test), {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    /* indent= */ c"  ".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            if TestSuite::reportable_test_count(UnitTest::get_test_suite(unit_test, i)) > 0 {
                Self::print_xml_test_suite(stream, UnitTest::get_test_suite(unit_test, i));
            }
            i += 1;
        }
        // If there was a test failure outside of one of the test suites (like in a
        // test environment) include that in the output.
        if TestResult::failed(UnitTest::ad_hoc_test_result(unit_test)) {
            Self::output_xml_test_suite_for_test_result(stream, UnitTest::ad_hoc_test_result(unit_test));
        }
        print_str(print_string(print_str(stream, c"</".as_ptr()), testsuites), c">\n".as_ptr());
    }

    /// Prints an XML summary of all unit tests.
    pub unsafe fn print_xml_tests_list(stream: *mut basic_ostream, test_suites: *const VectorTestSuite) {
        rt::object!(
            basic_string<i8>,
            testsuites = <basic_string<i8>>::construct_with_s(c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        print_str(stream, c"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".as_ptr());
        print_string(print_str(stream, c"<".as_ptr()), testsuites);
        let mut total_tests: i32 = 0;
        for test_suite in
            rt::values(VectorTestSuite::begin_const(test_suites).__i, VectorTestSuite::end_const(test_suites).__i)
        {
            total_tests = total_tests.wrapping_add(TestSuite::total_test_count(test_suite));
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                streamable_to_string::<i32>(t_2.p(), &raw const total_tests);
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_xml_attribute(stream, testsuites, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        print_str(stream, c">\n".as_ptr());
        for test_suite in
            rt::values(VectorTestSuite::begin_const(test_suites).__i, VectorTestSuite::end_const(test_suites).__i)
        {
            Self::print_xml_test_suite(stream, test_suite);
        }
        print_str(print_string(print_str(stream, c"</".as_ptr()), testsuites), c">\n".as_ptr());
    }

    /// Streams an XML representation of the test properties of a TestResult
    /// object.
    pub unsafe fn output_xml_test_properties(
        stream: *mut basic_ostream,
        result: *const TestResult,
        indent: *const basic_string<i8>,
    ) {
        rt::object!(
            basic_string<i8>,
            properties = <basic_string<i8>>::construct_with_s(c"properties".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            basic_string<i8>,
            property = <basic_string<i8>>::construct_with_s(c"property".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        if TestResult::test_property_count(result) <= 0 {
            return;
        }
        print_str(print_string(print_str(print_string(stream, indent), c"<".as_ptr()), properties), c">\n".as_ptr());
        let mut i: i32 = 0;
        while i < TestResult::test_property_count(result) {
            let property_2 = TestResult::get_test_property(result, i);
            print_string(print_str(print_string(stream, indent), c"  <".as_ptr()), property);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_str(stream, c" name=\"".as_ptr()), {
                        Self::escape_xml_attribute(t_2.p(), {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                TestProperty::key(property_2),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    }),
                    c"\"".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_str(stream, c" value=\"".as_ptr()), {
                        Self::escape_xml_attribute(t_2.p(), {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                TestProperty::value(property_2),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    }),
                    c"\"".as_ptr(),
                );
            }
            print_str(stream, c"/>\n".as_ptr());
            i += 1;
        }
        print_str(print_string(print_str(print_string(stream, indent), c"</".as_ptr()), properties), c">\n".as_ptr());
    }
}

// End XmlUnitTestResultPrinter

/// This class generates an JSON output file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonUnitTestResultPrinter {
    pub base: EmptyTestEventListener,
    /// The output file.
    pub output_file: basic_string<i8>,
}

impl JsonUnitTestResultPrinter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const JSON_UNIT_TEST_RESULT_PRINTER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).output_file);
        EmptyTestEventListener::destroy(this as *mut EmptyTestEventListener);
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
    unsafe fn destroy(this: *mut JsonUnitTestResultPrinter) { JsonUnitTestResultPrinter::destroy(this) }
}

pub static JSON_UNIT_TEST_RESULT_PRINTER_VTABLE: rt::Const<(rt::VTable<JsonUnitTestResultPrinterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonUnitTestResultPrinterVtable {
            destroy: JsonUnitTestResultPrinter::destroy,
            delete: |p0| unsafe {
                JsonUnitTestResultPrinter::destroy(p0);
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
            on_test_iteration_end: JsonUnitTestResultPrinter::on_test_iteration_end,
            on_test_program_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_program_end(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl JsonUnitTestResultPrinter {
    /// Creates a new JsonUnitTestResultPrinter.
    pub unsafe fn construct(this: *mut Self, output_file: *const i8) {
        *(this as *mut EmptyTestEventListener) = EmptyTestEventListener::new();
        (*this).base.base.vptr = &raw const JSON_UNIT_TEST_RESULT_PRINTER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_with_s(&raw mut (*this).output_file, output_file, rt::zeroed!(allocator<i8>));
        if <basic_string<i8>>::empty(&raw const (*this).output_file) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4610,
                );
                print_str(GTestLog::get_stream(t.live()), c"JSON output file may not be null".as_ptr());
            }
        }
    }

    pub unsafe fn on_test_iteration_end(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        let jsonout = open_file_for_writing(&raw const (*this).output_file);
        rt::object!(stream = basic_stringstream::construct());
        Self::print_json_unit_test(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            unit_test,
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::fprintf(
                jsonout,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    string_stream_to_string(t.p(), stream);
                    t.live()
                })),
            );
        }
        fclose(jsonout);
    }

    /// Returns an JSON-escaped copy of the input string str.
    pub unsafe fn escape_json(ret: *mut basic_string<i8>, str_: *const basic_string<i8>) {
        rt::object!(m = Message::construct());
        let mut i: usize = 0;
        while i < <basic_string<i8>>::size(str_) {
            let ch = *<basic_string<i8>>::index(str_, i);
            match ch as u8 {
                b'\\' | b'"' | b'/' => {
                    Message::shl_2::<i8, CharTraitsI8>(Message::shl_2::<i8, CharTraitsI8>(m, 92), ch);
                }
                8 => {
                    Message::shl_i8_array::<3>(m, rt::literal(b"\\b\0"));
                }
                b'\t' => {
                    Message::shl_i8_array::<3>(m, rt::literal(b"\\t\0"));
                }
                b'\n' => {
                    Message::shl_i8_array::<3>(m, rt::literal(b"\\n\0"));
                }
                12 => {
                    Message::shl_i8_array::<3>(m, rt::literal(b"\\f\0"));
                }
                b'\r' => {
                    Message::shl_i8_array::<3>(m, rt::literal(b"\\r\0"));
                }
                _ => {
                    if (ch as u8) < b' ' || ch == 127 {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            Message::shl_string(Message::shl_i8_array::<5>(m, rt::literal(b"\\u00\0")), {
                                String::format_byte(t_2.p(), ch as u8);
                                t_2.live()
                            });
                        }
                    } else {
                        Message::shl_2::<i8, CharTraitsI8>(m, ch);
                    }
                }
            }
            i += 1;
        }
        Message::get_string(ret, m);
    }
}

// The following routines generate an JSON representation of a UnitTest
// object.

/// Formats the given time in milliseconds as seconds.
pub unsafe fn format_time_in_millis_as_duration(ret: *mut basic_string<i8>, ms: isize) {
    rt::object!(ss = basic_stringstream::construct());
    print_str(
        basic_ostream::shl_f64(
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            ms as f64 * 1e-3,
        ),
        c"s".as_ptr(),
    );
    basic_stringstream::str(ret, ss);
}

/// Converts the given epoch time in milliseconds to a date string in the
/// RFC3339 format, without the timezone information.
pub unsafe fn format_epoch_time_in_millis_as_rfc3339(ret: *mut basic_string<i8>, ms: isize) {
    let mut time_struct = rt::room!(tm);
    if !portable_localtime(ms / 1000, &raw mut time_struct) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    // YYYY-MM-DDThh:mm:ss
    {
        let mut t = rt::room!(i32);
        rt::temp!(t_11, basic_string<i8>);
        rt::temp!(t_10, basic_string<i8>);
        rt::temp!(t_12, basic_string<i8>);
        rt::temp!(t_9, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_13, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_14, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_15, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_16, basic_string<i8>);
        rt::temp!(t_17, basic_string<i8>);
        add_move_move(
            t_17.p(),
            {
                add_move_str(
                    t_2.p(),
                    {
                        add_move_move(
                            t_3.p(),
                            {
                                add_move_str(
                                    t_4.p(),
                                    {
                                        add_move_move(
                                            t_5.p(),
                                            {
                                                add_move_str(
                                                    t_6.p(),
                                                    {
                                                        add_move_move(
                                                            t_7.p(),
                                                            {
                                                                add_move_str(
                                                                    t_8.p(),
                                                                    {
                                                                        add_move_move(
                                                                            t_9.p(),
                                                                            {
                                                                                add_move_str(
                                                                                    t_10.p(),
                                                                                    {
                                                                                        streamable_to_string::<i32>(
                                                                                            t_11.p(),
                                                                                            {
                                                                                                t = time_struct
                                                                                                    .tm_year
                                                                                                    .wrapping_add(1900);
                                                                                                &raw const t
                                                                                            },
                                                                                        );
                                                                                        t_11.live()
                                                                                    },
                                                                                    c"-".as_ptr(),
                                                                                );
                                                                                t_10.live()
                                                                            },
                                                                            {
                                                                                String::format_int_width2(
                                                                                    t_12.p(),
                                                                                    time_struct.tm_mon.wrapping_add(1),
                                                                                );
                                                                                t_12.live()
                                                                            },
                                                                        );
                                                                        t_9.live()
                                                                    },
                                                                    c"-".as_ptr(),
                                                                );
                                                                t_8.live()
                                                            },
                                                            {
                                                                String::format_int_width2(
                                                                    t_13.p(),
                                                                    time_struct.tm_mday,
                                                                );
                                                                t_13.live()
                                                            },
                                                        );
                                                        t_7.live()
                                                    },
                                                    c"T".as_ptr(),
                                                );
                                                t_6.live()
                                            },
                                            {
                                                String::format_int_width2(t_14.p(), time_struct.tm_hour);
                                                t_14.live()
                                            },
                                        );
                                        t_5.live()
                                    },
                                    c":".as_ptr(),
                                );
                                t_4.live()
                            },
                            {
                                String::format_int_width2(t_15.p(), time_struct.tm_min);
                                t_15.live()
                            },
                        );
                        t_3.live()
                    },
                    c":".as_ptr(),
                );
                t_2.live()
            },
            {
                String::format_int_width2(t_16.p(), time_struct.tm_sec);
                t_16.live()
            },
        );
        add_move_str(ret, t_17.live(), c"Z".as_ptr());
    }
}

#[inline]
pub unsafe fn indent(ret: *mut basic_string<i8>, width: usize) {
    <basic_string<i8>>::construct_with_n(ret, width, b' ' as i8, rt::zeroed!(allocator<i8>));
}

impl JsonUnitTestResultPrinter {
    /// Verifies that the given attribute belongs to the given element and
    /// streams the attribute as JSON.
    pub unsafe fn output_json_key(
        stream: *mut basic_ostream,
        element_name: *const basic_string<i8>,
        name: *const basic_string<i8>,
        value: *const basic_string<i8>,
        indent: *const basic_string<i8>,
        comma: bool,
    ) {
        rt::object!(VectorStringAllocator, allowed_names = get_reserved_output_attributes_for_element(element_name));
        if !is_true(!eq_wrap_iter_wrap_iter::<basic_string<i8>>(
            find_ptr___wrap_iter::<*const basic_string<i8>, basic_string<i8>>(
                VectorStringAllocator::begin_const(allowed_names),
                VectorStringAllocator::end_const(allowed_names),
                name,
            ),
            VectorStringAllocator::end_const(allowed_names),
        )) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4702,
                );
                print_str(print_string(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".as_ptr()), c"Key \"".as_ptr()), name), c"\" is not allowed for value \"".as_ptr()), element_name), c"\".".as_ptr());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(print_string(stream, indent), c"\"".as_ptr()), name),
                        c"\": \"".as_ptr(),
                    ),
                    {
                        Self::escape_json(t.p(), value);
                        t.live()
                    },
                ),
                c"\"".as_ptr(),
            );
        }
        if comma {
            print_str(stream, c",\n".as_ptr());
        }
    }

    pub unsafe fn output_json_key_i32(
        stream: *mut basic_ostream,
        element_name: *const basic_string<i8>,
        name: *const basic_string<i8>,
        value: i32,
        indent: *const basic_string<i8>,
        comma: bool,
    ) {
        rt::object!(VectorStringAllocator, allowed_names = get_reserved_output_attributes_for_element(element_name));
        if !is_true(!eq_wrap_iter_wrap_iter::<basic_string<i8>>(
            find_ptr___wrap_iter::<*const basic_string<i8>, basic_string<i8>>(
                VectorStringAllocator::begin_const(allowed_names),
                VectorStringAllocator::end_const(allowed_names),
                name,
            ),
            VectorStringAllocator::end_const(allowed_names),
        )) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4717,
                );
                print_str(print_string(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".as_ptr()), c"Key \"".as_ptr()), name), c"\" is not allowed for value \"".as_ptr()), element_name), c"\".".as_ptr());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(
                    print_string(print_str(print_string(stream, indent), c"\"".as_ptr()), name),
                    c"\": ".as_ptr(),
                ),
                {
                    streamable_to_string::<i32>(t.p(), &raw const value);
                    t.live()
                },
            );
        }
        if comma {
            print_str(stream, c",\n".as_ptr());
        }
    }

    /// Streams a test suite JSON stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_json_test_suite_for_test_result(stream: *mut basic_ostream, result: *const TestResult) {
        // Output the boilerplate for a new test suite.
        {
            rt::temp!(t, basic_string<i8>);
            indent(t.p(), 4);
            print_str(print_string(stream, t.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_3.p(),
                        c"NonTestSuiteFailure".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
                {
                    indent(t_4.p(), 6);
                    t_4.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                1,
                {
                    indent(t_3.p(), 6);
                    t_3.live()
                },
                true,
            );
        }
        if !*FLAGS_GTEST_LIST_TESTS.p() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(
                    stream,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    1,
                    {
                        indent(t_3.p(), 6);
                        t_3.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(
                    stream,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                    {
                        indent(t_3.p(), 6);
                        t_3.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(
                    stream,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                    {
                        indent(t_3.p(), 6);
                        t_3.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(
                    stream,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                    {
                        indent(t_3.p(), 6);
                        t_3.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key(
                    stream,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    {
                        format_time_in_millis_as_duration(t_3.p(), TestResult::elapsed_time(result));
                        t_3.live()
                    },
                    {
                        indent(t_4.p(), 6);
                        t_4.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key(
                    stream,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"timestamp".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    {
                        format_epoch_time_in_millis_as_rfc3339(t_3.p(), TestResult::start_timestamp(result));
                        t_3.live()
                    },
                    {
                        indent(t_4.p(), 6);
                        t_4.live()
                    },
                    true,
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            indent(t.p(), 6);
            print_str(print_string(stream, t.live()), c"\"testsuite\": [\n".as_ptr());
        }
        Self::output_json_test_case_for_test_result(stream, result);
        // Finish the test suite.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(stream, c"\n".as_ptr()), {
                            indent(t.p(), 6);
                            t.live()
                        }),
                        c"]\n".as_ptr(),
                    ),
                    {
                        indent(t_2.p(), 4);
                        t_2.live()
                    },
                ),
                c"}".as_ptr(),
            );
        }
    }

    /// Streams a test case JSON stanza containing the given test result.
    ///
    /// Requires: result.failed()
    pub unsafe fn output_json_test_case_for_test_result(stream: *mut basic_ostream, result: *const TestResult) {
        // Output the boilerplate for a new test case.
        {
            rt::temp!(t, basic_string<i8>);
            indent(t.p(), 8);
            print_str(print_string(stream, t.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    indent(t_4.p(), 10);
                    t_4.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"RUN".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    indent(t_4.p(), 10);
                    t_4.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"COMPLETED".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    indent(t_4.p(), 10);
                    t_4.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    format_epoch_time_in_millis_as_rfc3339(t_3.p(), TestResult::start_timestamp(result));
                    t_3.live()
                },
                {
                    indent(t_4.p(), 10);
                    t_4.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    format_time_in_millis_as_duration(t_3.p(), TestResult::elapsed_time(result));
                    t_3.live()
                },
                {
                    indent(t_4.p(), 10);
                    t_4.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    indent(t_4.p(), 10);
                    t_4.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Self::test_properties_as_json(t_2.p(), result, {
                indent(t.p(), 10);
                t.live()
            });
            print_string(stream, t_2.live());
        }
        // Output the actual test result.
        Self::output_json_test_result(stream, result);
    }

    /// Streams a JSON representation of a TestInfo object.
    /// Prints a JSON representation of a TestInfo object.
    pub unsafe fn output_json_test_info(
        stream: *mut basic_ostream,
        test_suite_name: *const i8,
        test_info: *const TestInfo,
    ) {
        let result = TestInfo::result(test_info);
        rt::object!(
            basic_string<i8>,
            testsuite = <basic_string<i8>>::construct_with_s(c"testcase".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let mut indent = rt::room!(basic_string<i8>);
        self::indent(&raw mut indent, 10);
        let _k_indent = rt::guard(&raw mut indent);
        {
            rt::temp!(t, basic_string<i8>);
            self::indent(t.p(), 8);
            print_str(print_string(stream, t.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        TestInfo::name(test_info),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        if !TestInfo::value_param(test_info).is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"value_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key(
                    stream,
                    testsuite,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            TestInfo::value_param(test_info),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    &raw const indent,
                    true,
                );
            }
        }
        if !TestInfo::type_param(test_info).is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"type_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key(
                    stream,
                    testsuite,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            TestInfo::type_param(test_info),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    &raw const indent,
                    true,
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"file".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        TestInfo::file(test_info),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"line".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(stream, testsuite, t.live(), TestInfo::line(test_info), &raw const indent, false);
        }
        if *FLAGS_GTEST_LIST_TESTS.p() {
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(print_str(stream, c"\n".as_ptr()), {
                        self::indent(t.p(), 8);
                        t.live()
                    }),
                    c"}".as_ptr(),
                );
            }
            return;
        } else {
            print_str(stream, c",\n".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        if TestInfo::should_run(test_info) { c"RUN".as_ptr() } else { c"NOTRUN".as_ptr() },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        if TestInfo::should_run(test_info) {
                            if TestResult::skipped(result) { c"SKIPPED".as_ptr() } else { c"COMPLETED".as_ptr() }
                        } else {
                            c"SUPPRESSED".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    format_epoch_time_in_millis_as_rfc3339(t_2.p(), TestResult::start_timestamp(result));
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    format_time_in_millis_as_duration(t_2.p(), TestResult::elapsed_time(result));
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), test_suite_name, rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const indent,
                false,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            Self::test_properties_as_json(t.p(), result, &raw const indent);
            print_string(stream, t.live());
        }
        Self::output_json_test_result(stream, result);
    }

    /// Streams a JSON representation of a TestResult object.
    pub unsafe fn output_json_test_result(stream: *mut basic_ostream, result: *const TestResult) {
        let mut indent = rt::room!(basic_string<i8>);
        self::indent(&raw mut indent, 10);
        let _k_indent = rt::guard(&raw mut indent);
        let mut failures: i32 = 0;
        let mut i: i32 = 0;
        while i < TestResult::total_part_count(result) {
            let part = TestResult::get_test_part_result(result, i);
            if TestPartResult::failed(part) {
                print_str(stream, c",\n".as_ptr());
                failures = failures.wrapping_add(1);
                if failures == 1 {
                    print_str(
                        print_str(
                            print_str(print_string(stream, &raw const indent), c"\"".as_ptr()),
                            c"failures".as_ptr(),
                        ),
                        c"\": [\n".as_ptr(),
                    );
                }
                rt::object!(
                    basic_string<i8>,
                    location = format_compiler_independent_file_location(
                        TestPartResult::file_name(part),
                        TestPartResult::line_number(part)
                    )
                );
                rt::local!(message, basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str_string(t.p(), location, c"\n".as_ptr());
                            t.live()
                        },
                        TestPartResult::message(part),
                    );
                    Self::escape_json(message, t_2.live());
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
                                                print_str(print_string(stream, &raw const indent), c"  {\n".as_ptr()),
                                                &raw const indent,
                                            ),
                                            c"    \"failure\": \"".as_ptr(),
                                        ),
                                        message,
                                    ),
                                    c"\",\n".as_ptr(),
                                ),
                                &raw const indent,
                            ),
                            c"    \"type\": \"\"\n".as_ptr(),
                        ),
                        &raw const indent,
                    ),
                    c"  }".as_ptr(),
                );
            }
            i += 1;
        }
        if failures > 0 {
            print_str(print_string(print_str(stream, c"\n".as_ptr()), &raw const indent), c"]".as_ptr());
        }
        let mut skipped: i32 = 0;
        let mut i: i32 = 0;
        while i < TestResult::total_part_count(result) {
            let part = TestResult::get_test_part_result(result, i);
            if TestPartResult::skipped(part) {
                print_str(stream, c",\n".as_ptr());
                skipped = skipped.wrapping_add(1);
                if skipped == 1 {
                    print_str(
                        print_str(
                            print_str(print_string(stream, &raw const indent), c"\"".as_ptr()),
                            c"skipped".as_ptr(),
                        ),
                        c"\": [\n".as_ptr(),
                    );
                }
                rt::object!(
                    basic_string<i8>,
                    location = format_compiler_independent_file_location(
                        TestPartResult::file_name(part),
                        TestPartResult::line_number(part)
                    )
                );
                rt::local!(message, basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str_string(t.p(), location, c"\n".as_ptr());
                            t.live()
                        },
                        TestPartResult::message(part),
                    );
                    Self::escape_json(message, t_2.live());
                }
                let _message = rt::guard(message);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(print_string(stream, &raw const indent), c"  {\n".as_ptr()),
                                        &raw const indent,
                                    ),
                                    c"    \"message\": \"".as_ptr(),
                                ),
                                message,
                            ),
                            c"\"\n".as_ptr(),
                        ),
                        &raw const indent,
                    ),
                    c"  }".as_ptr(),
                );
            }
            i += 1;
        }
        if skipped > 0 {
            print_str(print_string(print_str(stream, c"\n".as_ptr()), &raw const indent), c"]".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(stream, c"\n".as_ptr()), {
                    self::indent(t.p(), 8);
                    t.live()
                }),
                c"}".as_ptr(),
            );
        }
    }

    /// Prints a JSON representation of a TestSuite object
    /// Prints an JSON representation of a TestSuite object
    pub unsafe fn print_json_test_suite(stream: *mut basic_ostream, test_suite: *const TestSuite) {
        rt::object!(
            basic_string<i8>,
            testsuite = <basic_string<i8>>::construct_with_s(c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let mut indent = rt::room!(basic_string<i8>);
        self::indent(&raw mut indent, 6);
        let _k_indent = rt::guard(&raw mut indent);
        {
            rt::temp!(t, basic_string<i8>);
            self::indent(t.p(), 4);
            print_str(print_string(stream, t.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuite,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        TestSuite::name(test_suite),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(
                stream,
                testsuite,
                t.live(),
                TestSuite::reportable_test_count(test_suite),
                &raw const indent,
                true,
            );
        }
        if !*FLAGS_GTEST_LIST_TESTS.p() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(
                    stream,
                    testsuite,
                    t.live(),
                    TestSuite::failed_test_count(test_suite),
                    &raw const indent,
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(
                    stream,
                    testsuite,
                    t.live(),
                    TestSuite::reportable_disabled_test_count(test_suite),
                    &raw const indent,
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(stream, testsuite, t.live(), 0, &raw const indent, true);
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key(
                    stream,
                    testsuite,
                    t.live(),
                    {
                        format_epoch_time_in_millis_as_rfc3339(t_2.p(), TestSuite::start_timestamp(test_suite));
                        t_2.live()
                    },
                    &raw const indent,
                    true,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key(
                    stream,
                    testsuite,
                    t.live(),
                    {
                        format_time_in_millis_as_duration(t_2.p(), TestSuite::elapsed_time(test_suite));
                        t_2.live()
                    },
                    &raw const indent,
                    false,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                Self::test_properties_as_json(t.p(), TestSuite::ad_hoc_test_result(test_suite), &raw const indent);
                print_str(print_string(stream, t.live()), c",\n".as_ptr());
            }
        }
        print_str(
            print_string(print_str(print_string(stream, &raw const indent), c"\"".as_ptr()), testsuite),
            c"\": [\n".as_ptr(),
        );
        let mut comma = false;
        let mut i: i32 = 0;
        while i < TestSuite::total_test_count(test_suite) {
            if TestInfo::is_reportable(TestSuite::get_test_info(test_suite, i)) {
                if comma {
                    print_str(stream, c",\n".as_ptr());
                } else {
                    comma = true;
                }
                Self::output_json_test_info(
                    stream,
                    TestSuite::name(test_suite),
                    TestSuite::get_test_info(test_suite, i),
                );
            }
            i += 1;
        }
        // If there was a failure in the test suite setup or teardown include that in
        // the output.
        if TestResult::failed(TestSuite::ad_hoc_test_result(test_suite)) {
            if comma {
                print_str(stream, c",\n".as_ptr());
            }
            Self::output_json_test_case_for_test_result(stream, TestSuite::ad_hoc_test_result(test_suite));
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(print_string(print_str(stream, c"\n".as_ptr()), &raw const indent), c"]\n".as_ptr()),
                    {
                        self::indent(t.p(), 4);
                        t.live()
                    },
                ),
                c"}".as_ptr(),
            );
        }
    }

    /// Prints a JSON summary of unit_test to output stream out.
    pub unsafe fn print_json_unit_test(stream: *mut basic_ostream, unit_test: *const UnitTest) {
        rt::object!(
            basic_string<i8>,
            testsuites = <basic_string<i8>>::construct_with_s(c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let mut indent = rt::room!(basic_string<i8>);
        self::indent(&raw mut indent, 2);
        let _k_indent = rt::guard(&raw mut indent);
        print_str(stream, c"{\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(
                stream,
                testsuites,
                t.live(),
                UnitTest::reportable_test_count(unit_test),
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(
                stream,
                testsuites,
                t.live(),
                UnitTest::failed_test_count(unit_test),
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(
                stream,
                testsuites,
                t.live(),
                UnitTest::reportable_disabled_test_count(unit_test),
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(stream, testsuites, t.live(), 0, &raw const indent, true);
        }
        if *FLAGS_GTEST_SHUFFLE.p() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"random_seed".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::output_json_key_i32(
                    stream,
                    testsuites,
                    t.live(),
                    UnitTest::random_seed(unit_test),
                    &raw const indent,
                    true,
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuites,
                t.live(),
                {
                    format_epoch_time_in_millis_as_rfc3339(t_2.p(), UnitTest::start_timestamp(unit_test));
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuites,
                t.live(),
                {
                    format_time_in_millis_as_duration(t_2.p(), UnitTest::elapsed_time(unit_test));
                    t_2.live()
                },
                &raw const indent,
                false,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            Self::test_properties_as_json(t.p(), UnitTest::ad_hoc_test_result(unit_test), &raw const indent);
            print_str(print_string(stream, t.live()), c",\n".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuites,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        print_str(
            print_string(print_str(print_string(stream, &raw const indent), c"\"".as_ptr()), testsuites),
            c"\": [\n".as_ptr(),
        );
        let mut comma = false;
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            if TestSuite::reportable_test_count(UnitTest::get_test_suite(unit_test, i)) > 0 {
                if comma {
                    print_str(stream, c",\n".as_ptr());
                } else {
                    comma = true;
                }
                Self::print_json_test_suite(stream, UnitTest::get_test_suite(unit_test, i));
            }
            i += 1;
        }
        // If there was a test failure outside of one of the test suites (like in a
        // test environment) include that in the output.
        if TestResult::failed(UnitTest::ad_hoc_test_result(unit_test)) {
            if comma {
                print_str(stream, c",\n".as_ptr());
            }
            Self::output_json_test_suite_for_test_result(stream, UnitTest::ad_hoc_test_result(unit_test));
        }
        print_str(
            print_str(print_string(print_str(stream, c"\n".as_ptr()), &raw const indent), c"]\n".as_ptr()),
            c"}\n".as_ptr(),
        );
    }

    /// Prints an JSON summary of all unit tests.
    pub unsafe fn print_json_test_list(stream: *mut basic_ostream, test_suites: *const VectorTestSuite) {
        rt::object!(
            basic_string<i8>,
            testsuites = <basic_string<i8>>::construct_with_s(c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let mut indent = rt::room!(basic_string<i8>);
        self::indent(&raw mut indent, 2);
        let _k_indent = rt::guard(&raw mut indent);
        print_str(stream, c"{\n".as_ptr());
        let mut total_tests: i32 = 0;
        for test_suite in
            rt::values(VectorTestSuite::begin_const(test_suites).__i, VectorTestSuite::end_const(test_suites).__i)
        {
            total_tests = total_tests.wrapping_add(TestSuite::total_test_count(test_suite));
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key_i32(stream, testsuites, t.live(), total_tests, &raw const indent, true);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::output_json_key(
                stream,
                testsuites,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const indent,
                true,
            );
        }
        print_str(
            print_string(print_str(print_string(stream, &raw const indent), c"\"".as_ptr()), testsuites),
            c"\": [\n".as_ptr(),
        );
        let mut i: usize = 0;
        while i < VectorTestSuite::size(test_suites) {
            if i != 0 {
                print_str(stream, c",\n".as_ptr());
            }
            Self::print_json_test_suite(stream, *VectorTestSuite::index_const(test_suites, i));
            i += 1;
        }
        print_str(
            print_str(print_string(print_str(stream, c"\n".as_ptr()), &raw const indent), c"]\n".as_ptr()),
            c"}\n".as_ptr(),
        );
    }

    /// Produces a string representing the test properties in a result as
    /// a JSON dictionary.
    pub unsafe fn test_properties_as_json(
        ret: *mut basic_string<i8>,
        result: *const TestResult,
        indent: *const basic_string<i8>,
    ) {
        rt::object!(attributes = Message::construct());
        let mut i: i32 = 0;
        while i < TestResult::test_property_count(result) {
            let property = TestResult::get_test_property(result, i);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Message::shl_i8_array::<2>(
                    Message::shl_string(
                        Message::shl_i8_array::<2>(
                            Message::shl_i8_array::<4>(
                                Message::shl_i8_const(
                                    Message::shl_i8_array::<2>(
                                        Message::shl_string(
                                            Message::shl_i8_array::<3>(attributes, rt::literal(b",\n\0")),
                                            indent,
                                        ),
                                        rt::literal(b"\"\0"),
                                    ),
                                    TestProperty::key(property),
                                ),
                                rt::literal(b"\": \0"),
                            ),
                            rt::literal(b"\"\0"),
                        ),
                        {
                            Self::escape_json(t_2.p(), {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    TestProperty::value(property),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            });
                            t_2.live()
                        },
                    ),
                    rt::literal(b"\"\0"),
                );
            }
            i += 1;
        }
        Message::get_string(ret, attributes);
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
    pub unsafe fn url_encode(ret: *mut basic_string<i8>, mut str_: *const i8) {
        <basic_string<i8>>::construct(ret);
        let _result = rt::guard(ret);
        <basic_string<i8>>::reserve(ret, rt::strlen(str_).wrapping_add(1));
        let mut ch = *str_;
        while ch != 0 {
            match ch as u8 {
                b'%' | b'=' | b'&' | b'\n' => {
                    <basic_string<i8>>::push_back(ret, b'%' as i8);
                    {
                        rt::temp!(t, basic_string<i8>);
                        String::format_byte(t.p(), ch as u8);
                        <basic_string<i8>>::append(ret, t.live());
                    }
                }
                _ => {
                    <basic_string<i8>>::push_back(ret, ch);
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
    pub unsafe fn make_connection(this: *mut Self) {
        if !is_true((*this).sockfd == -1) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5055,
                );
                print_str(
                    print_str(GTestLog::get_stream(t.live()), c"Condition sockfd_ == -1 failed. ".as_ptr()),
                    c"MakeConnection() can't be called when there is already a connection.".as_ptr(),
                );
            }
        }
        let mut hints = rt::room!(addrinfo);
        rt::memset_inline(&raw mut hints as *mut rt::c_void, 0i32, size_of::<addrinfo>());
        hints.ai_family = 0; // To allow both IPv4 and IPv6 addresses.
        hints.ai_socktype = SOCK_STREAM as i32;
        let mut servinfo: *mut addrinfo = std::ptr::null_mut::<addrinfo>();
        // Use the getaddrinfo() to get a linked list of IP addresses for
        // the given host name.
        let error_num = getaddrinfo(
            <basic_string<i8>>::c_str(&raw const (*this).host_name),
            <basic_string<i8>>::c_str(&raw const (*this).port_num),
            &raw const hints,
            &raw mut servinfo,
        );
        if error_num != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5069,
                );
                print_str(
                    print_str(GTestLog::get_stream(t.live()), c"stream_result_to: getaddrinfo() failed: ".as_ptr()),
                    gai_strerror(error_num),
                );
            }
        }
        // Loop through all the results and connect to the first we can.
        let mut cur_addr = servinfo;
        while (*this).sockfd == -1 && !cur_addr.is_null() {
            (*this).sockfd = socket((*cur_addr).ai_family, (*cur_addr).ai_socktype, (*cur_addr).ai_protocol);
            if (*this).sockfd != -1 {
                // Connect the client socket to the server socket.
                if connect((*this).sockfd, (*cur_addr).ai_addr, (*cur_addr).ai_addrlen) == -1 {
                    close((*this).sockfd);
                    (*this).sockfd = -1;
                }
            }
            cur_addr = (*cur_addr).ai_next;
        }
        freeaddrinfo(servinfo); // all done with this structure
        if (*this).sockfd == -1 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5090,
                );
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                GTestLog::get_stream(t.live()),
                                c"stream_result_to: failed to connect to ".as_ptr(),
                            ),
                            &raw const (*this).host_name,
                        ),
                        c":".as_ptr(),
                    ),
                    &raw const (*this).port_num,
                );
            }
        }
    }
}

// End of class Streaming Listener

// class OsStackTraceGetter

pub static ELIDED_FRAMES_MARKER: rt::Const<*const i8> = rt::Const::new(c"... Google Test internal frames ...".as_ptr());

impl OsStackTraceGetter {
    pub unsafe fn current_stack_trace(ret: *mut basic_string<i8>, this: *mut Self, max_depth: i32, skip_count: i32) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }

    pub unsafe fn upon_leaving_g_test(this: *mut Self) {}
}

/// A helper class that creates the premature-exit file in its
/// constructor and deletes the file in its destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrematureExitFile {
    pub premature_exit_filepath: basic_string<i8>,
}

impl ScopedPrematureExitFile {
    #[inline]
    pub unsafe fn construct(this: *mut Self, premature_exit_filepath: *const i8) {
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).premature_exit_filepath,
            if !premature_exit_filepath.is_null() { premature_exit_filepath } else { rt::EMPTY.as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        // If a path to the premature-exit file is specified...
        if !<basic_string<i8>>::empty(&raw const (*this).premature_exit_filepath) {
            // create the file with a single "0" character in it.  I/O
            // errors are ignored as there's nothing better we can do and we
            // don't want to fail the test because of this.
            let pfile = f_open(<basic_string<i8>>::c_str(&raw const (*this).premature_exit_filepath), c"w".as_ptr());
            if !pfile.is_null() {
                fwrite(c"0".as_ptr() as *const rt::c_void, 1, 1, pfile);
                fclose(pfile);
            } else {
                <basic_string<i8>>::clear(&raw mut (*this).premature_exit_filepath);
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !<basic_string<i8>>::empty(&raw const (*this).premature_exit_filepath) {
            let retval = remove(<basic_string<i8>>::c_str(&raw const (*this).premature_exit_filepath));
            if retval != 0 {
                {
                    rt::temp!(t, GTestLog);
                    GTestLog::construct(
                        t.p(),
                        GTestLogSeverity::GTEST_ERROR,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        5192,
                    );
                    basic_ostream::shl_i32(
                        print_str(
                            print_string(
                                print_str(
                                    GTestLog::get_stream(t.live()),
                                    c"Failed to remove premature exit filepath \"".as_ptr(),
                                ),
                                &raw const (*this).premature_exit_filepath,
                            ),
                            c"\" with error ".as_ptr(),
                        ),
                        retval,
                    );
                }
            }
        }
        <basic_string<i8>>::destroy(&raw mut (*this).premature_exit_filepath);
    }
}

impl rt::Destroy for ScopedPrematureExitFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedPrematureExitFile) { ScopedPrematureExitFile::destroy(this) }
}

impl TestEventListeners {
    // class TestEventListeners

    pub unsafe fn construct(this: *mut Self) {
        (*this).repeater = rt::new_at(
            rt::operator_new(size_of::<TestEventRepeater>()) as *mut TestEventRepeater,
            TestEventRepeater::new(),
        );
        (*this).default_result_printer = std::ptr::null_mut::<TestEventListener>();
        (*this).default_xml_generator = std::ptr::null_mut::<TestEventListener>();
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).repeater.is_null() {
            ((**((*this).repeater as *const *const TestEventRepeaterVtable)).delete)((*this).repeater);
        }
    }

    /// Appends an event listener to the end of the list. Google Test assumes
    /// the ownership of the listener (i.e. it will delete the listener when
    /// the test program finishes).
    /// Returns the standard listener responsible for the default console
    /// output.  Can be removed from the listeners list to shut down default
    /// console output.  Note that removing this object from the listener list
    /// with Release transfers its ownership to the user.
    pub unsafe fn append(this: *mut Self, listener: *mut TestEventListener) {
        TestEventRepeater::append((*this).repeater, listener);
    }

    /// Removes the given event listener from the list and returns it.  It then
    /// becomes the caller's responsibility to delete the listener. Returns
    /// NULL if the listener is not found in the list.
    pub unsafe fn release(this: *mut Self, listener: *mut TestEventListener) -> *mut TestEventListener {
        if listener == (*this).default_result_printer {
            (*this).default_result_printer = std::ptr::null_mut::<TestEventListener>();
        } else if listener == (*this).default_xml_generator {
            (*this).default_xml_generator = std::ptr::null_mut::<TestEventListener>();
        }
        TestEventRepeater::release((*this).repeater, listener)
    }

    /// Returns repeater that broadcasts the TestEventListener events to all
    /// subscribers.
    pub unsafe fn repeater(this: *mut Self) -> *mut TestEventListener { (*this).repeater as *mut TestEventListener }

    /// Sets the default_result_printer attribute to the provided listener.
    /// The listener is also added to the listener list and previous
    /// default_result_printer is removed from it and deleted. The listener can
    /// also be NULL in which case it will not be added to the list. Does
    /// nothing if the previous and the current listener objects are the same.
    pub unsafe fn set_default_result_printer(this: *mut Self, listener: *mut TestEventListener) {
        if (*this).default_result_printer != listener {
            // It is an error to pass this method a listener that is already in the
            // list.
            let p = Self::release(this, (*this).default_result_printer);
            if !p.is_null() {
                ((**(p as *const *const TestEventListenerVtable)).delete)(p);
            }
            (*this).default_result_printer = listener;
            if !listener.is_null() {
                Self::append(this, listener);
            }
        }
    }

    /// Sets the default_xml_generator attribute to the provided listener.  The
    /// listener is also added to the listener list and previous
    /// default_xml_generator is removed from it and deleted. The listener can
    /// also be NULL in which case it will not be added to the list. Does
    /// nothing if the previous and the current listener objects are the same.
    pub unsafe fn set_default_xml_generator(this: *mut Self, listener: *mut TestEventListener) {
        if (*this).default_xml_generator != listener {
            // It is an error to pass this method a listener that is already in the
            // list.
            let p = Self::release(this, (*this).default_xml_generator);
            if !p.is_null() {
                ((**(p as *const *const TestEventListenerVtable)).delete)(p);
            }
            (*this).default_xml_generator = listener;
            if !listener.is_null() {
                Self::append(this, listener);
            }
        }
    }

    /// Controls whether events will be forwarded by the repeater to the
    /// listeners in the list.
    pub unsafe fn event_forwarding_enabled(this: *const Self) -> bool {
        TestEventRepeater::forwarding_enabled((*this).repeater)
    }

    /// Controls whether events will be forwarded by the repeater to the
    /// listeners in the list.
    pub unsafe fn suppress_event_forwarding(this: *mut Self, suppress: bool) {
        TestEventRepeater::set_forwarding_enabled((*this).repeater, !suppress);
    }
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
    pub unsafe fn get_instance() -> *mut Self {
        if GET_INSTANCE_INSTANCE_GUARD.begin() {
            Self::construct(GET_INSTANCE_INSTANCE.p());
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
    pub unsafe fn successful_test_suite_count(this: *const Self) -> i32 {
        UnitTestImpl::successful_test_suite_count(Self::impl_const(this))
    }

    /// Gets the number of failed test suites.
    pub unsafe fn failed_test_suite_count(this: *const Self) -> i32 {
        UnitTestImpl::failed_test_suite_count(Self::impl_const(this))
    }

    /// Gets the number of all test suites.
    pub unsafe fn total_test_suite_count(this: *const Self) -> i32 {
        UnitTestImpl::total_test_suite_count(Self::impl_const(this))
    }

    /// Gets the number of all test suites that contain at least one test
    /// that should run.
    pub unsafe fn test_suite_to_run_count(this: *const Self) -> i32 {
        UnitTestImpl::test_suite_to_run_count(Self::impl_const(this))
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn successful_test_case_count(this: *const Self) -> i32 {
        UnitTestImpl::successful_test_suite_count(Self::impl_const(this))
    }

    pub unsafe fn failed_test_case_count(this: *const Self) -> i32 {
        UnitTestImpl::failed_test_suite_count(Self::impl_const(this))
    }

    pub unsafe fn total_test_case_count(this: *const Self) -> i32 {
        UnitTestImpl::total_test_suite_count(Self::impl_const(this))
    }

    pub unsafe fn test_case_to_run_count(this: *const Self) -> i32 {
        UnitTestImpl::test_suite_to_run_count(Self::impl_const(this))
    }

    /// Gets the number of successful tests.
    pub unsafe fn successful_test_count(this: *const Self) -> i32 {
        UnitTestImpl::successful_test_count(Self::impl_const(this))
    }

    /// Gets the number of skipped tests.
    pub unsafe fn skipped_test_count(this: *const Self) -> i32 {
        UnitTestImpl::skipped_test_count(Self::impl_const(this))
    }

    /// Gets the number of failed tests.
    pub unsafe fn failed_test_count(this: *const Self) -> i32 {
        UnitTestImpl::failed_test_count(Self::impl_const(this))
    }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(this: *const Self) -> i32 {
        UnitTestImpl::reportable_disabled_test_count(Self::impl_const(this))
    }

    /// Gets the number of disabled tests.
    pub unsafe fn disabled_test_count(this: *const Self) -> i32 {
        UnitTestImpl::disabled_test_count(Self::impl_const(this))
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(this: *const Self) -> i32 {
        UnitTestImpl::reportable_test_count(Self::impl_const(this))
    }

    /// Gets the number of all tests.
    pub unsafe fn total_test_count(this: *const Self) -> i32 { UnitTestImpl::total_test_count(Self::impl_const(this)) }

    /// Gets the number of tests that should run.
    pub unsafe fn test_to_run_count(this: *const Self) -> i32 {
        UnitTestImpl::test_to_run_count(Self::impl_const(this))
    }

    /// Gets the time of the test program start, in ms from the start of the
    /// UNIX epoch.
    pub unsafe fn start_timestamp(this: *const Self) -> isize { UnitTestImpl::start_timestamp(Self::impl_const(this)) }

    /// Gets the elapsed time, in milliseconds.
    pub unsafe fn elapsed_time(this: *const Self) -> isize { UnitTestImpl::elapsed_time(Self::impl_const(this)) }

    /// Returns true if and only if the unit test passed (i.e. all test suites
    /// passed).
    pub unsafe fn passed(this: *const Self) -> bool { UnitTestImpl::passed(Self::impl_const(this)) }

    /// Returns true if and only if the unit test failed (i.e. some test suite
    /// failed or something outside of all tests failed).
    pub unsafe fn failed(this: *const Self) -> bool { UnitTestImpl::failed(Self::impl_const(this)) }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_test_suite(this: *const Self, i: i32) -> *const TestSuite {
        UnitTestImpl::get_test_suite(Self::impl_const(this), i)
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn get_test_case(this: *const Self, i: i32) -> *const TestSuite {
        UnitTestImpl::get_test_case(Self::impl_const(this), i)
    }

    /// Returns the TestResult containing information on test failures and
    /// properties logged outside of individual test suites.
    pub unsafe fn ad_hoc_test_result(this: *const Self) -> *const TestResult {
        UnitTestImpl::ad_hoc_test_result(Self::impl_const(this))
    }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn get_mutable_test_suite(this: *mut Self, i: i32) -> *mut TestSuite {
        UnitTestImpl::get_mutable_suite_case(Self::impl_(this), i)
    }

    /// Invokes OsStackTrackGetterInterface::upon_leaving_g_test. upon_leaving_g_test()
    /// should be called immediately before Google Test calls user code. It saves
    /// some information about the current stack that current_stack_trace() will use
    /// to find and hide Google Test stack frames.
    pub unsafe fn upon_leaving_g_test(this: *mut Self) {
        let object = UnitTestImpl::os_stack_trace_getter(Self::impl_(this));
        OsStackTraceGetter::upon_leaving_g_test(object as *mut OsStackTraceGetter);
    }

    /// Sets the TestSuite object for the test that's currently running.
    pub unsafe fn set_current_test_suite(this: *mut Self, a_current_test_suite: *mut TestSuite) {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).mutex.base));
        UnitTestImpl::set_current_test_suite((*this).impl_, a_current_test_suite);
    }

    /// Sets the TestInfo object for the test that's currently running.
    pub unsafe fn set_current_test_info(this: *mut Self, a_current_test_info: *mut TestInfo) {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).mutex.base));
        UnitTestImpl::set_current_test_info((*this).impl_, a_current_test_info);
    }

    /// Returns the list of event listeners that can be used to track events
    /// inside Google Test.
    pub unsafe fn listeners(this: *mut Self) -> *mut TestEventListeners { UnitTestImpl::listeners(Self::impl_(this)) }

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
    pub unsafe fn add_environment(this: *mut Self, env: *mut Environment) -> *mut Environment {
        if env.is_null() {
            return std::ptr::null_mut::<Environment>();
        }
        VectorEnvironment::push_back(UnitTestImpl::environments((*this).impl_), env);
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
        this: *mut Self,
        result_type: TestPartResultType,
        file_name: basic_string_view<i8, CharTraitsI8>,
        line_number: i32,
        message: *const basic_string<i8>,
        os_stack_trace: *const basic_string<i8>,
    ) {
        rt::object!(msg = Message::construct());
        Message::shl_string(msg, message);
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).mutex.base));
        if !VectorTraceInfo::empty(UnitTestImpl::gtest_trace_stack((*this).impl_)) {
            Message::shl_i8_array::<8>(
                Message::shl_i8_array::<12>(
                    Message::shl_i8_array::<2>(msg, rt::literal(b"\n\0")),
                    rt::literal(b"Google Test\0"),
                ),
                rt::literal(b" trace:\0"),
            );
            let mut i = VectorTraceInfo::size(UnitTestImpl::gtest_trace_stack((*this).impl_));
            while i > 0 {
                let trace =
                    VectorTraceInfo::index(UnitTestImpl::gtest_trace_stack((*this).impl_), i - 1) as *const TraceInfo;
                {
                    rt::temp!(t, basic_string<i8>);
                    Message::shl_string(
                        Message::shl_i8_array::<2>(
                            Message::shl_string(Message::shl_i8_array::<2>(msg, rt::literal(b"\n\0")), {
                                format_file_location(t.p(), (*trace).file, (*trace).line);
                                t.live()
                            }),
                            rt::literal(b" \0"),
                        ),
                        &raw const (*trace).message,
                    );
                }
                i -= 1;
            }
        }
        if !<basic_string<i8>>::c_str(os_stack_trace).is_null() && !<basic_string<i8>>::empty(os_stack_trace) {
            Message::shl_string(Message::shl_i8_array::<15>(msg, STACK_TRACE_MARKER.p()), os_stack_trace);
        } else {
            Message::shl_i8_array::<2>(msg, rt::literal(b"\n\0"));
        }
        rt::local!(result, TestPartResult);
        {
            rt::temp!(t, basic_string<i8>);
            Message::get_string(t.p(), msg);
            TestPartResult::construct(
                result,
                result_type,
                file_name,
                line_number,
                basic_string_view::<i8, CharTraitsI8>::from_s(<basic_string<i8>>::c_str(t.live())),
            );
        }
        let _result = rt::guard(result);
        let object = UnitTestImpl::get_test_part_result_reporter_for_current_thread((*this).impl_);
        ((**(object as *const *const TestPartResultReporterInterfaceVtable)).report_test_part_result)(object, result);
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
    pub unsafe fn record_property(
        this: *mut Self,
        key: basic_string_view<i8, CharTraitsI8>,
        value: basic_string_view<i8, CharTraitsI8>,
    ) {
        {
            rt::temp!(t, TestProperty);
            UnitTestImpl::record_property((*this).impl_, {
                TestProperty::construct(t.p(), key, value);
                t.live()
            });
        }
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
    pub unsafe fn run(this: *mut Self) -> i32 {
        let in_death_test_child_process = !<basic_string<i8>>::empty(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p());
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
                std::ptr::null::<i8>()
            } else {
                get_env(c"TEST_PREMATURE_EXIT_FILE".as_ptr())
            })
        );
        // Captures the value of GTEST_FLAG(catch_exceptions).  This value will be
        // used for the duration of the program.
        UnitTestImpl::set_catch_exceptions(Self::impl_(this), *FLAGS_GTEST_CATCH_EXCEPTIONS.p());
        if handle_exceptions_in_method_if_supported::<UnitTestImpl, bool>(
            Self::impl_(this),
            rt::MemberFn::new(UnitTestImpl::run_all_tests as unsafe fn(*mut UnitTestImpl) -> bool),
            c"auxiliary test code (environments or event listeners)".as_ptr(),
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
    pub unsafe fn original_working_dir(this: *const Self) -> *const i8 {
        FilePath::c_str(&raw const (*(*this).impl_).original_working_dir)
    }

    /// Returns the TestSuite object for the test that's currently running,
    /// or NULL if no test is running.
    pub unsafe fn current_test_suite(this: *const Self) -> *const TestSuite {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*(this as *mut Self)).mutex.base));
        UnitTestImpl::current_test_suite((*this).impl_)
    }

    // Legacy API is still available but deprecated

    // Legacy API is still available but deprecated

    pub unsafe fn current_test_case(this: *const Self) -> *const TestSuite {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*(this as *mut Self)).mutex.base));
        UnitTestImpl::current_test_suite((*this).impl_)
    }

    /// Returns the TestInfo object for the test that's currently running,
    /// or NULL if no test is running.
    pub unsafe fn current_test_info(this: *const Self) -> *const TestInfo {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*(this as *mut Self)).mutex.base));
        UnitTestImpl::current_test_info((*this).impl_)
    }

    /// Returns the random seed used at the start of the current test run.
    pub unsafe fn random_seed(this: *const Self) -> i32 { UnitTestImpl::random_seed((*this).impl_) }

    /// Returns the ParameterizedTestSuiteRegistry object used to keep track of
    /// value-parameterized tests and instantiate and register them.
    ///
    /// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
    /// Returns ParameterizedTestSuiteRegistry object used to keep track of
    /// value-parameterized tests and instantiate and register them.
    pub unsafe fn parameterized_test_registry(this: *mut Self) -> *mut ParameterizedTestSuiteRegistry {
        UnitTestImpl::parameterized_test_registry((*this).impl_)
    }

    /// Creates an empty UnitTest.
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const UNIT_TEST_VTABLE.0.0.slots as *const rt::Table;
        Mutex::construct(&raw mut (*this).mutex);
        let p = rt::operator_new(size_of::<UnitTestImpl>()) as *mut UnitTestImpl;
        UnitTestImpl::construct(p, this);
        (*this).impl_ = p;
    }

    /// D'tor
    /// Destructor of UnitTest.
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const UNIT_TEST_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).impl_.is_null() {
            ((**((*this).impl_ as *const *const UnitTestImplVtable)).delete)((*this).impl_);
        }
        Mutex::destroy(&raw mut (*this).mutex);
    }

    /// Pushes a trace defined by SCOPED_TRACE() on to the per-thread
    /// Google Test trace stack.
    pub unsafe fn push_g_test_trace(this: *mut Self, trace: *const TraceInfo) {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).mutex.base));
        VectorTraceInfo::push_back_2(UnitTestImpl::gtest_trace_stack((*this).impl_), trace);
    }

    /// Pops a trace from the per-thread Google Test trace stack.
    pub unsafe fn pop_g_test_trace(this: *mut Self) {
        rt::object!(lock = GTestMutexLock::construct(&raw mut (*this).mutex.base));
        VectorTraceInfo::pop_back_2(UnitTestImpl::gtest_trace_stack((*this).impl_));
    }
}

impl UnitTestImpl {
    pub unsafe fn construct(this: *mut Self, parent: *mut UnitTest) {
        (*this).vptr = &raw const UNIT_TEST_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent = parent;
        FilePath::construct(&raw mut (*this).original_working_dir);
        DefaultGlobalTestPartResultReporter::construct(&raw mut (*this).default_global_test_part_result_reporter, this);
        DefaultPerThreadTestPartResultReporter::construct(
            &raw mut (*this).default_per_thread_test_part_result_reporter,
            this,
        );
        (*this).global_test_part_result_reporter =
            &raw mut (*this).default_global_test_part_result_reporter as *mut TestPartResultReporterInterface;
        Mutex::construct(&raw mut (*this).global_test_part_result_reporter_mutex);
        (*this).per_thread_test_part_result_reporter = ThreadLocal::<*mut TestPartResultReporterInterface>::with_value(
            &(&raw mut (*this).default_per_thread_test_part_result_reporter as *mut TestPartResultReporterInterface),
        );
        (*this).environments = VectorEnvironment::new();
        (*this).test_suites = VectorTestSuite::new();
        (*this).test_suites_by_name = UnorderedMapTestSuite::new();
        (*this).test_suite_indices = VectorI32Allocator::new();
        (*this).parameterized_test_registry = ParameterizedTestSuiteRegistry::new();
        TypeParameterizedTestSuiteRegistry::construct(&raw mut (*this).type_parameterized_test_registry);
        SetStringString::construct(&raw mut (*this).ignored_parameterized_test_suites);
        (*this).parameterized_tests_registered = false;
        (*this).last_death_test_suite = -1;
        (*this).current_test_suite = std::ptr::null_mut::<TestSuite>();
        (*this).current_test_info = std::ptr::null_mut::<TestInfo>();
        TestResult::construct(&raw mut (*this).ad_hoc_test_result);
        TestEventListeners::construct(&raw mut (*this).listeners);
        (*this).os_stack_trace_getter = std::ptr::null_mut::<OsStackTraceGetterInterface>();
        (*this).post_flag_parse_init_performed = false;
        (*this).random_seed = 0;
        (*this).random = Random::new(0);
        (*this).start_timestamp = 0;
        (*this).elapsed_time = 0;
        (*this).internal_run_death_test_flag = UniquePtrInternalRunDeathTestFlag::new();
        (*this).death_test_factory = UniquePtrDeathTestFactory::with_p(rt::new_at(
            rt::operator_new(size_of::<DefaultDeathTestFactory>()) as *mut DefaultDeathTestFactory,
            DefaultDeathTestFactory::new(),
        ) as *mut DeathTestFactory);
        (*this).gtest_trace_stack = ThreadLocal::<VectorTraceInfo>::new();
        (*this).catch_exceptions = false;
        TestEventListeners::set_default_result_printer(
            Self::listeners(this),
            rt::new_at(
                rt::operator_new(size_of::<PrettyUnitTestResultPrinter>()) as *mut PrettyUnitTestResultPrinter,
                PrettyUnitTestResultPrinter::new(),
            ) as *mut TestEventListener,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const UNIT_TEST_IMPL_VTABLE.0.0.slots as *const rt::Table;
        // Deletes every TestSuite.
        for_each::<TestSuite>(&raw const (*this).test_suites, Some(delete_test_suite));
        // Deletes every Environment.
        for_each::<Environment>(&raw const (*this).environments, Some(delete_environment));
        if !(*this).os_stack_trace_getter.is_null() {
            ((**((*this).os_stack_trace_getter as *const *const OsStackTraceGetterInterfaceVtable)).delete)(
                (*this).os_stack_trace_getter,
            );
        }
        ThreadLocal::<VectorTraceInfo>::destroy(&raw mut (*this).gtest_trace_stack);
        UniquePtrDeathTestFactory::destroy::<(), (), ()>(&raw mut (*this).death_test_factory);
        UniquePtrInternalRunDeathTestFlag::destroy_2::<()>(&raw mut (*this).internal_run_death_test_flag);
        TestEventListeners::destroy(&raw mut (*this).listeners);
        TestResult::destroy(&raw mut (*this).ad_hoc_test_result);
        SetStringString::destroy_3(&raw mut (*this).ignored_parameterized_test_suites);
        TypeParameterizedTestSuiteRegistry::destroy(&raw mut (*this).type_parameterized_test_registry);
        ParameterizedTestSuiteRegistry::destroy(&raw mut (*this).parameterized_test_registry);
        VectorI32Allocator::destroy(&raw mut (*this).test_suite_indices);
        UnorderedMapTestSuite::destroy_6(&raw mut (*this).test_suites_by_name);
        VectorTestSuite::destroy(&raw mut (*this).test_suites);
        VectorEnvironment::destroy(&raw mut (*this).environments);
        ThreadLocal::<*mut TestPartResultReporterInterface>::destroy(
            &raw mut (*this).per_thread_test_part_result_reporter,
        );
        Mutex::destroy(&raw mut (*this).global_test_part_result_reporter_mutex);
        DefaultPerThreadTestPartResultReporter::destroy(&raw mut (*this).default_per_thread_test_part_result_reporter);
        DefaultGlobalTestPartResultReporter::destroy(&raw mut (*this).default_global_test_part_result_reporter);
        FilePath::destroy(&raw mut (*this).original_working_dir);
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
    pub unsafe fn record_property(this: *mut Self, test_property: *const TestProperty) {
        rt::object!(basic_string<i8>, xml_element = <basic_string<i8>>::construct());
        let test_result: *mut TestResult = if !(*this).current_test_info.is_null() {
            <basic_string<i8>>::assign_str_2(xml_element, c"testcase".as_ptr());
            &raw mut (*(*this).current_test_info).result
        } else if !(*this).current_test_suite.is_null() {
            <basic_string<i8>>::assign_str_2(xml_element, c"testsuite".as_ptr());
            &raw mut (*(*this).current_test_suite).ad_hoc_test_result
        } else {
            <basic_string<i8>>::assign_str_2(xml_element, c"testsuites".as_ptr());
            &raw mut (*this).ad_hoc_test_result
        }; // TestResult appropriate for property recording.
        TestResult::record_property(test_result, xml_element, test_property);
    }

    /// Disables event forwarding if the control is currently in a death test
    /// subprocess. Must not be called before InitGoogleTest.
    pub unsafe fn suppress_test_events_if_in_subprocess(this: *mut Self) {
        if !eq_unique_ptr::<InternalRunDeathTestFlag, default_delete<InternalRunDeathTestFlag>>(
            (*this).internal_run_death_test_flag,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            TestEventListeners::suppress_event_forwarding(Self::listeners(this), true);
        }
    }

    /// Initializes the event listener performing XML output as specified by
    /// UnitTestOptions. Must not be called before InitGoogleTest.
    /// Initializes event listeners performing XML output as specified by
    /// UnitTestOptions. Must not be called before InitGoogleTest.
    pub unsafe fn configure_xml_output(this: *mut Self) {
        rt::object!(basic_string<i8>, output_format = UnitTestOptions::get_output_format());
        if eq_str(output_format, c"xml".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                TestEventListeners::set_default_xml_generator(
                    Self::listeners(this),
                    &raw mut (*{
                        let p =
                            rt::operator_new(size_of::<XmlUnitTestResultPrinter>()) as *mut XmlUnitTestResultPrinter;
                        UnitTestOptions::get_absolute_path_to_output_file(t.p());
                        XmlUnitTestResultPrinter::construct(p, <basic_string<i8>>::c_str(t.live()));
                        p
                    })
                    .base
                    .base,
                );
            }
        } else if eq_str(output_format, c"json".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                TestEventListeners::set_default_xml_generator(
                    Self::listeners(this),
                    &raw mut (*{
                        let p =
                            rt::operator_new(size_of::<JsonUnitTestResultPrinter>()) as *mut JsonUnitTestResultPrinter;
                        UnitTestOptions::get_absolute_path_to_output_file(t.p());
                        JsonUnitTestResultPrinter::construct(p, <basic_string<i8>>::c_str(t.live()));
                        p
                    })
                    .base
                    .base,
                );
            }
        } else if !<basic_string<i8>>::empty(output_format) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5779,
                );
                print_str(
                    print_string(
                        print_str(GTestLog::get_stream(t.live()), c"WARNING: unrecognized output format \"".as_ptr()),
                        output_format,
                    ),
                    c"\" ignored.".as_ptr(),
                );
            }
        }
    }

    /// Initializes the event listener for streaming test results to a socket.
    /// Must not be called before InitGoogleTest.
    /// Initializes event listeners for streaming test results in string form.
    /// Must not be called before InitGoogleTest.
    pub unsafe fn configure_streaming_output(this: *mut Self) {
        let target = FLAGS_GTEST_STREAM_RESULT_TO.p() as *const basic_string<i8>;
        if !<basic_string<i8>>::empty(target) {
            let pos = <basic_string<i8>>::find_2(target, b':' as i8, 0);
            if pos != usize::MAX {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    TestEventListeners::append(
                        Self::listeners(this),
                        &raw mut (*rt::new_at(
                            rt::operator_new(size_of::<StreamingListener>()) as *mut StreamingListener,
                            StreamingListener::new(
                                {
                                    <basic_string<i8>>::substr(t.p(), target, 0, pos);
                                    t.live()
                                },
                                {
                                    <basic_string<i8>>::substr(t_2.p(), target, pos + 1, usize::MAX);
                                    t_2.live()
                                },
                            ),
                        ))
                        .base
                        .base,
                    );
                }
            } else {
                {
                    rt::temp!(t, GTestLog);
                    GTestLog::construct(
                        t.p(),
                        GTestLogSeverity::GTEST_WARNING,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        5801,
                    );
                    print_str(
                        print_string(
                            print_str(GTestLog::get_stream(t.live()), c"unrecognized streaming target \"".as_ptr()),
                            target,
                        ),
                        c"\" ignored.".as_ptr(),
                    );
                }
            }
        }
    }

    /// Performs initialization dependent upon flag values obtained in
    /// ParseGoogleTestFlagsOnly.  Is called from InitGoogleTest after the call to
    /// ParseGoogleTestFlagsOnly.  In case a user neglects to call InitGoogleTest
    /// this function is also called from run_all_tests.  Since this function can be
    /// called more than once, it has to be idempotent.
    pub unsafe fn post_flag_parsing_init(this: *mut Self) {
        // Ensures that this function does not execute more than once.
        if !(*this).post_flag_parse_init_performed {
            (*this).post_flag_parse_init_performed = true;
            Self::init_death_test_subprocess_control_info(this);
            Self::suppress_test_events_if_in_subprocess(this);
            // Registers parameterized tests. This makes parameterized tests
            // available to the UnitTest reflection API without running
            // RUN_ALL_TESTS.
            Self::register_parameterized_tests(this);
            // Configures listeners for XML output. This makes it possible for users
            // to shut down the default XML output before invoking RUN_ALL_TESTS.
            Self::configure_xml_output(this);
            if *FLAGS_GTEST_BRIEF.p() {
                TestEventListeners::set_default_result_printer(
                    Self::listeners(this),
                    rt::new_at(
                        rt::operator_new(size_of::<BriefUnitTestResultPrinter>()) as *mut BriefUnitTestResultPrinter,
                        BriefUnitTestResultPrinter::new(),
                    ) as *mut TestEventListener,
                );
            }
            // Configures listeners for streaming test results to the specified server.
            Self::configure_streaming_output(this);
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
        this: *mut Self,
        test_suite_name: *const basic_string<i8>,
        type_param: *const i8,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
    ) -> *mut TestSuite {
        // During initialization, all TestInfos for a given suite are added in
        // sequence. To optimize this case, see if the most recently added suite is
        // the one being requested now.
        if !VectorTestSuite::empty(&raw const (*this).test_suites)
            && eq(&raw const (**VectorTestSuite::rbegin(&raw mut (*this).test_suites).deref_4()).name, test_suite_name)
        {
            return *VectorTestSuite::rbegin(&raw mut (*this).test_suites).deref_4();
        }
        // Fall back to searching the collection.
        let item_it = UnorderedMapTestSuite::find(&raw mut (*this).test_suites_by_name, test_suite_name);
        if !unordered_map::eq::<basic_string<i8>, *mut TestSuite>(
            item_it,
            UnorderedMapTestSuite::end(&raw mut (*this).test_suites_by_name),
        ) {
            return (*item_it.arrow()).second;
        }
        // Not found. Create a new instance.
        let new_test_suite = rt::operator_new(size_of::<TestSuite>()) as *mut TestSuite;
        TestSuite::construct(new_test_suite, test_suite_name, type_param, set_up_tc, tear_down_tc);
        UnorderedMapTestSuite::emplace::<
            *const basic_string<i8>,
            *const *mut TestSuite,
            *const basic_string<i8>,
            *const *mut TestSuite,
        >(&raw mut (*this).test_suites_by_name, test_suite_name, &raw const new_test_suite);
        rt::local!(death_test_suite_filter, UnitTestFilter);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                DEATH_TEST_SUITE_FILTER.p() as *const i8,
                rt::zeroed!(allocator<i8>),
            );
            UnitTestFilter::construct(death_test_suite_filter, t.live());
        }
        let _death_test_suite_filter = rt::guard(death_test_suite_filter);
        // Is this a death test suite?
        if UnitTestFilter::matches_name(death_test_suite_filter, test_suite_name) {
            // Yes.  Inserts the test suite after the last death test suite
            // defined so far.  This only works when the test suites haven't
            // been shuffled.  Otherwise we may end up running a death test
            // after a non-death test.
            (*this).last_death_test_suite = (*this).last_death_test_suite.wrapping_add(1);
            VectorTestSuite::insert(
                &raw mut (*this).test_suites,
                __wrap_iter::<*const *mut TestSuite>::from_ptr(
                    VectorTestSuite::begin(&raw mut (*this).test_suites).add((*this).last_death_test_suite as isize),
                ),
                &raw const new_test_suite,
            );
        } else {
            // No.  Appends to the end of the list.
            VectorTestSuite::push_back(&raw mut (*this).test_suites, new_test_suite);
        }
        VectorI32Allocator::push_back_move_move(
            &raw mut (*this).test_suite_indices,
            VectorI32Allocator::size(&raw const (*this).test_suite_indices) as i32,
        );
        new_test_suite
    }
}

/// Helpers for setting up / tearing down the given environment.  They
/// are for use in the ForEach() function.
pub unsafe fn set_up_environment(env: *mut Environment) { ((**(env as *const *const EnvironmentVtable)).set_up)(env); }

pub unsafe fn tear_down_environment(env: *mut Environment) {
    ((**(env as *const *const EnvironmentVtable)).tear_down)(env);
}

// If the environment variable TEST_WARNINGS_OUTPUT_FILE was provided, appends
// `str` to the file, creating the file if necessary.

pub unsafe fn append_to_test_warnings_output_file(str_: *const basic_string<i8>) {
    let filename = get_env(TEST_WARNINGS_OUTPUT_FILE.p() as *const i8);
    if filename.is_null() {
        return;
    }
    let file = f_open(filename, c"a".as_ptr());
    if file.is_null() {
        return;
    }
    if !is_true(
        fwrite(<basic_string<i8>>::data(str_) as *const rt::c_void, 1, <basic_string<i8>>::size(str_), file)
            == <basic_string<i8>>::size(str_),
    ) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                5926,
            );
            print_str(
                GTestLog::get_stream(t.live()),
                c"Condition fwrite(str.data(), 1, str.size(), file) == str.size() failed. ".as_ptr(),
            );
        }
    }
    if !is_true(f_close(file) == 0) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                5927,
            );
            print_str(GTestLog::get_stream(t.live()), c"Condition posix::FClose(file) == 0 failed. ".as_ptr());
        }
    }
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
    pub unsafe fn run_all_tests(this: *mut Self) -> bool {
        // True if and only if Google Test is initialized before RUN_ALL_TESTS() is
        // called.
        let gtest_is_initialized_before_run_all_tests = g_test_is_initialized();
        // Do not run any test if the --help flag was specified.
        if *G_HELP_FLAG.p() {
            return true;
        }
        // Repeats the call to the post-flag parsing initialization in case the
        // user didn't call InitGoogleTest.
        Self::post_flag_parsing_init(this);
        // Handle the case where the program has no tests linked.
        // Sometimes this is a programmer mistake, but sometimes it is intended.
        if Self::total_test_count(this) == 0 {
            let fail_if_no_test_linked = *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p();
            colored_printf(
                GTestColor::Red,
                c"%s %s\n".as_ptr(),
                rt::va!(
                    NO_TEST_LINKED_MESSAGE.p() as *const i8,
                    if fail_if_no_test_linked {
                        NO_TEST_LINKED_FATAL.p() as *const i8
                    } else {
                        NO_TEST_LINKED_WARNING.p() as *const i8
                    }
                ),
            );
            if fail_if_no_test_linked {
                return false;
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                add_string_move(
                    t_4.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_string_move(
                                    t_3.p(),
                                    {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            NO_TEST_LINKED_MESSAGE.p() as *const i8,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    },
                                    b' ' as i8,
                                );
                                t_3.live()
                            },
                            NO_TEST_LINKED_WARNING.p() as *const i8,
                        );
                        t_2.live()
                    },
                    b'\n' as i8,
                );
                append_to_test_warnings_output_file(t_4.live());
            }
        }
        // Even if sharding is not on, test runners may want to use the
        // GTEST_SHARD_STATUS_FILE to query whether the test supports the sharding
        // protocol.
        write_to_shard_status_file_if_needed();
        // True if and only if we are in a subprocess for running a thread-safe-style
        // death test.
        let in_subprocess_for_death_test =
            !eq_unique_ptr::<InternalRunDeathTestFlag, default_delete<InternalRunDeathTestFlag>>(
                (*this).internal_run_death_test_flag,
                std::ptr::null_mut::<rt::c_void>(),
            );
        let should_shard = self::should_shard(in_subprocess_for_death_test);
        // Compares the full test names with the filter to decide which
        // tests to run.
        let has_tests_to_run = Self::filter_tests(
            this,
            if should_shard {
                ReactionToSharding::HONOR_SHARDING_PROTOCOL
            } else {
                ReactionToSharding::IGNORE_SHARDING_PROTOCOL
            },
        ) > 0;
        // Lists the tests and exits if the --gtest_list_tests flag was specified.
        if *FLAGS_GTEST_LIST_TESTS.p() {
            // This must be called *after* filter_tests() has been called.
            Self::list_tests_matching_filter(this);
            return true;
        }
        (*this).random_seed = get_random_seed_from_flag(*FLAGS_GTEST_RANDOM_SEED.p());
        // True if and only if at least one test has failed.
        let mut failed = false;
        let repeater = TestEventListeners::repeater(Self::listeners(this));
        (*this).start_timestamp = get_time_in_millis();
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_program_start)(repeater, (*this).parent);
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
            Self::clear_non_ad_hoc_test_result(this);
            let mut timer = Timer::new();
            // Shuffles test suites and tests if requested.
            if has_tests_to_run && *FLAGS_GTEST_SHUFFLE.p() {
                Random::reseed(Self::random(this), (*this).random_seed as u32);
                // This should be done before calling on_test_iteration_start(),
                // such that a test event listener can see the actual test order
                // in the event.
                Self::shuffle_tests(this);
            }
            // Tells the unit test event listeners that the tests are about to start.
            ((**(repeater as *const *const TestEventListenerVtable)).on_test_iteration_start)(
                repeater,
                (*this).parent,
                i,
            );
            // Runs each test suite if there is at least one test to run.
            if has_tests_to_run {
                // Sets up all environments beforehand. If test environments aren't
                // recreated for each iteration, only do so on the first iteration.
                if i == 0 || recreate_environments_when_repeating {
                    ((**(repeater as *const *const TestEventListenerVtable)).on_environments_set_up_start)(
                        repeater,
                        (*this).parent,
                    );
                    for_each::<Environment>(&raw const (*this).environments, Some(set_up_environment));
                    ((**(repeater as *const *const TestEventListenerVtable)).on_environments_set_up_end)(
                        repeater,
                        (*this).parent,
                    );
                }
                // Runs the tests only if there was no fatal failure or skip triggered
                // during global set-up.
                if Test::is_skipped() {
                    // Emit diagnostics when global set-up calls skip, as it will not be
                    // emitted by default.
                    let test_result = Self::current_test_result(get_unit_test_impl());
                    let mut j: i32 = 0;
                    while j < TestResult::total_part_count(test_result) {
                        let test_part_result = TestResult::get_test_part_result(test_result, j);
                        if matches!(TestPartResult::type_(test_part_result), TestPartResultType::Skip) {
                            rt::object!(
                                basic_string<i8>,
                                result = <basic_string<i8>>::construct_with_s(
                                    TestPartResult::message(test_part_result),
                                    rt::zeroed!(allocator<i8>)
                                )
                            );
                            rt::printf(c"%s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(result)));
                        }
                        j += 1;
                    }
                    fflush(*stdout.p());
                } else if !Test::has_fatal_failure() {
                    let mut test_index: i32 = 0;
                    while test_index < Self::total_test_suite_count(this) {
                        TestSuite::run(Self::get_mutable_suite_case(this, test_index));
                        if *FLAGS_GTEST_FAIL_FAST.p()
                            && TestSuite::failed(Self::get_mutable_suite_case(this, test_index))
                        {
                            let mut j = test_index + 1;
                            while j < Self::total_test_suite_count(this) {
                                TestSuite::skip(Self::get_mutable_suite_case(this, j));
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
                    while test_index < Self::total_test_suite_count(this) {
                        TestSuite::skip(Self::get_mutable_suite_case(this, test_index));
                        test_index += 1;
                    }
                }
                // Tears down all environments in reverse order afterwards. If test
                // environments aren't recreated for each iteration, only do so on the
                // last iteration.
                if i == repeat.wrapping_sub(1) || recreate_environments_when_repeating {
                    ((**(repeater as *const *const TestEventListenerVtable)).on_environments_tear_down_start)(
                        repeater,
                        (*this).parent,
                    );
                    algorithm::for_each::<
                        reverse_iterator<__wrap_iter<*mut *mut Environment>>,
                        Option<unsafe fn(*mut Environment)>,
                    >(
                        VectorEnvironment::rbegin(&raw mut (*this).environments),
                        VectorEnvironment::rend(&raw mut (*this).environments),
                        Some(tear_down_environment),
                    );
                    ((**(repeater as *const *const TestEventListenerVtable)).on_environments_tear_down_end)(
                        repeater,
                        (*this).parent,
                    );
                }
            } else if *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p() {
                // If there were no tests to run, bail if we were requested to be
                // strict.
                colored_printf(GTestColor::Red, c"%s\n".as_ptr(), rt::va!(NO_TESTS_SELECTED_MESSAGE.p() as *const i8));
                return false;
            }
            (*this).elapsed_time = Timer::elapsed(&raw mut timer);
            // Tells the unit test event listener that the tests have just finished.
            ((**(repeater as *const *const TestEventListenerVtable)).on_test_iteration_end)(
                repeater,
                (*this).parent,
                i,
            );
            // Gets the result and clears it.
            if !Self::passed(this) {
                failed = true;
            }
            // Restores the original test order after the iteration.  This
            // allows the user to quickly repro a failure that happens in the
            // N-th iteration without repeating the first (N - 1) iterations.
            // This is not enclosed in "if (GTEST_FLAG(shuffle)) { ... }", in
            // case the user somehow changes the value of the flag somewhere
            // (it's always safe to unshuffle the tests).
            Self::unshuffle_tests(this);
            if *FLAGS_GTEST_SHUFFLE.p() {
                // Picks a new random seed for each iteration.
                (*this).random_seed = get_next_random_seed((*this).random_seed);
            }
            i = i.wrapping_add(1);
        }
        ((**(repeater as *const *const TestEventListenerVtable)).on_test_program_end)(repeater, (*this).parent);
        // Destroy environments in normal code, not in static teardown.
        let delete_environment_on_teardown = true;
        if delete_environment_on_teardown {
            for_each::<Environment>(&raw const (*this).environments, Some(delete_environment));
            VectorEnvironment::clear(&raw mut (*this).environments);
        }
        // Try to warn the user if no tests matched the test filter.
        if Self::should_warn_if_no_tests_match_filter(this) {
            let mut filter_warning = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"filter \"".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    FLAGS_GTEST_FILTER.p(),
                );
                add_move_str(
                    &raw mut filter_warning,
                    t_2.live(),
                    c"\" did not match any test; no tests were run\n".as_ptr(),
                );
            }
            let _filter_warning = rt::guard(&raw mut filter_warning);
            colored_printf(
                GTestColor::Red,
                c"WARNING: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const filter_warning)),
            );
            append_to_test_warnings_output_file(&raw const filter_warning);
        }
        if !gtest_is_initialized_before_run_all_tests {
            colored_printf(GTestColor::Red, c"\nIMPORTANT NOTICE - DO NOT IGNORE:\nThis test program did NOT call testing::InitGoogleTest() before calling RUN_ALL_TESTS(). This is INVALID. Soon Google Test will start to enforce the valid usage. Please fix it ASAP, or IT WILL START TO FAIL.\n".as_ptr(), rt::va!()); // NOLINT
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
    let test_shard_file = get_env(TEST_SHARD_STATUS_FILE.p() as *const i8);
    if !test_shard_file.is_null() {
        let file = f_open(test_shard_file, c"w".as_ptr());
        if file.is_null() {
            colored_printf(
                GTestColor::Red,
                c"Could not write to the test shard status file \"%s\" specified by the %s environment variable.\n"
                    .as_ptr(),
                rt::va!(test_shard_file, TEST_SHARD_STATUS_FILE.p() as *const i8),
            );
            fflush(*stdout.p());
            exit(1);
        }
        fclose(file);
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
                rt::temp!(t, Message);
                Message::construct(t.p());
                Message::new_copy(Message::shl_i8_array::<9>(
                    Message::shl_i8_array::<19>(
                        Message::shl_i8_array::<17>(
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<18>(
                                        Message::shl_i8_array::<28>(
                                            t.live(),
                                            rt::literal(b"Invalid sharding: you have \0"),
                                        ),
                                        TEST_SHARD_INDEX.p(),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                shard_index,
                            ),
                            rt::literal(b", but have left \0"),
                        ),
                        TEST_TOTAL_SHARDS.p(),
                    ),
                    rt::literal(b" unset.\n\0"),
                ))
            }
        );
        {
            rt::temp!(t, basic_string<i8>);
            colored_printf(
                GTestColor::Red,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Message::get_string(t.p(), &raw const msg);
                    t.live()
                })),
            );
        }
        fflush(*stdout.p());
        exit(1);
    } else if total_shards != -1 && shard_index == -1 {
        rt::scoped!(
            Message,
            msg = {
                rt::temp!(t, Message);
                Message::construct(t.p());
                Message::new_copy(Message::shl_i8_array::<9>(
                    Message::shl_i8_array::<18>(
                        Message::shl_i8_array::<17>(
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<19>(
                                        Message::shl_i8_array::<28>(
                                            t.live(),
                                            rt::literal(b"Invalid sharding: you have \0"),
                                        ),
                                        TEST_TOTAL_SHARDS.p(),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                total_shards,
                            ),
                            rt::literal(b", but have left \0"),
                        ),
                        TEST_SHARD_INDEX.p(),
                    ),
                    rt::literal(b" unset.\n\0"),
                ))
            }
        );
        {
            rt::temp!(t, basic_string<i8>);
            colored_printf(
                GTestColor::Red,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Message::get_string(t.p(), &raw const msg);
                    t.live()
                })),
            );
        }
        fflush(*stdout.p());
        exit(1);
    } else if shard_index < 0 || shard_index >= total_shards {
        rt::scoped!(
            Message,
            msg = {
                rt::temp!(t, Message);
                Message::construct(t.p());
                Message::new_copy(Message::shl_i8_array::<3>(
                    Message::shl::<i32>(
                        Message::shl_i8_array::<2>(
                            Message::shl_i8_array::<19>(
                                Message::shl_i8_array::<3>(
                                    Message::shl::<i32>(
                                        Message::shl_i8_array::<2>(
                                            Message::shl_i8_array::<18>(
                                                Message::shl_i8_array::<16>(
                                                    Message::shl_i8_array::<19>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<18>(
                                                                Message::shl_i8_array::<35>(
                                                                    t.live(),
                                                                    rt::literal(
                                                                        b"Invalid sharding: we require 0 <= \0",
                                                                    ),
                                                                ),
                                                                TEST_SHARD_INDEX.p(),
                                                            ),
                                                            rt::literal(b" < \0"),
                                                        ),
                                                        TEST_TOTAL_SHARDS.p(),
                                                    ),
                                                    rt::literal(b", but you have \0"),
                                                ),
                                                TEST_SHARD_INDEX.p(),
                                            ),
                                            rt::literal(b"=\0"),
                                        ),
                                        shard_index,
                                    ),
                                    rt::literal(b", \0"),
                                ),
                                TEST_TOTAL_SHARDS.p(),
                            ),
                            rt::literal(b"=\0"),
                        ),
                        total_shards,
                    ),
                    rt::literal(b".\n\0"),
                ))
            }
        );
        {
            rt::temp!(t, basic_string<i8>);
            colored_printf(
                GTestColor::Red,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Message::get_string(t.p(), &raw const msg);
                    t.live()
                })),
            );
        }
        fflush(*stdout.p());
        exit(1);
    }
    total_shards > 1
}

/// Parses the environment variable var as an Int32. If it is unset,
/// returns default_val. If it is not an Int32, prints an error
/// and aborts.
pub unsafe fn int32_from_env_or_die(var: *const i8, default_val: i32) -> i32 {
    let str_val = get_env(var);
    if str_val.is_null() {
        return default_val;
    }
    let mut result: i32 = 0;
    if {
        rt::temp!(t, Message);
        Message::construct(t.p());
        !parse_int32(
            Message::shl_i8_const(
                Message::shl_i8_array::<35>(t.live(), rt::literal(b"The value of environment variable \0")),
                var,
            ),
            str_val,
            &raw mut result,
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
    pub unsafe fn filter_tests(this: *mut Self, shard_tests: ReactionToSharding) -> i32 {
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
        rt::local!(disable_test_filter, UnitTestFilter);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                DISABLE_TEST_FILTER.p() as *const i8,
                rt::zeroed!(allocator<i8>),
            );
            UnitTestFilter::construct(disable_test_filter, t.live());
        }
        let _disable_test_filter = rt::guard(disable_test_filter);
        // num_runnable_tests are the number of tests that will
        // run across all shards (i.e., match filter and are not disabled).
        // num_selected_tests are the number of tests to be run on
        // this shard.
        let mut num_runnable_tests: i32 = 0;
        let mut num_selected_tests: i32 = 0;
        for test_suite in rt::values(
            VectorTestSuite::begin(&raw mut (*this).test_suites).__i,
            VectorTestSuite::end(&raw mut (*this).test_suites).__i,
        ) {
            let test_suite_name = &raw const (*test_suite).name;
            TestSuite::set_should_run(test_suite, false);
            let range = TestSuite::test_info_list(test_suite);
            for test_info in
                rt::values(VectorTestInfoPtrAllocator_2::begin(range).__i, VectorTestInfoPtrAllocator_2::end(range).__i)
            {
                let test_name = &raw const (*test_info).name;
                // A test is disabled if test suite name or test name matches
                // DISABLE_TEST_FILTER.
                let is_disabled = UnitTestFilter::matches_name(disable_test_filter, test_suite_name)
                    || UnitTestFilter::matches_name(disable_test_filter, test_name);
                (*test_info).is_disabled = is_disabled;
                let matches_filter =
                    PositiveAndNegativeUnitTestFilter::matches_test(gtest_flag_filter, test_suite_name, test_name);
                (*test_info).matches_filter = matches_filter;
                let is_runnable = (*FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() || !is_disabled) && matches_filter;
                let is_in_another_shard = !matches!(shard_tests, ReactionToSharding::IGNORE_SHARDING_PROTOCOL)
                    && !should_run_test_on_shard(total_shards, shard_index, num_runnable_tests);
                (*test_info).is_in_another_shard = is_in_another_shard;
                let is_selected = is_runnable && !is_in_another_shard;
                num_runnable_tests = num_runnable_tests.wrapping_add(is_runnable as i32);
                num_selected_tests = num_selected_tests.wrapping_add(is_selected as i32);
                (*test_info).should_run = is_selected;
                TestSuite::set_should_run(test_suite, TestSuite::should_run(test_suite) || is_selected);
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
    pub unsafe fn should_warn_if_no_tests_match_filter(this: *const Self) -> bool {
        if Self::total_test_count(this) == 0 {
            // No tests were linked in to program.
            // This case is handled by a different warning.
            return false;
        }
        rt::object!(gtest_flag_filter = PositiveAndNegativeUnitTestFilter::construct(FLAGS_GTEST_FILTER.p()));
        for test_suite in rt::values(
            VectorTestSuite::begin_const(&raw const (*this).test_suites).__i,
            VectorTestSuite::end_const(&raw const (*this).test_suites).__i,
        ) {
            let test_suite_name = &raw const (*test_suite).name;
            let range = TestSuite::test_info_list(test_suite);
            for test_info in
                rt::values(VectorTestInfoPtrAllocator_2::begin(range).__i, VectorTestInfoPtrAllocator_2::end(range).__i)
            {
                let test_name = &raw const (*test_info).name;
                if PositiveAndNegativeUnitTestFilter::matches_test(gtest_flag_filter, test_suite_name, test_name) {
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
pub unsafe fn print_on_one_line(mut str_: *const i8, max_length: i32) {
    if !str_.is_null() {
        let mut i: i32 = 0;
        while *str_ != 0 {
            if i >= max_length {
                rt::printf(c"...".as_ptr(), rt::va!());
                break;
            }
            if *str_ as u8 == b'\n' {
                rt::printf(c"\\n".as_ptr(), rt::va!());
                i = i.wrapping_add(2);
            } else {
                rt::printf(c"%c".as_ptr(), rt::va!(*str_ as i32));
                i = i.wrapping_add(1);
            }
            str_ = str_.add(1);
        }
    }
}

impl UnitTestImpl {
    /// Prints the names of the tests matching the user-specified filter flag.
    pub unsafe fn list_tests_matching_filter(this: *mut Self) {
        // Print at most this many characters for each type/value parameter.
        let max_param_length: i32 = 250;
        for test_suite in rt::values(
            VectorTestSuite::begin(&raw mut (*this).test_suites).__i,
            VectorTestSuite::end(&raw mut (*this).test_suites).__i,
        ) {
            let mut printed_test_suite_name = false;
            let mut j: usize = 0;
            while j < VectorTestInfoPtrAllocator_2::size(TestSuite::test_info_list(test_suite)) {
                let test_info =
                    *VectorTestInfoPtrAllocator_2::index(TestSuite::test_info_list(test_suite), j) as *const TestInfo;
                if (*test_info).matches_filter {
                    if !printed_test_suite_name {
                        printed_test_suite_name = true;
                        rt::printf(c"%s.".as_ptr(), rt::va!(TestSuite::name(test_suite)));
                        if !TestSuite::type_param(test_suite).is_null() {
                            rt::printf(c"  # %s = ".as_ptr(), rt::va!(TYPE_PARAM_LABEL.p() as *const i8));
                            // We print the type parameter on a single line to make
                            // the output easy to parse by a program.
                            print_on_one_line(TestSuite::type_param(test_suite), max_param_length);
                        }
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                    rt::printf(c"  %s".as_ptr(), rt::va!(TestInfo::name(test_info)));
                    if !TestInfo::value_param(test_info).is_null() {
                        rt::printf(c"  # %s = ".as_ptr(), rt::va!(VALUE_PARAM_LABEL.p() as *const i8));
                        // We print the value parameter on a single line to make the
                        // output easy to parse by a program.
                        print_on_one_line(TestInfo::value_param(test_info), max_param_length);
                    }
                    rt::printf(c"\n".as_ptr(), rt::va!());
                }
                j += 1;
            }
        }
        fflush(*stdout.p());
        rt::object!(basic_string<i8>, output_format = UnitTestOptions::get_output_format());
        if eq_str(output_format, c"xml".as_ptr()) || eq_str(output_format, c"json".as_ptr()) {
            let fileout: *mut IOFILE = {
                rt::temp!(t, basic_string<i8>);
                UnitTestOptions::get_absolute_path_to_output_file(t.p());
                open_file_for_writing(t.live())
            };
            rt::object!(stream = basic_stringstream::construct());
            if eq_str(output_format, c"xml".as_ptr()) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, XmlUnitTestResultPrinter);
                    {
                        XmlUnitTestResultPrinter::construct(
                            t_2.p(),
                            <basic_string<i8>>::c_str({
                                UnitTestOptions::get_absolute_path_to_output_file(t.p());
                                t.live()
                            }),
                        );
                        t_2.live();
                    }
                    XmlUnitTestResultPrinter::print_xml_tests_list(
                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        &raw const (*this).test_suites,
                    );
                }
            } else if eq_str(output_format, c"json".as_ptr()) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, JsonUnitTestResultPrinter);
                    {
                        JsonUnitTestResultPrinter::construct(
                            t_2.p(),
                            <basic_string<i8>>::c_str({
                                UnitTestOptions::get_absolute_path_to_output_file(t.p());
                                t.live()
                            }),
                        );
                        t_2.live();
                    }
                    JsonUnitTestResultPrinter::print_json_test_list(
                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        &raw const (*this).test_suites,
                    );
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::fprintf(
                    fileout,
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str({
                        string_stream_to_string(t.p(), stream);
                        t.live()
                    })),
                );
            }
            fclose(fileout);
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
    pub unsafe fn set_os_stack_trace_getter(this: *mut Self, getter: *mut OsStackTraceGetterInterface) {
        if (*this).os_stack_trace_getter != getter {
            if !(*this).os_stack_trace_getter.is_null() {
                ((**((*this).os_stack_trace_getter as *const *const OsStackTraceGetterInterfaceVtable)).delete)(
                    (*this).os_stack_trace_getter,
                );
            }
            (*this).os_stack_trace_getter = getter;
        }
    }

    /// Returns the current OS stack trace getter if it is not NULL;
    /// otherwise, creates an OsStackTraceGetter, makes it the current
    /// getter, and returns it.
    pub unsafe fn os_stack_trace_getter(this: *mut Self) -> *mut OsStackTraceGetterInterface {
        if (*this).os_stack_trace_getter.is_null() {
            (*this).os_stack_trace_getter = rt::new_at(
                rt::operator_new(size_of::<OsStackTraceGetter>()) as *mut OsStackTraceGetter,
                OsStackTraceGetter::new(),
            ) as *mut OsStackTraceGetterInterface;
        }
        (*this).os_stack_trace_getter
    }

    /// Returns the TestResult for the test that's currently running, or
    /// the TestResult for the ad hoc test if no test is running.
    /// Returns the most specific TestResult currently running.
    pub unsafe fn current_test_result(this: *mut Self) -> *mut TestResult {
        if !(*this).current_test_info.is_null() {
            return &raw mut (*(*this).current_test_info).result;
        }
        if !(*this).current_test_suite.is_null() {
            return &raw mut (*(*this).current_test_suite).ad_hoc_test_result;
        }
        &raw mut (*this).ad_hoc_test_result
    }

    /// Shuffles all test suites, and the tests within each test suite,
    /// making sure that death tests are still run first.
    pub unsafe fn shuffle_tests(this: *mut Self) {
        // Shuffles the death test suites.
        shuffle_range(
            Self::random(this),
            0,
            (*this).last_death_test_suite.wrapping_add(1),
            &raw mut (*this).test_suite_indices,
        );
        // Shuffles the non-death test suites.
        shuffle_range(
            Self::random(this),
            (*this).last_death_test_suite.wrapping_add(1),
            VectorTestSuite::size(&raw const (*this).test_suites) as i32,
            &raw mut (*this).test_suite_indices,
        );
        // Shuffles the tests inside each test suite.
        for test_suite in rt::each(
            VectorTestSuite::begin(&raw mut (*this).test_suites).__i,
            VectorTestSuite::end(&raw mut (*this).test_suites).__i,
        ) {
            TestSuite::shuffle_tests(*test_suite, Self::random(this));
        }
    }

    /// Restores the test suites and tests to their order before the first shuffle.
    pub unsafe fn unshuffle_tests(this: *mut Self) {
        let mut i: usize = 0;
        while i < VectorTestSuite::size(&raw const (*this).test_suites) {
            // Unshuffles the tests in each test suite.
            TestSuite::unshuffle_tests(*VectorTestSuite::index(&raw mut (*this).test_suites, i));
            // Resets the index of each test suite.
            *VectorI32Allocator::index(&raw mut (*this).test_suite_indices, i) = i as i32;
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
pub unsafe fn get_current_os_stack_trace_except_top(ret: *mut basic_string<i8>, skip_count: i32) {
    // We pass skip_count + 1 to skip this wrapper function in addition
    // to what the user really wants to skip.
    UnitTestImpl::current_os_stack_trace_except_top(ret, get_unit_test_impl(), skip_count.wrapping_add(1));
}

pub unsafe fn is_true(condition: bool) -> bool { condition }

pub unsafe fn always_true() -> bool { true }

/// If *pstr starts with the given prefix, modifies *pstr to be right
/// past the prefix and returns true; otherwise leaves *pstr unchanged
/// and returns false.  None of pstr, *pstr, and prefix can be NULL.
pub unsafe fn skip_prefix(prefix: *const i8, pstr: *mut *const i8) -> bool {
    let prefix_len: usize = rt::strlen(prefix);
    if strncmp(*pstr, prefix, prefix_len) == 0 {
        *pstr = (*pstr).add(prefix_len);
        return true;
    }
    false
}

/// Parses a string as a command line flag.  The string should have
/// the format "--flag=value".  When def_optional is true, the "=value"
/// part can be omitted.
///
/// Returns the value of the flag, or NULL if the parsing failed.
pub unsafe fn parse_flag_value(str_: *const i8, flag_name: *const i8, def_optional: bool) -> *const i8 {
    // str and flag must not be NULL.
    if str_.is_null() || flag_name.is_null() {
        return std::ptr::null::<i8>();
    }
    // The flag must start with "--" followed by GTEST_FLAG_PREFIX_.
    let mut flag_str = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"--".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            c"gtest_".as_ptr(),
        );
        add_move_str(&raw mut flag_str, t_2.live(), flag_name);
    }
    let _flag_str = rt::guard(&raw mut flag_str);
    let flag_len = <basic_string<i8>>::length(&raw const flag_str);
    if strncmp(str_, <basic_string<i8>>::c_str(&raw const flag_str), flag_len) != 0 {
        return std::ptr::null::<i8>();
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
        return std::ptr::null::<i8>();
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
pub unsafe fn parse_flag(str_: *const i8, flag_name: *const i8, value: *mut bool) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag_name, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    *value = !(*value_str as u8 == b'0' || *value_str as u8 == b'f' || *value_str as u8 == b'F');
    true
}

/// Parses a string for an int32_t flag, in the form of "--flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn parse_flag_i32(str_: *const i8, flag_name: *const i8, value: *mut i32) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    {
        rt::temp!(t, Message);
        Message::construct(t.p());
        parse_int32(
            Message::shl_i8_const(
                Message::shl_i8_array::<21>(t.live(), rt::literal(b"The value of flag --\0")),
                flag_name,
            ),
            value_str,
            value,
        )
    }
}

/// Parses a string for a string flag, in the form of "--flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn parse_flag_string(str_: *const i8, flag_name: *const i8, value: *mut basic_string<i8>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    <basic_string<i8>>::assign_str_2(value, value_str);
    true
}

/// Determines whether a string has a prefix that Google Test uses for its
/// flags, i.e., starts with GTEST_FLAG_PREFIX_ or GTEST_FLAG_PREFIX_DASH_.
/// If Google Test detects that a command line flag has its prefix but is not
/// recognized, it will print its help message. Flags starting with
/// GTEST_INTERNAL_PREFIX_ followed by "internal_" are considered Google Test
/// internal flags and do not trigger the help message.
pub unsafe fn has_google_test_flag_prefix(mut str_: *const i8) -> bool {
    (skip_prefix(c"--".as_ptr(), &raw mut str_)
        || skip_prefix(c"-".as_ptr(), &raw mut str_)
        || skip_prefix(c"/".as_ptr(), &raw mut str_))
        && !skip_prefix(c"gtest_internal_".as_ptr(), &raw mut str_)
        && (skip_prefix(c"gtest_".as_ptr(), &raw mut str_) || skip_prefix(c"gtest-".as_ptr(), &raw mut str_))
}

/// Prints a string containing code-encoded text.  The following escape
/// sequences can be used in the string to control the text color:
///
///   @@    prints a single '@' character.
///   @R    changes the color to red.
///   @G    changes the color to green.
///   @Y    changes the color to yellow.
///   @D    changes to the default terminal text color.
///
pub unsafe fn print_color_encoded(mut str_: *const i8) {
    let mut color = GTestColor::Default; // The current color.
    // Conceptually, we split the string into segments divided by escape
    // sequences.  Then we print one segment at a time.  At the end of
    // each iteration, the str pointer advances to the beginning of the
    // next segment.
    loop {
        let p = strchr_str(str_, b'@' as i32);
        if p.is_null() {
            colored_printf(color, c"%s".as_ptr(), rt::va!(str_));
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            colored_printf(
                color,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    <basic_string<i8>>::construct_with_first_str(t.p(), str_, p, rt::zeroed!(allocator<i8>));
                    t.live()
                })),
            );
        }
        let ch = *p.add(1);
        str_ = p.add(2);
        if ch as u8 == b'@' {
            colored_printf(color, c"@".as_ptr(), rt::va!());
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

pub unsafe fn parse_google_test_flag(arg: *const i8) -> bool {
    let mut value = *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p();
    if parse_flag(arg, c"also_run_disabled_tests".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_BREAK_ON_FAILURE.p();
    if parse_flag(arg, c"break_on_failure".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_BREAK_ON_FAILURE.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_CATCH_EXCEPTIONS.p();
    if parse_flag(arg, c"catch_exceptions".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_CATCH_EXCEPTIONS.p() = value;
        return true;
    }
    {
        rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct_copy(FLAGS_GTEST_COLOR.p()));
        if parse_flag_string(arg, c"color".as_ptr(), value) {
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_COLOR.p(), value);
            return true;
        }
    }
    {
        rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct_copy(FLAGS_GTEST_DEATH_TEST_STYLE.p()));
        if parse_flag_string(arg, c"death_test_style".as_ptr(), value) {
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_DEATH_TEST_STYLE.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_DEATH_TEST_USE_FORK.p();
    if parse_flag(arg, c"death_test_use_fork".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_DEATH_TEST_USE_FORK.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_FAIL_FAST.p();
    if parse_flag(arg, c"fail_fast".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_FAIL_FAST.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p();
    if parse_flag(arg, c"fail_if_no_test_linked".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_FAIL_IF_NO_TEST_LINKED.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p();
    if parse_flag(arg, c"fail_if_no_test_selected".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_FAIL_IF_NO_TEST_SELECTED.p() = value;
        return true;
    }
    {
        rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct_copy(FLAGS_GTEST_FILTER.p()));
        if parse_flag_string(arg, c"filter".as_ptr(), value) {
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_FILTER.p(), value);
            return true;
        }
    }
    {
        rt::object!(
            basic_string<i8>,
            value = <basic_string<i8>>::construct_copy(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p())
        );
        if parse_flag_string(arg, c"internal_run_death_test".as_ptr(), value) {
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_LIST_TESTS.p();
    if parse_flag(arg, c"list_tests".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_LIST_TESTS.p() = value;
        return true;
    }
    {
        rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct_copy(FLAGS_GTEST_OUTPUT.p()));
        if parse_flag_string(arg, c"output".as_ptr(), value) {
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_OUTPUT.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_BRIEF.p();
    if parse_flag(arg, c"brief".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_BRIEF.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_PRINT_TIME.p();
    if parse_flag(arg, c"print_time".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_PRINT_TIME.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_PRINT_UTF8.p();
    if parse_flag(arg, c"print_utf8".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_PRINT_UTF8.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_RANDOM_SEED.p();
    if parse_flag_i32(arg, c"random_seed".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_RANDOM_SEED.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_REPEAT.p();
    if parse_flag_i32(arg, c"repeat".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_REPEAT.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_SHARD_INDEX.p();
    if parse_flag_i32(arg, c"shard_index".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_SHARD_INDEX.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_TOTAL_SHARDS.p();
    if parse_flag_i32(arg, c"total_shards".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_TOTAL_SHARDS.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p();
    if parse_flag(arg, c"recreate_environments_when_repeating".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_SHUFFLE.p();
    if parse_flag(arg, c"shuffle".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_SHUFFLE.p() = value;
        return true;
    }
    let mut value = *FLAGS_GTEST_STACK_TRACE_DEPTH.p();
    if parse_flag_i32(arg, c"stack_trace_depth".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_STACK_TRACE_DEPTH.p() = value;
        return true;
    }
    {
        rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct_copy(FLAGS_GTEST_STREAM_RESULT_TO.p()));
        if parse_flag_string(arg, c"stream_result_to".as_ptr(), value) {
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_STREAM_RESULT_TO.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_GTEST_THROW_ON_FAILURE.p();
    if parse_flag(arg, c"throw_on_failure".as_ptr(), &raw mut value) {
        *FLAGS_GTEST_THROW_ON_FAILURE.p() = value;
        return true;
    }
    false
}

pub unsafe fn load_flags_from_file(path: *const basic_string<i8>) {
    let flagfile = f_open(<basic_string<i8>>::c_str(path), c"r".as_ptr());
    if flagfile.is_null() {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                6847,
            );
            print_str(
                print_string(
                    print_str(GTestLog::get_stream(t.live()), c"Unable to open file \"".as_ptr()),
                    FLAGS_GTEST_FLAGFILE.p(),
                ),
                c"\"".as_ptr(),
            );
        }
    }
    rt::object!(basic_string<i8>, contents = read_entire_file(flagfile));
    f_close(flagfile);
    rt::scoped!(VectorStringAllocator, lines = VectorStringAllocator::new());
    split_string(contents, b'\n' as i8, &raw mut lines);
    let mut i: usize = 0;
    while i < VectorStringAllocator::size(&raw const lines) {
        'next: {
            if <basic_string<i8>>::empty(VectorStringAllocator::index(&raw mut lines, i)) {
                break 'next;
            }
            if !parse_google_test_flag(<basic_string<i8>>::c_str(VectorStringAllocator::index(&raw mut lines, i))) {
                *G_HELP_FLAG.p() = true;
            }
        }
        i += 1;
    }
}

pub unsafe fn parse_flag_file_flag(arg: *const i8) -> bool {
    rt::object!(basic_string<i8>, flagfile_value = <basic_string<i8>>::construct());
    if !parse_flag_string(arg, c"flagfile".as_ptr(), flagfile_value) {
        return false;
    }
    <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_FLAGFILE.p(), flagfile_value);
    load_flags_from_file(flagfile_value);
    true
}

/// Parses the command line for Google Test flags, without initializing
/// other parts of Google Test.  The type parameter CharType can be
/// instantiated to either char or wchar_t.
pub unsafe fn parse_google_test_flags_only_impl<CharType: Copy>(argc: *mut i32, argv: *mut *mut CharType)
where
    *mut basic_string<i8>: StreamableToString<CharType, *mut CharType>,
{
    let mut i: i32 = 1;
    while i < *argc {
        {
            let mut arg_string = rt::room!(basic_string<i8>);
            <*mut basic_string<i8> as StreamableToString<CharType, *mut CharType>>::streamable_to_string(
                &raw mut arg_string,
                argv.offset(i as isize),
            );
            let _arg_string = rt::guard(&raw mut arg_string);
            let arg = <basic_string<i8>>::c_str(&raw const arg_string);
            let mut remove_flag = false;
            if parse_google_test_flag(arg) {
                remove_flag = true;
            } else if parse_flag_file_flag(arg) {
                remove_flag = true;
            } else if eq_str(&raw const arg_string, c"--help".as_ptr()) || has_google_test_flag_prefix(arg) {
                // Both help flag and unrecognized Google Test flags (excluding
                // internal ones) trigger help display.
                *G_HELP_FLAG.p() = true;
            }
            if remove_flag {
                // Shift the remainder of the argv list left by one.
                let mut j = i.wrapping_add(1);
                while j < *argc {
                    *argv.offset(j.wrapping_sub(1) as isize) = *argv.offset(j as isize);
                    j += 1;
                }
                // Decrements the argument count.
                *argc = (*argc).wrapping_sub(1);
                // Terminate the array with nullptr.
                *argv.offset(*argc as isize) = std::ptr::null_mut::<CharType>();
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
        print_color_encoded(COLOR_ENCODED_HELP_MESSAGE.p() as *const i8);
    }
}

pub trait ParseGoogleTestFlagsOnly<T>: Sized {
    unsafe fn parse_google_test_flags_only(argc: *mut i32, argv: *mut *mut T);
}

/// Parses the command line for Google Test flags, without initializing
/// other parts of Google Test. This function updates argc and argv by removing
/// flags that are known to GoogleTest (including other user flags defined using
/// ABSL_FLAG if GoogleTest is built with GTEST_USE_ABSL). Other arguments
/// remain in place. Unrecognized flags are not reported and do not cause the
/// program to exit.
pub unsafe fn parse_google_test_flags_only(argc: *mut i32, argv: *mut *mut i8) {
    parse_google_test_flags_only_impl::<i8>(argc, argv);
}

impl ParseGoogleTestFlagsOnly<i8> for *mut i32 {
    #[inline(always)]
    unsafe fn parse_google_test_flags_only(argc: Self, argv: *mut *mut i8) { parse_google_test_flags_only(argc, argv) }
}

pub unsafe fn parse_google_test_flags_only_i32(argc: *mut i32, argv: *mut *mut i32) {
    parse_google_test_flags_only_impl::<i32>(argc, argv);
}

impl ParseGoogleTestFlagsOnly<i32> for *mut i32 {
    #[inline(always)]
    unsafe fn parse_google_test_flags_only(argc: Self, argv: *mut Self) { parse_google_test_flags_only_i32(argc, argv) }
}

/// The internal implementation of InitGoogleTest().
///
/// The type parameter CharType can be instantiated to either char or
/// wchar_t.
pub unsafe fn init_google_test_impl<CharType: Copy>(argc: *mut i32, argv: *mut *mut CharType)
where
    *mut basic_string<i8>: StreamableToString<CharType, *mut CharType>,
    *mut i32: ParseGoogleTestFlagsOnly<CharType>,
{
    // We don't want to run the initialization code twice.
    if g_test_is_initialized() {
        return;
    }
    if *argc <= 0 {
        return;
    }
    VectorStringAllocator::clear_2(G_ARGVS.p());
    let mut i: i32 = 0;
    while i != *argc {
        {
            rt::temp!(t, basic_string<i8>);
            <*mut basic_string<i8> as StreamableToString<CharType, *mut CharType>>::streamable_to_string(
                t.p(),
                argv.offset(i as isize),
            );
            VectorStringAllocator::push_back_move_string_basic_string(G_ARGVS.p(), t.live());
        }
        i = i.wrapping_add(1);
    }
    <*mut i32 as ParseGoogleTestFlagsOnly<CharType>>::parse_google_test_flags_only(argc, argv);
    UnitTestImpl::post_flag_parsing_init(get_unit_test_impl());
}

pub trait InitGoogleTest<T>: Sized {
    unsafe fn init_google_test(argc: *mut i32, argv: *mut *mut T);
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
pub unsafe fn init_google_test_with_argc(argc: *mut i32, argv: *mut *mut i8) {
    init_google_test_impl::<i8>(argc, argv);
}

impl InitGoogleTest<i8> for *mut i32 {
    #[inline(always)]
    unsafe fn init_google_test(argc: Self, argv: *mut *mut i8) { init_google_test_with_argc(argc, argv) }
}

/// This overloaded version can be used in Windows programs compiled in
/// UNICODE mode.
pub unsafe fn init_google_test_with_argc_i32(argc: *mut i32, argv: *mut *mut i32) {
    init_google_test_impl::<i32>(argc, argv);
}

impl InitGoogleTest<i32> for *mut i32 {
    #[inline(always)]
    unsafe fn init_google_test(argc: Self, argv: *mut Self) { init_google_test_with_argc_i32(argc, argv) }
}

/// This overloaded version can be used on Arduino/embedded platforms where
/// there is no argc/argv.
pub unsafe fn init_google_test() {
    // Since Arduino doesn't have a command line, fake out the argc/argv arguments
    let mut argc: i32 = 1;
    let arg0: *const i8 = c"dummy".as_ptr();
    let mut argv0 = arg0 as *mut i8;
    let argv = &raw mut argv0;
    init_google_test_impl::<i8>(&raw mut argc, argv);
}

/// Returns the value of the first environment variable that is set and contains
/// a non-empty string. If there are none, returns the "fallback" string. Adds
/// the director-separator character as a suffix if not provided in the
/// environment variable value.
pub unsafe fn get_dir_from_env(
    ret: *mut basic_string<i8>,
    environment_variables: initializer_list<*const i8>,
    fallback: *const i8,
    separator: i8,
) {
    for variable_name in rt::values(environment_variables.begin(), environment_variables.end()) {
        let value = get_env(variable_name);
        if !value.is_null() && *value.add(0) != 0 {
            if *value.add(rt::strlen(value).wrapping_sub(1)) != separator {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), value, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_copy(ret, <basic_string<i8>>::append_usize(t.live(), 1, separator));
                }
                return;
            }
            <basic_string<i8>>::construct_with_s(ret, value, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    <basic_string<i8>>::construct_with_s(ret, fallback, rt::zeroed!(allocator<i8>));
}

pub unsafe fn temp_dir(ret: *mut basic_string<i8>) {
    get_dir_from_env(
        ret,
        initializer_list::<*const i8> {
            __begin: &[c"TEST_TMPDIR".as_ptr(), c"TMPDIR".as_ptr()] as *const [*const i8; 2] as *const *const i8,
            __size: 2,
        },
        c"/tmp/".as_ptr(),
        b'/' as i8,
    );
}

/// Returns the directory path (including terminating separator) of the current
/// executable as derived from argv[0].
pub unsafe fn get_current_executable_directory(ret: *mut basic_string<i8>) {
    rt::local!(argv_0, FilePath);
    {
        rt::temp!(t, VectorStringAllocator);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_copy(
            t_2.p(),
            VectorStringAllocator::index(
                {
                    get_argvs(t.p());
                    t.live()
                },
                0,
            ),
        );
        FilePath::construct_with_pathname(argv_0, t_2.live());
    }
    let _argv_0 = rt::guard(argv_0);
    {
        rt::temp!(t, FilePath);
        FilePath::remove_file_name(t.p(), argv_0);
        <basic_string<i8>>::construct_copy(ret, FilePath::string(t.live()));
    }
}

pub unsafe fn src_dir(ret: *mut basic_string<i8>) {
    {
        rt::temp!(t, basic_string<i8>);
        get_dir_from_env(
            ret,
            initializer_list::<*const i8> {
                __begin: &[c"TEST_SRCDIR".as_ptr()] as *const [*const i8; 1] as *const *const i8,
                __size: 1,
            },
            <basic_string<i8>>::c_str({
                get_current_executable_directory(t.p());
                t.live()
            }),
            b'/' as i8,
        );
    }
}

impl ScopedTrace {
    // Class ScopedTrace

    /// Pushes the given source file location and message onto a per-thread
    /// trace stack maintained by Google Test.
    pub unsafe fn push_trace(this: *mut Self, file: *const i8, line: i32, message: *mut basic_string<i8>) {
        rt::object!(trace = TraceInfo::construct());
        (*trace).file = file;
        (*trace).line = line;
        <basic_string<i8>>::swap(&raw mut (*trace).message, message);
        UnitTest::push_g_test_trace(UnitTest::get_instance(), trace);
    }

    /// The d'tor pops the info pushed by the c'tor.
    ///
    /// Note that the d'tor is not virtual in order to be efficient.
    /// Don't inherit from ScopedTrace!
    /// Pops the info pushed by the c'tor.
    pub unsafe fn destroy(this: *mut Self) { UnitTest::pop_g_test_trace(UnitTest::get_instance()); }
}
