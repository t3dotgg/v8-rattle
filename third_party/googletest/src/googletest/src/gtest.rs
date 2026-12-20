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
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{
    chrono_now_0b55f, chrono_now_726c2, close, connect, cout, exit, fclose, fflush, freeaddrinfo, from_time_t, fwrite,
    gai_strerror, getaddrinfo, localtime_r, nextafter, remove, socket, stdout, strcmp, strncmp, wcscasecmp, wcscmp,
    wcslen_i32_ptr, wcsstr,
};
use crate::lib::__algorithm::for_each::for_each_0944;
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_97efd;
use crate::lib::__chrono::duration::{chrono_duration_cast_T_109_e36d3, nanoseconds};
use crate::lib::__chrono::steady_clock::steady_clock;
use crate::lib::__chrono::system_clock::system_clock;
use crate::lib::__chrono::time_point::{op_sub, time_point};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_node_string_void_ptr};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_d2a2d;
use crate::lib::__iterator::insert_iterator::inserter;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_d2053, __wrap_iter,
};
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_b9cf3, op_eq, unique_ptr_DeathTestFactory, unique_ptr_GTestFlagSaver,
    unique_ptr_InternalRunDeathTestFlag, unique_ptr_stringstream,
};
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_iterator_846b, __tree_iterator_eaa4,
    __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_const_string_fc4f, pair_const_string_usize};
use crate::lib::__vector::vector::{
    vector_BigO, vector_ElementOfImplCorpusType, vector_Environment_ptr, vector_TestEventListener_ptr,
    vector_TestInfo_ptr, vector_TestPartResult, vector_TestProperty, vector_TestSuite_ptr, vector_TraceInfo,
    vector_f64, vector_i32, vector_string, vector_vector_EditType, vector_vector_f64,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{__Cr_setprecision_i32_62ece, op_shl___iom_t5_ref, op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{fixed, hex, showpoint, uppercase};
use crate::lib::list::{
    __Cr_op_ne_T_T_7f2bb, __list_const_iterator_pair_i8_const_i8_ptr_void_ptr, list_pair_i8_const_i8_ptr,
};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_string_1d64, map_string_usize};
use crate::lib::netdb::addrinfo;
use crate::lib::set::set_string;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, strchr_i8_ptr_i32_83a14, strstr_i8_ptr_i8_ptr_28cc0, wstring,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_string_TestSuite_ptr};
use crate::lib::unordered_set::unordered_set_string;
use crate::lib::x86_64_linux_gnu::bits::socket_type::SOCK_STREAM;
use crate::lib::x86_64_linux_gnu::bits::stdio::vprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::opaque::{__value_type_string_2407, __value_type_string_usize};
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_3759;
use crate::test_::common::copies::lib::__algorithm::any_of::{any_of_058e, any_of___wrap_iter_const_i8_ptr_Lambda};
use crate::test_::common::copies::lib::__algorithm::find::find_583e;
use crate::test_::common::copies::lib::__algorithm::find_if::find_if_ee65;
use crate::test_::common::copies::lib::__algorithm::move_::{move__1974, move__4951};
use crate::test_::common::copies::lib::__algorithm::partition::partition___wrap_iter_string_ptr_fn;
use crate::test_::common::copies::lib::__algorithm::stable_sort::stable_sort_6f41;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, AssertHelper_AssertHelperData, EmptyTestEventListener, Environment, Environment_vtable, ScopedTrace,
    Test, TestEventListener, TestEventListener_vtable, TestEventListeners, TestInfo, TestProperty, TestResult,
    TestSuite, TestSuite_VTABLE, Test_Setup_should_be_spelled_SetUp, Test_VTABLE, UnitTest, UnitTest_VTABLE,
    kMaxStackTraceDepth, testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_0ccb8,
    testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_47abc,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{
    Message, StreamableToString_i32, StreamableToString_i32_ptr, StreamableToString_i8_ptr, StreamableToString_isize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintToString_const_i32_ptr, PrintToString_const_i8_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_spi::{
    ScopedFakeTestPartResultReporter, ScopedFakeTestPartResultReporter_InterceptMode,
    ScopedFakeTestPartResultReporter_VTABLE, SingleFailureChecker,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResultArray, TestPartResultReporterInterface, TestPartResultReporterInterface_vtable,
    TestPartResult_Type,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, DefaultDeathTestFactory, InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_filepath::FilePath;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, EditType, FloatingPoint, Random, TestFactoryBase, TestFactoryBase_vtable, kAdd, kMatch, kRemove,
    kReplace,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    MarkAsIgnored, ParameterizedTestSuiteRegistry, TypeParameterizedTestSuiteRegistry,
    TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    Abort, FClose, FOpen, FileNo, GTEST_ERROR, GTEST_FATAL, GTEST_WARNING, GTestLog, GTestMutexLock, GetEnv, IsATTY,
    Mutex, StrCaseCmp, ThreadLocal,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String_;
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{AssertionFailure, AssertionSuccess};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    FLAGS_gtest_death_test_style, FLAGS_gtest_death_test_use_fork, FLAGS_gtest_internal_run_death_test,
};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    CountIf, CountIf_vector_TestPartResult_fn, DefaultGlobalTestPartResultReporter,
    DefaultGlobalTestPartResultReporter_VTABLE, DefaultPerThreadTestPartResultReporter,
    DefaultPerThreadTestPartResultReporter_VTABLE, Delete_Environment, Delete_TestEventListener, Delete_TestInfo,
    Delete_TestSuite, ForEach, GTestFlagSaver, GetElementOr_i32, GetNextRandomSeed, GetRandomSeedFromFlag,
    GetUnitTestImpl, OsStackTraceGetter, OsStackTraceGetterInterface, OsStackTraceGetterInterface_vtable,
    ShuffleRange_i32, Shuffle_i32, StreamingListener, StreamingListener_SocketWriter, TestPropertyKeyIs, TraceInfo,
    UnitTestImpl, UnitTestImpl_ReactionToSharding, UnitTestImpl_VTABLE, UnitTestImpl_vtable, UnitTestOptions,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::{
    BoolFromGTestEnv, FormatCompilerIndependentFileLocation, FormatFileLocation, Int32FromGTestEnv,
    OutputFlagAlsoCheckEnvVar, ParseInt32, ReadEntireFile, StringFromGTestEnv,
};

// Constants.

/// A test whose test suite name or test name matches this filter is
/// disabled and not run.
pub static kDisableTestFilter: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"DISABLED_*:*/DISABLED_*"));

/// A test suite whose name matches this filter is considered a death
/// test suite and will be run before test suites whose name doesn't
/// match this filter.
pub static kDeathTestSuiteFilter: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"*DeathTest:*DeathTest/*"));

/// A test filter that matches everything.
pub static kUniversalFilter: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"*"));

/// The default output format.
pub static kDefaultOutputFormat: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"xml"));

/// The default output file.
pub static kDefaultOutputFile: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"test_detail"));

/// These environment variables are set by Bazel.
/// https://bazel.build/reference/test-encyclopedia#initial-conditions
///
/// The environment variable name for the test shard index.
pub static kTestShardIndex: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"GTEST_SHARD_INDEX"));

/// The environment variable name for the total number of test shards.
pub static kTestTotalShards: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"GTEST_TOTAL_SHARDS"));

/// The environment variable name for the test shard status file.
pub static kTestShardStatusFile: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"GTEST_SHARD_STATUS_FILE"));

/// The environment variable name for the test output warnings file.
pub static kTestWarningsOutputFile: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"TEST_WARNINGS_OUTPUT_FILE"));

/// The text used in failure messages to indicate the start of the
/// stack trace.
pub static kStackTraceMarker: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"\nStack trace:\n"));

/// g_help_flag is true if and only if the --help flag or an equivalent form
/// is specified on the command line.
pub static g_help_flag: rt::Global<bool> = rt::Global::new(false);

/// Utility function to Open File for Writing
pub unsafe fn OpenFileForWriting(output_file: *const basic_string<i8>) -> *mut _IO_FILE {
    let mut fileout: *mut _IO_FILE = std::ptr::null_mut::<_IO_FILE>();
    rt::local!(output_file_path, FilePath);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), output_file);
        FilePath::ctor_string(output_file_path, t_1.live());
    }
    let _output_file_path = rt::guard(output_file_path);
    rt::local!(output_dir, FilePath);
    FilePath::RemoveFileName(output_dir, output_file_path);
    let _output_dir = rt::guard(output_dir);
    if FilePath::CreateDirectoriesRecursively(output_dir) {
        fileout = FOpen(<basic_string<i8>>::__Cr_c_str_const_e0295(output_file), c"w".as_ptr());
    }
    if fileout.is_null() {
        {
            rt::temp!(t_2, GTestLog);
            GTestLog::ctor(
                t_2.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                229,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_2.live()), c"Unable to open file \"".as_ptr()),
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
pub unsafe fn GetDefaultFilter() -> *const i8 {
    let testbridge_test_only = GetEnv(c"TESTBRIDGE_TEST_ONLY".as_ptr());
    if !testbridge_test_only.is_null() {
        return testbridge_test_only;
    }
    kUniversalFilter.p() as *const i8
}

/// Bazel passes in the argument to '--test_runner_fail_fast' via the
/// TESTBRIDGE_TEST_RUNNER_FAIL_FAST environment variable.
pub unsafe fn GetDefaultFailFast() -> bool {
    let testbridge_test_runner_fail_fast = GetEnv(c"TESTBRIDGE_TEST_RUNNER_FAIL_FAST".as_ptr());
    if !testbridge_test_runner_fail_fast.is_null() {
        return strcmp(testbridge_test_runner_fail_fast, c"1".as_ptr()) == 0;
    }
    false
}

pub static FLAGS_gtest_fail_fast: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_fail_fast() {
    *FLAGS_gtest_fail_fast.p() = BoolFromGTestEnv(c"fail_fast".as_ptr(), GetDefaultFailFast());
}

pub static FLAGS_gtest_fail_if_no_test_linked: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_fail_if_no_test_linked() {
    *FLAGS_gtest_fail_if_no_test_linked.p() = BoolFromGTestEnv(c"fail_if_no_test_linked".as_ptr(), false);
}

pub static FLAGS_gtest_fail_if_no_test_selected: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_fail_if_no_test_selected() {
    *FLAGS_gtest_fail_if_no_test_selected.p() = BoolFromGTestEnv(c"fail_if_no_test_selected".as_ptr(), false);
}

pub static FLAGS_gtest_also_run_disabled_tests: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_also_run_disabled_tests() {
    *FLAGS_gtest_also_run_disabled_tests.p() = BoolFromGTestEnv(c"also_run_disabled_tests".as_ptr(), false);
}

pub static FLAGS_gtest_break_on_failure: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_break_on_failure() {
    *FLAGS_gtest_break_on_failure.p() = BoolFromGTestEnv(c"break_on_failure".as_ptr(), false);
}

pub static FLAGS_gtest_catch_exceptions: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_catch_exceptions() {
    *FLAGS_gtest_catch_exceptions.p() = BoolFromGTestEnv(c"catch_exceptions".as_ptr(), true);
}

pub static FLAGS_gtest_color: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_color() {
    <basic_string<i8>>::ctor_0(
        FLAGS_gtest_color.p(),
        StringFromGTestEnv(c"color".as_ptr(), c"auto".as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_gtest_color.p());
}

pub static FLAGS_gtest_filter: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_filter() {
    <basic_string<i8>>::ctor_0(
        FLAGS_gtest_filter.p(),
        StringFromGTestEnv(c"filter".as_ptr(), GetDefaultFilter()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_gtest_filter.p());
}

pub static FLAGS_gtest_install_failure_signal_handler: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_install_failure_signal_handler() {
    *FLAGS_gtest_install_failure_signal_handler.p() =
        BoolFromGTestEnv(c"install_failure_signal_handler".as_ptr(), false);
}

pub static FLAGS_gtest_list_tests: rt::Global<bool> = rt::Global::new(false);

/// The net priority order after flag processing is thus:
///   --gtest_output command line flag
///   GTEST_OUTPUT environment variable
///   XML_OUTPUT_FILE environment variable
///   ''
pub static FLAGS_gtest_output: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_output() {
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            FLAGS_gtest_output.p(),
            StringFromGTestEnv(
                c"output".as_ptr(),
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    OutputFlagAlsoCheckEnvVar(t_1.p());
                    t_1.live()
                }),
            ),
            rt::zeroed!(allocator<i8>),
        );
    }
    rt::at_exit!(FLAGS_gtest_output.p());
}

pub static FLAGS_gtest_brief: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_brief() { *FLAGS_gtest_brief.p() = BoolFromGTestEnv(c"brief".as_ptr(), false); }

pub static FLAGS_gtest_print_time: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_print_time() {
    *FLAGS_gtest_print_time.p() = BoolFromGTestEnv(c"print_time".as_ptr(), true);
}

pub static FLAGS_gtest_print_utf8: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_print_utf8() {
    *FLAGS_gtest_print_utf8.p() = BoolFromGTestEnv(c"print_utf8".as_ptr(), true);
}

pub static FLAGS_gtest_random_seed: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_random_seed() {
    *FLAGS_gtest_random_seed.p() = Int32FromGTestEnv(c"random_seed".as_ptr(), 0);
}

pub static FLAGS_gtest_repeat: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_repeat() { *FLAGS_gtest_repeat.p() = Int32FromGTestEnv(c"repeat".as_ptr(), 1); }

pub static FLAGS_gtest_recreate_environments_when_repeating: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_recreate_environments_when_repeating() {
    *FLAGS_gtest_recreate_environments_when_repeating.p() =
        BoolFromGTestEnv(c"recreate_environments_when_repeating".as_ptr(), false);
}

pub static FLAGS_gtest_show_internal_stack_frames: rt::Global<bool> = rt::Global::new(false);

pub static FLAGS_gtest_shuffle: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_shuffle() { *FLAGS_gtest_shuffle.p() = BoolFromGTestEnv(c"shuffle".as_ptr(), false); }

pub static FLAGS_gtest_stack_trace_depth: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_stack_trace_depth() {
    *FLAGS_gtest_stack_trace_depth.p() = Int32FromGTestEnv(c"stack_trace_depth".as_ptr(), kMaxStackTraceDepth);
}

pub static FLAGS_gtest_stream_result_to: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_stream_result_to() {
    <basic_string<i8>>::ctor_0(
        FLAGS_gtest_stream_result_to.p(),
        StringFromGTestEnv(c"stream_result_to".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_gtest_stream_result_to.p());
}

pub static FLAGS_gtest_throw_on_failure: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_throw_on_failure() {
    *FLAGS_gtest_throw_on_failure.p() = BoolFromGTestEnv(c"throw_on_failure".as_ptr(), false);
}

pub static FLAGS_gtest_shard_index: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_shard_index() {
    *FLAGS_gtest_shard_index.p() = Int32FromEnvOrDie(kTestShardIndex.p() as *const i8, -1);
}

pub static FLAGS_gtest_total_shards: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_total_shards() {
    *FLAGS_gtest_total_shards.p() = Int32FromEnvOrDie(kTestTotalShards.p() as *const i8, -1);
}

pub static FLAGS_gtest_flagfile: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_flagfile() {
    <basic_string<i8>>::ctor_0(
        FLAGS_gtest_flagfile.p(),
        StringFromGTestEnv(c"flagfile".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_gtest_flagfile.p());
}

impl Random {
    /// Generates a random number from [0, range).  Crashes if 'range' is
    /// 0 or greater than kMaxRange.
    /// Generates a random number from [0, range), using a Linear
    /// Congruential Generator (LCG).  Crashes if 'range' is 0 or greater
    /// than kMaxRange.
    pub unsafe fn Generate(this: *mut Self, range: u32) -> u32 {
        // These constants are the same as are used in glibc's rand(3).
        // Use wider types than necessary to prevent unsigned overflow diagnostics.
        (*this).state_ = 1103515245u64.wrapping_mul((*this).state_ as u64).wrapping_add(12345) as u32 % Self::kMaxRange;
        if !IsTrue(range > 0) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    441,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        GTestLog::GetStream(t_1.live()),
                        c"Condition range > 0 failed. ".as_ptr(),
                    ),
                    c"Cannot generate a number in the range [0, 0).".as_ptr(),
                );
            }
        }
        if !IsTrue(range <= Self::kMaxRange) {
            {
                rt::temp!(t_2, GTestLog);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    442,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            GTestLog::GetStream(t_2.live()),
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
                        Self::kMaxRange,
                    ),
                    c").".as_ptr(),
                );
            }
        }
        // Converting via modulus introduces a bit of downward bias, but
        // it's simple, and a linear congruential generator isn't too good
        // to begin with.
        rt::rem((*this).state_, range)
    }
}

/// GTestIsInitialized() returns true if and only if the user has initialized
/// Google Test.  Useful for catching the user mistake of not initializing
/// Google Test before calling RUN_ALL_TESTS().
pub unsafe fn GTestIsInitialized() -> bool {
    rt::temp!(t_1, vector_string);
    GetArgvs(t_1.p());
    !vector_string::empty(t_1.live())
}

/// Iterates over a vector of TestSuites, keeping a running sum of the
/// results of calling a given int-returning method on each.
/// Returns the sum.
pub unsafe fn SumOverTestSuiteList(case_list: *const vector_TestSuite_ptr, method: rt::MemberFn) -> i32 {
    let mut sum: i32 = 0;
    let mut i: usize = 0;
    while i < vector_TestSuite_ptr::size(case_list) {
        sum = sum.wrapping_add({
            let this_1 = *vector_TestSuite_ptr::op_index_const(case_list, i);
            method.get::<unsafe fn(*const TestSuite) -> i32, _>(this_1)(method.adjust(this_1))
        });
        i = i.wrapping_add(1);
    }
    sum
}

/// Returns true if and only if the test suite passed.
pub unsafe fn TestSuitePassed(test_suite: *const TestSuite) -> bool {
    TestSuite::should_run(test_suite) && TestSuite::Passed(test_suite)
}

/// Returns true if and only if the test suite failed.
pub unsafe fn TestSuiteFailed(test_suite: *const TestSuite) -> bool {
    TestSuite::should_run(test_suite) && TestSuite::Failed(test_suite)
}

/// Returns true if and only if test_suite contains at least one test that
/// should run.
pub unsafe fn ShouldRunTestSuite(test_suite: *const TestSuite) -> bool { TestSuite::should_run(test_suite) }

/// Returns true if test part results of type `type` should include a stack
/// trace.
pub unsafe fn ShouldEmitStackTraceForResultType(type_: TestPartResult_Type) -> bool {
    // Suppress emission of the stack trace for SUCCEED() since it likely never
    // requires investigation, and GTEST_SKIP() since skipping is an intentional
    // act by the developer rather than a failure requiring investigation.
    type_ != TestPartResult::kSuccess && type_ != TestPartResult::kSkip
}

impl AssertHelper {
    /// Constructor.
    /// AssertHelper constructor.
    pub unsafe fn ctor(this: *mut Self, type_: TestPartResult_Type, file: *const i8, line: i32, message: *const i8) {
        Self::ctor_string_view(
            this,
            type_,
            if file.is_null() {
                basic_string_view::<i8, char_traits_i8>::new()
            } else {
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(file)
            },
            line,
            if message.is_null() {
                basic_string_view::<i8, char_traits_i8>::new()
            } else {
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(message)
            },
        );
    }

    pub unsafe fn ctor_string_view(
        this: *mut Self,
        type_: TestPartResult_Type,
        file: basic_string_view<i8, char_traits_i8>,
        line: i32,
        message: basic_string_view<i8, char_traits_i8>,
    ) {
        let p_1 = rt::operator_new(size_of::<AssertHelper_AssertHelperData>()) as *mut AssertHelper_AssertHelperData;
        AssertHelper_AssertHelperData::ctor(p_1, type_, file, line, message);
        (*this).data_ = p_1;
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).data_.is_null() {
            AssertHelper_AssertHelperData::dtor((*this).data_);
            rt::operator_delete((*this).data_ as *mut rt::c_void);
        }
    }

    /// Message assignment is a semantic trick to enable assertion
    /// streaming; see the GTEST_MESSAGE_ macro below.
    /// Message assignment, for assertion streaming support.
    pub unsafe fn op_assign(this: *const Self, message: *const Message) {
        // Skips the stack frame for this function itself.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            UnitTest::AddTestPartResult(
                UnitTest::GetInstance(),
                (*(*this).data_).type_,
                (*(*this).data_).file,
                (*(*this).data_).line,
                {
                    AppendUserMessage(t_1.p(), &raw const (*(*this).data_).message, message);
                    t_1.live()
                },
                {
                    if ShouldEmitStackTraceForResultType((*(*this).data_).type_) {
                        UnitTestImpl::CurrentOsStackTraceExceptTop(
                            t_2.p(),
                            UnitTest::impl_(UnitTest::GetInstance()),
                            1,
                        );
                    } else {
                        <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
pub const kErrorOnUninstantiatedParameterizedTest: bool = true;

pub const kErrorOnUninstantiatedTypeParameterizedTest: bool = true;

/// A test that fails at a given file/line location with a given message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureTest {
    pub base: Test,
    pub loc_: CodeLocation,
    pub error_message_: basic_string<i8>,
    pub as_error_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureTest_vtable {
    pub destroy: unsafe fn(*mut FailureTest),
    pub delete: unsafe fn(*mut FailureTest),
    pub SetUp: unsafe fn(*mut FailureTest),
    pub TearDown: unsafe fn(*mut FailureTest),
    pub TestBody: unsafe fn(*mut FailureTest),
    pub Setup: unsafe fn(*mut FailureTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FailureTest_VTABLE: rt::Const<(rt::VTable<FailureTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FailureTest_vtable {
        destroy: FailureTest::dtor,
        delete: |p0| unsafe {
            FailureTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FailureTest::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FailureTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FailureTest_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error_message_);
        CodeLocation::dtor(&raw mut (*this).loc_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        loc: *const CodeLocation,
        error_message: *mut basic_string<i8>,
        as_error: bool,
    ) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FailureTest_VTABLE.0.0.slots as *const rt::Table;
        CodeLocation::internal_ctor_CodeLocation_ref_6ea72(&raw mut (*this).loc_, loc);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).error_message_, error_message);
        (*this).as_error_ = as_error;
    }

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {
        if (*this).as_error_ {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::op_shl_string(t_1.live(), &raw const (*this).error_message_) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).loc_.file),
                    (*this).loc_.line,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        } else {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_i8_char_traits_i8_allocator_i8(cout.p(), &raw const (*this).error_message_),
                Some(endl_i8_char_traits_i8),
            );
        }
    }
}

pub unsafe fn GetIgnoredParameterizedTestSuites() -> *mut set_string {
    UnitTestImpl::ignored_parameterized_test_suites(UnitTest::impl_(UnitTest::GetInstance()))
}

impl MarkAsIgnored {
    /// Add a given test_suit to the list of them allow to go un-instantiated.
    pub unsafe fn ctor(this: *mut Self, test_suite: *const i8) {
        {
            rt::temp!(t_1, basic_string<i8>);
            set_string::__Cr_insert_string_ref_2a76d(GetIgnoredParameterizedTestSuites(), {
                <basic_string<i8>>::ctor_0(t_1.p(), test_suite, rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
    }
}

/// If this parameterized test suite has no instantiations (and that
/// has not been marked as okay), emit a test case reporting that.
pub unsafe fn InsertSyntheticTestCase(name: *const basic_string<i8>, location: *mut CodeLocation, has_test_p: bool) {
    let ignored = GetIgnoredParameterizedTestSuites() as *const set_string;
    if __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
        set_string::__Cr_find_string_ref_const_cbb86(ignored, name),
        set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(ignored),
    ) {
        return;
    }
    let mut message = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_2.p(), {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_3.p(), {
                    op_add_i8_char_traits_i8_allocator_i8(t_4.p(), c"Parameterized test suite ".as_ptr(), name);
                    t_4.live()
                }, if has_test_p { InsertSyntheticTestCase_kMissingInstantiation.p() as *const i8 } else { InsertSyntheticTestCase_kMissingTestCase.p() as *const i8 });
                t_3.live()
            }, c"\n\nTo suppress this error for this test suite, insert the following line (in a non-header) in the namespace it is defined in:\n\nGTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(".as_ptr());
                t_2.live()
            },
            name,
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut message, t_1.live(), c");".as_ptr());
    }
    let _message = rt::guard(&raw mut message);
    let mut full_name = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_5, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"UninstantiatedParameterizedTestSuite<".as_ptr(), name);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut full_name, t_5.live(), c">".as_ptr());
    }
    let _full_name = rt::guard(&raw mut full_name);
    //
    {
        rt::temp!(t_6, InsertSyntheticTestCase_Lambda);
        testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_0ccb8(
            c"GoogleTestVerification".as_ptr(),
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const full_name),
            /* No type parameter. */ std::ptr::null::<i8>(),
            /* No value parameter. */ std::ptr::null::<i8>(),
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*location).file),
            (*location).line,
            {
                let v_7 = t_6.p();
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_7).message, &raw const message);
                CodeLocation::internal_ctor_CodeLocation_ref_6ea72(&raw mut (*v_7).location, location);
                t_6.live()
            },
        );
    }
}

pub static InsertSyntheticTestCase_kMissingInstantiation: rt::Const<[i8; 378]> = rt::Const::new(rt::chars(b" is defined via TEST_P, but never instantiated. None of the test cases will run. Either no INSTANTIATE_TEST_SUITE_P is provided or the only ones provided expand to nothing.\n\nIdeally, TEST_P definitions should only ever be included as part of binaries that intend to use them. (As opposed to, for example, being placed in a library that may be linked in to get other utilities.)"));

pub static InsertSyntheticTestCase_kMissingTestCase: rt::Const<[i8; 348]> = rt::Const::new(rt::chars(b" is instantiated via INSTANTIATE_TEST_SUITE_P, but no tests are defined via TEST_P . No test cases will run.\n\nIdeally, INSTANTIATE_TEST_SUITE_P should only ever be invoked from code that always depend on code that provides TEST_P. Failing to do so is often an indication of dead code, e.g. the last TEST_P was removed but the rest got left behind."));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertSyntheticTestCase_Lambda {
    pub message: basic_string<i8>,
    pub location: CodeLocation,
}

impl rt::Destroy for InsertSyntheticTestCase_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut InsertSyntheticTestCase_Lambda) { InsertSyntheticTestCase_Lambda::dtor(this) }
}

impl InsertSyntheticTestCase_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, &raw mut (*p1).message);
        CodeLocation::internal_ctor_CodeLocation_ref_1344c(&raw mut (*this).location, &raw mut (*p1).location);
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut FailureTest {
        rt::temp!(t_2, basic_string<i8>);
        let p_1 = rt::operator_new(size_of::<FailureTest>()) as *mut FailureTest;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*this).message);
        FailureTest::ctor(p_1, &raw const (*this).location, t_2.live(), kErrorOnUninstantiatedParameterizedTest);
        p_1
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeLocation::dtor(&raw mut (*this).location);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message);
    }
}

pub unsafe fn RegisterTypeParameterizedTestSuite(test_suite_name: *const i8, code_location: *mut CodeLocation) {
    {
        rt::temp!(t_1, CodeLocation);
        TypeParameterizedTestSuiteRegistry::RegisterTestSuite(
            UnitTestImpl::type_parameterized_test_registry(GetUnitTestImpl()),
            test_suite_name,
            {
                CodeLocation::internal_ctor_CodeLocation_ref_1344c(t_1.p(), code_location);
                t_1.live()
            },
        );
    }
}

pub unsafe fn RegisterTypeParameterizedTestSuiteInstantiation(case_name: *const i8) {
    TypeParameterizedTestSuiteRegistry::RegisterInstantiation(
        UnitTestImpl::type_parameterized_test_registry(GetUnitTestImpl()),
        case_name,
    );
}

impl TypeParameterizedTestSuiteRegistry {
    /// Add a suite definition
    pub unsafe fn RegisterTestSuite(this: *mut Self, test_suite_name: *const i8, code_location: *mut CodeLocation) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, CodeLocation);
            rt::temp!(t_2, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo);
            <basic_string<i8>>::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator<i8>));
            map_string_1d64::emplace_string_1702(&raw mut (*this).suites_, t_1.live(), {
                TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::ctor(t_2.p(), {
                    CodeLocation::internal_ctor_CodeLocation_ref_1344c(t_3.p(), code_location);
                    t_3.live()
                });
                t_2.live()
            });
        }
    }

    /// Add an instantiation of a suit.
    pub unsafe fn RegisterInstantiation(this: *mut Self, test_suite_name: *const i8) {
        let it: __map_iterator<__tree_iterator_eaa4> = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator<i8>));
            map_string_1d64::__Cr_find_string_ref_ad113(&raw mut (*this).suites_, t_1.live())
        };
        if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
            __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
        >(
            it,
            map_string_1d64::end::<__Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>>(
                &raw mut (*this).suites_,
            ),
        ) {
            (*__map_iterator::<__tree_iterator_eaa4>::__Cr_op_arrow_const_f7497(&raw const it)).second.instantiated =
                true;
        } else {
            {
                rt::temp!(t_2, GTestLog);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_ERROR,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    641,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_2.live()),
                            c"Unknown type parameterized test suit '".as_ptr(),
                        ),
                        test_suite_name,
                    ),
                    c"'".as_ptr(),
                );
            }
        }
    }

    /// For each suit repored as defined but not reported as instantiation,
    /// emit a test that reports that fact (configurably, as an error).
    pub unsafe fn CheckForInstantiations(this: *mut Self) {
        let ignored = GetIgnoredParameterizedTestSuites() as *const set_string;
        let mut begin_1 = map_string_1d64::begin::<
            __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
        >(&raw mut (*this).suites_);
        let end_1 = map_string_1d64::end::<__Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>>(
            &raw mut (*this).suites_,
        );
        while __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
            __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
        >(begin_1, end_1)
        {
            'next: {
                let testcase = __map_iterator::<__tree_iterator_eaa4>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                    as *const pair_const_string_fc4f;
                if (*testcase).second.instantiated {
                    break 'next;
                }
                if __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                    set_string::__Cr_find_string_ref_const_cbb86(ignored, &raw const (*testcase).first),
                    set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(ignored),
                ) {
                    break 'next;
                }
                let mut message = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_2.p(), {
                            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"Type parameterized test suite ".as_ptr(), &raw const (*testcase).first);
                            t_3.live()
                        }, c" is defined via REGISTER_TYPED_TEST_SUITE_P, but never instantiated via INSTANTIATE_TYPED_TEST_SUITE_P. None of the test cases will run.\n\nIdeally, TYPED_TEST_P definitions should only ever be included as part of binaries that intend to use them. (As opposed to, for example, being placed in a library that may be linked in to get other utilities.)\n\nTo suppress this error for this test suite, insert the following line (in a non-header) in the namespace it is defined in:\n\nGTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(".as_ptr());
                            t_2.live()
                        },
                        &raw const (*testcase).first,
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut message,
                        t_1.live(),
                        c");".as_ptr(),
                    );
                }
                let _message = rt::guard(&raw mut message);
                let mut full_name = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_4, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_4.p(),
                        c"UninstantiatedTypeParameterizedTestSuite<".as_ptr(),
                        &raw const (*testcase).first,
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut full_name,
                        t_4.live(),
                        c">".as_ptr(),
                    );
                }
                let _full_name = rt::guard(&raw mut full_name);
                //
                {
                    rt::temp!(t_5, TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda);
                    testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_47abc(
                        c"GoogleTestVerification".as_ptr(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const full_name),
                        /* No type parameter. */ std::ptr::null::<i8>(),
                        /* No value parameter. */ std::ptr::null::<i8>(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*testcase).second.code_location.file),
                        (*testcase).second.code_location.line,
                        {
                            let v_6 = t_5.p();
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_6).message, &raw const message);
                            pair_const_string_fc4f::ctor_pair_const_string_fc4f_ref(&raw mut (*v_6).testcase, testcase);
                            t_5.live()
                        },
                    );
                }
            }
            __map_iterator::<__tree_iterator_eaa4>::op_inc(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda {
    pub message: basic_string<i8>,
    pub testcase: pair_const_string_fc4f,
}

impl rt::Destroy for TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda) {
        TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::dtor(this)
    }
}

impl TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, &raw mut (*p1).message);
        pair_const_string_fc4f::ctor_pair_const_string_fc4f_ref(&raw mut (*this).testcase, &raw const (*p1).testcase);
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut FailureTest {
        rt::temp!(t_2, basic_string<i8>);
        let p_1 = rt::operator_new(size_of::<FailureTest>()) as *mut FailureTest;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*this).message);
        FailureTest::ctor(
            p_1,
            &raw const (*this).testcase.second.code_location,
            t_2.live(),
            kErrorOnUninstantiatedTypeParameterizedTest,
        );
        p_1
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        pair_const_string_fc4f::__Cr_dtor_b2f4d(&raw mut (*this).testcase);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message);
    }
}

/// A copy of all command line arguments.  Set by InitGoogleTest().
pub static g_argvs: rt::Global<vector_string> = rt::Global::zeroed();

pub unsafe fn start_g_argvs() {
    rt::at_exit!(g_argvs.p());
}

pub unsafe fn GetArgvs(ret: *mut vector_string) { vector_string::__Cr_ctor_vector_string_ref_80f08(ret, g_argvs.p()); }

/// Returns the current application's name, removing directory path if that
/// is present.
pub unsafe fn GetCurrentExecutableName(ret: *mut FilePath) {
    rt::local!(result, FilePath);
    FilePath::ctor(result);
    let _result = rt::guard(result);
    rt::local!(args, vector_string);
    GetArgvs(args);
    let _args = rt::guard(args);
    if !vector_string::empty(args) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, FilePath);
            FilePath::ctor_string(t_1.p(), {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), vector_string::op_index(args, 0));
                t_2.live()
            });
            FilePath::Set(result, t_1.live());
        }
    }
    FilePath::RemoveDirectoryName(ret, result);
}

impl UnitTestOptions {
    // Functions for processing the gtest_output flag.

    // Functions for processing the gtest_output flag.

    /// Returns the output format, or "" for normal printed output.
    pub unsafe fn GetOutputFormat(ret: *mut basic_string<i8>) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(s, FLAGS_gtest_output.p());
        let _s = rt::guard(s);
        let gtest_output_flag = <basic_string<i8>>::__Cr_c_str_const_e0295(s);
        let colon = strchr_i8_ptr_i32_83a14(gtest_output_flag, b':' as i32);
        if colon.is_null() {
            <basic_string<i8>>::ctor_0(ret, gtest_output_flag, rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::ctor_i8_ptr(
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
    pub unsafe fn GetAbsolutePathToOutputFile(ret: *mut basic_string<i8>) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(s, FLAGS_gtest_output.p());
        let _s = rt::guard(s);
        let gtest_output_flag = <basic_string<i8>>::__Cr_c_str_const_e0295(s);
        rt::local!(format, basic_string<i8>);
        Self::GetOutputFormat(format);
        let _format = rt::guard(format);
        if <basic_string<i8>>::__Cr_empty_const_672c8(format) {
            <basic_string<i8>>::op_assign_i8_ptr(format, kDefaultOutputFormat.p() as *const i8);
        }
        let colon = strchr_i8_ptr_i32_83a14(gtest_output_flag, b':' as i32);
        if colon.is_null() {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, FilePath);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, FilePath);
                rt::temp!(t_1, FilePath);
                FilePath::MakeFileName(
                    t_1.p(),
                    {
                        FilePath::ctor_string(t_2.p(), {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                UnitTest::original_working_dir(UnitTest::GetInstance()),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        FilePath::ctor_string(t_4.p(), {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                kDefaultOutputFile.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        });
                        t_4.live()
                    },
                    0,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(format),
                );
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, FilePath::string(t_1.live()));
            }
            return;
        }
        rt::local!(output_name, FilePath);
        {
            rt::temp!(t_6, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_6.p(), colon.add(1), rt::zeroed!(allocator<i8>));
            FilePath::ctor_string(output_name, t_6.live());
        }
        let _output_name = rt::guard(output_name);
        if !FilePath::IsAbsolutePath(output_name) {
            {
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, FilePath);
                rt::temp!(t_11, basic_string<i8>);
                rt::temp!(t_10, FilePath);
                rt::temp!(t_7, FilePath);
                FilePath::ConcatPaths(
                    t_7.p(),
                    {
                        FilePath::ctor_string(t_8.p(), {
                            <basic_string<i8>>::ctor_0(
                                t_9.p(),
                                UnitTest::original_working_dir(UnitTest::GetInstance()),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        });
                        t_8.live()
                    },
                    {
                        FilePath::ctor_string(t_10.p(), {
                            <basic_string<i8>>::ctor_0(t_11.p(), colon.add(1), rt::zeroed!(allocator<i8>));
                            t_11.live()
                        });
                        t_10.live()
                    },
                );
                FilePath::op_assign(output_name, t_7.live());
            }
        }
        if !FilePath::IsDirectory(output_name) {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, FilePath::string(output_name));
            return;
        }
        rt::local!(result, FilePath);
        {
            rt::temp!(t_12, FilePath);
            rt::temp!(t_13, basic_string<i8>);
            GetCurrentExecutableName(t_12.p());
            FilePath::GenerateUniqueFileName(
                result,
                output_name,
                t_12.live(),
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::GetOutputFormat(t_13.p());
                    t_13.live()
                }),
            );
        }
        let _result = rt::guard(result);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, FilePath::string(result));
    }
}

/// Returns true if and only if the wildcard pattern matches the string. Each
/// pattern consists of regular characters, single-character wildcards (?), and
/// multi-character wildcards (*).
///
/// This function implements a linear-time string globbing algorithm based on
/// https://research.swtch.com/glob.
pub unsafe fn PatternMatchesString(
    name_str: *const basic_string<i8>,
    mut pattern: *const i8,
    pattern_end: *const i8,
) -> bool {
    let mut name = <basic_string<i8>>::__Cr_c_str_const_e0295(name_str);
    let name_begin = name;
    let name_end = name.add(<basic_string<i8>>::__Cr_size_const_a6eef(name_str));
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

pub unsafe fn IsGlobPattern(pattern: *const basic_string<i8>) -> bool {
    any_of___wrap_iter_const_i8_ptr_Lambda(
        <basic_string<i8>>::__Cr_begin_const_a7072(pattern),
        <basic_string<i8>>::__Cr_end_const_83253(pattern),
        IsGlobPattern_Lambda { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsGlobPattern_Lambda {
    pub _empty: u8,
}

impl IsGlobPattern_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 == b'?' || c as u8 == b'*' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestFilter {
    pub glob_patterns_: vector_string,
    pub exact_match_patterns_: unordered_set_string,
}

impl rt::Destroy for UnitTestFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnitTestFilter) { UnitTestFilter::dtor(this) }
}

impl UnitTestFilter {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_string::__Cr_op_assign_vector_string_ref_03688(
            &raw mut (*this).glob_patterns_,
            &raw mut (*p1).glob_patterns_,
        );
        unordered_set_string::op_assign(&raw mut (*this).exact_match_patterns_, &raw mut (*p1).exact_match_patterns_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_string::__Cr_dtor_61bfd(&raw mut (*this).exact_match_patterns_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).glob_patterns_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { glob_patterns_: vector_string::new(), exact_match_patterns_: unordered_set_string::new() }
    }

    /// Constructs a filter from a string of patterns separated by `:`.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, filter: *const basic_string<i8>) {
        (*this).glob_patterns_ = vector_string::new();
        (*this).exact_match_patterns_ = unordered_set_string::new();
        // By design "" filter matches "" string.
        let mut all_patterns = vector_string::new();
        let _all_patterns = rt::guard(&raw mut all_patterns);
        SplitString(filter, b':' as i8, &raw mut all_patterns);
        let exact_match_patterns_begin = partition___wrap_iter_string_ptr_fn(
            vector_string::begin(&raw mut all_patterns),
            vector_string::end(&raw mut all_patterns),
            Some(IsGlobPattern),
        );
        vector_string::__Cr_reserve_usize_4df19(
            &raw mut (*this).glob_patterns_,
            __Cr_distance_T_T_73_d2a2d::<basic_string<i8>>(
                vector_string::begin(&raw mut all_patterns),
                exact_match_patterns_begin,
            ) as usize,
        );
        move__4951(
            vector_string::begin(&raw mut all_patterns),
            exact_match_patterns_begin,
            inserter::<vector_string, __wrap_iter<*mut basic_string<i8>>>(
                &raw mut (*this).glob_patterns_,
                vector_string::begin(&raw mut (*this).glob_patterns_),
            ),
        );
        move__1974(
            exact_match_patterns_begin,
            vector_string::end(&raw mut all_patterns),
            inserter::<unordered_set_string, __hash_const_iterator<*mut __hash_node_string_void_ptr>>(
                &raw mut (*this).exact_match_patterns_,
                unordered_set_string::__Cr_begin_aca29(&raw mut (*this).exact_match_patterns_),
            ),
        );
    }

    /// Returns true if and only if name matches at least one of the patterns in
    /// the filter.
    #[inline]
    pub unsafe fn MatchesName(this: *const Self, name: *const basic_string<i8>) -> bool {
        __Cr_op_ne_T_T_abc4b::<basic_string<i8>, basic_string<i8>>(
            unordered_set_string::__Cr_find_string_ref_const_8771b(&raw const (*this).exact_match_patterns_, name),
            unordered_set_string::__Cr_end_const_f7e45(&raw const (*this).exact_match_patterns_),
        ) || any_of_058e(
            vector_string::begin_const(&raw const (*this).glob_patterns_),
            vector_string::end_const(&raw const (*this).glob_patterns_),
            UnitTestFilter_MatchesName_Lambda { name },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestFilter_MatchesName_Lambda {
    pub name: *const basic_string<i8>,
}

impl UnitTestFilter_MatchesName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pattern: *const basic_string<i8>) -> bool {
        PatternMatchesString(
            (*this).name,
            <basic_string<i8>>::__Cr_c_str_const_e0295(pattern),
            <basic_string<i8>>::__Cr_c_str_const_e0295(pattern).add(<basic_string<i8>>::__Cr_size_const_a6eef(pattern)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositiveAndNegativeUnitTestFilter {
    pub positive_filter_: UnitTestFilter,
    pub negative_filter_: UnitTestFilter,
}

impl rt::Destroy for PositiveAndNegativeUnitTestFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut PositiveAndNegativeUnitTestFilter) { PositiveAndNegativeUnitTestFilter::dtor(this) }
}

impl PositiveAndNegativeUnitTestFilter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UnitTestFilter::dtor(&raw mut (*this).negative_filter_);
        UnitTestFilter::dtor(&raw mut (*this).positive_filter_);
    }

    /// Constructs a positive and a negative filter from a string. The string
    /// contains a positive filter optionally followed by a '-' character and a
    /// negative filter. In case only a negative filter is provided the positive
    /// filter will be assumed "*".
    /// A filter is a list of patterns separated by ':'.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, filter: *const basic_string<i8>) {
        (*this).positive_filter_ = UnitTestFilter::new();
        (*this).negative_filter_ = UnitTestFilter::new();
        let mut positive_and_negative_filters = vector_string::new();
        let _positive_and_negative_filters = rt::guard(&raw mut positive_and_negative_filters);
        // NOTE: `SplitString` always returns a non-empty container.
        SplitString(filter, b'-' as i8, &raw mut positive_and_negative_filters);
        let positive_filter = vector_string::front(&raw mut positive_and_negative_filters) as *const basic_string<i8>;
        if vector_string::size(&raw const positive_and_negative_filters) > 1 {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, UnitTestFilter);
                UnitTestFilter::ctor(t_1.p(), {
                    if <basic_string<i8>>::__Cr_empty_const_672c8(positive_filter) {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            kUniversalFilter.p() as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                    } else {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), positive_filter);
                    }
                    t_2.live()
                });
                UnitTestFilter::op_assign(&raw mut (*this).positive_filter_, t_1.live());
            }
            // TODO(b/214626361): Fail on multiple '-' characters
            // For the moment to preserve old behavior we concatenate the rest of the
            // string parts with `-` as separator to generate the negative filter.
            rt::local!(negative_filter_string, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                negative_filter_string,
                vector_string::op_index(&raw mut positive_and_negative_filters, 1),
            );
            let _negative_filter_string = rt::guard(negative_filter_string);
            let mut i: usize = 2;
            while i < vector_string::size(&raw const positive_and_negative_filters) {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_3.p(),
                        {
                            crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8(
                                t_4.p(),
                                negative_filter_string,
                                b'-' as i8,
                            );
                            t_4.live()
                        },
                        vector_string::op_index(&raw mut positive_and_negative_filters, i),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(negative_filter_string, t_3.live());
                }
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_5, UnitTestFilter);
                UnitTestFilter::ctor(t_5.p(), negative_filter_string);
                UnitTestFilter::op_assign(&raw mut (*this).negative_filter_, t_5.live());
            }
        } else {
            // In case we don't have a negative filter and positive filter is ""
            // we do not use kUniversalFilter by design as opposed to when we have a
            // negative filter.
            {
                rt::temp!(t_6, UnitTestFilter);
                UnitTestFilter::ctor(t_6.p(), positive_filter);
                UnitTestFilter::op_assign(&raw mut (*this).positive_filter_, t_6.live());
            }
        }
    }

    /// Returns true if and only if test name (this is generated by appending test
    /// suit name and test name via a '.' character) matches the positive filter
    /// and does not match the negative filter.
    #[inline]
    pub unsafe fn MatchesTest(
        this: *const Self,
        test_suite_name: *const basic_string<i8>,
        test_name: *const basic_string<i8>,
    ) -> bool {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_2.p(), test_suite_name, c".".as_ptr());
                t_2.live()
            },
            test_name,
        );
        Self::MatchesName(this, t_1.live())
    }

    /// Returns true if and only if name matches the positive filter and does not
    /// match the negative filter.
    #[inline]
    pub unsafe fn MatchesName(this: *const Self, name: *const basic_string<i8>) -> bool {
        UnitTestFilter::MatchesName(&raw const (*this).positive_filter_, name)
            && !UnitTestFilter::MatchesName(&raw const (*this).negative_filter_, name)
    }
}

impl UnitTestOptions {
    /// Returns true if "name" matches the ':' separated list of glob-style
    /// filters in "filter".
    pub unsafe fn MatchesFilter(name_str: *const basic_string<i8>, filter: *const i8) -> bool {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, UnitTestFilter);
        UnitTestFilter::ctor(t_1.p(), {
            <basic_string<i8>>::ctor_0(t_2.p(), filter, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        UnitTestFilter::MatchesName(t_1.live(), name_str)
    }

    // Functions for processing the gtest_filter flag.

    /// Returns true if and only if the user-specified filter matches the test
    /// suite name and the test name.
    pub unsafe fn FilterMatchesTest(
        test_suite_name: *const basic_string<i8>,
        test_name: *const basic_string<i8>,
    ) -> bool {
        // Split --gtest_filter at '-', if there is one, to separate into
        // positive filter and negative filter portions
        rt::temp!(t_1, PositiveAndNegativeUnitTestFilter);
        PositiveAndNegativeUnitTestFilter::ctor(t_1.p(), FLAGS_gtest_filter.p());
        PositiveAndNegativeUnitTestFilter::MatchesTest(t_1.live(), test_suite_name, test_name)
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
    pub unsafe fn ctor(this: *mut Self, result: *mut TestPartResultArray) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const ScopedFakeTestPartResultReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).intercept_mode_ = Self::INTERCEPT_ONLY_CURRENT_THREAD;
        (*this).result_ = result;
        Self::Init(this);
    }

    /// Same as above, but you can choose the interception scope of this object.
    /// The c'tor sets this object as the test part result reporter used by
    /// Google Test.  The 'result' parameter specifies where to report the
    /// results.
    pub unsafe fn ctor_InterceptMode(
        this: *mut Self,
        intercept_mode: ScopedFakeTestPartResultReporter_InterceptMode,
        result: *mut TestPartResultArray,
    ) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const ScopedFakeTestPartResultReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).intercept_mode_ = intercept_mode;
        (*this).result_ = result;
        Self::Init(this);
    }

    pub unsafe fn Init(this: *mut Self) {
        let impl_ = GetUnitTestImpl();
        if (*this).intercept_mode_ == Self::INTERCEPT_ALL_THREADS {
            (*this).old_reporter_ = UnitTestImpl::GetGlobalTestPartResultReporter(impl_);
            UnitTestImpl::SetGlobalTestPartResultReporter(impl_, this as *mut TestPartResultReporterInterface);
        } else {
            (*this).old_reporter_ = UnitTestImpl::GetTestPartResultReporterForCurrentThread(impl_);
            UnitTestImpl::SetTestPartResultReporterForCurrentThread(
                impl_,
                this as *mut TestPartResultReporterInterface,
            );
        }
    }

    /// The d'tor restores the previous test part result reporter.
    /// The d'tor restores the test part result reporter used by Google Test
    /// before.
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ScopedFakeTestPartResultReporter_VTABLE.0.0.slots as *const rt::Table;
        let impl_ = GetUnitTestImpl();
        if (*this).intercept_mode_ == Self::INTERCEPT_ALL_THREADS {
            UnitTestImpl::SetGlobalTestPartResultReporter(impl_, (*this).old_reporter_);
        } else {
            UnitTestImpl::SetTestPartResultReporterForCurrentThread(impl_, (*this).old_reporter_);
        }
        TestPartResultReporterInterface::dtor(this as *mut TestPartResultReporterInterface);
    }

    /// Appends the TestPartResult object to the TestPartResultArray
    /// received in the constructor.
    ///
    /// This method is from the TestPartResultReporterInterface
    /// interface.
    /// Increments the test part result count and remembers the result.
    /// This method is from the TestPartResultReporterInterface interface.
    pub unsafe fn ReportTestPartResult(this: *mut Self, result: *const TestPartResult) {
        TestPartResultArray::Append((*this).result_, result);
    }
}

/// Returns the type ID of ::testing::Test.  We should always call this
/// instead of GetTypeId< ::testing::Test>() to get the type ID of
/// testing::Test.  This is to work around a suspected linker bug when
/// using Google Test as a framework on Mac OS X.  The bug causes
/// GetTypeId< ::testing::Test>() to return different values depending
/// on whether the call is from the Google Test framework itself or
/// from user test code.  GetTestTypeId() is guaranteed to always
/// return the same value, as it always calls GetTypeId<>() from the
/// gtest.cc, which is within the Google Test framework.
pub unsafe fn GetTestTypeId() -> *const rt::c_void { GetTypeId_Test() }

/// The value of GetTestTypeId() as seen from within the Google Test
/// library.  This is solely for testing GetTestTypeId().
pub static kTestTypeIdInGoogleTest: rt::Late<*const rt::c_void> = rt::Late::zeroed();

pub unsafe fn start_kTestTypeIdInGoogleTest() { *kTestTypeIdInGoogleTest.start() = GetTestTypeId(); }

/// This predicate-formatter checks that 'results' contains a test part
/// failure of the given type and that the failure message contains the
/// given substring.
pub unsafe fn HasOneFailure(
    ret: *mut AssertionResult,
    p1: *const i8,
    p2: *const i8,
    p3: *const i8,
    results: *const TestPartResultArray,
    type_: TestPartResult_Type,
    substr: *const basic_string<i8>,
) {
    rt::local!(expected, basic_string<i8>);
    <basic_string<i8>>::ctor_0(
        expected,
        if type_ == TestPartResult::kFatalFailure {
            c"1 fatal failure".as_ptr()
        } else {
            c"1 non-fatal failure".as_ptr()
        },
        rt::zeroed!(allocator<i8>),
    );
    let _expected = rt::guard(expected);
    rt::local!(msg, Message);
    Message::ctor(msg);
    let _msg = rt::guard(msg);
    if TestPartResultArray::size(results) != 1 {
        Message::op_shl_i8_array_ref::<10>(
            Message::op_shl_i32(
                Message::op_shl_i8_array_ref::<11>(
                    Message::op_shl_i8_array_ref::<2>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<11>(msg, c"Expected: ".as_ptr() as *const [i8; 11]),
                            expected,
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    ),
                    c"  Actual: ".as_ptr() as *const [i8; 11],
                ),
                TestPartResultArray::size(results),
            ),
            c" failures".as_ptr() as *const [i8; 10],
        );
        let mut i: i32 = 0;
        while i < TestPartResultArray::size(results) {
            Message::op_shl_TestPartResult(
                Message::op_shl_i8_array_ref::<2>(msg, c"\n".as_ptr() as *const [i8; 2]),
                TestPartResultArray::GetTestPartResult(results, i),
            );
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_2, AssertionResult);
            AssertionFailure(t_2.p());
            AssertionResult::ctor(ret, AssertionResult::op_shl_Message(t_2.live(), msg));
        }
        return;
    }
    let r = TestPartResultArray::GetTestPartResult(results, 0);
    if TestPartResult::type_(r) != type_ {
        {
            rt::temp!(t_3, AssertionResult);
            AssertionFailure(t_3.p());
            AssertionResult::ctor(
                ret,
                AssertionResult::op_shl_TestPartResult(
                    AssertionResult::op_shl::<11>(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<11>(t_3.live(), c"Expected: ".as_ptr() as *const [i8; 11]),
                                expected,
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        c"  Actual:\n".as_ptr() as *const [i8; 11],
                    ),
                    r,
                ),
            );
        }
        return;
    }
    if strstr_i8_ptr_i8_ptr_28cc0(TestPartResult::message(r), <basic_string<i8>>::__Cr_c_str_const_e0295(substr))
        .is_null()
    {
        {
            rt::temp!(t_4, AssertionResult);
            AssertionFailure(t_4.p());
            AssertionResult::ctor(
                ret,
                AssertionResult::op_shl_TestPartResult(
                    AssertionResult::op_shl::<11>(
                        AssertionResult::op_shl::<3>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<14>(
                                    AssertionResult::op_shl_string(
                                        AssertionResult::op_shl::<11>(
                                            t_4.live(),
                                            c"Expected: ".as_ptr() as *const [i8; 11],
                                        ),
                                        expected,
                                    ),
                                    c" containing \"".as_ptr() as *const [i8; 14],
                                ),
                                substr,
                            ),
                            c"\"\n".as_ptr() as *const [i8; 3],
                        ),
                        c"  Actual:\n".as_ptr() as *const [i8; 11],
                    ),
                    r,
                ),
            );
        }
        return;
    }
    AssertionSuccess(ret);
}

impl SingleFailureChecker {
    /// The constructor remembers the arguments.
    /// The constructor of SingleFailureChecker remembers where to look up
    /// test part results, what type of failure we expect, and what
    /// substring the failure message should contain.
    pub unsafe fn ctor(
        this: *mut Self,
        results: *const TestPartResultArray,
        type_: TestPartResult_Type,
        substr: *const basic_string<i8>,
    ) {
        (*this).results_ = results;
        (*this).type_ = type_;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).substr_, substr);
    }

    /// The destructor of SingleFailureChecker verifies that the given
    /// TestPartResultArray contains exactly one failure that has the given
    /// type and contains the given substring.  If that's not the case, a
    /// non-fatal failure will be generated.
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            HasOneFailure(
                &raw mut gtest_ar,
                c"*results_".as_ptr(),
                c"type_".as_ptr(),
                c"substr_".as_ptr(),
                (*this).results_,
                (*this).type_,
                &raw const (*this).substr_,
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
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        1090,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).substr_);
    }
}

impl DefaultGlobalTestPartResultReporter {
    pub unsafe fn ctor(this: *mut Self, unit_test: *mut UnitTestImpl) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const DefaultGlobalTestPartResultReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).unit_test_ = unit_test;
    }

    /// Implements the TestPartResultReporterInterface. Reports the test part
    /// result in the current test.
    pub unsafe fn ReportTestPartResult(this: *mut Self, result: *const TestPartResult) {
        TestResult::AddTestPartResult(UnitTestImpl::current_test_result((*this).unit_test_), result);
        let this_1 = TestEventListeners::repeater(UnitTestImpl::listeners((*this).unit_test_));
        ((**(this_1 as *const *const TestEventListener_vtable)).OnTestPartResult)(this_1, result);
    }
}

impl DefaultPerThreadTestPartResultReporter {
    pub unsafe fn ctor(this: *mut Self, unit_test: *mut UnitTestImpl) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const DefaultPerThreadTestPartResultReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).unit_test_ = unit_test;
    }

    /// Implements the TestPartResultReporterInterface. The implementation just
    /// delegates to the current global test part result reporter of *unit_test_.
    pub unsafe fn ReportTestPartResult(this: *mut Self, result: *const TestPartResult) {
        let this_1 = UnitTestImpl::GetGlobalTestPartResultReporter((*this).unit_test_);
        ((**(this_1 as *const *const TestPartResultReporterInterface_vtable)).ReportTestPartResult)(this_1, result);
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
    pub unsafe fn GetGlobalTestPartResultReporter(this: *mut Self) -> *mut TestPartResultReporterInterface {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).global_test_part_result_reporter_mutex_.base);
        let _lock = rt::guard(lock);
        (*this).global_test_part_result_reporter_
    }

    /// Sets the global test part result reporter.
    pub unsafe fn SetGlobalTestPartResultReporter(this: *mut Self, reporter: *mut TestPartResultReporterInterface) {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).global_test_part_result_reporter_mutex_.base);
        let _lock = rt::guard(lock);
        (*this).global_test_part_result_reporter_ = reporter;
    }

    /// Returns the test part result reporter for the current thread.
    pub unsafe fn GetTestPartResultReporterForCurrentThread(this: *mut Self) -> *mut TestPartResultReporterInterface {
        *ThreadLocal::<*mut TestPartResultReporterInterface>::internal_get_const_dd890(
            &raw const (*this).per_thread_test_part_result_reporter_,
        )
    }

    /// Sets the test part result reporter for the current thread.
    pub unsafe fn SetTestPartResultReporterForCurrentThread(
        this: *mut Self,
        reporter: *mut TestPartResultReporterInterface,
    ) {
        ThreadLocal::<*mut TestPartResultReporterInterface>::set_TestPartResultReporterInterface_ptr_ref(
            &raw mut (*this).per_thread_test_part_result_reporter_,
            reporter,
        );
    }

    /// Gets the number of successful test suites.
    pub unsafe fn successful_test_suite_count(this: *const Self) -> i32 {
        CountIf::<TestSuite>(&raw const (*this).test_suites_, Some(TestSuitePassed))
    }

    /// Gets the number of failed test suites.
    pub unsafe fn failed_test_suite_count(this: *const Self) -> i32 {
        CountIf::<TestSuite>(&raw const (*this).test_suites_, Some(TestSuiteFailed))
    }

    /// Gets the number of all test suites.
    pub unsafe fn total_test_suite_count(this: *const Self) -> i32 {
        vector_TestSuite_ptr::size(&raw const (*this).test_suites_) as i32
    }

    /// Gets the number of all test suites that contain at least one test
    /// that should run.
    pub unsafe fn test_suite_to_run_count(this: *const Self) -> i32 {
        CountIf::<TestSuite>(&raw const (*this).test_suites_, Some(ShouldRunTestSuite))
    }

    /// Gets the number of successful tests.
    pub unsafe fn successful_test_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
            rt::MemberFn::new(TestSuite::successful_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of skipped tests.
    pub unsafe fn skipped_test_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
            rt::MemberFn::new(TestSuite::skipped_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of failed tests.
    pub unsafe fn failed_test_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
            rt::MemberFn::new(TestSuite::failed_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
            rt::MemberFn::new(TestSuite::reportable_disabled_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of disabled tests.
    pub unsafe fn disabled_test_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
            rt::MemberFn::new(TestSuite::disabled_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
            rt::MemberFn::new(TestSuite::reportable_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of all tests.
    pub unsafe fn total_test_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
            rt::MemberFn::new(TestSuite::total_test_count as unsafe fn(*const TestSuite) -> i32),
        )
    }

    /// Gets the number of tests that should run.
    pub unsafe fn test_to_run_count(this: *const Self) -> i32 {
        SumOverTestSuiteList(
            &raw const (*this).test_suites_,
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
    /// For example, if Foo() calls Bar(), which in turn calls
    /// CurrentOsStackTraceExceptTop(1), Foo() will be included in the
    /// trace but Bar() and CurrentOsStackTraceExceptTop() won't.
    #[inline(never)]
    pub unsafe fn CurrentOsStackTraceExceptTop(ret: *mut basic_string<i8>, this: *mut Self, skip_count: i32) {
        // Skips the user-specified number of frames plus this function
        // itself.
        // NOLINT
        let this_1 = Self::os_stack_trace_getter(this);
        OsStackTraceGetter::CurrentStackTrace(
            ret,
            this_1 as *mut OsStackTraceGetter,
            *FLAGS_gtest_stack_trace_depth.p(),
            skip_count.wrapping_add(1),
        );
    }
}

/// A helper class for measuring elapsed times.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Timer {
    pub start_: time_point<steady_clock, nanoseconds>,
}

impl Timer {
    #[inline]
    pub unsafe fn new() -> Self { Self { start_: rt::same_bytes(chrono_now_726c2()) } }

    /// Return time elapsed in milliseconds since the timer was created.
    #[inline]
    pub unsafe fn Elapsed(this: *mut Self) -> isize {
        chrono_duration_cast_T_109_e36d3::<1000000000, 1000000, 1000000>(op_sub::<steady_clock, 1000000000>(
            rt::same_bytes(chrono_now_726c2()),
            (*this).start_,
        ))
        .count() as isize
    }
}

/// Returns a timestamp as milliseconds since the epoch. Note this time may jump
/// around subject to adjustments by the system, to measure elapsed time use
/// Timer instead.
pub unsafe fn GetTimeInMillis() -> isize {
    chrono_duration_cast_T_109_e36d3::<1000000, 1000, 1000>(op_sub::<system_clock, 1000000>(
        rt::same_bytes(chrono_now_0b55f()),
        rt::same_bytes(from_time_t(0)),
    ))
    .count() as isize
}

impl String_ {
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
    pub unsafe fn CStringEquals(lhs: *const i8, rhs: *const i8) -> bool {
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
pub unsafe fn StreamWideCharsToMessage(wstr: *const i32, length: usize, msg: *mut Message) {
    let mut i: usize = 0;
    while i != length {
        // NOLINT
        if *wstr.add(i) != 0 {
            {
                rt::temp!(t_1, basic_string<i8>);
                WideStringToUtf8(t_1.p(), wstr.add(i), length.wrapping_sub(i) as i32);
                Message::op_shl_string(msg, t_1.live());
            }
            while i != length && *wstr.add(i) != 0 {
                i = i.wrapping_add(1);
            }
        } else {
            Message::testing_op_shl_i8_i8_ref_132_fc2ee(msg, 0);
            i = i.wrapping_add(1);
        }
    }
}

/// Splits a given string on a given delimiter, populating a given
/// vector with the fields.
pub unsafe fn SplitString(str_: *const basic_string<i8>, delimiter: i8, dest: *mut vector_string) {
    let mut parsed = vector_string::new();
    let _parsed = rt::guard(&raw mut parsed);
    let mut pos: usize = 0;
    while AlwaysTrue() {
        let colon = <basic_string<i8>>::find(str_, delimiter, pos);
        if colon == usize::MAX {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), str_, pos, usize::MAX);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut parsed, t_1.live());
            }
            break;
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), str_, pos, colon.wrapping_sub(pos));
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut parsed, t_2.live());
            }
            pos = colon.wrapping_add(1);
        }
    }
    vector_string::swap(dest, &raw mut parsed);
}

impl Message {
    /// Constructs an empty Message.
    /// Constructs an empty Message.
    /// We allocate the stringstream separately because otherwise each use of
    /// ASSERT/EXPECT in a procedure adds over 200 bytes to the procedure's
    /// stack frame leading to huge stack frames in some cases; gcc does not reuse
    /// the stack space.
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = rt::operator_new(size_of::<stringstream>()) as *mut stringstream;
        stringstream::ctor(p_1);
        (*this).ss_ = unique_ptr_stringstream::new_165(p_1);
        // By default, we want there to be enough precision when printing
        // a double to a Message.
        op_shl___iom_t5_ref(
            ((*this).ss_.op_deref() as *mut u8).add(16) as *mut ostream,
            __Cr_setprecision_i32_62ece(15 + 2),
        );
    }

    /// These two overloads allow streaming a wide C string to a Message
    /// using the UTF-8 encoding.
    pub unsafe fn testing_op_shl_i32_ptr_834d4(this: *mut Self, wide_c_str: *const i32) -> *mut Self {
        rt::temp!(t_1, basic_string<i8>);
        String_::ShowWideCString(t_1.p(), wide_c_str);
        Self::op_shl_string(this, t_1.live())
    }

    pub unsafe fn testing_op_shl_i32_ptr_9818e(this: *mut Self, wide_c_str: *mut i32) -> *mut Self {
        rt::temp!(t_1, basic_string<i8>);
        String_::ShowWideCString(t_1.p(), wide_c_str);
        Self::op_shl_string(this, t_1.live())
    }

    /// Converts the given wide string to a narrow string using the UTF-8
    /// encoding, and streams the result to this Message object.
    pub unsafe fn op_shl_wstring_ref(this: *mut Self, wstr: *const wstring) -> *mut Self {
        StreamWideCharsToMessage(wstring::__Cr_c_str_const_a6209(wstr), wstring::__Cr_length_const_89a03(wstr), this);
        this
    }

    /// Gets the text streamed to this object so far as an std::string.
    /// Each '\0' character in the buffer is replaced with "\\0".
    ///
    /// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
    pub unsafe fn GetString(ret: *mut basic_string<i8>, this: *const Self) {
        StringStreamToString(ret, (*this).ss_.get());
    }
}

pub unsafe fn CalculateOptimalEdits(
    ret: *mut vector_BigO,
    left: *const vector_ElementOfImplCorpusType,
    right: *const vector_ElementOfImplCorpusType,
) {
    rt::local!(costs, vector_vector_f64);
    {
        rt::temp!(t_1, vector_f64);
        vector_vector_f64::__Cr_ctor_usize_T_13443(
            costs,
            vector_ElementOfImplCorpusType::size(left).wrapping_add(1),
            {
                vector_f64::__Cr_ctor_usize_748cc(t_1.p(), vector_ElementOfImplCorpusType::size(right).wrapping_add(1));
                t_1.live()
            },
        );
    }
    let _costs = rt::guard(costs);
    rt::local!(best_move, vector_vector_EditType);
    {
        rt::temp!(t_2, vector_BigO);
        vector_vector_EditType::__Cr_ctor_usize_T_13443(
            best_move,
            vector_ElementOfImplCorpusType::size(left).wrapping_add(1),
            {
                vector_BigO::__Cr_ctor_usize_44d9b(
                    t_2.p(),
                    vector_ElementOfImplCorpusType::size(right).wrapping_add(1),
                );
                t_2.live()
            },
        );
    }
    let _best_move = rt::guard(best_move);
    // Populate for empty right.
    let mut l_i: usize = 0;
    while l_i < vector_vector_f64::size(costs) {
        *vector_f64::op_index(vector_vector_f64::op_index(costs, l_i), 0) = l_i as f64;
        *vector_BigO::op_index(vector_vector_EditType::op_index(best_move, l_i), 0) = kRemove;
        l_i = l_i.wrapping_add(1);
    }
    // Populate for empty left.
    let mut r_i: usize = 1;
    while r_i < vector_f64::size(vector_vector_f64::op_index(costs, 0)) {
        *vector_f64::op_index(vector_vector_f64::op_index(costs, 0), r_i) = r_i as f64;
        *vector_BigO::op_index(vector_vector_EditType::op_index(best_move, 0), r_i) = kAdd;
        r_i = r_i.wrapping_add(1);
    }
    let mut l_i: usize = 0;
    while l_i < vector_ElementOfImplCorpusType::size(left) {
        let mut r_i: usize = 0;
        while r_i < vector_ElementOfImplCorpusType::size(right) {
            'next: {
                if *vector_ElementOfImplCorpusType::op_index_const(left, l_i)
                    == *vector_ElementOfImplCorpusType::op_index_const(right, r_i)
                {
                    // Found a match. Consume it.
                    *vector_f64::op_index(
                        vector_vector_f64::op_index(costs, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = *vector_f64::op_index(vector_vector_f64::op_index(costs, l_i), r_i);
                    *vector_BigO::op_index(
                        vector_vector_EditType::op_index(best_move, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = kMatch;
                    break 'next;
                }
                let add = *vector_f64::op_index(vector_vector_f64::op_index(costs, l_i.wrapping_add(1)), r_i);
                let remove = *vector_f64::op_index(vector_vector_f64::op_index(costs, l_i), r_i.wrapping_add(1));
                let replace = *vector_f64::op_index(vector_vector_f64::op_index(costs, l_i), r_i);
                if add < remove && add < replace {
                    *vector_f64::op_index(
                        vector_vector_f64::op_index(costs, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = add + 1.0;
                    *vector_BigO::op_index(
                        vector_vector_EditType::op_index(best_move, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = kAdd;
                } else if remove < add && remove < replace {
                    *vector_f64::op_index(
                        vector_vector_f64::op_index(costs, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = remove + 1.0;
                    *vector_BigO::op_index(
                        vector_vector_EditType::op_index(best_move, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = kRemove;
                } else {
                    // We make replace a little more expensive than add/remove to lower
                    // their priority.
                    *vector_f64::op_index(
                        vector_vector_f64::op_index(costs, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = replace + 1.00001;
                    *vector_BigO::op_index(
                        vector_vector_EditType::op_index(best_move, l_i.wrapping_add(1)),
                        r_i.wrapping_add(1),
                    ) = kReplace;
                }
            }
            r_i = r_i.wrapping_add(1);
        }
        l_i = l_i.wrapping_add(1);
    }
    // Reconstruct the best path. We do it in reverse order.
    *ret = vector_BigO::new();
    let _best_path = rt::guard(ret);
    let mut l_i = vector_ElementOfImplCorpusType::size(left);
    let mut r_i = vector_ElementOfImplCorpusType::size(right);
    while l_i > 0 || r_i > 0 {
        let move_ = *vector_BigO::op_index(vector_vector_EditType::op_index(best_move, l_i), r_i);
        vector_BigO::__Cr_push_back_T_7444b(ret, move_);
        l_i = l_i.wrapping_sub((move_ != kAdd) as usize);
        r_i = r_i.wrapping_sub((move_ != kRemove) as usize);
    }
    __Cr_reverse_T_T_54_97efd::<EditType>(vector_BigO::begin(ret), vector_BigO::end(ret));
    core::mem::forget(_best_path);
}

/// Helper class to convert string into ids with deduplication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalStrings {
    pub ids_: map_string_usize,
}

impl rt::Destroy for InternalStrings {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalStrings) { InternalStrings::dtor(this) }
}

impl InternalStrings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { map_string_usize::ctor(&raw mut (*this).ids_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_string_usize::__Cr_dtor_10063(&raw mut (*this).ids_); }

    #[inline]
    pub unsafe fn GetId(this: *mut Self, str_: *const basic_string<i8>) -> usize {
        let it = map_string_usize::__Cr_find_string_ref_ad113(&raw mut (*this).ids_, str_);
        if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            usize,
            __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
        >(
            it,
            map_string_usize::end::<__Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>>(
                &raw mut (*this).ids_,
            ),
        ) {
            return (*__map_iterator::<__tree_iterator_846b>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        }
        let id = map_string_usize::size(&raw const (*this).ids_);
        let p_1 = map_string_usize::__Cr_op_index_string_ref_8ef5c(&raw mut (*this).ids_, str_);
        *p_1 = id;
        *p_1
    }
}

pub unsafe fn CalculateOptimalEdits_vector_string_ref(
    ret: *mut vector_BigO,
    left: *const vector_string,
    right: *const vector_string,
) {
    let mut left_ids = vector_ElementOfImplCorpusType::new();
    let _left_ids = rt::guard(&raw mut left_ids);
    let mut right_ids = vector_ElementOfImplCorpusType::new();
    let _right_ids = rt::guard(&raw mut right_ids);
    {
        rt::local!(intern_table, InternalStrings);
        InternalStrings::ctor(intern_table);
        let _intern_table = rt::guard(intern_table);
        let mut i: usize = 0;
        while i < vector_string::size(left) {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                &raw mut left_ids,
                InternalStrings::GetId(intern_table, vector_string::op_index_const(left, i)),
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < vector_string::size(right) {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                &raw mut right_ids,
                InternalStrings::GetId(intern_table, vector_string::op_index_const(right, i)),
            );
            i = i.wrapping_add(1);
        }
    }
    CalculateOptimalEdits(ret, &raw const left_ids, &raw const right_ids);
}

/// Helper class that holds the state for one hunk and prints it out to the
/// stream.
/// It reorders adds/removes when possible to group all removes before all
/// adds. It also adds the hunk header before printint into the stream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hunk {
    pub left_start_: usize,
    pub right_start_: usize,
    pub adds_: usize,
    pub removes_: usize,
    pub common_: usize,
    pub hunk_: list_pair_i8_const_i8_ptr,
    pub hunk_adds_: list_pair_i8_const_i8_ptr,
    pub hunk_removes_: list_pair_i8_const_i8_ptr,
}

impl rt::Destroy for Hunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut Hunk) { Hunk::dtor(this) }
}

impl Hunk {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        list_pair_i8_const_i8_ptr::__Cr_dtor_abdb5(&raw mut (*this).hunk_removes_);
        list_pair_i8_const_i8_ptr::__Cr_dtor_abdb5(&raw mut (*this).hunk_adds_);
        list_pair_i8_const_i8_ptr::__Cr_dtor_abdb5(&raw mut (*this).hunk_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, left_start: usize, right_start: usize) {
        (*this).left_start_ = left_start;
        (*this).right_start_ = right_start;
        (*this).adds_ = 0;
        (*this).removes_ = 0;
        (*this).common_ = 0;
        list_pair_i8_const_i8_ptr::ctor(&raw mut (*this).hunk_);
        list_pair_i8_const_i8_ptr::ctor(&raw mut (*this).hunk_adds_);
        list_pair_i8_const_i8_ptr::ctor(&raw mut (*this).hunk_removes_);
    }

    #[inline]
    pub unsafe fn PushLine(this: *mut Self, edit: i8, line: *const i8) {
        match edit as u8 {
            b' ' => {
                (*this).common_ = (*this).common_.wrapping_add(1);
                Self::FlushEdits(this);
                list_pair_i8_const_i8_ptr::__Cr_push_back_T_f90a5(
                    &raw mut (*this).hunk_,
                    &mut __Cr_make_pair_T_T_525_9be21::<i8, *const i8>(b' ' as i8, line),
                );
            }
            b'-' => {
                (*this).removes_ = (*this).removes_.wrapping_add(1);
                list_pair_i8_const_i8_ptr::__Cr_push_back_T_f90a5(
                    &raw mut (*this).hunk_removes_,
                    &mut __Cr_make_pair_T_T_525_9be21::<i8, *const i8>(b'-' as i8, line),
                );
            }
            b'+' => {
                (*this).adds_ = (*this).adds_.wrapping_add(1);
                list_pair_i8_const_i8_ptr::__Cr_push_back_T_f90a5(
                    &raw mut (*this).hunk_adds_,
                    &mut __Cr_make_pair_T_T_525_9be21::<i8, *const i8>(b'+' as i8, line),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintTo(this: *mut Self, os: *mut ostream) {
        Self::PrintHeader(this, os);
        Self::FlushEdits(this);
        let mut it = __list_const_iterator_pair_i8_const_i8_ptr_void_ptr::__Cr_new_T_0113b(
            list_pair_i8_const_i8_ptr::begin(&raw mut (*this).hunk_),
        );
        while __Cr_op_ne_T_T_7f2bb::<pair<i8, *const i8>>(
            it,
            __list_const_iterator_pair_i8_const_i8_ptr_void_ptr::__Cr_new_T_0113b(list_pair_i8_const_i8_ptr::end(
                &raw mut (*this).hunk_,
            )),
        ) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8(os, (*it.op_arrow()).first),
                    (*it.op_arrow()).second,
                ),
                c"\n".as_ptr(),
            );
            __list_const_iterator_pair_i8_const_i8_ptr_void_ptr::op_inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn has_edits(this: *const Self) -> bool { (*this).adds_ != 0 || (*this).removes_ != 0 }

    #[inline]
    pub unsafe fn FlushEdits(this: *mut Self) {
        list_pair_i8_const_i8_ptr::splice(
            &raw mut (*this).hunk_,
            __list_const_iterator_pair_i8_const_i8_ptr_void_ptr::__Cr_new_T_0113b(list_pair_i8_const_i8_ptr::end(
                &raw mut (*this).hunk_,
            )),
            &raw mut (*this).hunk_removes_,
        );
        list_pair_i8_const_i8_ptr::splice(
            &raw mut (*this).hunk_,
            __list_const_iterator_pair_i8_const_i8_ptr_void_ptr::__Cr_new_T_0113b(list_pair_i8_const_i8_ptr::end(
                &raw mut (*this).hunk_,
            )),
            &raw mut (*this).hunk_adds_,
        );
    }

    /// Print a unified diff header for one hunk.
    /// The format is
    ///   "@@ -<left_start>,<left_length> +<right_start>,<right_length> @@"
    /// where the left/right lengths are omitted if unnecessary.
    #[inline]
    pub unsafe fn PrintHeader(this: *const Self, ss: *mut ostream) {
        let left_length = (*this).removes_.wrapping_add((*this).common_);
        let right_length = (*this).adds_.wrapping_add((*this).common_);
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ss, c"@@ ".as_ptr()), c"-".as_ptr()),
            (*this).left_start_,
        );
        if left_length != 1 {
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ss, c",".as_ptr()), left_length);
        }
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ss, c" ".as_ptr()), c"+".as_ptr()),
            (*this).right_start_,
        );
        if right_length != 1 {
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ss, c",".as_ptr()), right_length);
        }
        op_shl_char_traits_i8_i8_ptr(ss, c" @@\n".as_ptr());
    }
}

/// Create a list of diff hunks in Unified diff format.
/// Each hunk has a header generated by PrintHeader above plus a body with
/// lines prefixed with ' ' for no change, '-' for deletion and '+' for
/// addition.
/// 'context' represents the desired unchanged prefix/suffix around the diff.
/// If two hunks are close enough that their contexts overlap, then they are
/// joined into one hunk.
pub unsafe fn CreateUnifiedDiff(
    ret: *mut basic_string<i8>,
    left: *const vector_string,
    right: *const vector_string,
    context: usize,
) {
    rt::local!(edits, vector_BigO);
    CalculateOptimalEdits_vector_string_ref(edits, left, right);
    let _edits = rt::guard(edits);
    let mut l_i: usize = 0;
    let mut r_i: usize = 0;
    let mut edit_i: usize = 0;
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    while edit_i < vector_BigO::size(edits) {
        // Find first edit.
        while edit_i < vector_BigO::size(edits) && *vector_BigO::op_index_const(edits, edit_i) == kMatch {
            l_i = l_i.wrapping_add(1);
            r_i = r_i.wrapping_add(1);
            edit_i = edit_i.wrapping_add(1);
        }
        // Find the first line to include in the hunk.
        let prefix_context = l_i.min(context);
        rt::local!(hunk, Hunk);
        Hunk::ctor(
            hunk,
            l_i.wrapping_sub(prefix_context).wrapping_add(1),
            r_i.wrapping_sub(prefix_context).wrapping_add(1),
        );
        let _hunk = rt::guard(hunk);
        let mut i = prefix_context;
        while i > 0 {
            Hunk::PushLine(
                hunk,
                b' ' as i8,
                <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(left, l_i.wrapping_sub(i))),
            );
            i = i.wrapping_sub(1);
        }
        // Iterate the edits until we found enough suffix for the hunk or the input
        // is over.
        let mut n_suffix: usize = 0;
        while edit_i < vector_BigO::size(edits) {
            if n_suffix >= context {
                // Continue only if the next hunk is very close.
                let mut it = vector_BigO::begin_const(edits).__Cr_op_add_isize_const_3e81d(edit_i as i32 as isize);
                while !__Cr_op_eq_T_T_1f82b::<EditType>(it, vector_BigO::end_const(edits)) && *it.op_deref() == kMatch {
                    __wrap_iter::<*const u32>::__Cr_op_inc_9f5ff(&raw mut it);
                }
                if __Cr_op_eq_T_T_1f82b::<EditType>(it, vector_BigO::end_const(edits))
                    || (__Cr_op_sub_T_T_218_d2053::<EditType>(it, vector_BigO::begin_const(edits)) as usize)
                        .wrapping_sub(edit_i)
                        >= context
                {
                    // There is no next edit or it is too far away.
                    break;
                }
            }
            let edit = *vector_BigO::op_index_const(edits, edit_i);
            // Reset count when a non match is found.
            n_suffix = if edit == kMatch { n_suffix.wrapping_add(1) } else { 0 };
            if edit == kMatch || edit == kRemove || edit == kReplace {
                Hunk::PushLine(
                    hunk,
                    if edit == kMatch { b' ' as i8 } else { b'-' as i8 },
                    <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(left, l_i)),
                );
            }
            if edit == kAdd || edit == kReplace {
                Hunk::PushLine(
                    hunk,
                    b'+' as i8,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(right, r_i)),
                );
            }
            // Advance indices, depending on edit type.
            l_i = l_i.wrapping_add((edit != kAdd) as usize);
            r_i = r_i.wrapping_add((edit != kRemove) as usize);
            edit_i = edit_i.wrapping_add(1);
        }
        if !Hunk::has_edits(hunk) {
            // We are done. We don't want this hunk.
            break;
        }
        Hunk::PrintTo(hunk, (ss as *mut u8).add(16) as *mut ostream);
    }
    stringstream::str__const(ret, ss);
}

/// The string representation of the values received in EqFailure() are already
/// escaped. Split them on escaped '\n' boundaries. Leave all other escaped
/// characters the same.
pub unsafe fn SplitEscapedString(ret: *mut vector_string, str_: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    let mut end = <basic_string<i8>>::__Cr_size_const_a6eef(str_);
    if end > 2
        && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, 0) as u8 == b'"'
        && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, end.wrapping_sub(1)) as u8 == b'"'
    {
        start = start.wrapping_add(1);
        end = end.wrapping_sub(1);
    }
    let mut escaped = false;
    let mut i = start;
    while i.wrapping_add(1) < end {
        if escaped {
            escaped = false;
            if *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, i) as u8 == b'n' {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                        t_1.p(),
                        str_,
                        start,
                        i.wrapping_sub(start).wrapping_sub(1),
                    );
                    vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
                }
                start = i.wrapping_add(1);
            }
        } else {
            escaped = *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, i) == 92;
        }
        i = i.wrapping_add(1);
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), str_, start, end.wrapping_sub(start));
        vector_string::__Cr_push_back_string_ref_206d1(ret, t_2.live());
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
pub unsafe fn EqFailure(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs_value: *const basic_string<i8>,
    rhs_value: *const basic_string<i8>,
    ignoring_case: bool,
) {
    rt::local!(msg, Message);
    Message::ctor(msg);
    let _msg = rt::guard(msg);
    Message::op_shl_i8_array_ref::<35>(msg, c"Expected equality of these values:".as_ptr() as *const [i8; 35]);
    Message::op_shl_const_i8(
        Message::op_shl_i8_array_ref::<4>(msg, c"\n  ".as_ptr() as *const [i8; 4]),
        lhs_expression,
    );
    if !op_eq_i8_char_traits_i8_allocator_i8(lhs_value, lhs_expression) {
        Message::op_shl_string(
            Message::op_shl_i8_array_ref::<16>(msg, c"\n    Which is: ".as_ptr() as *const [i8; 16]),
            lhs_value,
        );
    }
    Message::op_shl_const_i8(
        Message::op_shl_i8_array_ref::<4>(msg, c"\n  ".as_ptr() as *const [i8; 4]),
        rhs_expression,
    );
    if !op_eq_i8_char_traits_i8_allocator_i8(rhs_value, rhs_expression) {
        Message::op_shl_string(
            Message::op_shl_i8_array_ref::<16>(msg, c"\n    Which is: ".as_ptr() as *const [i8; 16]),
            rhs_value,
        );
    }
    if ignoring_case {
        Message::op_shl_i8_array_ref::<15>(msg, c"\nIgnoring case".as_ptr() as *const [i8; 15]);
    }
    if !<basic_string<i8>>::__Cr_empty_const_672c8(lhs_value) && !<basic_string<i8>>::__Cr_empty_const_672c8(rhs_value)
    {
        rt::local!(lhs_lines, vector_string);
        SplitEscapedString(lhs_lines, lhs_value);
        let _lhs_lines = rt::guard(lhs_lines);
        rt::local!(rhs_lines, vector_string);
        SplitEscapedString(rhs_lines, rhs_value);
        let _rhs_lines = rt::guard(rhs_lines);
        if vector_string::size(lhs_lines) > 1 || vector_string::size(rhs_lines) > 1 {
            {
                rt::temp!(t_1, basic_string<i8>);
                Message::op_shl_string(
                    Message::op_shl_i8_array_ref::<13>(msg, c"\nWith diff:\n".as_ptr() as *const [i8; 13]),
                    {
                        CreateUnifiedDiff(t_1.p(), lhs_lines, rhs_lines, 2);
                        t_1.live()
                    },
                );
            }
        }
    }
    {
        rt::temp!(t_2, AssertionResult);
        AssertionFailure(t_2.p());
        AssertionResult::ctor(ret, AssertionResult::op_shl_Message(t_2.live(), msg));
    }
}

/// Constructs a failure message for Boolean assertions such as EXPECT_TRUE.
pub unsafe fn GetBoolAssertionFailureMessage(
    ret: *mut basic_string<i8>,
    assertion_result: *const AssertionResult,
    expression_text: *const i8,
    actual_predicate_value: *const i8,
    expected_predicate_value: *const i8,
) {
    let actual_message = AssertionResult::message(assertion_result);
    rt::local!(msg, Message);
    Message::ctor(msg);
    let _msg = rt::guard(msg);
    Message::op_shl_const_i8(
        Message::op_shl_i8_array_ref::<12>(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<11>(msg, c"Value of: ".as_ptr() as *const [i8; 11]),
                expression_text,
            ),
            c"\n  Actual: ".as_ptr() as *const [i8; 12],
        ),
        actual_predicate_value,
    );
    if *actual_message.add(0) != 0 {
        Message::op_shl_i8_array_ref::<2>(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<3>(msg, c" (".as_ptr() as *const [i8; 3]),
                actual_message,
            ),
            c")".as_ptr() as *const [i8; 2],
        );
    }
    Message::op_shl_const_i8(
        Message::op_shl_i8_array_ref::<12>(msg, c"\nExpected: ".as_ptr() as *const [i8; 12]),
        expected_predicate_value,
    );
    Message::GetString(ret, msg);
}

/// Helper function for implementing ASSERT_NEAR. Treats infinity as a specific
/// value, such that comparing infinity to infinity is equal, the distance
/// between -infinity and +infinity is infinity, and infinity <= infinity is
/// true.
pub unsafe fn DoubleNearPredFormat(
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
        && (signbit_void_f64(val1) == signbit_void_f64(val2) || (abs_error > 0.0 && isinf_f64(abs_error)))
    {
        AssertionSuccess(ret);
        return;
    }
    let diff: f64 = rt::math::fabs(val1 - val2);
    if diff <= abs_error {
        AssertionSuccess(ret);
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
            rt::temp!(t_1, AssertionResult);
            AssertionFailure(t_1.p());
            AssertionResult::ctor(ret, AssertionResult::op_shl::<106>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<100>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<15>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<27>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<15>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<3>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<15>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<9>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<5>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<6>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<24>(t_1.live(), c"The difference between ".as_ptr() as *const [i8; 24]), &raw const expr1), c" and ".as_ptr() as *const [i8; 6]), &raw const expr2), c" is ".as_ptr() as *const [i8; 5]), &raw const diff), c", where\n".as_ptr() as *const [i8; 9]), &raw const expr1), c" evaluates to ".as_ptr() as *const [i8; 15]), &raw const val1), c",\n".as_ptr() as *const [i8; 3]), &raw const expr2), c" evaluates to ".as_ptr() as *const [i8; 15]), &raw const val2), c".\nThe abs_error parameter ".as_ptr() as *const [i8; 27]), &raw const abs_error_expr), c" evaluates to ".as_ptr() as *const [i8; 15]), &raw const abs_error), c" which is smaller than the minimum distance between doubles for numbers of this magnitude which is ".as_ptr() as *const [i8; 100]), &raw const epsilon), c", thus making this EXPECT_NEAR check equivalent to EXPECT_EQUAL. Consider using EXPECT_DOUBLE_EQ instead.".as_ptr() as *const [i8; 106]));
        }
        return;
    }
    {
        rt::temp!(t_2, AssertionResult);
        AssertionFailure(t_2.p());
        AssertionResult::ctor(ret, AssertionResult::op_shl::<2>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<15>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<7>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<15>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<3>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<15>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<9>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<17>(AssertionResult::op_shl_f64(AssertionResult::op_shl::<5>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<6>(AssertionResult::op_shl_const_i8_ptr(AssertionResult::op_shl::<24>(t_2.live(), c"The difference between ".as_ptr() as *const [i8; 24]), &raw const expr1), c" and ".as_ptr() as *const [i8; 6]), &raw const expr2), c" is ".as_ptr() as *const [i8; 5]), &raw const diff), c", which exceeds ".as_ptr() as *const [i8; 17]), &raw const abs_error_expr), c", where\n".as_ptr() as *const [i8; 9]), &raw const expr1), c" evaluates to ".as_ptr() as *const [i8; 15]), &raw const val1), c",\n".as_ptr() as *const [i8; 3]), &raw const expr2), c" evaluates to ".as_ptr() as *const [i8; 15]), &raw const val2), c", and\n".as_ptr() as *const [i8; 7]), &raw const abs_error_expr), c" evaluates to ".as_ptr() as *const [i8; 15]), &raw const abs_error), c".".as_ptr() as *const [i8; 2]));
    }
}

/// Helper template for implementing FloatLE() and DoubleLE().
pub unsafe fn FloatingPointLE_f64(ret: *mut AssertionResult, expr1: *const i8, expr2: *const i8, val1: f64, val2: f64) {
    // Returns success if val1 is less than val2,
    if val1 < val2 {
        AssertionSuccess(ret);
        return;
    }
    // or if val1 is almost equal to val2.
    let lhs = FloatingPoint::<f64, usize>::new(val1);
    let rhs = FloatingPoint::<f64, usize>::new(val2);
    if lhs.AlmostEquals_Double_ref(&raw const rhs) {
        AssertionSuccess(ret);
        return;
    }
    // Note that the above two checks will both fail if either val1 or
    // val2 is NaN, as the IEEE floating-point standard requires that
    // any predicate involving a NaN must return false.

    rt::local!(val1_ss, stringstream);
    stringstream::ctor(val1_ss);
    let _val1_ss = rt::guard(val1_ss);
    ostream::op_shl_f64(
        op_shl___iom_t5_ref((val1_ss as *mut u8).add(16) as *mut ostream, __Cr_setprecision_i32_62ece(15 + 2)),
        val1,
    );
    rt::local!(val2_ss, stringstream);
    stringstream::ctor(val2_ss);
    let _val2_ss = rt::guard(val2_ss);
    ostream::op_shl_f64(
        op_shl___iom_t5_ref((val2_ss as *mut u8).add(16) as *mut ostream, __Cr_setprecision_i32_62ece(15 + 2)),
        val2,
    );
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<11>(
                            AssertionResult::op_shl::<3>(
                                AssertionResult::op_shl_const_i8_ptr(
                                    AssertionResult::op_shl::<7>(
                                        AssertionResult::op_shl_const_i8_ptr(
                                            AssertionResult::op_shl::<12>(
                                                t_1.live(),
                                                c"Expected: (".as_ptr() as *const [i8; 12],
                                            ),
                                            &raw const expr1,
                                        ),
                                        c") <= (".as_ptr() as *const [i8; 7],
                                    ),
                                    &raw const expr2,
                                ),
                                c")\n".as_ptr() as *const [i8; 3],
                            ),
                            c"  Actual: ".as_ptr() as *const [i8; 11],
                        ),
                        {
                            StringStreamToString(t_2.p(), val1_ss);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    StringStreamToString(t_3.p(), val2_ss);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn FloatingPointLE_f32(ret: *mut AssertionResult, expr1: *const i8, expr2: *const i8, val1: f32, val2: f32) {
    // Returns success if val1 is less than val2,
    if val1 < val2 {
        AssertionSuccess(ret);
        return;
    }
    // or if val1 is almost equal to val2.
    let lhs = <FloatingPoint<f32>>::new(val1);
    let rhs = <FloatingPoint<f32>>::new(val2);
    if lhs.AlmostEquals(&raw const rhs) {
        AssertionSuccess(ret);
        return;
    }
    // Note that the above two checks will both fail if either val1 or
    // val2 is NaN, as the IEEE floating-point standard requires that
    // any predicate involving a NaN must return false.

    rt::local!(val1_ss, stringstream);
    stringstream::ctor(val1_ss);
    let _val1_ss = rt::guard(val1_ss);
    ostream::op_shl_f32(
        op_shl___iom_t5_ref((val1_ss as *mut u8).add(16) as *mut ostream, __Cr_setprecision_i32_62ece(6 + 2)),
        val1,
    );
    rt::local!(val2_ss, stringstream);
    stringstream::ctor(val2_ss);
    let _val2_ss = rt::guard(val2_ss);
    ostream::op_shl_f32(
        op_shl___iom_t5_ref((val2_ss as *mut u8).add(16) as *mut ostream, __Cr_setprecision_i32_62ece(6 + 2)),
        val2,
    );
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<11>(
                            AssertionResult::op_shl::<3>(
                                AssertionResult::op_shl_const_i8_ptr(
                                    AssertionResult::op_shl::<7>(
                                        AssertionResult::op_shl_const_i8_ptr(
                                            AssertionResult::op_shl::<12>(
                                                t_1.live(),
                                                c"Expected: (".as_ptr() as *const [i8; 12],
                                            ),
                                            &raw const expr1,
                                        ),
                                        c") <= (".as_ptr() as *const [i8; 7],
                                    ),
                                    &raw const expr2,
                                ),
                                c")\n".as_ptr() as *const [i8; 3],
                            ),
                            c"  Actual: ".as_ptr() as *const [i8; 11],
                        ),
                        {
                            StringStreamToString(t_2.p(), val1_ss);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    StringStreamToString(t_3.p(), val2_ss);
                    t_3.live()
                },
            ),
        );
    }
}

/// Asserts that val1 is less than, or almost equal to, val2.  Fails
/// otherwise.  In particular, it fails if either val1 or val2 is NaN.
pub unsafe fn FloatLE(ret: *mut AssertionResult, expr1: *const i8, expr2: *const i8, val1: f32, val2: f32) {
    FloatingPointLE_f32(ret, expr1, expr2, val1, val2);
}

/// Asserts that val1 is less than, or almost equal to, val2.  Fails
/// otherwise.  In particular, it fails if either val1 or val2 is NaN.
pub unsafe fn DoubleLE(ret: *mut AssertionResult, expr1: *const i8, expr2: *const i8, val1: f64, val2: f64) {
    FloatingPointLE_f64(ret, expr1, expr2, val1, val2);
}

/// The helper function for {ASSERT|EXPECT}_STREQ.
pub unsafe fn CmpHelperSTREQ(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if String_::CStringEquals(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        PrintToString_const_i8_ptr(t_1.p(), &raw const lhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                PrintToString_const_i8_ptr(t_2.p(), &raw const rhs);
                t_2.live()
            },
            false,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_STRCASEEQ.
pub unsafe fn CmpHelperSTRCASEEQ(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if String_::CaseInsensitiveCStringEquals(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        PrintToString_const_i8_ptr(t_1.p(), &raw const lhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                PrintToString_const_i8_ptr(t_2.p(), &raw const rhs);
                t_2.live()
            },
            true,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_STRNE.
pub unsafe fn CmpHelperSTRNE(
    ret: *mut AssertionResult,
    s1_expression: *const i8,
    s2_expression: *const i8,
    s1: *const i8,
    s2: *const i8,
) {
    if !String_::CStringEquals(s1, s2) {
        AssertionSuccess(ret);
    } else {
        {
            rt::temp!(t_1, AssertionResult);
            AssertionFailure(t_1.p());
            AssertionResult::ctor(
                ret,
                AssertionResult::op_shl::<2>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<7>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<13>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<7>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const s1_expression,
                                            ),
                                            c") != (".as_ptr() as *const [i8; 7],
                                        ),
                                        &raw const s2_expression,
                                    ),
                                    c"), actual: \"".as_ptr() as *const [i8; 13],
                                ),
                                &raw const s1,
                            ),
                            c"\" vs \"".as_ptr() as *const [i8; 7],
                        ),
                        &raw const s2,
                    ),
                    c"\"".as_ptr() as *const [i8; 2],
                ),
            );
        }
    }
}

/// The helper function for {ASSERT|EXPECT}_STRCASENE.
pub unsafe fn CmpHelperSTRCASENE(
    ret: *mut AssertionResult,
    s1_expression: *const i8,
    s2_expression: *const i8,
    s1: *const i8,
    s2: *const i8,
) {
    if !String_::CaseInsensitiveCStringEquals(s1, s2) {
        AssertionSuccess(ret);
    } else {
        {
            rt::temp!(t_1, AssertionResult);
            AssertionFailure(t_1.p());
            AssertionResult::ctor(
                ret,
                AssertionResult::op_shl::<2>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<7>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<29>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<7>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const s1_expression,
                                            ),
                                            c") != (".as_ptr() as *const [i8; 7],
                                        ),
                                        &raw const s2_expression,
                                    ),
                                    c") (ignoring case), actual: \"".as_ptr() as *const [i8; 29],
                                ),
                                &raw const s1,
                            ),
                            c"\" vs \"".as_ptr() as *const [i8; 7],
                        ),
                        &raw const s2,
                    ),
                    c"\"".as_ptr() as *const [i8; 2],
                ),
            );
        }
    }
}

// Helper functions for implementing IsSubString() and IsNotSubstring().

// This group of overloaded functions return true if and only if needle
// is a substring of haystack.  NULL is considered a substring of
// itself only.

pub unsafe fn IsSubstringPred(needle: *const i8, haystack: *const i8) -> bool {
    if needle.is_null() || haystack.is_null() {
        return needle == haystack;
    }
    !strstr_i8_ptr_i8_ptr_28cc0(haystack, needle).is_null()
}

pub unsafe fn IsSubstringPred_i32_ptr(needle: *const i32, haystack: *const i32) -> bool {
    if needle.is_null() || haystack.is_null() {
        return needle == haystack;
    }
    !wcsstr(haystack, needle).is_null()
}

/// StringType here can be either ::std::string or ::std::wstring.
pub unsafe fn IsSubstringPred_string(needle: *const basic_string<i8>, haystack: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::find_string_ref(haystack, needle, 0) != usize::MAX
}

pub unsafe fn IsSubstringPred_wstring(needle: *const wstring, haystack: *const wstring) -> bool {
    wstring::find_wstring_ref(haystack, needle, 0) != usize::MAX
}

/// This function implements either IsSubstring() or IsNotSubstring(),
/// depending on the value of the expected_to_be_substring parameter.
/// StringType here can be const char*, const wchar_t*, ::std::string,
/// or ::std::wstring.
pub unsafe fn IsSubstringImpl_const_i8_ptr(
    ret: *mut AssertionResult,
    expected_to_be_substring: bool,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const *const i8,
    haystack: *const *const i8,
) {
    if IsSubstringPred(*needle, *haystack) == expected_to_be_substring {
        AssertionSuccess(ret);
        return;
    }
    let is_wide_string = size_of::<i8>() > 1;
    let begin_string_quote: *const i8 = if is_wide_string { c"L\"".as_ptr() } else { c"\"".as_ptr() };
    {
        rt::temp!(t_1, AssertionResult);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl::<2>(
                AssertionResult::op_shl_const_i8_ptr(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<11>(
                            AssertionResult::op_shl::<2>(
                                AssertionResult::op_shl_const_i8_ptr(
                                    AssertionResult::op_shl::<16>(
                                        AssertionResult::op_shl_const_i8_ptr(
                                            AssertionResult::op_shl::<11>(
                                                AssertionResult::op_shl::<3>(
                                                    AssertionResult::op_shl_const_i8_ptr(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<11>(
                                                                AssertionResult::op_shl::<2>(
                                                                    AssertionResult::op_shl_const_i8_ptr(
                                                                        AssertionResult::op_shl::<11>(
                                                                            t_1.live(),
                                                                            c"Value of: ".as_ptr() as *const [i8; 11],
                                                                        ),
                                                                        &raw const needle_expr,
                                                                    ),
                                                                    c"\n".as_ptr() as *const [i8; 2],
                                                                ),
                                                                c"  Actual: ".as_ptr() as *const [i8; 11],
                                                            ),
                                                            &raw const begin_string_quote,
                                                        ),
                                                        needle,
                                                    ),
                                                    c"\"\n".as_ptr() as *const [i8; 3],
                                                ),
                                                c"Expected: ".as_ptr() as *const [i8; 11],
                                            ),
                                            &if expected_to_be_substring {
                                                rt::EMPTY.as_ptr()
                                            } else {
                                                c"not ".as_ptr()
                                            },
                                        ),
                                        c"a substring of ".as_ptr() as *const [i8; 16],
                                    ),
                                    &raw const haystack_expr,
                                ),
                                c"\n".as_ptr() as *const [i8; 2],
                            ),
                            c"Which is: ".as_ptr() as *const [i8; 11],
                        ),
                        &raw const begin_string_quote,
                    ),
                    haystack,
                ),
                c"\"".as_ptr() as *const [i8; 2],
            ),
        );
    }
}

pub unsafe fn IsSubstringImpl_const_i32_ptr(
    ret: *mut AssertionResult,
    expected_to_be_substring: bool,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const *const i32,
    haystack: *const *const i32,
) {
    if IsSubstringPred_i32_ptr(*needle, *haystack) == expected_to_be_substring {
        AssertionSuccess(ret);
        return;
    }
    let is_wide_string = size_of::<i32>() > 1;
    let begin_string_quote: *const i8 = if is_wide_string { c"L\"".as_ptr() } else { c"\"".as_ptr() };
    {
        rt::temp!(t_1, AssertionResult);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl::<2>(
                AssertionResult::op_shl_const_i32_ptr(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<11>(
                            AssertionResult::op_shl::<2>(
                                AssertionResult::op_shl_const_i8_ptr(
                                    AssertionResult::op_shl::<16>(
                                        AssertionResult::op_shl_const_i8_ptr(
                                            AssertionResult::op_shl::<11>(
                                                AssertionResult::op_shl::<3>(
                                                    AssertionResult::op_shl_const_i32_ptr(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<11>(
                                                                AssertionResult::op_shl::<2>(
                                                                    AssertionResult::op_shl_const_i8_ptr(
                                                                        AssertionResult::op_shl::<11>(
                                                                            t_1.live(),
                                                                            c"Value of: ".as_ptr() as *const [i8; 11],
                                                                        ),
                                                                        &raw const needle_expr,
                                                                    ),
                                                                    c"\n".as_ptr() as *const [i8; 2],
                                                                ),
                                                                c"  Actual: ".as_ptr() as *const [i8; 11],
                                                            ),
                                                            &raw const begin_string_quote,
                                                        ),
                                                        needle,
                                                    ),
                                                    c"\"\n".as_ptr() as *const [i8; 3],
                                                ),
                                                c"Expected: ".as_ptr() as *const [i8; 11],
                                            ),
                                            &if expected_to_be_substring {
                                                rt::EMPTY.as_ptr()
                                            } else {
                                                c"not ".as_ptr()
                                            },
                                        ),
                                        c"a substring of ".as_ptr() as *const [i8; 16],
                                    ),
                                    &raw const haystack_expr,
                                ),
                                c"\n".as_ptr() as *const [i8; 2],
                            ),
                            c"Which is: ".as_ptr() as *const [i8; 11],
                        ),
                        &raw const begin_string_quote,
                    ),
                    haystack,
                ),
                c"\"".as_ptr() as *const [i8; 2],
            ),
        );
    }
}

pub unsafe fn IsSubstringImpl_string(
    ret: *mut AssertionResult,
    expected_to_be_substring: bool,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const basic_string<i8>,
    haystack: *const basic_string<i8>,
) {
    if IsSubstringPred_string(needle, haystack) == expected_to_be_substring {
        AssertionSuccess(ret);
        return;
    }
    let is_wide_string = size_of::<i8>() > 1;
    let begin_string_quote: *const i8 = if is_wide_string { c"L\"".as_ptr() } else { c"\"".as_ptr() };
    {
        rt::temp!(t_1, AssertionResult);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl::<2>(
                AssertionResult::op_shl_string(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<11>(
                            AssertionResult::op_shl::<2>(
                                AssertionResult::op_shl_const_i8_ptr(
                                    AssertionResult::op_shl::<16>(
                                        AssertionResult::op_shl_const_i8_ptr(
                                            AssertionResult::op_shl::<11>(
                                                AssertionResult::op_shl::<3>(
                                                    AssertionResult::op_shl_string(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<11>(
                                                                AssertionResult::op_shl::<2>(
                                                                    AssertionResult::op_shl_const_i8_ptr(
                                                                        AssertionResult::op_shl::<11>(
                                                                            t_1.live(),
                                                                            c"Value of: ".as_ptr() as *const [i8; 11],
                                                                        ),
                                                                        &raw const needle_expr,
                                                                    ),
                                                                    c"\n".as_ptr() as *const [i8; 2],
                                                                ),
                                                                c"  Actual: ".as_ptr() as *const [i8; 11],
                                                            ),
                                                            &raw const begin_string_quote,
                                                        ),
                                                        needle,
                                                    ),
                                                    c"\"\n".as_ptr() as *const [i8; 3],
                                                ),
                                                c"Expected: ".as_ptr() as *const [i8; 11],
                                            ),
                                            &if expected_to_be_substring {
                                                rt::EMPTY.as_ptr()
                                            } else {
                                                c"not ".as_ptr()
                                            },
                                        ),
                                        c"a substring of ".as_ptr() as *const [i8; 16],
                                    ),
                                    &raw const haystack_expr,
                                ),
                                c"\n".as_ptr() as *const [i8; 2],
                            ),
                            c"Which is: ".as_ptr() as *const [i8; 11],
                        ),
                        &raw const begin_string_quote,
                    ),
                    haystack,
                ),
                c"\"".as_ptr() as *const [i8; 2],
            ),
        );
    }
}

pub unsafe fn IsSubstringImpl_wstring(
    ret: *mut AssertionResult,
    expected_to_be_substring: bool,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const wstring,
    haystack: *const wstring,
) {
    if IsSubstringPred_wstring(needle, haystack) == expected_to_be_substring {
        AssertionSuccess(ret);
        return;
    }
    let is_wide_string = size_of::<i32>() > 1;
    let begin_string_quote: *const i8 = if is_wide_string { c"L\"".as_ptr() } else { c"\"".as_ptr() };
    {
        rt::temp!(t_1, AssertionResult);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl::<2>(
                AssertionResult::op_shl_wstring(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<11>(
                            AssertionResult::op_shl::<2>(
                                AssertionResult::op_shl_const_i8_ptr(
                                    AssertionResult::op_shl::<16>(
                                        AssertionResult::op_shl_const_i8_ptr(
                                            AssertionResult::op_shl::<11>(
                                                AssertionResult::op_shl::<3>(
                                                    AssertionResult::op_shl_wstring(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<11>(
                                                                AssertionResult::op_shl::<2>(
                                                                    AssertionResult::op_shl_const_i8_ptr(
                                                                        AssertionResult::op_shl::<11>(
                                                                            t_1.live(),
                                                                            c"Value of: ".as_ptr() as *const [i8; 11],
                                                                        ),
                                                                        &raw const needle_expr,
                                                                    ),
                                                                    c"\n".as_ptr() as *const [i8; 2],
                                                                ),
                                                                c"  Actual: ".as_ptr() as *const [i8; 11],
                                                            ),
                                                            &raw const begin_string_quote,
                                                        ),
                                                        needle,
                                                    ),
                                                    c"\"\n".as_ptr() as *const [i8; 3],
                                                ),
                                                c"Expected: ".as_ptr() as *const [i8; 11],
                                            ),
                                            &if expected_to_be_substring {
                                                rt::EMPTY.as_ptr()
                                            } else {
                                                c"not ".as_ptr()
                                            },
                                        ),
                                        c"a substring of ".as_ptr() as *const [i8; 16],
                                    ),
                                    &raw const haystack_expr,
                                ),
                                c"\n".as_ptr() as *const [i8; 2],
                            ),
                            c"Which is: ".as_ptr() as *const [i8; 11],
                        ),
                        &raw const begin_string_quote,
                    ),
                    haystack,
                ),
                c"\"".as_ptr() as *const [i8; 2],
            ),
        );
    }
}

// IsSubstring() and IsNotSubstring() check whether needle is a
// substring of haystack (NULL is considered a substring of itself
// only), and return an appropriate error message when they fail.

pub unsafe fn IsSubstring(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i8,
    haystack: *const i8,
) {
    IsSubstringImpl_const_i8_ptr(ret, true, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn IsNotSubstring(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i8,
    haystack: *const i8,
) {
    IsSubstringImpl_const_i8_ptr(ret, false, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn IsSubstring_string_ref(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const basic_string<i8>,
    haystack: *const basic_string<i8>,
) {
    IsSubstringImpl_string(ret, true, needle_expr, haystack_expr, needle, haystack);
}

pub unsafe fn IsNotSubstring_string_ref(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const basic_string<i8>,
    haystack: *const basic_string<i8>,
) {
    IsSubstringImpl_string(ret, false, needle_expr, haystack_expr, needle, haystack);
}

pub unsafe fn IsSubstring_i32_ptr(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i32,
    haystack: *const i32,
) {
    IsSubstringImpl_const_i32_ptr(ret, true, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn IsNotSubstring_i32_ptr(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const i32,
    haystack: *const i32,
) {
    IsSubstringImpl_const_i32_ptr(ret, false, needle_expr, haystack_expr, &raw const needle, &raw const haystack);
}

pub unsafe fn IsSubstring_wstring_ref(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const wstring,
    haystack: *const wstring,
) {
    IsSubstringImpl_wstring(ret, true, needle_expr, haystack_expr, needle, haystack);
}

pub unsafe fn IsNotSubstring_wstring_ref(
    ret: *mut AssertionResult,
    needle_expr: *const i8,
    haystack_expr: *const i8,
    needle: *const wstring,
    haystack: *const wstring,
) {
    IsSubstringImpl_wstring(ret, false, needle_expr, haystack_expr, needle, haystack);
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
pub const kMaxCodePoint1: u32 = (1 << 7) - 1;

/// The maximum code-point a two-byte UTF-8 sequence can represent.
pub const kMaxCodePoint2: u32 = (1 << (5i32 + 6)) - 1;

/// The maximum code-point a three-byte UTF-8 sequence can represent.
pub const kMaxCodePoint3: u32 = (1 << (4i32 + 2 * 6)) - 1;

/// The maximum code-point a four-byte UTF-8 sequence can represent.
pub const kMaxCodePoint4: u32 = (1 << (3i32 + 3 * 6)) - 1;

/// Chops off the n lowest bits from a bit pattern.  Returns the n
/// lowest bits.  As a side effect, the original bit pattern will be
/// shifted to the right by n bits.
#[inline]
pub unsafe fn ChopLowBits(bits: *mut u32, n: i32) -> u32 {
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
pub unsafe fn CodePointToUtf8(ret: *mut basic_string<i8>, mut code_point: u32) {
    if code_point > kMaxCodePoint4 {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"(Invalid Unicode 0x".as_ptr(), {
                String_::FormatHexUInt32(t_2.p(), code_point);
                t_2.live()
            });
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c")".as_ptr());
        }
        return;
    }
    rt::local!(str_, [i8; 5]); // Big enough for the largest valid code point.
    if code_point <= kMaxCodePoint1 {
        (*str_)[1] = 0;
        (*str_)[0] = code_point as i8; // 0xxxxxxx
    } else if code_point <= kMaxCodePoint2 {
        (*str_)[2] = 0;
        (*str_)[1] = (0x80 | ChopLowBits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[0] = (0xC0 | code_point) as i8; // 110xxxxx
    } else if code_point <= kMaxCodePoint3 {
        (*str_)[3] = 0;
        (*str_)[2] = (0x80 | ChopLowBits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[1] = (0x80 | ChopLowBits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[0] = (0xE0 | code_point) as i8; // 1110xxxx
    } else {
        // code_point <= kMaxCodePoint4
        (*str_)[4] = 0;
        (*str_)[3] = (0x80 | ChopLowBits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[2] = (0x80 | ChopLowBits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[1] = (0x80 | ChopLowBits(&raw mut code_point, 6)) as i8; // 10xxxxxx
        (*str_)[0] = (0xF0 | code_point) as i8; // 11110xxx
    }
    <basic_string<i8>>::ctor_0(ret, str_ as *const i8, rt::zeroed!(allocator<i8>));
}

// The following two functions only make sense if the system
// uses UTF-16 for wide string encoding. All supported systems
// with 16 bit wchar_t (Windows, Cygwin) do use UTF-16.

/// Determines if the arguments constitute UTF-16 surrogate pair
/// and thus should be combined into a single Unicode code point
/// using CreateCodePointFromUtf16SurrogatePair.
#[inline]
pub unsafe fn IsUtf16SurrogatePair(first: i32, second: i32) -> bool {
    size_of::<i32>() == 2 && (first & 0xFC00) == 0xD800 && (second & 0xFC00) == 0xDC00
}

/// Creates a Unicode code point from UTF16 surrogate pair.
#[inline]
pub unsafe fn CreateCodePointFromUtf16SurrogatePair(first: i32, second: i32) -> u32 {
    let first_u = first as u32;
    let second_u = second as u32;
    let mask = ((1i32 << 10) - 1) as u32;
    // This function should not be called when the condition is
    // false, but we provide a sensible default in case it is.
    if size_of::<i32>() == 2 { (((first_u & mask) << 10) | (second_u & mask)).wrapping_add(0x10000) } else { first_u }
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
pub unsafe fn WideStringToUtf8(ret: *mut basic_string<i8>, str_: *const i32, mut num_chars: i32) {
    if num_chars == -1 {
        num_chars = wcslen_i32_ptr(str_) as i32;
    }
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    let mut i: i32 = 0;
    while i < num_chars {
        let unicode_code_point: u32;
        if *str_.offset(i as isize) == 0 {
            break;
        } else if i.wrapping_add(1) < num_chars
            && IsUtf16SurrogatePair(*str_.offset(i as isize), *str_.offset(i.wrapping_add(1) as isize))
        {
            unicode_code_point = CreateCodePointFromUtf16SurrogatePair(
                *str_.offset(i as isize),
                *str_.offset(i.wrapping_add(1) as isize),
            );
            i = i.wrapping_add(1);
        } else {
            unicode_code_point = *str_.offset(i as isize) as u32;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8((stream as *mut u8).add(16) as *mut ostream, {
                CodePointToUtf8(t_1.p(), unicode_code_point);
                t_1.live()
            });
        }
        i = i.wrapping_add(1);
    }
    StringStreamToString(ret, stream);
}

impl String_ {
    /// Converts a wide C string to a String using the UTF-8 encoding.
    /// NULL will be converted to "(null)".  If an error occurred during
    /// the conversion, "(failed to convert from wide string)" is
    /// returned.
    /// Converts a wide C string to an std::string using the UTF-8 encoding.
    /// NULL will be converted to "(null)".
    pub unsafe fn ShowWideCString(ret: *mut basic_string<i8>, wide_c_str: *const i32) {
        if wide_c_str.is_null() {
            <basic_string<i8>>::ctor_0(ret, c"(null)".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        WideStringToUtf8(ret, wide_c_str, -1);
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
    pub unsafe fn WideCStringEquals(lhs: *const i32, rhs: *const i32) -> bool {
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
pub unsafe fn CmpHelperSTREQ_i32_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i32,
) {
    if String_::WideCStringEquals(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        PrintToString_const_i32_ptr(t_1.p(), &raw const lhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                PrintToString_const_i32_ptr(t_2.p(), &raw const rhs);
                t_2.live()
            },
            false,
        );
    }
}

/// Helper function for *_STRNE on wide strings.
pub unsafe fn CmpHelperSTRNE_i32_ptr(
    ret: *mut AssertionResult,
    s1_expression: *const i8,
    s2_expression: *const i8,
    s1: *const i32,
    s2: *const i32,
) {
    if !String_::WideCStringEquals(s1, s2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<7>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<12>(
                                            t_1.live(),
                                            c"Expected: (".as_ptr() as *const [i8; 12],
                                        ),
                                        &raw const s1_expression,
                                    ),
                                    c") != (".as_ptr() as *const [i8; 7],
                                ),
                                &raw const s2_expression,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            PrintToString_const_i32_ptr(t_2.p(), &raw const s1);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    PrintToString_const_i32_ptr(t_3.p(), &raw const s2);
                    t_3.live()
                },
            ),
        );
    }
}

impl String_ {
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
    pub unsafe fn CaseInsensitiveCStringEquals(lhs: *const i8, rhs: *const i8) -> bool {
        if lhs.is_null() {
            return rhs.is_null();
        }
        if rhs.is_null() {
            return false;
        }
        StrCaseCmp(lhs, rhs) == 0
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
    pub unsafe fn CaseInsensitiveWideCStringEquals(lhs: *const i32, rhs: *const i32) -> bool {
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
    pub unsafe fn EndsWithCaseInsensitive(str_: *const basic_string<i8>, suffix: *const basic_string<i8>) -> bool {
        let str_len = <basic_string<i8>>::__Cr_length_const_f9999(str_);
        let suffix_len = <basic_string<i8>>::__Cr_length_const_f9999(suffix);
        str_len >= suffix_len
            && Self::CaseInsensitiveCStringEquals(
                <basic_string<i8>>::__Cr_c_str_const_e0295(str_)
                    .add(str_len)
                    .offset((suffix_len as isize).wrapping_neg()),
                <basic_string<i8>>::__Cr_c_str_const_e0295(suffix),
            )
    }

    /// Formats an int value as "%02d".
    /// "%02d" for width == 2
    pub unsafe fn FormatIntWidth2(ret: *mut basic_string<i8>, value: i32) { Self::FormatIntWidthN(ret, value, 2); }

    /// Formats an int value to given width with leading zeros.
    pub unsafe fn FormatIntWidthN(ret: *mut basic_string<i8>, value: i32, width: i32) {
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        ostream::op_shl_i32(
            op_shl_i8_char_traits_i8(
                crate::lib::iomanip::op_shl_char_traits_i8(
                    (ss as *mut u8).add(16) as *mut ostream,
                    setfill_i8(b'0' as i8),
                ),
                setw(width),
            ),
            value,
        );
        stringstream::str__const(ret, ss);
    }

    /// Formats an int value as "%X".
    pub unsafe fn FormatHexUInt32(ret: *mut basic_string<i8>, value: u32) {
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        ostream::op_shl_u32(
            ostream::__Cr_op_shl_fn_912af(
                ostream::__Cr_op_shl_fn_912af((ss as *mut u8).add(16) as *mut ostream, Some(hex)),
                Some(uppercase),
            ),
            value,
        );
        stringstream::str__const(ret, ss);
    }

    /// Formats an int value as "%X".
    pub unsafe fn FormatHexInt(ret: *mut basic_string<i8>, value: i32) { Self::FormatHexUInt32(ret, value as u32); }

    /// Formats a byte as "%02X".
    pub unsafe fn FormatByte(ret: *mut basic_string<i8>, value: u8) {
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        ostream::op_shl_u32(
            ostream::__Cr_op_shl_fn_912af(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_i8_char_traits_i8(
                        crate::lib::iomanip::op_shl_char_traits_i8(
                            (ss as *mut u8).add(16) as *mut ostream,
                            setfill_i8(b'0' as i8),
                        ),
                        setw(2),
                    ),
                    Some(hex),
                ),
                Some(uppercase),
            ),
            value as u32,
        );
        stringstream::str__const(ret, ss);
    }
}

/// Converts the buffer in a stringstream to an std::string, converting NUL
/// bytes to "\\0" along the way.
pub unsafe fn StringStreamToString(ret: *mut basic_string<i8>, ss: *mut stringstream) {
    let mut str_ = rt::room!(basic_string<i8>);
    stringstream::str__const(&raw mut str_, ss);
    let _str = rt::guard(&raw mut str_);
    let start = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const str_);
    let end = start.add(<basic_string<i8>>::__Cr_length_const_f9999(&raw const str_));
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, 2isize.wrapping_mul(rt::ptr_diff(end, start)) as usize);
    let mut ch = start;
    while ch != end {
        if *ch == 0 {
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\0".as_ptr()); // Replaces NUL with "\\0";
        } else {
            <basic_string<i8>>::op_add_assign(ret, *ch);
        }
        ch = ch.add(1);
    }
    core::mem::forget(_result);
}

/// Appends the user-supplied message to the Google-Test-generated message.
pub unsafe fn AppendUserMessage(
    ret: *mut basic_string<i8>,
    gtest_msg: *const basic_string<i8>,
    user_msg: *const Message,
) {
    // Appends the user message if it's non-empty.
    rt::local!(user_msg_string, basic_string<i8>);
    Message::GetString(user_msg_string, user_msg);
    let _user_msg_string = rt::guard(user_msg_string);
    if <basic_string<i8>>::__Cr_empty_const_672c8(user_msg_string) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, gtest_msg);
        return;
    }
    if <basic_string<i8>>::__Cr_empty_const_672c8(gtest_msg) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, user_msg_string);
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), gtest_msg, c"\n".as_ptr());
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(ret, t_1.live(), user_msg_string);
    }
}

impl TestResult {
    // class TestResult

    /// Creates an empty TestResult.
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).test_properties_mutex_);
        (*this).test_part_results_ = vector_TestPartResult::new();
        (*this).test_properties_ = vector_TestProperty::new();
        (*this).death_test_count_ = 0;
        (*this).start_timestamp_ = 0;
        (*this).elapsed_time_ = 0;
    }

    /// D'tor.  Do not inherit from TestResult.
    pub unsafe fn dtor(this: *mut Self) {
        vector_TestProperty::__Cr_dtor_eaa43(&raw mut (*this).test_properties_);
        vector_TestPartResult::__Cr_dtor_3435e(&raw mut (*this).test_part_results_);
        Mutex::dtor(&raw mut (*this).test_properties_mutex_);
    }

    /// Returns the i-th test part result among all the results. i can range from 0
    /// to total_part_count() - 1. If i is not in that range, aborts the program.
    /// Returns the i-th test part result among all the results. i can
    /// range from 0 to total_part_count() - 1. If i is not in that range,
    /// aborts the program.
    pub unsafe fn GetTestPartResult(this: *const Self, i: i32) -> *const TestPartResult {
        if i < 0 || i >= Self::total_part_count(this) {
            Abort();
        }
        vector_TestPartResult::__Cr_at_usize_const_2bde3(&raw const (*this).test_part_results_, i as usize)
    }

    /// Returns the i-th test property. i can range from 0 to
    /// test_property_count() - 1. If i is not in that range, aborts the
    /// program.
    pub unsafe fn GetTestProperty(this: *const Self, i: i32) -> *const TestProperty {
        if i < 0 || i >= Self::test_property_count(this) {
            Abort();
        }
        vector_TestProperty::__Cr_at_usize_const_2bde3(&raw const (*this).test_properties_, i as usize)
    }

    /// Clears the test part results.
    pub unsafe fn ClearTestPartResults(this: *mut Self) {
        vector_TestPartResult::__Cr_clear_a1a4b(&raw mut (*this).test_part_results_);
    }

    /// Adds a test part result to the list.
    pub unsafe fn AddTestPartResult(this: *mut Self, test_part_result: *const TestPartResult) {
        vector_TestPartResult::push_back_TestPartResult_ref(&raw mut (*this).test_part_results_, test_part_result);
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
    pub unsafe fn RecordProperty(
        this: *mut Self,
        xml_element: *const basic_string<i8>,
        test_property: *const TestProperty,
    ) {
        if !Self::ValidateTestProperty(xml_element, test_property) {
            return;
        }
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).test_properties_mutex_.base);
        let _lock = rt::guard(lock);
        let property_with_matching_key: __wrap_iter<*mut TestProperty> = {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, TestPropertyKeyIs);
            find_if_ee65(
                vector_TestProperty::begin(&raw mut (*this).test_properties_),
                vector_TestProperty::end(&raw mut (*this).test_properties_),
                {
                    TestPropertyKeyIs::ctor(t_1.p(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            TestProperty::key(test_property),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    t_1.live()
                },
            )
        };
        if __Cr_op_eq_T_T_bc68b::<TestProperty>(
            property_with_matching_key,
            vector_TestProperty::end(&raw mut (*this).test_properties_),
        ) {
            vector_TestProperty::push_back_TestProperty_ref(&raw mut (*this).test_properties_, test_property);
            return;
        }
        TestProperty::SetValue(
            property_with_matching_key.op_arrow(),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(TestProperty::value(test_property)),
        );
    }
}

/// The list of reserved attributes used in the <testsuites> element of XML
/// output.
pub static kReservedTestSuitesAttributes: rt::Const<[*const i8; 8]> = rt::Const::new([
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
pub static kReservedTestSuiteAttributes: rt::Const<[*const i8; 8]> = rt::Const::new([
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
pub static kReservedTestCaseAttributes: rt::Const<[*const i8; 8]> = rt::Const::new([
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
/// still RecordProperty("result") or RecordProperty("timestamp")
pub static kReservedOutputTestCaseAttributes: rt::Const<[*const i8; 10]> = rt::Const::new([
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

pub unsafe fn ArrayAsVector<const kSize: usize>(ret: *mut vector_string, array: *const [*const i8; kSize]) {
    vector_string::ctor_const_i8_ptr_ptr_0(ret, array as *const *const i8, (array as *const *const i8).add(kSize));
}

pub unsafe fn GetReservedAttributesForElement(ret: *mut vector_string, xml_element: *const basic_string<i8>) {
    if op_eq_i8_char_traits_i8_allocator_i8(xml_element, c"testsuites".as_ptr()) {
        ArrayAsVector::<8>(ret, kReservedTestSuitesAttributes.p());
        return;
    } else if op_eq_i8_char_traits_i8_allocator_i8(xml_element, c"testsuite".as_ptr()) {
        ArrayAsVector::<8>(ret, kReservedTestSuiteAttributes.p());
        return;
    } else if op_eq_i8_char_traits_i8_allocator_i8(xml_element, c"testcase".as_ptr()) {
        ArrayAsVector::<8>(ret, kReservedTestCaseAttributes.p());
        return;
    } else if !IsTrue(false) {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                2428,
            );
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition false failed. ".as_ptr()),
                    c"Unrecognized xml_element provided: ".as_ptr(),
                ),
                xml_element,
            );
        }
    }
    // This code is unreachable but some compilers may not realizes that.
    *ret = vector_string::new();
}

/// TODO(jdesprez): Merge the two getReserved attributes once skip is improved
/// This function is only used when file systems are enabled.
pub unsafe fn GetReservedOutputAttributesForElement(ret: *mut vector_string, xml_element: *const basic_string<i8>) {
    if op_eq_i8_char_traits_i8_allocator_i8(xml_element, c"testsuites".as_ptr()) {
        ArrayAsVector::<8>(ret, kReservedTestSuitesAttributes.p());
        return;
    } else if op_eq_i8_char_traits_i8_allocator_i8(xml_element, c"testsuite".as_ptr()) {
        ArrayAsVector::<8>(ret, kReservedTestSuiteAttributes.p());
        return;
    } else if op_eq_i8_char_traits_i8_allocator_i8(xml_element, c"testcase".as_ptr()) {
        ArrayAsVector::<10>(ret, kReservedOutputTestCaseAttributes.p());
        return;
    } else if !IsTrue(false) {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                2446,
            );
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition false failed. ".as_ptr()),
                    c"Unrecognized xml_element provided: ".as_ptr(),
                ),
                xml_element,
            );
        }
    }
    // This code is unreachable but some compilers may not realizes that.
    *ret = vector_string::new();
}

pub unsafe fn FormatWordList(ret: *mut basic_string<i8>, words: *const vector_string) {
    rt::local!(word_list, Message);
    Message::ctor(word_list);
    let _word_list = rt::guard(word_list);
    let mut i: usize = 0;
    while i < vector_string::size(words) {
        if i > 0 && vector_string::size(words) > 2 {
            Message::op_shl_i8_array_ref::<3>(word_list, c", ".as_ptr() as *const [i8; 3]);
        }
        if i == vector_string::size(words).wrapping_sub(1) {
            Message::op_shl_i8_array_ref::<5>(word_list, c"and ".as_ptr() as *const [i8; 5]);
        }
        Message::op_shl_i8_array_ref::<2>(
            Message::op_shl_string(
                Message::op_shl_i8_array_ref::<2>(word_list, c"'".as_ptr() as *const [i8; 2]),
                vector_string::op_index_const(words, i),
            ),
            c"'".as_ptr() as *const [i8; 2],
        );
        i = i.wrapping_add(1);
    }
    Message::GetString(ret, word_list);
}

pub unsafe fn ValidateTestPropertyName(
    property_name: *const basic_string<i8>,
    reserved_names: *const vector_string,
) -> bool {
    if !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(
        find_583e(vector_string::begin_const(reserved_names), vector_string::end_const(reserved_names), property_name),
        vector_string::end_const(reserved_names),
    ) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, AssertHelper);
            Message::ctor(t_1.p());
            let a_3 = Message::op_shl_i8_array_ref::<2>(
                Message::op_shl_i8_array_ref::<12>(
                    Message::op_shl_i8_array_ref::<18>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<3>(
                                Message::op_shl_string(
                                    Message::op_shl_i8_array_ref::<40>(
                                        t_1.live(),
                                        c"Reserved key used in RecordProperty(): ".as_ptr() as *const [i8; 40],
                                    ),
                                    property_name,
                                ),
                                c" (".as_ptr() as *const [i8; 3],
                            ),
                            {
                                FormatWordList(t_2.p(), reserved_names);
                                t_2.live()
                            },
                        ),
                        c" are reserved by ".as_ptr() as *const [i8; 18],
                    ),
                    c"Google Test".as_ptr() as *const [i8; 12],
                ),
                c")".as_ptr() as *const [i8; 2],
            ) as *const Message;
            AssertHelper::ctor(
                t_4.p(),
                TestPartResult::kNonFatalFailure,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                2472,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_4.live(), a_3);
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
    pub unsafe fn ValidateTestProperty(
        xml_element: *const basic_string<i8>,
        test_property: *const TestProperty,
    ) -> bool {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, vector_string);
        <basic_string<i8>>::ctor_0(t_1.p(), TestProperty::key(test_property), rt::zeroed!(allocator<i8>));
        ValidateTestPropertyName(t_1.live(), {
            GetReservedAttributesForElement(t_2.p(), xml_element);
            t_2.live()
        })
    }

    /// Clears the object.
    pub unsafe fn Clear(this: *mut Self) {
        vector_TestPartResult::__Cr_clear_a1a4b(&raw mut (*this).test_part_results_);
        vector_TestProperty::__Cr_clear_daf32(&raw mut (*this).test_properties_);
        (*this).death_test_count_ = 0;
        (*this).elapsed_time_ = 0;
    }
}

/// Returns true off the test part was skipped.
pub unsafe fn TestPartSkipped(result: *const TestPartResult) -> bool { TestPartResult::skipped(result) }

impl TestResult {
    /// Returns true if and only if the test was skipped.
    pub unsafe fn Skipped(this: *const Self) -> bool {
        !Self::Failed(this)
            && CountIf_vector_TestPartResult_fn(&raw const (*this).test_part_results_, Some(TestPartSkipped)) > 0
    }

    /// Returns true if and only if the test failed.
    pub unsafe fn Failed(this: *const Self) -> bool {
        let mut i: i32 = 0;
        while i < Self::total_part_count(this) {
            if TestPartResult::failed(Self::GetTestPartResult(this, i)) {
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }
}

/// Returns true if and only if the test part fatally failed.
pub unsafe fn TestPartFatallyFailed(result: *const TestPartResult) -> bool { TestPartResult::fatally_failed(result) }

impl TestResult {
    /// Returns true if and only if the test fatally failed.
    pub unsafe fn HasFatalFailure(this: *const Self) -> bool {
        CountIf_vector_TestPartResult_fn(&raw const (*this).test_part_results_, Some(TestPartFatallyFailed)) > 0
    }
}

/// Returns true if and only if the test part non-fatally failed.
pub unsafe fn TestPartNonfatallyFailed(result: *const TestPartResult) -> bool {
    TestPartResult::nonfatally_failed(result)
}

impl TestResult {
    /// Returns true if and only if the test has a non-fatal failure.
    pub unsafe fn HasNonfatalFailure(this: *const Self) -> bool {
        CountIf_vector_TestPartResult_fn(&raw const (*this).test_part_results_, Some(TestPartNonfatallyFailed)) > 0
    }

    /// Gets the number of all test parts.  This is the sum of the number
    /// of successful test parts and the number of failed test parts.
    pub unsafe fn total_part_count(this: *const Self) -> i32 {
        vector_TestPartResult::size(&raw const (*this).test_part_results_) as i32
    }

    /// Returns the number of the test properties.
    pub unsafe fn test_property_count(this: *const Self) -> i32 {
        vector_TestProperty::size(&raw const (*this).test_properties_) as i32
    }
}

impl Test {
    // class Test

    // Creates a Test object.

    /// Creates a Test object.
    /// The c'tor saves the states of all flags.
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const Test_VTABLE.0.0.slots as *const rt::Table;
        let p_1 = rt::operator_new(size_of::<GTestFlagSaver>()) as *mut GTestFlagSaver;
        GTestFlagSaver::ctor(p_1);
        (*this).gtest_flag_saver_ = unique_ptr_GTestFlagSaver::new_165(p_1);
    }

    /// The d'tor is virtual as we intend to inherit from Test.
    /// The d'tor restores the states of all flags.  The actual work is
    /// done by the d'tor of the gtest_flag_saver_ field, and thus not
    /// visible here.
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Test_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_GTestFlagSaver::__Cr_dtor_e2590(&raw mut (*this).gtest_flag_saver_);
    }

    /// Sets up the test fixture.
    /// Sets up the test fixture.
    ///
    /// A sub-class may override this.
    pub unsafe fn SetUp(this: *mut Self) {}

    /// Tears down the test fixture.
    /// Tears down the test fixture.
    ///
    /// A sub-class may override this.
    pub unsafe fn TearDown(this: *mut Self) {}

    /// Logs a property for the current test, test suite, or for the entire
    /// invocation of the test program when used outside of the context of a
    /// test suite.  Only the last value for a given key is remembered.  These
    /// are public static so they can be called from utility functions that are
    /// not members of the test fixture.  Calls to RecordProperty made during
    /// lifespan of the test (from the moment its constructor starts to the
    /// moment its destructor finishes) will be output in XML as attributes of
    /// the <testcase> element.  Properties recorded from fixture's
    /// SetUpTestSuite or TearDownTestSuite are logged as attributes of the
    /// corresponding <testsuite> element.  Calls to RecordProperty made in the
    /// global context (before or after invocation of RUN_ALL_TESTS and from
    /// SetUp/TearDown method of Environment objects registered with Google
    /// Test) will be output as attributes of the <testsuites> element.
    /// Allows user supplied key value pairs to be recorded for later output.
    pub unsafe fn RecordProperty(
        key: basic_string_view<i8, char_traits_i8>,
        value: basic_string_view<i8, char_traits_i8>,
    ) {
        UnitTest::RecordProperty(UnitTest::GetInstance(), key, value);
    }
}

pub unsafe fn ReportFailureInUnknownLocation(result_type: TestPartResult_Type, message: *const basic_string<i8>) {
    // This function is a friend of UnitTest and as such has access to
    // AddTestPartResult.
    {
        rt::temp!(t_1, basic_string<i8>);
        UnitTest::AddTestPartResult(
            UnitTest::GetInstance(),
            result_type,
            /* No info about the source file where the exception occurred. */
            basic_string_view::<i8, char_traits_i8>::new(),
            /* We have no info on which line caused the exception. */ -1,
            message,
            {
                <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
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
    pub unsafe fn HasSameFixtureClass() -> bool {
        let impl_ = GetUnitTestImpl();
        let test_suite = UnitTestImpl::current_test_suite(impl_);
        // Info about the first test in the current test suite.
        let first_test_info =
            *vector_TestInfo_ptr::op_index_const(TestSuite::test_info_list_const(test_suite), 0) as *const TestInfo;
        let first_fixture_id = (*first_test_info).fixture_class_id_;
        let first_test_name = TestInfo::name(first_test_info);
        // Info about the current test.
        let this_test_info = UnitTestImpl::current_test_info(impl_) as *const TestInfo;
        let this_fixture_id = (*this_test_info).fixture_class_id_;
        let this_test_name = TestInfo::name(this_test_info);
        if this_fixture_id != first_fixture_id {
            // Is the first test defined using TEST?
            let first_is_TEST = first_fixture_id == GetTestTypeId();
            // Is this test defined using TEST?
            let this_is_TEST = this_fixture_id == GetTestTypeId();
            if first_is_TEST || this_is_TEST {
                // Both TEST and TEST_F appear in same test suite, which is incorrect.
                // Tell the user how to fix this.

                // Gets the name of the TEST and the name of the TEST_F.  Note
                // that first_is_TEST and this_is_TEST cannot both be true, as
                // the fixture IDs are different for the two tests.
                let TEST_name: *const i8 = if first_is_TEST { first_test_name } else { this_test_name };
                let TEST_F_name: *const i8 = if first_is_TEST { this_test_name } else { first_test_name };
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_3 = Message::op_shl_i8_array_ref::<6>(Message::op_shl_i8_array_ref::<62>(Message::op_shl_i8_array_ref::<39>(Message::op_shl_const_i8(Message::op_shl_i8_array_ref::<6>(Message::op_shl_i8_array_ref::<30>(Message::op_shl_const_i8(Message::op_shl_i8_array_ref::<6>(Message::op_shl_i8_array_ref::<3>(Message::op_shl_const_i8(Message::op_shl_i8_array_ref::<25>(Message::op_shl_i8_array_ref::<60>(Message::op_shl_i8_array_ref::<65>(t_1.live(), c"All tests in the same test suite must use the same test fixture\n".as_ptr() as *const [i8; 65]), c"class, so mixing TEST_F and TEST in the same test suite is\n".as_ptr() as *const [i8; 60]), c"illegal.  In test suite ".as_ptr() as *const [i8; 25]), TestInfo::test_suite_name(this_test_info)), c",\n".as_ptr() as *const [i8; 3]), c"test ".as_ptr() as *const [i8; 6]), TEST_F_name), c" is defined using TEST_F but\n".as_ptr() as *const [i8; 30]), c"test ".as_ptr() as *const [i8; 6]), TEST_name), c" is defined using TEST.  You probably\n".as_ptr() as *const [i8; 39]), c"want to change the TEST to TEST_F or move it to another test\n".as_ptr() as *const [i8; 62]), c"case.".as_ptr() as *const [i8; 6]) as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        2626,
                        c"Failed".as_ptr(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            } else {
                // Two fixture classes with the same name appear in two different
                // namespaces, which is not allowed. Tell the user how to fix this.
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_7 = Message::op_shl_i8_array_ref::<60>(Message::op_shl_i8_array_ref::<63>(Message::op_shl_i8_array_ref::<62>(Message::op_shl_i8_array_ref::<63>(Message::op_shl_i8_array_ref::<2>(Message::op_shl_const_i8(Message::op_shl_i8_array_ref::<11>(Message::op_shl_const_i8(Message::op_shl_i8_array_ref::<18>(Message::op_shl_i8_array_ref::<3>(Message::op_shl_const_i8(Message::op_shl_i8_array_ref::<32>(Message::op_shl_i8_array_ref::<65>(t_5.live(), c"All tests in the same test suite must use the same test fixture\n".as_ptr() as *const [i8; 65]), c"class.  However, in test suite ".as_ptr() as *const [i8; 32]), TestInfo::test_suite_name(this_test_info)), c",\n".as_ptr() as *const [i8; 3]), c"you defined test ".as_ptr() as *const [i8; 18]), first_test_name), c" and test ".as_ptr() as *const [i8; 11]), this_test_name), c"\n".as_ptr() as *const [i8; 2]), c"using two different test fixture classes.  This can happen if\n".as_ptr() as *const [i8; 63]), c"the two classes are from different namespaces or translation\n".as_ptr() as *const [i8; 62]), c"units and have the same name.  You should probably rename one\n".as_ptr() as *const [i8; 63]), c"of the classes to put the tests into different test suites.".as_ptr() as *const [i8; 60]) as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        2638,
                        c"Failed".as_ptr(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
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
pub unsafe fn internal_HandleSehExceptionsInMethodIfSupported_T_member_i8_ptr_2691_6f68d<T: Copy>(
    object: *mut T,
    method: rt::MemberFn,
    location: *const i8,
) {
    method.get::<unsafe fn(*mut T), _>(object)(method.adjust(object));
}

pub unsafe fn internal_HandleSehExceptionsInMethodIfSupported_T_member_i8_ptr_2691_b63bd<T: Copy, Result_: Copy>(
    object: *mut T,
    method: rt::MemberFn,
    location: *const i8,
) -> Result_ {
    method.get::<unsafe fn(*mut T) -> Result_, _>(object)(method.adjust(object))
}

/// Runs the given method and catches and reports C++ and/or SEH-style
/// exceptions, if they are supported; returns the default-value for type
/// Result in case of an SEH exception.
pub unsafe fn internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_2ec91<T: Copy>(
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
    if UnitTestImpl::catch_exceptions(GetUnitTestImpl()) {
        internal_HandleSehExceptionsInMethodIfSupported_T_member_i8_ptr_2691_6f68d::<T>(object, method, location);
    } else {
        method.get::<unsafe fn(*mut T), _>(object)(method.adjust(object));
    }
}

pub unsafe fn internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_606cf<T: Copy, Result_: Copy>(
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
    if UnitTestImpl::catch_exceptions(GetUnitTestImpl()) {
        internal_HandleSehExceptionsInMethodIfSupported_T_member_i8_ptr_2691_b63bd::<T, Result_>(
            object, method, location,
        )
    } else {
        method.get::<unsafe fn(*mut T) -> Result_, _>(object)(method.adjust(object))
    }
}

impl Test {
    /// Sets up, executes, and tears down the test.
    /// Runs the test and updates the test result.
    pub unsafe fn Run(this: *mut Self) {
        if !Self::HasSameFixtureClass() {
            return;
        }
        let impl_ = GetUnitTestImpl();
        let this_1 = UnitTestImpl::os_stack_trace_getter(impl_);
        OsStackTraceGetter::UponLeavingGTest(this_1 as *mut OsStackTraceGetter);
        internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_2ec91::<Self>(
            this,
            rt::MemberFn::new(Self::SetUp_by_pointer as unsafe fn(*mut Self)),
            c"SetUp()".as_ptr(),
        );
        // We will run the test only if SetUp() was successful and didn't call
        // GTEST_SKIP().
        if !Self::HasFatalFailure() && !Self::IsSkipped() {
            let this_2 = UnitTestImpl::os_stack_trace_getter(impl_);
            OsStackTraceGetter::UponLeavingGTest(this_2 as *mut OsStackTraceGetter);
            internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_2ec91::<Self>(
                this,
                rt::MemberFn::new(Self::TestBody_by_pointer as unsafe fn(*mut Self)),
                c"the test body".as_ptr(),
            );
        }
        // However, we want to clean up as much as possible.  Hence we will
        // always call TearDown(), even if SetUp() or the test body has
        // failed.
        let this_3 = UnitTestImpl::os_stack_trace_getter(impl_);
        OsStackTraceGetter::UponLeavingGTest(this_3 as *mut OsStackTraceGetter);
        internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_2ec91::<Self>(
            this,
            rt::MemberFn::new(Self::TearDown_by_pointer as unsafe fn(*mut Self)),
            c"TearDown()".as_ptr(),
        );
    }

    /// Returns true if and only if the current test has a fatal failure.
    pub unsafe fn HasFatalFailure() -> bool {
        TestResult::HasFatalFailure(UnitTestImpl::current_test_result(GetUnitTestImpl()))
    }

    /// Returns true if and only if the current test has a non-fatal failure.
    pub unsafe fn HasNonfatalFailure() -> bool {
        TestResult::HasNonfatalFailure(UnitTestImpl::current_test_result(GetUnitTestImpl()))
    }

    /// Returns true if and only if the current test was skipped.
    pub unsafe fn IsSkipped() -> bool { TestResult::Skipped(UnitTestImpl::current_test_result(GetUnitTestImpl())) }
}

impl TestInfo {
    // class TestInfo

    /// Constructs a TestInfo object. The newly constructed instance assumes
    /// ownership of the factory object.
    /// Constructs a TestInfo object. It assumes ownership of the test factory
    /// object.
    pub unsafe fn ctor(
        this: *mut Self,
        a_test_suite_name: *mut basic_string<i8>,
        a_name: *mut basic_string<i8>,
        a_type_param: *const i8,
        a_value_param: *const i8,
        a_code_location: *mut CodeLocation,
        fixture_class_id: *const rt::c_void,
        factory: *mut TestFactoryBase,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).test_suite_name_, a_test_suite_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, a_name);
        (*this).type_param_ = __Cr_unique_ptr_b9cf3::<basic_string<i8>>::new_165(if !a_type_param.is_null() {
            let p_1 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(p_1, a_type_param, rt::zeroed!(allocator<i8>));
            p_1
        } else {
            std::ptr::null_mut::<basic_string<i8>>()
        });
        (*this).value_param_ = __Cr_unique_ptr_b9cf3::<basic_string<i8>>::new_165(if !a_value_param.is_null() {
            let p_2 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(p_2, a_value_param, rt::zeroed!(allocator<i8>));
            p_2
        } else {
            std::ptr::null_mut::<basic_string<i8>>()
        });
        CodeLocation::internal_ctor_CodeLocation_ref_1344c(&raw mut (*this).location_, a_code_location);
        (*this).fixture_class_id_ = fixture_class_id;
        (*this).should_run_ = false;
        (*this).is_disabled_ = false;
        (*this).matches_filter_ = false;
        (*this).is_in_another_shard_ = false;
        (*this).factory_ = factory;
        TestResult::ctor(&raw mut (*this).result_);
    }

    /// Destructs a TestInfo object.  This function is not virtual, so
    /// don't inherit from TestInfo.
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).factory_.is_null() {
            ((**((*this).factory_ as *const *const TestFactoryBase_vtable)).delete)((*this).factory_);
        }
        TestResult::dtor(&raw mut (*this).result_);
        CodeLocation::dtor(&raw mut (*this).location_);
        __Cr_unique_ptr_b9cf3::<basic_string<i8>>::__Cr_dtor_b8d58(&raw mut (*this).value_param_);
        __Cr_unique_ptr_b9cf3::<basic_string<i8>>::__Cr_dtor_b8d58(&raw mut (*this).type_param_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).test_suite_name_);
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
pub unsafe fn MakeAndRegisterTestInfo(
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
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, CodeLocation);
        let p_1 = rt::operator_new(size_of::<TestInfo>()) as *mut TestInfo;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), test_suite_name);
        TestInfo::ctor(
            p_1,
            t_2.live(),
            {
                <basic_string<i8>>::ctor_0(t_3.p(), name, rt::zeroed!(allocator<i8>));
                t_3.live()
            },
            type_param,
            value_param,
            {
                CodeLocation::internal_ctor_CodeLocation_ref_1344c(t_4.p(), code_location);
                t_4.live()
            },
            fixture_class_id,
            factory,
        );
        p_1
    };
    UnitTestImpl::AddTestInfo(GetUnitTestImpl(), set_up_tc, tear_down_tc, test_info);
    test_info
}

pub unsafe fn ReportInvalidTestSuiteType(test_suite_name: *const i8, code_location: *const CodeLocation) {
    rt::local!(errors, Message);
    Message::ctor(errors);
    let _errors = rt::guard(errors);
    Message::op_shl_i8_array_ref::<13>(
        Message::op_shl_i8_array_ref::<68>(
            Message::op_shl_i8_array_ref::<62>(
                Message::op_shl_i8_array_ref::<62>(
                    Message::op_shl_i8_array_ref::<63>(
                        Message::op_shl_i8_array_ref::<13>(
                            Message::op_shl_const_i8(
                                Message::op_shl_i8_array_ref::<32>(
                                    Message::op_shl_i8_array_ref::<65>(
                                        Message::op_shl_i8_array_ref::<3>(
                                            Message::op_shl_const_i8(
                                                Message::op_shl_i8_array_ref::<38>(
                                                    errors,
                                                    c"Attempted redefinition of test suite ".as_ptr()
                                                        as *const [i8; 38],
                                                ),
                                                test_suite_name,
                                            ),
                                            c".\n".as_ptr() as *const [i8; 3],
                                        ),
                                        c"All tests in the same test suite must use the same test fixture\n".as_ptr()
                                            as *const [i8; 65],
                                    ),
                                    c"class.  However, in test suite ".as_ptr() as *const [i8; 32],
                                ),
                                test_suite_name,
                            ),
                            c", you tried\n".as_ptr() as *const [i8; 13],
                        ),
                        c"to define a test using a fixture class different from the one\n".as_ptr() as *const [i8; 63],
                    ),
                    c"used earlier. This can happen if the two fixture classes are\n".as_ptr() as *const [i8; 62],
                ),
                c"from different namespaces and have the same name. You should\n".as_ptr() as *const [i8; 62],
            ),
            c"probably rename one of the classes to put the tests into different\n".as_ptr() as *const [i8; 68],
        ),
        c"test suites.".as_ptr() as *const [i8; 13],
    );
    {
        rt::temp!(t_1, GTestLog);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        GTestLog::ctor(
            t_1.p(),
            GTEST_ERROR,
            c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
            2876,
        );
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(GTestLog::GetStream(t_1.live()), {
                    FormatFileLocation(
                        t_2.p(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*code_location).file),
                        (*code_location).line,
                    );
                    t_2.live()
                }),
                c" ".as_ptr(),
            ),
            {
                Message::GetString(t_3.p(), errors);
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
    /// value-parameterized tests are disabled, RegisterParameterizedTests is
    /// present but does nothing.
    /// This method expands all parameterized tests registered with macros TEST_P
    /// and INSTANTIATE_TEST_SUITE_P into regular tests and registers those.
    /// This will be done just once during the program runtime.
    pub unsafe fn RegisterParameterizedTests(this: *mut Self) {
        if !(*this).parameterized_tests_registered_ {
            ParameterizedTestSuiteRegistry::RegisterTests(&raw mut (*this).parameterized_test_registry_);
            TypeParameterizedTestSuiteRegistry::CheckForInstantiations(
                &raw mut (*this).type_parameterized_test_registry_,
            );
            (*this).parameterized_tests_registered_ = true;
        }
    }
}

impl TestInfo {
    /// Creates the test object, runs it, records its result, and then
    /// deletes it.
    pub unsafe fn Run(this: *mut Self) {
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::GetInstance()));
        if !(*this).should_run_ {
            if (*this).is_disabled_ && (*this).matches_filter_ {
                ((**(repeater as *const *const TestEventListener_vtable)).OnTestDisabled)(repeater, this);
            }
            return;
        }
        // Tells UnitTest where to store test result.
        UnitTest::set_current_test_info(UnitTest::GetInstance(), this);
        // Notifies the unit test event listeners that a test is about to start.
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestStart)(repeater, this);
        TestResult::set_start_timestamp(&raw mut (*this).result_, GetTimeInMillis());
        let mut timer = Timer::new();
        UnitTest::UponLeavingGTest(UnitTest::GetInstance());
        // Creates the test object.
        let test = internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_606cf::<TestFactoryBase, *mut Test>(
            (*this).factory_,
            rt::MemberFn::new(TestFactoryBase::CreateTest_by_pointer as unsafe fn(*mut TestFactoryBase) -> *mut Test),
            c"the test fixture's constructor".as_ptr(),
        );
        // Runs the test if the constructor didn't generate a fatal failure or invoke
        // GTEST_SKIP().
        // Note that the object will not be null
        if !Test::HasFatalFailure() && !Test::IsSkipped() {
            // This doesn't throw as all user code that can throw are wrapped into
            // exception handling code.
            Test::Run(test);
        }
        if !test.is_null() {
            // Deletes the test object.
            UnitTest::UponLeavingGTest(UnitTest::GetInstance());
            internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_2ec91::<Test>(
                test,
                rt::MemberFn::new(Test::DeleteSelf_ as unsafe fn(*mut Test)),
                c"the test fixture's destructor".as_ptr(),
            );
        }
        TestResult::set_elapsed_time(&raw mut (*this).result_, Timer::Elapsed(&raw mut timer));
        // Notifies the unit test event listener that a test has just finished.
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestEnd)(repeater, this);
        // Tells UnitTest to stop associating assertion results to this
        // test.
        UnitTest::set_current_test_info(UnitTest::GetInstance(), std::ptr::null_mut::<Self>());
    }

    /// Skip and records the test result for this object.
    /// Skip and records a skipped test result for this object.
    pub unsafe fn Skip(this: *mut Self) {
        if !(*this).should_run_ {
            return;
        }
        UnitTest::set_current_test_info(UnitTest::GetInstance(), this);
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::GetInstance()));
        // Notifies the unit test event listeners that a test is about to start.
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestStart)(repeater, this);
        rt::local!(test_part_result, TestPartResult);
        TestPartResult::ctor_Type(
            test_part_result,
            TestPartResult::kSkip,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Self::file(this)),
            Self::line(this),
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        );
        let _test_part_result = rt::guard(test_part_result);
        let this_1 = UnitTestImpl::GetTestPartResultReporterForCurrentThread(GetUnitTestImpl());
        ((**(this_1 as *const *const TestPartResultReporterInterface_vtable)).ReportTestPartResult)(
            this_1,
            test_part_result,
        );
        // Notifies the unit test event listener that a test has just finished.
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestEnd)(repeater, this);
        UnitTest::set_current_test_info(UnitTest::GetInstance(), std::ptr::null_mut::<Self>());
    }
}

impl TestSuite {
    // class TestSuite

    /// Gets the number of successful tests in this test suite.
    pub unsafe fn successful_test_count(this: *const Self) -> i32 {
        CountIf::<TestInfo>(&raw const (*this).test_info_list_, Some(Self::TestPassed))
    }

    /// Gets the number of skipped tests in this test suite.
    /// Gets the number of successful tests in this test suite.
    pub unsafe fn skipped_test_count(this: *const Self) -> i32 {
        CountIf::<TestInfo>(&raw const (*this).test_info_list_, Some(Self::TestSkipped))
    }

    /// Gets the number of failed tests in this test suite.
    pub unsafe fn failed_test_count(this: *const Self) -> i32 {
        CountIf::<TestInfo>(&raw const (*this).test_info_list_, Some(Self::TestFailed))
    }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(this: *const Self) -> i32 {
        CountIf::<TestInfo>(&raw const (*this).test_info_list_, Some(Self::TestReportableDisabled))
    }

    /// Gets the number of disabled tests in this test suite.
    pub unsafe fn disabled_test_count(this: *const Self) -> i32 {
        CountIf::<TestInfo>(&raw const (*this).test_info_list_, Some(Self::TestDisabled))
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(this: *const Self) -> i32 {
        CountIf::<TestInfo>(&raw const (*this).test_info_list_, Some(Self::TestReportable))
    }

    /// Get the number of tests in this test suite that should run.
    pub unsafe fn test_to_run_count(this: *const Self) -> i32 {
        CountIf::<TestInfo>(&raw const (*this).test_info_list_, Some(Self::ShouldRunTest))
    }

    /// Gets the number of all tests in this test suite.
    /// Gets the number of all tests.
    pub unsafe fn total_test_count(this: *const Self) -> i32 {
        vector_TestInfo_ptr::size(&raw const (*this).test_info_list_) as i32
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
    pub unsafe fn ctor(
        this: *mut Self,
        a_name: *const basic_string<i8>,
        a_type_param: *const i8,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
    ) {
        (*this).vptr = &raw const TestSuite_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, a_name);
        (*this).type_param_ = __Cr_unique_ptr_b9cf3::<basic_string<i8>>::new_165(if !a_type_param.is_null() {
            let p_1 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(p_1, a_type_param, rt::zeroed!(allocator<i8>));
            p_1
        } else {
            std::ptr::null_mut::<basic_string<i8>>()
        });
        (*this).test_info_list_ = vector_TestInfo_ptr::new();
        (*this).test_indices_ = vector_i32::new();
        (*this).set_up_tc_ = set_up_tc;
        (*this).tear_down_tc_ = tear_down_tc;
        (*this).should_run_ = false;
        (*this).start_timestamp_ = 0;
        (*this).elapsed_time_ = 0;
        TestResult::ctor(&raw mut (*this).ad_hoc_test_result_);
    }

    /// Destructor of TestSuite.
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const TestSuite_VTABLE.0.0.slots as *const rt::Table;
        // Deletes every Test in the collection.
        ForEach::<TestInfo>(&raw const (*this).test_info_list_, Some(Delete_TestInfo));
        TestResult::dtor(&raw mut (*this).ad_hoc_test_result_);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).test_indices_);
        vector_TestInfo_ptr::__Cr_dtor_6810b(&raw mut (*this).test_info_list_);
        __Cr_unique_ptr_b9cf3::<basic_string<i8>>::__Cr_dtor_b8d58(&raw mut (*this).type_param_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
    }

    /// Returns the i-th test among all the tests. i can range from 0 to
    /// total_test_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn GetTestInfo(this: *const Self, i: i32) -> *const TestInfo {
        let index = GetElementOr_i32(&raw const (*this).test_indices_, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestInfo>()
        } else {
            *vector_TestInfo_ptr::op_index_const(&raw const (*this).test_info_list_, index as usize)
        }
    }

    /// Returns the i-th test among all the tests. i can range from 0 to
    /// total_test_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn GetMutableTestInfo(this: *mut Self, i: i32) -> *mut TestInfo {
        let index = GetElementOr_i32(&raw const (*this).test_indices_, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestInfo>()
        } else {
            *vector_TestInfo_ptr::op_index(&raw mut (*this).test_info_list_, index as usize)
        }
    }

    /// Adds a TestInfo to this test suite.  Will delete the TestInfo upon
    /// destruction of the TestSuite object.
    /// Adds a test to this test suite.  Will delete the test upon
    /// destruction of the TestSuite object.
    pub unsafe fn AddTestInfo(this: *mut Self, test_info: *mut TestInfo) {
        vector_TestInfo_ptr::__Cr_push_back_T_7444b(&raw mut (*this).test_info_list_, test_info);
        vector_i32::__Cr_push_back_T_780bf(
            &raw mut (*this).test_indices_,
            vector_i32::size(&raw const (*this).test_indices_) as i32,
        );
    }

    /// Runs every test in this TestSuite.
    pub unsafe fn Run(this: *mut Self) {
        if !(*this).should_run_ {
            return;
        }
        UnitTest::set_current_test_suite(UnitTest::GetInstance(), this);
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::GetInstance()));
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
        stable_sort_6f41(
            vector_TestInfo_ptr::begin(&raw mut (*this).test_info_list_),
            vector_TestInfo_ptr::end(&raw mut (*this).test_info_list_),
            TestSuite_Run_Lambda { _empty: 0 },
        );
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestSuiteStart)(repeater, this);
        //  Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListener_vtable)).OnTestCaseStart)(repeater, this);
        UnitTest::UponLeavingGTest(UnitTest::GetInstance());
        internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_2ec91::<Self>(
            this,
            rt::MemberFn::new(Self::RunSetUpTestSuite as unsafe fn(*mut Self)),
            c"SetUpTestSuite()".as_ptr(),
        );
        let skip_all =
            TestResult::Failed(Self::ad_hoc_test_result(this)) || TestResult::Skipped(Self::ad_hoc_test_result(this));
        (*this).start_timestamp_ = GetTimeInMillis();
        let mut timer = Timer::new();
        let mut i: i32 = 0;
        while i < Self::total_test_count(this) {
            if skip_all {
                TestInfo::Skip(Self::GetMutableTestInfo(this, i));
            } else {
                TestInfo::Run(Self::GetMutableTestInfo(this, i));
            }
            if *FLAGS_gtest_fail_fast.p() && TestResult::Failed(TestInfo::result(Self::GetMutableTestInfo(this, i))) {
                let mut j = i.wrapping_add(1);
                while j < Self::total_test_count(this) {
                    TestInfo::Skip(Self::GetMutableTestInfo(this, j));
                    j = j.wrapping_add(1);
                }
                break;
            }
            i = i.wrapping_add(1);
        }
        (*this).elapsed_time_ = Timer::Elapsed(&raw mut timer);
        UnitTest::UponLeavingGTest(UnitTest::GetInstance());
        internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_2ec91::<Self>(
            this,
            rt::MemberFn::new(Self::RunTearDownTestSuite as unsafe fn(*mut Self)),
            c"TearDownTestSuite()".as_ptr(),
        );
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestSuiteEnd)(repeater, this);
        //  Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListener_vtable)).OnTestCaseEnd)(repeater, this);
        UnitTest::set_current_test_suite(UnitTest::GetInstance(), std::ptr::null_mut::<Self>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuite_Run_Lambda {
    pub _empty: u8,
}

impl TestSuite_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const TestInfo, b: *const TestInfo) -> bool {
        let result = strcmp(TestInfo::file(a), TestInfo::file(b));
        if result != 0 {
            return result < 0;
        }
        TestInfo::line(a) < TestInfo::line(b)
    }
}

impl TestSuite {
    /// Skips the execution of tests under this TestSuite
    /// Skips all tests under this TestSuite.
    pub unsafe fn Skip(this: *mut Self) {
        if !(*this).should_run_ {
            return;
        }
        UnitTest::set_current_test_suite(UnitTest::GetInstance(), this);
        let repeater = TestEventListeners::repeater(UnitTest::listeners(UnitTest::GetInstance()));
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestSuiteStart)(repeater, this);
        //  Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListener_vtable)).OnTestCaseStart)(repeater, this);
        let mut i: i32 = 0;
        while i < Self::total_test_count(this) {
            TestInfo::Skip(Self::GetMutableTestInfo(this, i));
            i = i.wrapping_add(1);
        }
        // Call both legacy and the new API
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestSuiteEnd)(repeater, this);
        // Legacy API is deprecated but still available

        ((**(repeater as *const *const TestEventListener_vtable)).OnTestCaseEnd)(repeater, this);
        UnitTest::set_current_test_suite(UnitTest::GetInstance(), std::ptr::null_mut::<Self>());
    }

    /// Clears the results of all tests in this test suite.
    pub unsafe fn ClearResult(this: *mut Self) {
        TestResult::Clear(&raw mut (*this).ad_hoc_test_result_);
        ForEach::<TestInfo>(&raw const (*this).test_info_list_, Some(TestInfo::ClearTestResult));
    }

    /// Shuffles the tests in this test suite.
    pub unsafe fn ShuffleTests(this: *mut Self, random: *mut Random) {
        Shuffle_i32(random, &raw mut (*this).test_indices_);
    }

    /// Restores the test order to before the first shuffle.
    pub unsafe fn UnshuffleTests(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_i32::size(&raw const (*this).test_indices_) {
            *vector_i32::op_index(&raw mut (*this).test_indices_, i) = i as i32;
            i = i.wrapping_add(1);
        }
    }
}

/// Formats a countable noun.  Depending on its quantity, either the
/// singular form or the plural form is used. e.g.
///
/// FormatCountableNoun(1, "formula", "formuli") returns "1 formula".
/// FormatCountableNoun(5, "book", "books") returns "5 books".
pub unsafe fn FormatCountableNoun(
    ret: *mut basic_string<i8>,
    count: i32,
    singular_form: *const i8,
    plural_form: *const i8,
) {
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                StreamableToString_i32(t_2.p(), &raw const count);
                t_2.live()
            },
            c" ".as_ptr(),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            t_1.live(),
            if count == 1 { singular_form } else { plural_form },
        );
    }
}

/// Formats the count of tests.
pub unsafe fn FormatTestCount(ret: *mut basic_string<i8>, test_count: i32) {
    FormatCountableNoun(ret, test_count, c"test".as_ptr(), c"tests".as_ptr());
}

/// Formats the count of test suites.
pub unsafe fn FormatTestSuiteCount(ret: *mut basic_string<i8>, test_suite_count: i32) {
    FormatCountableNoun(ret, test_suite_count, c"test suite".as_ptr(), c"test suites".as_ptr());
}

/// Converts a TestPartResult::Type enum to human-friendly string
/// representation.  Both kNonFatalFailure and kFatalFailure are translated
/// to "Failure", as the user usually doesn't care about the difference
/// between the two when viewing the test result.
pub unsafe fn TestPartResultTypeToString(type_: TestPartResult_Type) -> *const i8 {
    match type_ {
        TestPartResult::kSkip => c"Skipped\n".as_ptr(),
        TestPartResult::kSuccess => c"Success".as_ptr(),
        TestPartResult::kNonFatalFailure | TestPartResult::kFatalFailure => c"Failure\n".as_ptr(),
        _ => c"Unknown result type".as_ptr(),
    }
}

pub type GTestColor = i32;
pub mod g_test_color {
    pub const kDefault: i32 = 0;
    pub const kRed: i32 = 1;
    pub const kGreen: i32 = 2;
    pub const kYellow: i32 = 3;
}

/// Prints a TestPartResult to an std::string.
pub unsafe fn PrintTestPartResultToString(ret: *mut basic_string<i8>, test_part_result: *const TestPartResult) {
    {
        rt::temp!(t_1, Message);
        rt::temp!(t_2, basic_string<i8>);
        Message::ctor(t_1.p());
        Message::GetString(
            ret,
            Message::op_shl_const_i8(
                Message::op_shl_const_i8(
                    Message::op_shl_i8_array_ref::<2>(
                        Message::op_shl_string(t_1.live(), {
                            FormatFileLocation(
                                t_2.p(),
                                TestPartResult::file_name(test_part_result),
                                TestPartResult::line_number(test_part_result),
                            );
                            t_2.live()
                        }),
                        c" ".as_ptr() as *const [i8; 2],
                    ),
                    TestPartResultTypeToString(TestPartResult::type_(test_part_result)),
                ),
                TestPartResult::message(test_part_result),
            ),
        );
    }
}

/// Prints a TestPartResult.
pub unsafe fn PrintTestPartResult(test_part_result: *const TestPartResult) {
    rt::local!(result, basic_string<i8>);
    PrintTestPartResultToString(result, test_part_result);
    let _result = rt::guard(result);
    rt::printf(c"%s\n".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(result)));
    fflush(*stdout.p());
}

/// Returns the ANSI color code for the given color. GTestColor::kDefault is
/// an invalid input.
pub unsafe fn GetAnsiColorCode(color: GTestColor) -> *const i8 {
    match color {
        g_test_color::kRed => c"1".as_ptr(),
        g_test_color::kGreen => c"2".as_ptr(),
        g_test_color::kYellow => c"3".as_ptr(),
        _ => c"9".as_ptr(),
    }
}

/// Returns true if and only if Google Test should use colors in the output.
pub unsafe fn ShouldUseColor(stdout_is_tty: bool) -> bool {
    rt::local!(c, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(c, FLAGS_gtest_color.p());
    let _c = rt::guard(c);
    let gtest_color = <basic_string<i8>>::__Cr_c_str_const_e0295(c);
    if String_::CaseInsensitiveCStringEquals(gtest_color, c"auto".as_ptr()) {
        // On non-Windows platforms, we rely on the TERM variable.
        let term = GetEnv(c"TERM".as_ptr());
        let term_supports_color: bool = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            !term.is_null()
                && (String_::CStringEquals(term, c"xterm".as_ptr())
                    || String_::CStringEquals(term, c"xterm-color".as_ptr())
                    || String_::CStringEquals(term, c"xterm-ghostty".as_ptr())
                    || String_::CStringEquals(term, c"xterm-kitty".as_ptr())
                    || String_::CStringEquals(term, c"alacritty".as_ptr())
                    || String_::CStringEquals(term, c"screen".as_ptr())
                    || String_::CStringEquals(term, c"tmux".as_ptr())
                    || String_::CStringEquals(term, c"rxvt-unicode".as_ptr())
                    || String_::CStringEquals(term, c"linux".as_ptr())
                    || String_::CStringEquals(term, c"cygwin".as_ptr())
                    || String_::EndsWithCaseInsensitive(
                        {
                            <basic_string<i8>>::ctor_0(t_1.p(), term, rt::zeroed!(allocator<i8>));
                            t_1.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_2.p(), c"-256color".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                    ))
        };
        return stdout_is_tty && term_supports_color;
    }
    String_::CaseInsensitiveCStringEquals(gtest_color, c"yes".as_ptr())
        || String_::CaseInsensitiveCStringEquals(gtest_color, c"true".as_ptr())
        || String_::CaseInsensitiveCStringEquals(gtest_color, c"t".as_ptr())
        || String_::CStringEquals(gtest_color, c"1".as_ptr())
}

// Helpers for printing colored strings to stdout. Note that on Windows, we
// cannot simply emit special characters and have the terminal change colors.
// This routine must actually emit the characters rather than return a string
// that would be colored when printed, as can be done on Linux.

pub unsafe fn ColoredPrintf(color: GTestColor, fmt: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    // We don't condition this on GTEST_HAS_FILE_SYSTEM because we still need
    // to be able to detect terminal I/O regardless.
    if ColoredPrintf_in_color_mode_guard.begin() {
        *ColoredPrintf_in_color_mode.start() = ShouldUseColor(IsATTY(FileNo(*stdout.p())) != 0);
        ColoredPrintf_in_color_mode_guard.end();
    }
    let use_color = *ColoredPrintf_in_color_mode.p() && color != g_test_color::kDefault;
    if !use_color {
        vprintf(fmt, &raw mut args as *mut __va_list_tag);
        return;
    }
    rt::printf(c"\x1b[0;3%sm".as_ptr(), rt::va!(GetAnsiColorCode(color)));
    vprintf(fmt, &raw mut args as *mut __va_list_tag);
    rt::printf(c"\x1b[m".as_ptr(), rt::va!()); // Resets the terminal to default.
}

pub static ColoredPrintf_in_color_mode: rt::Late<bool> = rt::Late::zeroed();

pub static ColoredPrintf_in_color_mode_guard: rt::StaticGuard = rt::StaticGuard::new();

/// Text printed in Google Test's text output and --gtest_list_tests
/// output to label the type parameter and value parameter for a test.
pub static kTypeParamLabel: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"TypeParam"));

pub static kValueParamLabel: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"GetParam()"));

pub unsafe fn PrintFullTestCommentIfPresent(test_info: *const TestInfo) {
    let type_param = TestInfo::type_param(test_info);
    let value_param = TestInfo::value_param(test_info);
    if !type_param.is_null() || !value_param.is_null() {
        rt::printf(c", where ".as_ptr(), rt::va!());
        if !type_param.is_null() {
            rt::printf(c"%s = %s".as_ptr(), rt::va!(kTypeParamLabel.p() as *const i8, type_param));
            if !value_param.is_null() {
                rt::printf(c" and ".as_ptr(), rt::va!());
            }
        }
        if !value_param.is_null() {
            rt::printf(c"%s = %s".as_ptr(), rt::va!(kValueParamLabel.p() as *const i8, value_param));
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrettyUnitTestResultPrinter_vtable {
    pub destroy: unsafe fn(*mut PrettyUnitTestResultPrinter),
    pub delete: unsafe fn(*mut PrettyUnitTestResultPrinter),
    pub OnTestProgramStart: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut PrettyUnitTestResultPrinter, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut PrettyUnitTestResultPrinter, *const UnitTest),
}

pub static PrettyUnitTestResultPrinter_VTABLE: rt::Const<(rt::VTable<PrettyUnitTestResultPrinter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrettyUnitTestResultPrinter_vtable {
            destroy: PrettyUnitTestResultPrinter::dtor,
            delete: |p0| unsafe {
                PrettyUnitTestResultPrinter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: PrettyUnitTestResultPrinter::OnTestProgramStart,
            OnTestIterationStart: PrettyUnitTestResultPrinter::OnTestIterationStart,
            OnEnvironmentsSetUpStart: PrettyUnitTestResultPrinter::OnEnvironmentsSetUpStart,
            OnEnvironmentsSetUpEnd: PrettyUnitTestResultPrinter::OnEnvironmentsSetUpEnd,
            OnTestSuiteStart: |p0, p1| unsafe { TestEventListener::OnTestSuiteStart(p0 as *mut TestEventListener, p1) },
            OnTestCaseStart: PrettyUnitTestResultPrinter::OnTestCaseStart,
            OnTestStart: PrettyUnitTestResultPrinter::OnTestStart,
            OnTestDisabled: PrettyUnitTestResultPrinter::OnTestDisabled,
            OnTestPartResult: PrettyUnitTestResultPrinter::OnTestPartResult,
            OnTestEnd: PrettyUnitTestResultPrinter::OnTestEnd,
            OnTestSuiteEnd: |p0, p1| unsafe { TestEventListener::OnTestSuiteEnd(p0 as *mut TestEventListener, p1) },
            OnTestCaseEnd: PrettyUnitTestResultPrinter::OnTestCaseEnd,
            OnEnvironmentsTearDownStart: PrettyUnitTestResultPrinter::OnEnvironmentsTearDownStart,
            OnEnvironmentsTearDownEnd: PrettyUnitTestResultPrinter::OnEnvironmentsTearDownEnd,
            OnTestIterationEnd: PrettyUnitTestResultPrinter::OnTestIterationEnd,
            OnTestProgramEnd: PrettyUnitTestResultPrinter::OnTestProgramEnd,
        },
    },));

impl PrettyUnitTestResultPrinter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestEventListener::dtor(this as *mut TestEventListener); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.base.vptr = &raw const PrettyUnitTestResultPrinter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn PrintTestName(test_suite: *const i8, test: *const i8) {
        rt::printf(c"%s.%s".as_ptr(), rt::va!(test_suite, test));
    }

    /// The following methods override what's in the TestEventListener class.
    #[inline]
    pub unsafe fn OnTestProgramStart(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnEnvironmentsSetUpEnd(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnEnvironmentsTearDownEnd(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnTestProgramEnd(this: *mut Self, p1: *const UnitTest) {}

    /// Fired before each iteration of tests starts.
    pub unsafe fn OnTestIterationStart(this: *mut Self, unit_test: *const UnitTest, iteration: i32) {
        if *FLAGS_gtest_repeat.p() != 1 {
            rt::printf(c"\nRepeating all tests (iteration %d) . . .\n\n".as_ptr(), rt::va!(iteration.wrapping_add(1)));
        }
        rt::local!(f, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(f, FLAGS_gtest_filter.p());
        let _f = rt::guard(f);
        let filter = <basic_string<i8>>::__Cr_c_str_const_e0295(f);
        // Prints the filter if it's not *.  This reminds the user that some
        // tests may be skipped.
        if !String_::CStringEquals(filter, kUniversalFilter.p() as *const i8) {
            ColoredPrintf(
                g_test_color::kYellow,
                c"Note: %s filter = %s\n".as_ptr(),
                rt::va!(c"Google Test".as_ptr(), filter),
            );
        }
        if ShouldShard(false) {
            let shard_index = *FLAGS_gtest_shard_index.p();
            ColoredPrintf(
                g_test_color::kYellow,
                c"Note: This is test shard %d of %d.\n".as_ptr(),
                rt::va!(shard_index.wrapping_add(1), *FLAGS_gtest_total_shards.p()),
            );
        }
        if *FLAGS_gtest_shuffle.p() {
            ColoredPrintf(
                g_test_color::kYellow,
                c"Note: Randomizing tests' orders with a seed of %d .\n".as_ptr(),
                rt::va!(UnitTest::random_seed(unit_test)),
            );
        }
        ColoredPrintf(g_test_color::kGreen, c"[==========] ".as_ptr(), rt::va!());
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"Running %s from %s.\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestCount(t_1.p(), UnitTest::test_to_run_count(unit_test));
                        t_1.live()
                    }),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestSuiteCount(t_2.p(), UnitTest::test_suite_to_run_count(unit_test));
                        t_2.live()
                    })
                ),
            );
        }
        fflush(*stdout.p());
    }

    pub unsafe fn OnEnvironmentsSetUpStart(this: *mut Self, p1: *const UnitTest) {
        ColoredPrintf(g_test_color::kGreen, c"[----------] ".as_ptr(), rt::va!());
        rt::printf(c"Global test environment set-up.\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    pub unsafe fn OnTestCaseStart(this: *mut Self, test_case: *const TestSuite) {
        rt::local!(counts, basic_string<i8>);
        FormatCountableNoun(counts, TestSuite::test_to_run_count(test_case), c"test".as_ptr(), c"tests".as_ptr());
        let _counts = rt::guard(counts);
        ColoredPrintf(g_test_color::kGreen, c"[----------] ".as_ptr(), rt::va!());
        rt::printf(
            c"%s from %s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(counts), TestSuite::name(test_case)),
        );
        if TestSuite::type_param(test_case).is_null() {
            rt::printf(c"\n".as_ptr(), rt::va!());
        } else {
            rt::printf(
                c", where %s = %s\n".as_ptr(),
                rt::va!(kTypeParamLabel.p() as *const i8, TestSuite::type_param(test_case)),
            );
        }
        fflush(*stdout.p());
    }

    pub unsafe fn OnTestStart(this: *mut Self, test_info: *const TestInfo) {
        ColoredPrintf(g_test_color::kGreen, c"[ RUN      ] ".as_ptr(), rt::va!());
        Self::PrintTestName(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
        rt::printf(c"\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    pub unsafe fn OnTestDisabled(this: *mut Self, test_info: *const TestInfo) {
        ColoredPrintf(g_test_color::kYellow, c"[ DISABLED ] ".as_ptr(), rt::va!());
        Self::PrintTestName(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
        rt::printf(c"\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    /// Called after an assertion failure.
    pub unsafe fn OnTestPartResult(this: *mut Self, result: *const TestPartResult) {
        match TestPartResult::type_(result) {
            // If the test part succeeded, we don't need to do anything.
            TestPartResult::kSuccess => {}
            _ => {
                // Print failure message from the assertion
                // (e.g. expected this and got that).
                PrintTestPartResult(result);
                fflush(*stdout.p());
            }
        }
    }

    pub unsafe fn OnTestEnd(this: *mut Self, test_info: *const TestInfo) {
        if TestResult::Passed(TestInfo::result(test_info)) {
            ColoredPrintf(g_test_color::kGreen, c"[       OK ] ".as_ptr(), rt::va!());
        } else if TestResult::Skipped(TestInfo::result(test_info)) {
            ColoredPrintf(g_test_color::kGreen, c"[  SKIPPED ] ".as_ptr(), rt::va!());
        } else {
            ColoredPrintf(g_test_color::kRed, c"[  FAILED  ] ".as_ptr(), rt::va!());
        }
        Self::PrintTestName(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
        if TestResult::Failed(TestInfo::result(test_info)) {
            PrintFullTestCommentIfPresent(test_info);
        }
        if *FLAGS_gtest_print_time.p() {
            {
                let mut t_2 = rt::room!(isize);
                rt::temp!(t_1, basic_string<i8>);
                rt::printf(
                    c" (%s ms)\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        StreamableToString_isize(t_1.p(), {
                            t_2 = TestResult::elapsed_time(TestInfo::result(test_info));
                            &raw const t_2
                        });
                        t_1.live()
                    })),
                );
            }
        } else {
            rt::printf(c"\n".as_ptr(), rt::va!());
        }
        fflush(*stdout.p());
    }

    pub unsafe fn OnTestCaseEnd(this: *mut Self, test_case: *const TestSuite) {
        if !*FLAGS_gtest_print_time.p() {
            return;
        }
        rt::local!(counts, basic_string<i8>);
        FormatCountableNoun(counts, TestSuite::test_to_run_count(test_case), c"test".as_ptr(), c"tests".as_ptr());
        let _counts = rt::guard(counts);
        ColoredPrintf(g_test_color::kGreen, c"[----------] ".as_ptr(), rt::va!());
        {
            let mut t_2 = rt::room!(isize);
            rt::temp!(t_1, basic_string<i8>);
            rt::printf(
                c"%s from %s (%s ms total)\n\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(counts),
                    TestSuite::name(test_case),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        StreamableToString_isize(t_1.p(), {
                            t_2 = TestSuite::elapsed_time(test_case);
                            &raw const t_2
                        });
                        t_1.live()
                    })
                ),
            );
        }
        fflush(*stdout.p());
    }

    pub unsafe fn OnEnvironmentsTearDownStart(this: *mut Self, p1: *const UnitTest) {
        ColoredPrintf(g_test_color::kGreen, c"[----------] ".as_ptr(), rt::va!());
        rt::printf(c"Global test environment tear-down\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    /// Internal helper for printing the list of failed tests.
    pub unsafe fn PrintFailedTests(unit_test: *const UnitTest) {
        let failed_test_count = UnitTest::failed_test_count(unit_test);
        ColoredPrintf(g_test_color::kRed, c"[  FAILED  ] ".as_ptr(), rt::va!());
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::printf(
                c"%s, listed below:\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    FormatTestCount(t_1.p(), failed_test_count);
                    t_1.live()
                })),
            );
        }
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            'next: {
                let test_suite = UnitTest::GetTestSuite(unit_test, i);
                if !TestSuite::should_run(test_suite) || TestSuite::failed_test_count(test_suite) == 0 {
                    break 'next;
                }
                let mut j: i32 = 0;
                while j < TestSuite::total_test_count(test_suite) {
                    'next2: {
                        let test_info = TestSuite::GetTestInfo(test_suite, j);
                        if !TestInfo::should_run(test_info) || !TestResult::Failed(TestInfo::result(test_info)) {
                            break 'next2;
                        }
                        ColoredPrintf(g_test_color::kRed, c"[  FAILED  ] ".as_ptr(), rt::va!());
                        rt::printf(c"%s.%s".as_ptr(), rt::va!(TestSuite::name(test_suite), TestInfo::name(test_info)));
                        PrintFullTestCommentIfPresent(test_info);
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        rt::printf(
            c"\n%2d FAILED %s\n".as_ptr(),
            rt::va!(failed_test_count, if failed_test_count == 1 { c"TEST".as_ptr() } else { c"TESTS".as_ptr() }),
        );
    }

    /// Internal helper for printing the list of test suite failures not covered by
    /// PrintFailedTests.
    pub unsafe fn PrintFailedTestSuites(unit_test: *const UnitTest) {
        let mut suite_failure_count: i32 = 0;
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            'next: {
                let test_suite = UnitTest::GetTestSuite(unit_test, i);
                if !TestSuite::should_run(test_suite) {
                    break 'next;
                }
                if TestResult::Failed(TestSuite::ad_hoc_test_result(test_suite)) {
                    ColoredPrintf(g_test_color::kRed, c"[  FAILED  ] ".as_ptr(), rt::va!());
                    rt::printf(
                        c"%s: SetUpTestSuite or TearDownTestSuite\n".as_ptr(),
                        rt::va!(TestSuite::name(test_suite)),
                    );
                    suite_failure_count = suite_failure_count.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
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
    pub unsafe fn PrintSkippedTests(unit_test: *const UnitTest) {
        let skipped_test_count = UnitTest::skipped_test_count(unit_test);
        if skipped_test_count == 0 {
            return;
        }
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            'next: {
                let test_suite = UnitTest::GetTestSuite(unit_test, i);
                if !TestSuite::should_run(test_suite) || TestSuite::skipped_test_count(test_suite) == 0 {
                    break 'next;
                }
                let mut j: i32 = 0;
                while j < TestSuite::total_test_count(test_suite) {
                    'next2: {
                        let test_info = TestSuite::GetTestInfo(test_suite, j);
                        if !TestInfo::should_run(test_info) || !TestResult::Skipped(TestInfo::result(test_info)) {
                            break 'next2;
                        }
                        ColoredPrintf(g_test_color::kGreen, c"[  SKIPPED ] ".as_ptr(), rt::va!());
                        rt::printf(c"%s.%s".as_ptr(), rt::va!(TestSuite::name(test_suite), TestInfo::name(test_info)));
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn OnTestIterationEnd(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        ColoredPrintf(g_test_color::kGreen, c"[==========] ".as_ptr(), rt::va!());
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"%s from %s ran.".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestCount(t_1.p(), UnitTest::test_to_run_count(unit_test));
                        t_1.live()
                    }),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestSuiteCount(t_2.p(), UnitTest::test_suite_to_run_count(unit_test));
                        t_2.live()
                    })
                ),
            );
        }
        if *FLAGS_gtest_print_time.p() {
            {
                let mut t_4 = rt::room!(isize);
                rt::temp!(t_3, basic_string<i8>);
                rt::printf(
                    c" (%s ms total)".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        StreamableToString_isize(t_3.p(), {
                            t_4 = UnitTest::elapsed_time(unit_test);
                            &raw const t_4
                        });
                        t_3.live()
                    })),
                );
            }
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        ColoredPrintf(g_test_color::kGreen, c"[  PASSED  ] ".as_ptr(), rt::va!());
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::printf(
                c"%s.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    FormatTestCount(t_5.p(), UnitTest::successful_test_count(unit_test));
                    t_5.live()
                })),
            );
        }
        let skipped_test_count = UnitTest::skipped_test_count(unit_test);
        if skipped_test_count > 0 {
            ColoredPrintf(g_test_color::kGreen, c"[  SKIPPED ] ".as_ptr(), rt::va!());
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::printf(
                    c"%s, listed below:\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestCount(t_6.p(), skipped_test_count);
                        t_6.live()
                    })),
                );
            }
            Self::PrintSkippedTests(unit_test);
        }
        if !UnitTest::Passed(unit_test) {
            Self::PrintFailedTests(unit_test);
            Self::PrintFailedTestSuites(unit_test);
        }
        let num_disabled = UnitTest::reportable_disabled_test_count(unit_test);
        if num_disabled != 0 && !*FLAGS_gtest_also_run_disabled_tests.p() {
            if UnitTest::Passed(unit_test) {
                rt::printf(c"\n".as_ptr(), rt::va!()); // Add a spacer if no FAILURE banner is displayed.
            }
            ColoredPrintf(
                g_test_color::kYellow,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BriefUnitTestResultPrinter_vtable {
    pub destroy: unsafe fn(*mut BriefUnitTestResultPrinter),
    pub delete: unsafe fn(*mut BriefUnitTestResultPrinter),
    pub OnTestProgramStart: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut BriefUnitTestResultPrinter, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut BriefUnitTestResultPrinter, *const UnitTest),
}

pub static BriefUnitTestResultPrinter_VTABLE: rt::Const<(rt::VTable<BriefUnitTestResultPrinter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BriefUnitTestResultPrinter_vtable {
            destroy: BriefUnitTestResultPrinter::dtor,
            delete: |p0| unsafe {
                BriefUnitTestResultPrinter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: BriefUnitTestResultPrinter::OnTestProgramStart,
            OnTestIterationStart: BriefUnitTestResultPrinter::OnTestIterationStart,
            OnEnvironmentsSetUpStart: BriefUnitTestResultPrinter::OnEnvironmentsSetUpStart,
            OnEnvironmentsSetUpEnd: BriefUnitTestResultPrinter::OnEnvironmentsSetUpEnd,
            OnTestSuiteStart: |p0, p1| unsafe { TestEventListener::OnTestSuiteStart(p0 as *mut TestEventListener, p1) },
            OnTestCaseStart: BriefUnitTestResultPrinter::OnTestCaseStart,
            OnTestStart: BriefUnitTestResultPrinter::OnTestStart,
            OnTestDisabled: BriefUnitTestResultPrinter::OnTestDisabled,
            OnTestPartResult: BriefUnitTestResultPrinter::OnTestPartResult,
            OnTestEnd: BriefUnitTestResultPrinter::OnTestEnd,
            OnTestSuiteEnd: |p0, p1| unsafe { TestEventListener::OnTestSuiteEnd(p0 as *mut TestEventListener, p1) },
            OnTestCaseEnd: BriefUnitTestResultPrinter::OnTestCaseEnd,
            OnEnvironmentsTearDownStart: BriefUnitTestResultPrinter::OnEnvironmentsTearDownStart,
            OnEnvironmentsTearDownEnd: BriefUnitTestResultPrinter::OnEnvironmentsTearDownEnd,
            OnTestIterationEnd: BriefUnitTestResultPrinter::OnTestIterationEnd,
            OnTestProgramEnd: BriefUnitTestResultPrinter::OnTestProgramEnd,
        },
    },));

impl BriefUnitTestResultPrinter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestEventListener::dtor(this as *mut TestEventListener); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.base.vptr = &raw const BriefUnitTestResultPrinter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn PrintTestName(test_suite: *const i8, test: *const i8) {
        rt::printf(c"%s.%s".as_ptr(), rt::va!(test_suite, test));
    }

    /// The following methods override what's in the TestEventListener class.
    #[inline]
    pub unsafe fn OnTestProgramStart(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnTestIterationStart(this: *mut Self, p1: *const UnitTest, p2: i32) {}

    #[inline]
    pub unsafe fn OnEnvironmentsSetUpStart(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnEnvironmentsSetUpEnd(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnTestCaseStart(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn OnTestStart(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn OnTestDisabled(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn OnTestCaseEnd(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn OnEnvironmentsTearDownStart(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnEnvironmentsTearDownEnd(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnTestProgramEnd(this: *mut Self, p1: *const UnitTest) {}

    /// Called after an assertion failure.
    pub unsafe fn OnTestPartResult(this: *mut Self, result: *const TestPartResult) {
        match TestPartResult::type_(result) {
            // If the test part succeeded, we don't need to do anything.
            TestPartResult::kSuccess => {}
            _ => {
                // Print failure message from the assertion
                // (e.g. expected this and got that).
                PrintTestPartResult(result);
                fflush(*stdout.p());
            }
        }
    }

    pub unsafe fn OnTestEnd(this: *mut Self, test_info: *const TestInfo) {
        if TestResult::Failed(TestInfo::result(test_info)) {
            ColoredPrintf(g_test_color::kRed, c"[  FAILED  ] ".as_ptr(), rt::va!());
            Self::PrintTestName(TestInfo::test_suite_name(test_info), TestInfo::name(test_info));
            PrintFullTestCommentIfPresent(test_info);
            if *FLAGS_gtest_print_time.p() {
                {
                    let mut t_2 = rt::room!(isize);
                    rt::temp!(t_1, basic_string<i8>);
                    rt::printf(
                        c" (%s ms)\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                            StreamableToString_isize(t_1.p(), {
                                t_2 = TestResult::elapsed_time(TestInfo::result(test_info));
                                &raw const t_2
                            });
                            t_1.live()
                        })),
                    );
                }
            } else {
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
            fflush(*stdout.p());
        }
    }

    pub unsafe fn OnTestIterationEnd(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        ColoredPrintf(g_test_color::kGreen, c"[==========] ".as_ptr(), rt::va!());
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"%s from %s ran.".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestCount(t_1.p(), UnitTest::test_to_run_count(unit_test));
                        t_1.live()
                    }),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestSuiteCount(t_2.p(), UnitTest::test_suite_to_run_count(unit_test));
                        t_2.live()
                    })
                ),
            );
        }
        if *FLAGS_gtest_print_time.p() {
            {
                let mut t_4 = rt::room!(isize);
                rt::temp!(t_3, basic_string<i8>);
                rt::printf(
                    c" (%s ms total)".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        StreamableToString_isize(t_3.p(), {
                            t_4 = UnitTest::elapsed_time(unit_test);
                            &raw const t_4
                        });
                        t_3.live()
                    })),
                );
            }
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        ColoredPrintf(g_test_color::kGreen, c"[  PASSED  ] ".as_ptr(), rt::va!());
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::printf(
                c"%s.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    FormatTestCount(t_5.p(), UnitTest::successful_test_count(unit_test));
                    t_5.live()
                })),
            );
        }
        let skipped_test_count = UnitTest::skipped_test_count(unit_test);
        if skipped_test_count > 0 {
            ColoredPrintf(g_test_color::kGreen, c"[  SKIPPED ] ".as_ptr(), rt::va!());
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::printf(
                    c"%s.\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatTestCount(t_6.p(), skipped_test_count);
                        t_6.live()
                    })),
                );
            }
        }
        let num_disabled = UnitTest::reportable_disabled_test_count(unit_test);
        if num_disabled != 0 && !*FLAGS_gtest_also_run_disabled_tests.p() {
            if UnitTest::Passed(unit_test) {
                rt::printf(c"\n".as_ptr(), rt::va!()); // Add a spacer if no FAILURE banner is displayed.
            }
            ColoredPrintf(
                g_test_color::kYellow,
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
    /// Controls whether events will be forwarded to listeners_. Set to false
    /// in death test child processes.
    pub forwarding_enabled_: bool,
    /// The list of listeners that receive events.
    pub listeners_: vector_TestEventListener_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventRepeater_vtable {
    pub destroy: unsafe fn(*mut TestEventRepeater),
    pub delete: unsafe fn(*mut TestEventRepeater),
    pub OnTestProgramStart: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut TestEventRepeater, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut TestEventRepeater, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut TestEventRepeater, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut TestEventRepeater, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut TestEventRepeater, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut TestEventRepeater, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut TestEventRepeater, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut TestEventRepeater, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut TestEventRepeater, *const UnitTest),
}

pub static TestEventRepeater_VTABLE: rt::Const<(rt::VTable<TestEventRepeater_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestEventRepeater_vtable {
            destroy: TestEventRepeater::dtor,
            delete: |p0| unsafe {
                TestEventRepeater::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: TestEventRepeater::OnTestProgramStart,
            OnTestIterationStart: TestEventRepeater::OnTestIterationStart,
            OnEnvironmentsSetUpStart: TestEventRepeater::OnEnvironmentsSetUpStart,
            OnEnvironmentsSetUpEnd: TestEventRepeater::OnEnvironmentsSetUpEnd,
            OnTestSuiteStart: TestEventRepeater::OnTestSuiteStart,
            OnTestCaseStart: TestEventRepeater::OnTestCaseStart,
            OnTestStart: TestEventRepeater::OnTestStart,
            OnTestDisabled: TestEventRepeater::OnTestDisabled,
            OnTestPartResult: TestEventRepeater::OnTestPartResult,
            OnTestEnd: TestEventRepeater::OnTestEnd,
            OnTestSuiteEnd: TestEventRepeater::OnTestSuiteEnd,
            OnTestCaseEnd: TestEventRepeater::OnTestCaseEnd,
            OnEnvironmentsTearDownStart: TestEventRepeater::OnEnvironmentsTearDownStart,
            OnEnvironmentsTearDownEnd: TestEventRepeater::OnEnvironmentsTearDownEnd,
            OnTestIterationEnd: TestEventRepeater::OnTestIterationEnd,
            OnTestProgramEnd: TestEventRepeater::OnTestProgramEnd,
        },
    },));

impl TestEventRepeater {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestEventListener::new(),
            forwarding_enabled_: true,
            listeners_: vector_TestEventListener_ptr::new(),
        };
        this.base.vptr = &raw const TestEventRepeater_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Controls whether events will be forwarded to listeners_. Set to false
    /// in death test child processes.
    #[inline]
    pub unsafe fn forwarding_enabled(this: *const Self) -> bool { (*this).forwarding_enabled_ }

    #[inline]
    pub unsafe fn set_forwarding_enabled(this: *mut Self, enable: bool) { (*this).forwarding_enabled_ = enable; }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestEventRepeater_VTABLE.0.0.slots as *const rt::Table;
        ForEach::<TestEventListener>(&raw const (*this).listeners_, Some(Delete_TestEventListener));
        vector_TestEventListener_ptr::__Cr_dtor_6810b(&raw mut (*this).listeners_);
        TestEventListener::dtor(this as *mut TestEventListener);
    }

    pub unsafe fn Append(this: *mut Self, listener: *mut TestEventListener) {
        vector_TestEventListener_ptr::__Cr_push_back_T_7444b(&raw mut (*this).listeners_, listener);
    }

    pub unsafe fn Release(this: *mut Self, listener: *mut TestEventListener) -> *mut TestEventListener {
        let mut i: usize = 0;
        while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
            if *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i) == listener {
                vector_TestEventListener_ptr::__Cr_erase_T_95407(
                    &raw mut (*this).listeners_,
                    __wrap_iter::<*const *mut TestEventListener>::new_T_56(
                        vector_TestEventListener_ptr::begin(&raw mut (*this).listeners_)
                            .__Cr_op_add_isize_const_972f5(i as i32 as isize),
                    ),
                );
                return listener;
            }
            i = i.wrapping_add(1);
        }
        std::ptr::null_mut::<TestEventListener>()
    }

    pub unsafe fn OnTestProgramStart(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestProgramStart)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnEnvironmentsSetUpStart(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnEnvironmentsSetUpStart)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn OnTestCaseStart(this: *mut Self, parameter: *const TestSuite) {
        //  Legacy API is deprecated but still available

        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestCaseStart)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnTestSuiteStart(this: *mut Self, parameter: *const TestSuite) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestSuiteStart)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnTestStart(this: *mut Self, parameter: *const TestInfo) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestStart)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnTestDisabled(this: *mut Self, parameter: *const TestInfo) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestDisabled)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnTestPartResult(this: *mut Self, parameter: *const TestPartResult) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestPartResult)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnEnvironmentsTearDownStart(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnEnvironmentsTearDownStart)(this_1, parameter);
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnEnvironmentsSetUpEnd(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled_ {
            let mut i = vector_TestEventListener_ptr::size(&raw const (*this).listeners_);
            while i != 0 {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i.wrapping_sub(1));
                ((**(this_1 as *const *const TestEventListener_vtable)).OnEnvironmentsSetUpEnd)(this_1, parameter);
                i = i.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn OnEnvironmentsTearDownEnd(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled_ {
            let mut i = vector_TestEventListener_ptr::size(&raw const (*this).listeners_);
            while i != 0 {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i.wrapping_sub(1));
                ((**(this_1 as *const *const TestEventListener_vtable)).OnEnvironmentsTearDownEnd)(this_1, parameter);
                i = i.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn OnTestEnd(this: *mut Self, parameter: *const TestInfo) {
        if (*this).forwarding_enabled_ {
            let mut i = vector_TestEventListener_ptr::size(&raw const (*this).listeners_);
            while i != 0 {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i.wrapping_sub(1));
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestEnd)(this_1, parameter);
                i = i.wrapping_sub(1);
            }
        }
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn OnTestCaseEnd(this: *mut Self, parameter: *const TestSuite) {
        //  Legacy API is deprecated but still available

        if (*this).forwarding_enabled_ {
            let mut i = vector_TestEventListener_ptr::size(&raw const (*this).listeners_);
            while i != 0 {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i.wrapping_sub(1));
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestCaseEnd)(this_1, parameter);
                i = i.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn OnTestSuiteEnd(this: *mut Self, parameter: *const TestSuite) {
        if (*this).forwarding_enabled_ {
            let mut i = vector_TestEventListener_ptr::size(&raw const (*this).listeners_);
            while i != 0 {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i.wrapping_sub(1));
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestSuiteEnd)(this_1, parameter);
                i = i.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn OnTestProgramEnd(this: *mut Self, parameter: *const UnitTest) {
        if (*this).forwarding_enabled_ {
            let mut i = vector_TestEventListener_ptr::size(&raw const (*this).listeners_);
            while i != 0 {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i.wrapping_sub(1));
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestProgramEnd)(this_1, parameter);
                i = i.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn OnTestIterationStart(this: *mut Self, unit_test: *const UnitTest, iteration: i32) {
        if (*this).forwarding_enabled_ {
            let mut i: usize = 0;
            while i < vector_TestEventListener_ptr::size(&raw const (*this).listeners_) {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i);
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestIterationStart)(
                    this_1, unit_test, iteration,
                );
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn OnTestIterationEnd(this: *mut Self, unit_test: *const UnitTest, iteration: i32) {
        if (*this).forwarding_enabled_ {
            let mut i = vector_TestEventListener_ptr::size(&raw const (*this).listeners_);
            while i > 0 {
                let this_1 = *vector_TestEventListener_ptr::op_index(&raw mut (*this).listeners_, i.wrapping_sub(1));
                ((**(this_1 as *const *const TestEventListener_vtable)).OnTestIterationEnd)(
                    this_1, unit_test, iteration,
                );
                i = i.wrapping_sub(1);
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
    pub output_file_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XmlUnitTestResultPrinter_vtable {
    pub destroy: unsafe fn(*mut XmlUnitTestResultPrinter),
    pub delete: unsafe fn(*mut XmlUnitTestResultPrinter),
    pub OnTestProgramStart: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut XmlUnitTestResultPrinter, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut XmlUnitTestResultPrinter, *const UnitTest),
}

impl rt::Destroy for XmlUnitTestResultPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut XmlUnitTestResultPrinter) { XmlUnitTestResultPrinter::dtor(this) }
}

pub static XmlUnitTestResultPrinter_VTABLE: rt::Const<(rt::VTable<XmlUnitTestResultPrinter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: XmlUnitTestResultPrinter_vtable {
            destroy: XmlUnitTestResultPrinter::dtor,
            delete: |p0| unsafe {
                XmlUnitTestResultPrinter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestProgramStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationStart: |p0, p1, p2| unsafe {
                EmptyTestEventListener::OnTestIterationStart(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            OnEnvironmentsSetUpStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsSetUpEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestSuiteStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestStart: |p0, p1| unsafe { EmptyTestEventListener::OnTestStart(p0 as *mut EmptyTestEventListener, p1) },
            OnTestDisabled: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestDisabled(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestPartResult: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestPartResult(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestEnd: |p0, p1| unsafe { EmptyTestEventListener::OnTestEnd(p0 as *mut EmptyTestEventListener, p1) },
            OnTestSuiteEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationEnd: XmlUnitTestResultPrinter::OnTestIterationEnd,
            OnTestProgramEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestProgramEnd(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl XmlUnitTestResultPrinter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const XmlUnitTestResultPrinter_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).output_file_);
        EmptyTestEventListener::dtor(this as *mut EmptyTestEventListener);
    }

    /// Is c a whitespace character that is normalized to a space character
    /// when it appears in an XML attribute value?
    #[inline]
    pub unsafe fn IsNormalizableWhitespace(c: u8) -> bool { c == 9 || c == b'\n' || c == 13 }

    /// May c appear in a well-formed XML document?
    /// https://www.w3.org/TR/REC-xml/#charsets
    #[inline]
    pub unsafe fn IsValidXmlCharacter(c: u8) -> bool { Self::IsNormalizableWhitespace(c) || c >= 0x20 }

    /// Convenience wrapper around EscapeXml when str is an attribute value.
    #[inline]
    pub unsafe fn EscapeXmlAttribute(ret: *mut basic_string<i8>, str_: *const basic_string<i8>) {
        Self::EscapeXml(ret, str_, true);
    }

    /// Creates a new XmlUnitTestResultPrinter.
    pub unsafe fn ctor(this: *mut Self, output_file: *const i8) {
        *(this as *mut EmptyTestEventListener) = EmptyTestEventListener::new();
        (*this).base.base.vptr = &raw const XmlUnitTestResultPrinter_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::ctor_0(&raw mut (*this).output_file_, output_file, rt::zeroed!(allocator<i8>));
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).output_file_) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4082,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"XML output file may not be null".as_ptr(),
                );
            }
        }
    }

    /// Called after the unit test ends.
    pub unsafe fn OnTestIterationEnd(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        let xmlout = OpenFileForWriting(&raw const (*this).output_file_);
        rt::local!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Self::PrintXmlUnitTest((stream as *mut u8).add(16) as *mut ostream, unit_test);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::fprintf(
                xmlout,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    StringStreamToString(t_1.p(), stream);
                    t_1.live()
                })),
            );
        }
        fclose(xmlout);
    }

    pub unsafe fn ListTestsMatchingFilter(this: *mut Self, test_suites: *const vector_TestSuite_ptr) {
        let xmlout = OpenFileForWriting(&raw const (*this).output_file_);
        rt::local!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Self::PrintXmlTestsList((stream as *mut u8).add(16) as *mut ostream, test_suites);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::fprintf(
                xmlout,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    StringStreamToString(t_1.p(), stream);
                    t_1.live()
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
    pub unsafe fn EscapeXml(ret: *mut basic_string<i8>, str_: *const basic_string<i8>, is_attribute: bool) {
        rt::local!(m, Message);
        Message::ctor(m);
        let _m = rt::guard(m);
        let mut i: usize = 0;
        while i < <basic_string<i8>>::__Cr_size_const_a6eef(str_) {
            let ch = *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, i);
            match ch as u8 {
                b'<' => {
                    Message::op_shl_i8_array_ref::<5>(m, c"&lt;".as_ptr() as *const [i8; 5]);
                }
                b'>' => {
                    Message::op_shl_i8_array_ref::<5>(m, c"&gt;".as_ptr() as *const [i8; 5]);
                }
                b'&' => {
                    Message::op_shl_i8_array_ref::<6>(m, c"&amp;".as_ptr() as *const [i8; 6]);
                }
                b'\'' => {
                    if is_attribute {
                        Message::op_shl_i8_array_ref::<7>(m, c"&apos;".as_ptr() as *const [i8; 7]);
                    } else {
                        Message::testing_op_shl_i8_i8_ref_132_fc2ee(m, 39);
                    }
                }
                b'"' => {
                    if is_attribute {
                        Message::op_shl_i8_array_ref::<7>(m, c"&quot;".as_ptr() as *const [i8; 7]);
                    } else {
                        Message::testing_op_shl_i8_i8_ref_132_fc2ee(m, b'"' as i8);
                    }
                }
                _ => {
                    if Self::IsValidXmlCharacter(ch as u8) {
                        if is_attribute && Self::IsNormalizableWhitespace(ch as u8) {
                            {
                                rt::temp!(t_1, basic_string<i8>);
                                Message::op_shl_i8_array_ref::<2>(
                                    Message::op_shl_string(
                                        Message::op_shl_i8_array_ref::<4>(m, c"&#x".as_ptr() as *const [i8; 4]),
                                        {
                                            String_::FormatByte(t_1.p(), ch as u8);
                                            t_1.live()
                                        },
                                    ),
                                    c";".as_ptr() as *const [i8; 2],
                                );
                            }
                        } else {
                            Message::testing_op_shl_i8_i8_ref_132_fc2ee(m, ch);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        Message::GetString(ret, m);
    }

    /// Returns the given string with all characters invalid in XML removed.
    /// Returns the given string with all characters invalid in XML removed.
    /// Currently invalid characters are dropped from the string. An
    /// alternative is to replace them with certain characters such as . or ?.
    pub unsafe fn RemoveInvalidXmlCharacters(ret: *mut basic_string<i8>, str_: *const basic_string<i8>) {
        <basic_string<i8>>::ctor(ret);
        let _output = rt::guard(ret);
        <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, <basic_string<i8>>::__Cr_size_const_a6eef(str_));
        let mut it = <basic_string<i8>>::__Cr_begin_const_a7072(str_);
        while !__Cr_op_eq_T_T_1f82b::<i8>(it, <basic_string<i8>>::__Cr_end_const_83253(str_)) {
            if Self::IsValidXmlCharacter(*it.op_deref() as u8) {
                <basic_string<i8>>::push_back(ret, *it.op_deref());
            }
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut it);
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
pub unsafe fn FormatTimeInMillisAsSeconds(ret: *mut basic_string<i8>, ms: isize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    // For the exact N seconds, makes sure output has a trailing decimal point.
    // Sets precision so that we won't have many trailing zeros (e.g., 300 ms
    // will be just 0.3, 410 ms 0.41, and so on)
    ostream::__Cr_op_shl_fn_912af(
        op_shl___iom_t5_ref(
            ostream::__Cr_op_shl_fn_912af((ss as *mut u8).add(16) as *mut ostream, Some(fixed)),
            __Cr_setprecision_i32_62ece(if ms % 1000 == 0 {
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
    ostream::op_shl_f64((ss as *mut u8).add(16) as *mut ostream, ms as f64 * 1e-3);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PortableLocaltime(seconds: isize, out: *mut tm) -> bool {
    !localtime_r(&raw const seconds, out).is_null()
}

/// Converts the given epoch time in milliseconds to a date string in the ISO
/// 8601 format, without the timezone information.
pub unsafe fn FormatEpochTimeInMillisAsIso8601(ret: *mut basic_string<i8>, ms: isize) {
    let mut time_struct = rt::room!(tm);
    if !PortableLocaltime(ms / 1000, &raw mut time_struct) {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    // YYYY-MM-DDThh:mm:ss.sss
    {
        let mut t_19 = rt::room!(i32);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_18, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                    t_4.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_5.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                    t_6.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                            t_7.p(),
                                                            {
                                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(t_8.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_9.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(t_10.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_11.p(), {
                                                    StreamableToString_i32(t_12.p(), {
                                                        t_19 = time_struct.tm_year.wrapping_add(1900);
                                                        &raw const t_19
                                                    });
                                                    t_12.live()
                                                }, c"-".as_ptr());
                                                t_11.live()
                                            }, {
                                                String_::FormatIntWidth2(t_13.p(), time_struct.tm_mon.wrapping_add(1));
                                                t_13.live()
                                            });
                                            t_10.live()
                                        }, c"-".as_ptr());
                                        t_9.live()
                                    }, {
                                        String_::FormatIntWidth2(t_14.p(), time_struct.tm_mday);
                                        t_14.live()
                                    });
                                                                t_8.live()
                                                            },
                                                            c"T".as_ptr(),
                                                        );
                                                        t_7.live()
                                                    },
                                                    {
                                                        String_::FormatIntWidth2(t_15.p(), time_struct.tm_hour);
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
                                        String_::FormatIntWidth2(t_16.p(), time_struct.tm_min);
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
                        String_::FormatIntWidth2(t_17.p(), time_struct.tm_sec);
                        t_17.live()
                    },
                );
                t_2.live()
            },
            c".".as_ptr(),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
            String_::FormatIntWidthN(t_18.p(), (ms % 1000) as i32, 3);
            t_18.live()
        });
    }
}

impl XmlUnitTestResultPrinter {
    /// Streams an XML CDATA section, escaping invalid CDATA sequences as needed.
    pub unsafe fn OutputXmlCDataSection(stream: *mut ostream, data: *const i8) {
        let mut segment = data;
        op_shl_char_traits_i8_i8_ptr(stream, c"<![CDATA[".as_ptr());
        loop {
            let next_segment = strstr_i8_ptr_i8_ptr_28cc0(segment, c"]]>".as_ptr());
            if !next_segment.is_null() {
                ostream::write(stream, segment, rt::ptr_diff(next_segment, segment));
                op_shl_char_traits_i8_i8_ptr(stream, c"]]>]]&gt;<![CDATA[".as_ptr());
                segment = next_segment.add(3);
            } else {
                op_shl_char_traits_i8_i8_ptr(stream, segment);
                break;
            }
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"]]>".as_ptr());
    }

    /// Verifies that the given attribute belongs to the given element and
    /// streams the attribute as XML.
    pub unsafe fn OutputXmlAttribute(
        stream: *mut ostream,
        element_name: *const basic_string<i8>,
        name: *const basic_string<i8>,
        value: *const basic_string<i8>,
    ) {
        rt::local!(allowed_names, vector_string);
        GetReservedOutputAttributesForElement(allowed_names, element_name);
        let _allowed_names = rt::guard(allowed_names);
        if !IsTrue(!__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(
            find_583e(vector_string::begin_const(allowed_names), vector_string::end_const(allowed_names), name),
            vector_string::end_const(allowed_names),
        )) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4264,
                );
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".as_ptr()), c"Attribute ".as_ptr()), name), c" is not allowed for element <".as_ptr()), element_name), c">.".as_ptr());
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(stream, c" ".as_ptr()),
                            name,
                        ),
                        c"=\"".as_ptr(),
                    ),
                    {
                        Self::EscapeXmlAttribute(t_2.p(), value);
                        t_2.live()
                    },
                ),
                c"\"".as_ptr(),
            );
        }
    }

    /// Streams a test suite XML stanza containing the given test result.
    ///
    /// Requires: result.Failed()
    pub unsafe fn OutputXmlTestSuiteForTestResult(stream: *mut ostream, result: *const TestResult) {
        // Output the boilerplate for a minimal test suite with one test.
        op_shl_char_traits_i8_i8_ptr(stream, c"  <testsuite".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"NonTestSuiteFailure".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_4.live(),
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
            );
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_7.live(),
                {
                    <basic_string<i8>>::ctor_0(t_8.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_9.p(), c"1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_9.live()
                },
            );
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_10.live(),
                {
                    <basic_string<i8>>::ctor_0(t_11.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_11.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_12.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_12.live()
                },
            );
        }
        {
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_13.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_13.live(),
                {
                    <basic_string<i8>>::ctor_0(t_14.p(), c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_14.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_15.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_15.live()
                },
            );
        }
        {
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_16.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_16.live(),
                {
                    <basic_string<i8>>::ctor_0(t_17.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_17.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_18.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_18.live()
                },
            );
        }
        {
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_19.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_19.live(),
                {
                    <basic_string<i8>>::ctor_0(t_20.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_20.live()
                },
                {
                    FormatTimeInMillisAsSeconds(t_21.p(), TestResult::elapsed_time(result));
                    t_21.live()
                },
            );
        }
        {
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_24, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_22.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_22.live(),
                {
                    <basic_string<i8>>::ctor_0(t_23.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_23.live()
                },
                {
                    FormatEpochTimeInMillisAsIso8601(t_24.p(), TestResult::start_timestamp(result));
                    t_24.live()
                },
            );
        }
        op_shl_char_traits_i8_i8_ptr(stream, c">".as_ptr());
        Self::OutputXmlTestCaseForTestResult(stream, result);
        // Complete the test suite.
        op_shl_char_traits_i8_i8_ptr(stream, c"  </testsuite>\n".as_ptr());
    }

    /// Streams a test case XML stanza containing the given test result.
    ///
    /// Requires: result.Failed()
    pub unsafe fn OutputXmlTestCaseForTestResult(stream: *mut ostream, result: *const TestResult) {
        // Output the boilerplate for a minimal test case with a single test.
        op_shl_char_traits_i8_i8_ptr(stream, c"    <testcase".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_4.live(),
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"run".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
            );
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_7.live(),
                {
                    <basic_string<i8>>::ctor_0(t_8.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_9.p(), c"completed".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_9.live()
                },
            );
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_10.live(),
                {
                    <basic_string<i8>>::ctor_0(t_11.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_11.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_12.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_12.live()
                },
            );
        }
        {
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_13.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_13.live(),
                {
                    <basic_string<i8>>::ctor_0(t_14.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_14.live()
                },
                {
                    FormatTimeInMillisAsSeconds(t_15.p(), TestResult::elapsed_time(result));
                    t_15.live()
                },
            );
        }
        {
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_16.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(
                stream,
                t_16.live(),
                {
                    <basic_string<i8>>::ctor_0(t_17.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_17.live()
                },
                {
                    FormatEpochTimeInMillisAsIso8601(t_18.p(), TestResult::start_timestamp(result));
                    t_18.live()
                },
            );
        }
        // Output the actual test result.
        Self::OutputXmlTestResult(stream, result);
    }

    /// Streams an XML representation of a TestInfo object.
    /// Prints an XML representation of a TestInfo object.
    pub unsafe fn OutputXmlTestInfo(stream: *mut ostream, test_suite_name: *const i8, test_info: *const TestInfo) {
        let result = TestInfo::result(test_info);
        rt::local!(kTestsuite, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuite, c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuite = rt::guard(kTestsuite);
        if TestInfo::is_in_another_shard(test_info) {
            return;
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"    <testcase".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_1.live(), {
                <basic_string<i8>>::ctor_0(t_2.p(), TestInfo::name(test_info), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        if !TestInfo::value_param(test_info).is_null() {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), c"value_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_3.live(), {
                    <basic_string<i8>>::ctor_0(t_4.p(), TestInfo::value_param(test_info), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
        }
        if !TestInfo::type_param(test_info).is_null() {
            {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"type_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_5.live(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), TestInfo::type_param(test_info), rt::zeroed!(allocator<i8>));
                    t_6.live()
                });
            }
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"file".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_7.live(), {
                <basic_string<i8>>::ctor_0(t_8.p(), TestInfo::file(test_info), rt::zeroed!(allocator<i8>));
                t_8.live()
            });
        }
        {
            rt::temp!(t_9, basic_string<i8>);
            let mut t_11 = rt::room!(i32);
            rt::temp!(t_10, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_9.p(), c"line".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_9.live(), {
                StreamableToString_i32(t_10.p(), {
                    t_11 = TestInfo::line(test_info);
                    &raw const t_11
                });
                t_10.live()
            });
        }
        if *FLAGS_gtest_list_tests.p() {
            op_shl_char_traits_i8_i8_ptr(stream, c" />\n".as_ptr());
            return;
        }
        {
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_12.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_12.live(), {
                <basic_string<i8>>::ctor_0(
                    t_13.p(),
                    if TestInfo::should_run(test_info) { c"run".as_ptr() } else { c"notrun".as_ptr() },
                    rt::zeroed!(allocator<i8>),
                );
                t_13.live()
            });
        }
        {
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_14.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_14.live(), {
                <basic_string<i8>>::ctor_0(
                    t_15.p(),
                    if TestInfo::should_run(test_info) {
                        if TestResult::Skipped(result) { c"skipped".as_ptr() } else { c"completed".as_ptr() }
                    } else {
                        c"suppressed".as_ptr()
                    },
                    rt::zeroed!(allocator<i8>),
                );
                t_15.live()
            });
        }
        {
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_16.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_16.live(), {
                FormatTimeInMillisAsSeconds(t_17.p(), TestResult::elapsed_time(result));
                t_17.live()
            });
        }
        {
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_18.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_18.live(), {
                FormatEpochTimeInMillisAsIso8601(t_19.p(), TestResult::start_timestamp(result));
                t_19.live()
            });
        }
        {
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_20.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_20.live(), {
                <basic_string<i8>>::ctor_0(t_21.p(), test_suite_name, rt::zeroed!(allocator<i8>));
                t_21.live()
            });
        }
        Self::OutputXmlTestResult(stream, result);
    }

    /// Streams an XML representation of a TestResult object.
    pub unsafe fn OutputXmlTestResult(stream: *mut ostream, result: *const TestResult) {
        let mut failures: i32 = 0;
        let mut skips: i32 = 0;
        let mut i: i32 = 0;
        while i < TestResult::total_part_count(result) {
            let part = TestResult::GetTestPartResult(result, i);
            if TestPartResult::failed(part) {
                failures = failures.wrapping_add(1);
                if failures == 1 && skips == 0 {
                    op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
                }
                rt::local!(location, basic_string<i8>);
                FormatCompilerIndependentFileLocation(
                    location,
                    TestPartResult::file_name(part),
                    TestPartResult::line_number(part),
                );
                let _location = rt::guard(location);
                let mut summary = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), location, c"\n".as_ptr());
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut summary,
                        t_1.live(),
                        TestPartResult::summary(part),
                    );
                }
                let _summary = rt::guard(&raw mut summary);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(stream, c"      <failure message=\"".as_ptr()),
                            {
                                Self::EscapeXmlAttribute(t_2.p(), &raw const summary);
                                t_2.live()
                            },
                        ),
                        c"\" type=\"\">".as_ptr(),
                    );
                }
                let mut detail = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_3, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_3.p(), location, c"\n".as_ptr());
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut detail,
                        t_3.live(),
                        TestPartResult::message(part),
                    );
                }
                let _detail = rt::guard(&raw mut detail);
                {
                    rt::temp!(t_4, basic_string<i8>);
                    Self::RemoveInvalidXmlCharacters(t_4.p(), &raw const detail);
                    Self::OutputXmlCDataSection(stream, <basic_string<i8>>::__Cr_c_str_const_e0295(t_4.live()));
                }
                op_shl_char_traits_i8_i8_ptr(stream, c"</failure>\n".as_ptr());
            } else if TestPartResult::skipped(part) {
                skips = skips.wrapping_add(1);
                if skips == 1 && failures == 0 {
                    op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
                }
                rt::local!(location, basic_string<i8>);
                FormatCompilerIndependentFileLocation(
                    location,
                    TestPartResult::file_name(part),
                    TestPartResult::line_number(part),
                );
                let _location_2 = rt::guard(location);
                let mut summary = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_5, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_5.p(), location, c"\n".as_ptr());
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut summary,
                        t_5.live(),
                        TestPartResult::summary(part),
                    );
                }
                let _summary_2 = rt::guard(&raw mut summary);
                {
                    rt::temp!(t_6, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(stream, c"      <skipped message=\"".as_ptr()),
                            {
                                Self::EscapeXmlAttribute(t_6.p(), &raw const summary);
                                t_6.live()
                            },
                        ),
                        c"\">".as_ptr(),
                    );
                }
                let mut detail = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_7, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_7.p(), location, c"\n".as_ptr());
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut detail,
                        t_7.live(),
                        TestPartResult::message(part),
                    );
                }
                let _detail_2 = rt::guard(&raw mut detail);
                {
                    rt::temp!(t_8, basic_string<i8>);
                    Self::RemoveInvalidXmlCharacters(t_8.p(), &raw const detail);
                    Self::OutputXmlCDataSection(stream, <basic_string<i8>>::__Cr_c_str_const_e0295(t_8.live()));
                }
                op_shl_char_traits_i8_i8_ptr(stream, c"</skipped>\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
        if failures == 0 && skips == 0 && TestResult::test_property_count(result) == 0 {
            op_shl_char_traits_i8_i8_ptr(stream, c" />\n".as_ptr());
        } else {
            if failures == 0 && skips == 0 {
                op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
            }
            {
                rt::temp!(t_9, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_9.p(), /* indent= */ c"      ".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlTestProperties(stream, result, t_9.live());
            }
            op_shl_char_traits_i8_i8_ptr(stream, c"    </testcase>\n".as_ptr());
        }
    }

    /// Prints an XML representation of a TestSuite object
    pub unsafe fn PrintXmlTestSuite(stream: *mut ostream, test_suite: *const TestSuite) {
        rt::local!(kTestsuite, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuite, c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuite = rt::guard(kTestsuite);
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"  <".as_ptr()), kTestsuite);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_1.live(), {
                <basic_string<i8>>::ctor_0(t_2.p(), TestSuite::name(test_suite), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            let mut t_5 = rt::room!(i32);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuite, t_3.live(), {
                StreamableToString_i32(t_4.p(), {
                    t_5 = TestSuite::reportable_test_count(test_suite);
                    &raw const t_5
                });
                t_4.live()
            });
        }
        if !*FLAGS_gtest_list_tests.p() {
            {
                rt::temp!(t_6, basic_string<i8>);
                let mut t_8 = rt::room!(i32);
                rt::temp!(t_7, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_6.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_6.live(), {
                    StreamableToString_i32(t_7.p(), {
                        t_8 = TestSuite::failed_test_count(test_suite);
                        &raw const t_8
                    });
                    t_7.live()
                });
            }
            {
                rt::temp!(t_9, basic_string<i8>);
                let mut t_11 = rt::room!(i32);
                rt::temp!(t_10, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_9.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_9.live(), {
                    StreamableToString_i32(t_10.p(), {
                        t_11 = TestSuite::reportable_disabled_test_count(test_suite);
                        &raw const t_11
                    });
                    t_10.live()
                });
            }
            {
                rt::temp!(t_12, basic_string<i8>);
                let mut t_14 = rt::room!(i32);
                rt::temp!(t_13, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_12.p(), c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_12.live(), {
                    StreamableToString_i32(t_13.p(), {
                        t_14 = TestSuite::skipped_test_count(test_suite);
                        &raw const t_14
                    });
                    t_13.live()
                });
            }
            {
                rt::temp!(t_15, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_15.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_15.live(), {
                    <basic_string<i8>>::ctor_0(t_16.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_16.live()
                });
            }
            {
                rt::temp!(t_17, basic_string<i8>);
                rt::temp!(t_18, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_17.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_17.live(), {
                    FormatTimeInMillisAsSeconds(t_18.p(), TestSuite::elapsed_time(test_suite));
                    t_18.live()
                });
            }
            {
                rt::temp!(t_19, basic_string<i8>);
                rt::temp!(t_20, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_19.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuite, t_19.live(), {
                    FormatEpochTimeInMillisAsIso8601(t_20.p(), TestSuite::start_timestamp(test_suite));
                    t_20.live()
                });
            }
        }
        op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
        {
            rt::temp!(t_21, basic_string<i8>);
            Self::OutputXmlTestProperties(stream, TestSuite::ad_hoc_test_result(test_suite), {
                <basic_string<i8>>::ctor_0(t_21.p(), /* indent= */ c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_21.live()
            });
        }
        let mut i: i32 = 0;
        while i < TestSuite::total_test_count(test_suite) {
            if TestInfo::is_reportable(TestSuite::GetTestInfo(test_suite, i)) {
                Self::OutputXmlTestInfo(stream, TestSuite::name(test_suite), TestSuite::GetTestInfo(test_suite, i));
            }
            i = i.wrapping_add(1);
        }
        if TestResult::Failed(TestSuite::ad_hoc_test_result(test_suite)) {
            Self::OutputXmlTestCaseForTestResult(stream, TestSuite::ad_hoc_test_result(test_suite));
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"  </".as_ptr()), kTestsuite),
            c">\n".as_ptr(),
        );
    }

    /// Prints an XML summary of unit_test to output stream out.
    pub unsafe fn PrintXmlUnitTest(stream: *mut ostream, unit_test: *const UnitTest) {
        rt::local!(kTestsuites, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuites, c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuites = rt::guard(kTestsuites);
        op_shl_char_traits_i8_i8_ptr(stream, c"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".as_ptr());
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"<".as_ptr()), kTestsuites);
        {
            rt::temp!(t_1, basic_string<i8>);
            let mut t_3 = rt::room!(i32);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_1.live(), {
                StreamableToString_i32(t_2.p(), {
                    t_3 = UnitTest::reportable_test_count(unit_test);
                    &raw const t_3
                });
                t_2.live()
            });
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            let mut t_6 = rt::room!(i32);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_4.live(), {
                StreamableToString_i32(t_5.p(), {
                    t_6 = UnitTest::failed_test_count(unit_test);
                    &raw const t_6
                });
                t_5.live()
            });
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            let mut t_9 = rt::room!(i32);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_7.live(), {
                StreamableToString_i32(t_8.p(), {
                    t_9 = UnitTest::reportable_disabled_test_count(unit_test);
                    &raw const t_9
                });
                t_8.live()
            });
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_10.live(), {
                <basic_string<i8>>::ctor_0(t_11.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                t_11.live()
            });
        }
        {
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_12.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_12.live(), {
                FormatTimeInMillisAsSeconds(t_13.p(), UnitTest::elapsed_time(unit_test));
                t_13.live()
            });
        }
        {
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_14.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_14.live(), {
                FormatEpochTimeInMillisAsIso8601(t_15.p(), UnitTest::start_timestamp(unit_test));
                t_15.live()
            });
        }
        if *FLAGS_gtest_shuffle.p() {
            {
                rt::temp!(t_16, basic_string<i8>);
                let mut t_18 = rt::room!(i32);
                rt::temp!(t_17, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_16.p(), c"random_seed".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputXmlAttribute(stream, kTestsuites, t_16.live(), {
                    StreamableToString_i32(t_17.p(), {
                        t_18 = UnitTest::random_seed(unit_test);
                        &raw const t_18
                    });
                    t_17.live()
                });
            }
        }
        {
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_19.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_19.live(), {
                <basic_string<i8>>::ctor_0(t_20.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                t_20.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
        {
            rt::temp!(t_21, basic_string<i8>);
            Self::OutputXmlTestProperties(stream, UnitTest::ad_hoc_test_result(unit_test), {
                <basic_string<i8>>::ctor_0(t_21.p(), /* indent= */ c"  ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_21.live()
            });
        }
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            if TestSuite::reportable_test_count(UnitTest::GetTestSuite(unit_test, i)) > 0 {
                Self::PrintXmlTestSuite(stream, UnitTest::GetTestSuite(unit_test, i));
            }
            i = i.wrapping_add(1);
        }
        // If there was a test failure outside of one of the test suites (like in a
        // test environment) include that in the output.
        if TestResult::Failed(UnitTest::ad_hoc_test_result(unit_test)) {
            Self::OutputXmlTestSuiteForTestResult(stream, UnitTest::ad_hoc_test_result(unit_test));
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"</".as_ptr()), kTestsuites),
            c">\n".as_ptr(),
        );
    }

    /// Prints an XML summary of all unit tests.
    pub unsafe fn PrintXmlTestsList(stream: *mut ostream, test_suites: *const vector_TestSuite_ptr) {
        rt::local!(kTestsuites, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuites, c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuites = rt::guard(kTestsuites);
        op_shl_char_traits_i8_i8_ptr(stream, c"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".as_ptr());
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"<".as_ptr()), kTestsuites);
        let mut total_tests: i32 = 0;
        for test_suite in rt::values(
            vector_TestSuite_ptr::begin_const(test_suites).__i_,
            vector_TestSuite_ptr::end_const(test_suites).__i_,
        ) {
            total_tests = total_tests.wrapping_add(TestSuite::total_test_count(test_suite));
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_1.live(), {
                StreamableToString_i32(t_2.p(), &raw const total_tests);
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputXmlAttribute(stream, kTestsuites, t_3.live(), {
                <basic_string<i8>>::ctor_0(t_4.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(stream, c">\n".as_ptr());
        for test_suite in rt::values(
            vector_TestSuite_ptr::begin_const(test_suites).__i_,
            vector_TestSuite_ptr::end_const(test_suites).__i_,
        ) {
            Self::PrintXmlTestSuite(stream, test_suite);
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"</".as_ptr()), kTestsuites),
            c">\n".as_ptr(),
        );
    }

    /// Streams an XML representation of the test properties of a TestResult
    /// object.
    pub unsafe fn OutputXmlTestProperties(
        stream: *mut ostream,
        result: *const TestResult,
        indent: *const basic_string<i8>,
    ) {
        rt::local!(kProperties, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kProperties, c"properties".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kProperties = rt::guard(kProperties);
        rt::local!(kProperty, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kProperty, c"property".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kProperty = rt::guard(kProperty);
        if TestResult::test_property_count(result) <= 0 {
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, indent), c"<".as_ptr()),
                kProperties,
            ),
            c">\n".as_ptr(),
        );
        let mut i: i32 = 0;
        while i < TestResult::test_property_count(result) {
            let property = TestResult::GetTestProperty(result, i);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, indent), c"  <".as_ptr()),
                kProperty,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(stream, c" name=\"".as_ptr()),
                        {
                            Self::EscapeXmlAttribute(t_1.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_2.p(),
                                    TestProperty::key(property),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            });
                            t_1.live()
                        },
                    ),
                    c"\"".as_ptr(),
                );
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(stream, c" value=\"".as_ptr()),
                        {
                            Self::EscapeXmlAttribute(t_3.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_4.p(),
                                    TestProperty::value(property),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            });
                            t_3.live()
                        },
                    ),
                    c"\"".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(stream, c"/>\n".as_ptr());
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, indent), c"</".as_ptr()),
                kProperties,
            ),
            c">\n".as_ptr(),
        );
    }
}

// End XmlUnitTestResultPrinter

/// This class generates an JSON output file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonUnitTestResultPrinter {
    pub base: EmptyTestEventListener,
    /// The output file.
    pub output_file_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonUnitTestResultPrinter_vtable {
    pub destroy: unsafe fn(*mut JsonUnitTestResultPrinter),
    pub delete: unsafe fn(*mut JsonUnitTestResultPrinter),
    pub OnTestProgramStart: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut JsonUnitTestResultPrinter, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut JsonUnitTestResultPrinter, *const UnitTest),
}

impl rt::Destroy for JsonUnitTestResultPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonUnitTestResultPrinter) { JsonUnitTestResultPrinter::dtor(this) }
}

pub static JsonUnitTestResultPrinter_VTABLE: rt::Const<(rt::VTable<JsonUnitTestResultPrinter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonUnitTestResultPrinter_vtable {
            destroy: JsonUnitTestResultPrinter::dtor,
            delete: |p0| unsafe {
                JsonUnitTestResultPrinter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestProgramStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationStart: |p0, p1, p2| unsafe {
                EmptyTestEventListener::OnTestIterationStart(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            OnEnvironmentsSetUpStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsSetUpEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestSuiteStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestStart: |p0, p1| unsafe { EmptyTestEventListener::OnTestStart(p0 as *mut EmptyTestEventListener, p1) },
            OnTestDisabled: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestDisabled(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestPartResult: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestPartResult(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestEnd: |p0, p1| unsafe { EmptyTestEventListener::OnTestEnd(p0 as *mut EmptyTestEventListener, p1) },
            OnTestSuiteEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationEnd: JsonUnitTestResultPrinter::OnTestIterationEnd,
            OnTestProgramEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestProgramEnd(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl JsonUnitTestResultPrinter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const JsonUnitTestResultPrinter_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).output_file_);
        EmptyTestEventListener::dtor(this as *mut EmptyTestEventListener);
    }

    /// Creates a new JsonUnitTestResultPrinter.
    pub unsafe fn ctor(this: *mut Self, output_file: *const i8) {
        *(this as *mut EmptyTestEventListener) = EmptyTestEventListener::new();
        (*this).base.base.vptr = &raw const JsonUnitTestResultPrinter_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::ctor_0(&raw mut (*this).output_file_, output_file, rt::zeroed!(allocator<i8>));
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).output_file_) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4610,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"JSON output file may not be null".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn OnTestIterationEnd(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        let jsonout = OpenFileForWriting(&raw const (*this).output_file_);
        rt::local!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Self::PrintJsonUnitTest((stream as *mut u8).add(16) as *mut ostream, unit_test);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::fprintf(
                jsonout,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    StringStreamToString(t_1.p(), stream);
                    t_1.live()
                })),
            );
        }
        fclose(jsonout);
    }

    /// Returns an JSON-escaped copy of the input string str.
    pub unsafe fn EscapeJson(ret: *mut basic_string<i8>, str_: *const basic_string<i8>) {
        rt::local!(m, Message);
        Message::ctor(m);
        let _m = rt::guard(m);
        let mut i: usize = 0;
        while i < <basic_string<i8>>::__Cr_size_const_a6eef(str_) {
            let ch = *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, i);
            match ch as u8 {
                b'\\' | b'"' | b'/' => {
                    Message::testing_op_shl_i8_i8_ref_132_fc2ee(Message::testing_op_shl_i8_i8_ref_132_fc2ee(m, 92), ch);
                }
                8 => {
                    Message::op_shl_i8_array_ref::<3>(m, c"\\b".as_ptr() as *const [i8; 3]);
                }
                b'\t' => {
                    Message::op_shl_i8_array_ref::<3>(m, c"\\t".as_ptr() as *const [i8; 3]);
                }
                b'\n' => {
                    Message::op_shl_i8_array_ref::<3>(m, c"\\n".as_ptr() as *const [i8; 3]);
                }
                12 => {
                    Message::op_shl_i8_array_ref::<3>(m, c"\\f".as_ptr() as *const [i8; 3]);
                }
                b'\r' => {
                    Message::op_shl_i8_array_ref::<3>(m, c"\\r".as_ptr() as *const [i8; 3]);
                }
                _ => {
                    if (ch as u8) < b' ' || ch == 127 {
                        {
                            rt::temp!(t_1, basic_string<i8>);
                            Message::op_shl_string(
                                Message::op_shl_i8_array_ref::<5>(m, c"\\u00".as_ptr() as *const [i8; 5]),
                                {
                                    String_::FormatByte(t_1.p(), ch as u8);
                                    t_1.live()
                                },
                            );
                        }
                    } else {
                        Message::testing_op_shl_i8_i8_ref_132_fc2ee(m, ch);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        Message::GetString(ret, m);
    }
}

// The following routines generate an JSON representation of a UnitTest
// object.

/// Formats the given time in milliseconds as seconds.
pub unsafe fn FormatTimeInMillisAsDuration(ret: *mut basic_string<i8>, ms: isize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_f64((ss as *mut u8).add(16) as *mut ostream, ms as f64 * 1e-3),
        c"s".as_ptr(),
    );
    stringstream::str__const(ret, ss);
}

/// Converts the given epoch time in milliseconds to a date string in the
/// RFC3339 format, without the timezone information.
pub unsafe fn FormatEpochTimeInMillisAsRFC3339(ret: *mut basic_string<i8>, ms: isize) {
    let mut time_struct = rt::room!(tm);
    if !PortableLocaltime(ms / 1000, &raw mut time_struct) {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    // YYYY-MM-DDThh:mm:ss
    {
        let mut t_17 = rt::room!(i32);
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
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_4.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                            t_5.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_6.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(t_7.p(), {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_8.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(t_9.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_10.p(), {
                                                StreamableToString_i32(t_11.p(), {
                                                    t_17 = time_struct.tm_year.wrapping_add(1900);
                                                    &raw const t_17
                                                });
                                                t_11.live()
                                            }, c"-".as_ptr());
                                            t_10.live()
                                        }, {
                                            String_::FormatIntWidth2(t_12.p(), time_struct.tm_mon.wrapping_add(1));
                                            t_12.live()
                                        });
                                        t_9.live()
                                    }, c"-".as_ptr());
                                    t_8.live()
                                }, {
                                    String_::FormatIntWidth2(t_13.p(), time_struct.tm_mday);
                                    t_13.live()
                                });
                                                        t_7.live()
                                                    },
                                                    c"T".as_ptr(),
                                                );
                                                t_6.live()
                                            },
                                            {
                                                String_::FormatIntWidth2(t_14.p(), time_struct.tm_hour);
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
                                String_::FormatIntWidth2(t_15.p(), time_struct.tm_min);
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
                String_::FormatIntWidth2(t_16.p(), time_struct.tm_sec);
                t_16.live()
            },
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"Z".as_ptr());
    }
}

#[inline]
pub unsafe fn Indent(ret: *mut basic_string<i8>, width: usize) {
    <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(ret, width, b' ' as i8, rt::zeroed!(allocator<i8>));
}

impl JsonUnitTestResultPrinter {
    /// Verifies that the given attribute belongs to the given element and
    /// streams the attribute as JSON.
    pub unsafe fn OutputJsonKey_string_ref(
        stream: *mut ostream,
        element_name: *const basic_string<i8>,
        name: *const basic_string<i8>,
        value: *const basic_string<i8>,
        indent: *const basic_string<i8>,
        comma: bool,
    ) {
        rt::local!(allowed_names, vector_string);
        GetReservedOutputAttributesForElement(allowed_names, element_name);
        let _allowed_names = rt::guard(allowed_names);
        if !IsTrue(!__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(
            find_583e(vector_string::begin_const(allowed_names), vector_string::end_const(allowed_names), name),
            vector_string::end_const(allowed_names),
        )) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4702,
                );
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".as_ptr()), c"Key \"".as_ptr()), name), c"\" is not allowed for value \"".as_ptr()), element_name), c"\".".as_ptr());
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(stream, indent),
                                c"\"".as_ptr(),
                            ),
                            name,
                        ),
                        c"\": \"".as_ptr(),
                    ),
                    {
                        Self::EscapeJson(t_2.p(), value);
                        t_2.live()
                    },
                ),
                c"\"".as_ptr(),
            );
        }
        if comma {
            op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
        }
    }

    pub unsafe fn OutputJsonKey(
        stream: *mut ostream,
        element_name: *const basic_string<i8>,
        name: *const basic_string<i8>,
        value: i32,
        indent: *const basic_string<i8>,
        comma: bool,
    ) {
        rt::local!(allowed_names, vector_string);
        GetReservedOutputAttributesForElement(allowed_names, element_name);
        let _allowed_names = rt::guard(allowed_names);
        if !IsTrue(!__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(
            find_583e(vector_string::begin_const(allowed_names), vector_string::end_const(allowed_names), name),
            vector_string::end_const(allowed_names),
        )) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    4717,
                );
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition std::find(allowed_names.begin(), allowed_names.end(), name) != allowed_names.end() failed. ".as_ptr()), c"Key \"".as_ptr()), name), c"\" is not allowed for value \"".as_ptr()), element_name), c"\".".as_ptr());
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(stream, indent),
                            c"\"".as_ptr(),
                        ),
                        name,
                    ),
                    c"\": ".as_ptr(),
                ),
                {
                    StreamableToString_i32(t_2.p(), &raw const value);
                    t_2.live()
                },
            );
        }
        if comma {
            op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
        }
    }

    /// Streams a test suite JSON stanza containing the given test result.
    ///
    /// Requires: result.Failed()
    pub unsafe fn OutputJsonTestSuiteForTestResult(stream: *mut ostream, result: *const TestResult) {
        // Output the boilerplate for a new test suite.
        {
            rt::temp!(t_1, basic_string<i8>);
            Indent(t_1.p(), 4);
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, t_1.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                t_2.live(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_4.p(), c"NonTestSuiteFailure".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                {
                    Indent(t_5.p(), 6);
                    t_5.live()
                },
                true,
            );
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_6.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(
                stream,
                t_6.live(),
                {
                    <basic_string<i8>>::ctor_0(t_7.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                },
                1,
                {
                    Indent(t_8.p(), 6);
                    t_8.live()
                },
                true,
            );
        }
        if !*FLAGS_gtest_list_tests.p() {
            {
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_10, basic_string<i8>);
                rt::temp!(t_11, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_9.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(
                    stream,
                    t_9.live(),
                    {
                        <basic_string<i8>>::ctor_0(t_10.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_10.live()
                    },
                    1,
                    {
                        Indent(t_11.p(), 6);
                        t_11.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_13, basic_string<i8>);
                rt::temp!(t_14, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_12.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(
                    stream,
                    t_12.live(),
                    {
                        <basic_string<i8>>::ctor_0(t_13.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_13.live()
                    },
                    0,
                    {
                        Indent(t_14.p(), 6);
                        t_14.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t_15, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_17, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_15.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(
                    stream,
                    t_15.live(),
                    {
                        <basic_string<i8>>::ctor_0(t_16.p(), c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_16.live()
                    },
                    0,
                    {
                        Indent(t_17.p(), 6);
                        t_17.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t_18, basic_string<i8>);
                rt::temp!(t_19, basic_string<i8>);
                rt::temp!(t_20, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_18.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(
                    stream,
                    t_18.live(),
                    {
                        <basic_string<i8>>::ctor_0(t_19.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_19.live()
                    },
                    0,
                    {
                        Indent(t_20.p(), 6);
                        t_20.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t_21, basic_string<i8>);
                rt::temp!(t_22, basic_string<i8>);
                rt::temp!(t_23, basic_string<i8>);
                rt::temp!(t_24, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_21.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey_string_ref(
                    stream,
                    t_21.live(),
                    {
                        <basic_string<i8>>::ctor_0(t_22.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_22.live()
                    },
                    {
                        FormatTimeInMillisAsDuration(t_23.p(), TestResult::elapsed_time(result));
                        t_23.live()
                    },
                    {
                        Indent(t_24.p(), 6);
                        t_24.live()
                    },
                    true,
                );
            }
            {
                rt::temp!(t_25, basic_string<i8>);
                rt::temp!(t_26, basic_string<i8>);
                rt::temp!(t_27, basic_string<i8>);
                rt::temp!(t_28, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_25.p(), c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey_string_ref(
                    stream,
                    t_25.live(),
                    {
                        <basic_string<i8>>::ctor_0(t_26.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_26.live()
                    },
                    {
                        FormatEpochTimeInMillisAsRFC3339(t_27.p(), TestResult::start_timestamp(result));
                        t_27.live()
                    },
                    {
                        Indent(t_28.p(), 6);
                        t_28.live()
                    },
                    true,
                );
            }
        }
        {
            rt::temp!(t_29, basic_string<i8>);
            Indent(t_29.p(), 6);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(stream, t_29.live()),
                c"\"testsuite\": [\n".as_ptr(),
            );
        }
        Self::OutputJsonTestCaseForTestResult(stream, result);
        // Finish the test suite.
        {
            rt::temp!(t_30, basic_string<i8>);
            rt::temp!(t_31, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()), {
                            Indent(t_30.p(), 6);
                            t_30.live()
                        }),
                        c"]\n".as_ptr(),
                    ),
                    {
                        Indent(t_31.p(), 4);
                        t_31.live()
                    },
                ),
                c"}".as_ptr(),
            );
        }
    }

    /// Streams a test case JSON stanza containing the given test result.
    ///
    /// Requires: result.Failed()
    pub unsafe fn OutputJsonTestCaseForTestResult(stream: *mut ostream, result: *const TestResult) {
        // Output the boilerplate for a new test case.
        {
            rt::temp!(t_1, basic_string<i8>);
            Indent(t_1.p(), 8);
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, t_1.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                t_2.live(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                {
                    Indent(t_5.p(), 10);
                    t_5.live()
                },
                true,
            );
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_6.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                t_6.live(),
                {
                    <basic_string<i8>>::ctor_0(t_7.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_8.p(), c"RUN".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                },
                {
                    Indent(t_9.p(), 10);
                    t_9.live()
                },
                true,
            );
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                t_10.live(),
                {
                    <basic_string<i8>>::ctor_0(t_11.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_11.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_12.p(), c"COMPLETED".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_12.live()
                },
                {
                    Indent(t_13.p(), 10);
                    t_13.live()
                },
                true,
            );
        }
        {
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_14.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                t_14.live(),
                {
                    <basic_string<i8>>::ctor_0(t_15.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_15.live()
                },
                {
                    FormatEpochTimeInMillisAsRFC3339(t_16.p(), TestResult::start_timestamp(result));
                    t_16.live()
                },
                {
                    Indent(t_17.p(), 10);
                    t_17.live()
                },
                true,
            );
        }
        {
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_18.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                t_18.live(),
                {
                    <basic_string<i8>>::ctor_0(t_19.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_19.live()
                },
                {
                    FormatTimeInMillisAsDuration(t_20.p(), TestResult::elapsed_time(result));
                    t_20.live()
                },
                {
                    Indent(t_21.p(), 10);
                    t_21.live()
                },
                true,
            );
        }
        {
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_24, basic_string<i8>);
            rt::temp!(t_25, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_22.p(), c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                t_22.live(),
                {
                    <basic_string<i8>>::ctor_0(t_23.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_23.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_24.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_24.live()
                },
                {
                    Indent(t_25.p(), 10);
                    t_25.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_27, basic_string<i8>);
            rt::temp!(t_26, basic_string<i8>);
            Self::TestPropertiesAsJson(t_26.p(), result, {
                Indent(t_27.p(), 10);
                t_27.live()
            });
            op_shl_i8_char_traits_i8_allocator_i8(stream, t_26.live());
        }
        // Output the actual test result.
        Self::OutputJsonTestResult(stream, result);
    }

    /// Streams a JSON representation of a TestInfo object.
    /// Prints a JSON representation of a TestInfo object.
    pub unsafe fn OutputJsonTestInfo(stream: *mut ostream, test_suite_name: *const i8, test_info: *const TestInfo) {
        let result = TestInfo::result(test_info);
        rt::local!(kTestsuite, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuite, c"testcase".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuite = rt::guard(kTestsuite);
        let mut kIndent = rt::room!(basic_string<i8>);
        Indent(&raw mut kIndent, 10);
        let _kIndent = rt::guard(&raw mut kIndent);
        {
            rt::temp!(t_1, basic_string<i8>);
            Indent(t_1.p(), 8);
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, t_1.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_2.live(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), TestInfo::name(test_info), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const kIndent,
                true,
            );
        }
        if !TestInfo::value_param(test_info).is_null() {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_4.p(), c"value_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey_string_ref(
                    stream,
                    kTestsuite,
                    t_4.live(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_5.p(),
                            TestInfo::value_param(test_info),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_5.live()
                    },
                    &raw const kIndent,
                    true,
                );
            }
        }
        if !TestInfo::type_param(test_info).is_null() {
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_6.p(), c"type_param".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey_string_ref(
                    stream,
                    kTestsuite,
                    t_6.live(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_7.p(),
                            TestInfo::type_param(test_info),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_7.live()
                    },
                    &raw const kIndent,
                    true,
                );
            }
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_8.p(), c"file".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_8.live(),
                {
                    <basic_string<i8>>::ctor_0(t_9.p(), TestInfo::file(test_info), rt::zeroed!(allocator<i8>));
                    t_9.live()
                },
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), c"line".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(stream, kTestsuite, t_10.live(), TestInfo::line(test_info), &raw const kIndent, false);
        }
        if *FLAGS_gtest_list_tests.p() {
            {
                rt::temp!(t_11, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()), {
                        Indent(t_11.p(), 8);
                        t_11.live()
                    }),
                    c"}".as_ptr(),
                );
            }
            return;
        } else {
            op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
        }
        {
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_12.p(), c"status".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_12.live(),
                {
                    <basic_string<i8>>::ctor_0(
                        t_13.p(),
                        if TestInfo::should_run(test_info) { c"RUN".as_ptr() } else { c"NOTRUN".as_ptr() },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_13.live()
                },
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_14.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_14.live(),
                {
                    <basic_string<i8>>::ctor_0(
                        t_15.p(),
                        if TestInfo::should_run(test_info) {
                            if TestResult::Skipped(result) { c"SKIPPED".as_ptr() } else { c"COMPLETED".as_ptr() }
                        } else {
                            c"SUPPRESSED".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_15.live()
                },
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_16.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_16.live(),
                {
                    FormatEpochTimeInMillisAsRFC3339(t_17.p(), TestResult::start_timestamp(result));
                    t_17.live()
                },
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_18.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_18.live(),
                {
                    FormatTimeInMillisAsDuration(t_19.p(), TestResult::elapsed_time(result));
                    t_19.live()
                },
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_20.p(), c"classname".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_20.live(),
                {
                    <basic_string<i8>>::ctor_0(t_21.p(), test_suite_name, rt::zeroed!(allocator<i8>));
                    t_21.live()
                },
                &raw const kIndent,
                false,
            );
        }
        {
            rt::temp!(t_22, basic_string<i8>);
            Self::TestPropertiesAsJson(t_22.p(), result, &raw const kIndent);
            op_shl_i8_char_traits_i8_allocator_i8(stream, t_22.live());
        }
        Self::OutputJsonTestResult(stream, result);
    }

    /// Streams a JSON representation of a TestResult object.
    pub unsafe fn OutputJsonTestResult(stream: *mut ostream, result: *const TestResult) {
        let mut kIndent = rt::room!(basic_string<i8>);
        Indent(&raw mut kIndent, 10);
        let _kIndent = rt::guard(&raw mut kIndent);
        let mut failures: i32 = 0;
        let mut i: i32 = 0;
        while i < TestResult::total_part_count(result) {
            let part = TestResult::GetTestPartResult(result, i);
            if TestPartResult::failed(part) {
                op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
                failures = failures.wrapping_add(1);
                if failures == 1 {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const kIndent),
                                c"\"".as_ptr(),
                            ),
                            c"failures".as_ptr(),
                        ),
                        c"\": [\n".as_ptr(),
                    );
                }
                rt::local!(location, basic_string<i8>);
                FormatCompilerIndependentFileLocation(
                    location,
                    TestPartResult::file_name(part),
                    TestPartResult::line_number(part),
                );
                let _location = rt::guard(location);
                rt::local!(message, basic_string<i8>);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_2.p(),
                                location,
                                c"\n".as_ptr(),
                            );
                            t_2.live()
                        },
                        TestPartResult::message(part),
                    );
                    Self::EscapeJson(message, t_1.live());
                }
                let _message = rt::guard(message);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const kIndent),
                                                    c"  {\n".as_ptr(),
                                                ),
                                                &raw const kIndent,
                                            ),
                                            c"    \"failure\": \"".as_ptr(),
                                        ),
                                        message,
                                    ),
                                    c"\",\n".as_ptr(),
                                ),
                                &raw const kIndent,
                            ),
                            c"    \"type\": \"\"\n".as_ptr(),
                        ),
                        &raw const kIndent,
                    ),
                    c"  }".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        if failures > 0 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()),
                    &raw const kIndent,
                ),
                c"]".as_ptr(),
            );
        }
        let mut skipped: i32 = 0;
        let mut i: i32 = 0;
        while i < TestResult::total_part_count(result) {
            let part = TestResult::GetTestPartResult(result, i);
            if TestPartResult::skipped(part) {
                op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
                skipped = skipped.wrapping_add(1);
                if skipped == 1 {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const kIndent),
                                c"\"".as_ptr(),
                            ),
                            c"skipped".as_ptr(),
                        ),
                        c"\": [\n".as_ptr(),
                    );
                }
                rt::local!(location, basic_string<i8>);
                FormatCompilerIndependentFileLocation(
                    location,
                    TestPartResult::file_name(part),
                    TestPartResult::line_number(part),
                );
                let _location_2 = rt::guard(location);
                rt::local!(message, basic_string<i8>);
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_4.p(),
                                location,
                                c"\n".as_ptr(),
                            );
                            t_4.live()
                        },
                        TestPartResult::message(part),
                    );
                    Self::EscapeJson(message, t_3.live());
                }
                let _message_2 = rt::guard(message);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const kIndent),
                                            c"  {\n".as_ptr(),
                                        ),
                                        &raw const kIndent,
                                    ),
                                    c"    \"message\": \"".as_ptr(),
                                ),
                                message,
                            ),
                            c"\"\n".as_ptr(),
                        ),
                        &raw const kIndent,
                    ),
                    c"  }".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        if skipped > 0 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()),
                    &raw const kIndent,
                ),
                c"]".as_ptr(),
            );
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()), {
                    Indent(t_5.p(), 8);
                    t_5.live()
                }),
                c"}".as_ptr(),
            );
        }
    }

    /// Prints a JSON representation of a TestSuite object
    /// Prints an JSON representation of a TestSuite object
    pub unsafe fn PrintJsonTestSuite(stream: *mut ostream, test_suite: *const TestSuite) {
        rt::local!(kTestsuite, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuite, c"testsuite".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuite = rt::guard(kTestsuite);
        let mut kIndent = rt::room!(basic_string<i8>);
        Indent(&raw mut kIndent, 6);
        let _kIndent = rt::guard(&raw mut kIndent);
        {
            rt::temp!(t_1, basic_string<i8>);
            Indent(t_1.p(), 4);
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, t_1.live()), c"{\n".as_ptr());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuite,
                t_2.live(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), TestSuite::name(test_suite), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(
                stream,
                kTestsuite,
                t_4.live(),
                TestSuite::reportable_test_count(test_suite),
                &raw const kIndent,
                true,
            );
        }
        if !*FLAGS_gtest_list_tests.p() {
            {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(
                    stream,
                    kTestsuite,
                    t_5.live(),
                    TestSuite::failed_test_count(test_suite),
                    &raw const kIndent,
                    true,
                );
            }
            {
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_6.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(
                    stream,
                    kTestsuite,
                    t_6.live(),
                    TestSuite::reportable_disabled_test_count(test_suite),
                    &raw const kIndent,
                    true,
                );
            }
            {
                rt::temp!(t_7, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_7.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(stream, kTestsuite, t_7.live(), 0, &raw const kIndent, true);
            }
            {
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_9, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_8.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey_string_ref(
                    stream,
                    kTestsuite,
                    t_8.live(),
                    {
                        FormatEpochTimeInMillisAsRFC3339(t_9.p(), TestSuite::start_timestamp(test_suite));
                        t_9.live()
                    },
                    &raw const kIndent,
                    true,
                );
            }
            {
                rt::temp!(t_10, basic_string<i8>);
                rt::temp!(t_11, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_10.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey_string_ref(
                    stream,
                    kTestsuite,
                    t_10.live(),
                    {
                        FormatTimeInMillisAsDuration(t_11.p(), TestSuite::elapsed_time(test_suite));
                        t_11.live()
                    },
                    &raw const kIndent,
                    false,
                );
            }
            {
                rt::temp!(t_12, basic_string<i8>);
                Self::TestPropertiesAsJson(t_12.p(), TestSuite::ad_hoc_test_result(test_suite), &raw const kIndent);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(stream, t_12.live()),
                    c",\n".as_ptr(),
                );
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const kIndent),
                    c"\"".as_ptr(),
                ),
                kTestsuite,
            ),
            c"\": [\n".as_ptr(),
        );
        let mut comma = false;
        let mut i: i32 = 0;
        while i < TestSuite::total_test_count(test_suite) {
            if TestInfo::is_reportable(TestSuite::GetTestInfo(test_suite, i)) {
                if comma {
                    op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
                } else {
                    comma = true;
                }
                Self::OutputJsonTestInfo(stream, TestSuite::name(test_suite), TestSuite::GetTestInfo(test_suite, i));
            }
            i = i.wrapping_add(1);
        }
        // If there was a failure in the test suite setup or teardown include that in
        // the output.
        if TestResult::Failed(TestSuite::ad_hoc_test_result(test_suite)) {
            if comma {
                op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
            }
            Self::OutputJsonTestCaseForTestResult(stream, TestSuite::ad_hoc_test_result(test_suite));
        }
        {
            rt::temp!(t_13, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()),
                            &raw const kIndent,
                        ),
                        c"]\n".as_ptr(),
                    ),
                    {
                        Indent(t_13.p(), 4);
                        t_13.live()
                    },
                ),
                c"}".as_ptr(),
            );
        }
    }

    /// Prints a JSON summary of unit_test to output stream out.
    pub unsafe fn PrintJsonUnitTest(stream: *mut ostream, unit_test: *const UnitTest) {
        rt::local!(kTestsuites, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuites, c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuites = rt::guard(kTestsuites);
        let mut kIndent = rt::room!(basic_string<i8>);
        Indent(&raw mut kIndent, 2);
        let _kIndent = rt::guard(&raw mut kIndent);
        op_shl_char_traits_i8_i8_ptr(stream, c"{\n".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(
                stream,
                kTestsuites,
                t_1.live(),
                UnitTest::reportable_test_count(unit_test),
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"failures".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(
                stream,
                kTestsuites,
                t_2.live(),
                UnitTest::failed_test_count(unit_test),
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"disabled".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(
                stream,
                kTestsuites,
                t_3.live(),
                UnitTest::reportable_disabled_test_count(unit_test),
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"errors".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(stream, kTestsuites, t_4.live(), 0, &raw const kIndent, true);
        }
        if *FLAGS_gtest_shuffle.p() {
            {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"random_seed".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::OutputJsonKey(
                    stream,
                    kTestsuites,
                    t_5.live(),
                    UnitTest::random_seed(unit_test),
                    &raw const kIndent,
                    true,
                );
            }
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_6.p(), c"timestamp".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuites,
                t_6.live(),
                {
                    FormatEpochTimeInMillisAsRFC3339(t_7.p(), UnitTest::start_timestamp(unit_test));
                    t_7.live()
                },
                &raw const kIndent,
                true,
            );
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_8.p(), c"time".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuites,
                t_8.live(),
                {
                    FormatTimeInMillisAsDuration(t_9.p(), UnitTest::elapsed_time(unit_test));
                    t_9.live()
                },
                &raw const kIndent,
                false,
            );
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            Self::TestPropertiesAsJson(t_10.p(), UnitTest::ad_hoc_test_result(unit_test), &raw const kIndent);
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(stream, t_10.live()), c",\n".as_ptr());
        }
        {
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_11.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuites,
                t_11.live(),
                {
                    <basic_string<i8>>::ctor_0(t_12.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_12.live()
                },
                &raw const kIndent,
                true,
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const kIndent),
                    c"\"".as_ptr(),
                ),
                kTestsuites,
            ),
            c"\": [\n".as_ptr(),
        );
        let mut comma = false;
        let mut i: i32 = 0;
        while i < UnitTest::total_test_suite_count(unit_test) {
            if TestSuite::reportable_test_count(UnitTest::GetTestSuite(unit_test, i)) > 0 {
                if comma {
                    op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
                } else {
                    comma = true;
                }
                Self::PrintJsonTestSuite(stream, UnitTest::GetTestSuite(unit_test, i));
            }
            i = i.wrapping_add(1);
        }
        // If there was a test failure outside of one of the test suites (like in a
        // test environment) include that in the output.
        if TestResult::Failed(UnitTest::ad_hoc_test_result(unit_test)) {
            if comma {
                op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
            }
            Self::OutputJsonTestSuiteForTestResult(stream, UnitTest::ad_hoc_test_result(unit_test));
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()),
                    &raw const kIndent,
                ),
                c"]\n".as_ptr(),
            ),
            c"}\n".as_ptr(),
        );
    }

    /// Prints an JSON summary of all unit tests.
    pub unsafe fn PrintJsonTestList(stream: *mut ostream, test_suites: *const vector_TestSuite_ptr) {
        rt::local!(kTestsuites, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kTestsuites, c"testsuites".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kTestsuites = rt::guard(kTestsuites);
        let mut kIndent = rt::room!(basic_string<i8>);
        Indent(&raw mut kIndent, 2);
        let _kIndent = rt::guard(&raw mut kIndent);
        op_shl_char_traits_i8_i8_ptr(stream, c"{\n".as_ptr());
        let mut total_tests: i32 = 0;
        for test_suite in rt::values(
            vector_TestSuite_ptr::begin_const(test_suites).__i_,
            vector_TestSuite_ptr::end_const(test_suites).__i_,
        ) {
            total_tests = total_tests.wrapping_add(TestSuite::total_test_count(test_suite));
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"tests".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey(stream, kTestsuites, t_1.live(), total_tests, &raw const kIndent, true);
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::OutputJsonKey_string_ref(
                stream,
                kTestsuites,
                t_2.live(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"AllTests".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const kIndent,
                true,
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(stream, &raw const kIndent),
                    c"\"".as_ptr(),
                ),
                kTestsuites,
            ),
            c"\": [\n".as_ptr(),
        );
        let mut i: usize = 0;
        while i < vector_TestSuite_ptr::size(test_suites) {
            if i != 0 {
                op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
            }
            Self::PrintJsonTestSuite(stream, *vector_TestSuite_ptr::op_index_const(test_suites, i));
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c"\n".as_ptr()),
                    &raw const kIndent,
                ),
                c"]\n".as_ptr(),
            ),
            c"}\n".as_ptr(),
        );
    }

    /// Produces a string representing the test properties in a result as
    /// a JSON dictionary.
    pub unsafe fn TestPropertiesAsJson(
        ret: *mut basic_string<i8>,
        result: *const TestResult,
        indent: *const basic_string<i8>,
    ) {
        rt::local!(attributes, Message);
        Message::ctor(attributes);
        let _attributes = rt::guard(attributes);
        let mut i: i32 = 0;
        while i < TestResult::test_property_count(result) {
            let property = TestResult::GetTestProperty(result, i);
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Message::op_shl_i8_array_ref::<2>(
                    Message::op_shl_string(
                        Message::op_shl_i8_array_ref::<2>(
                            Message::op_shl_i8_array_ref::<4>(
                                Message::op_shl_const_i8(
                                    Message::op_shl_i8_array_ref::<2>(
                                        Message::op_shl_string(
                                            Message::op_shl_i8_array_ref::<3>(
                                                attributes,
                                                c",\n".as_ptr() as *const [i8; 3],
                                            ),
                                            indent,
                                        ),
                                        c"\"".as_ptr() as *const [i8; 2],
                                    ),
                                    TestProperty::key(property),
                                ),
                                c"\": ".as_ptr() as *const [i8; 4],
                            ),
                            c"\"".as_ptr() as *const [i8; 2],
                        ),
                        {
                            Self::EscapeJson(t_2.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_3.p(),
                                    TestProperty::value(property),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            });
                            t_2.live()
                        },
                    ),
                    c"\"".as_ptr() as *const [i8; 2],
                );
            }
            i = i.wrapping_add(1);
        }
        Message::GetString(ret, attributes);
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
    pub unsafe fn UrlEncode(ret: *mut basic_string<i8>, mut str_: *const i8) {
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, rt::strlen(str_).wrapping_add(1));
        let mut ch = *str_;
        while ch != 0 {
            match ch as u8 {
                b'%' | b'=' | b'&' | b'\n' => {
                    <basic_string<i8>>::push_back(ret, b'%' as i8);
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        String_::FormatByte(t_1.p(), ch as u8);
                        <basic_string<i8>>::append_string_ref(ret, t_1.live());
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

impl StreamingListener_SocketWriter {
    /// Creates a client socket and connects to the server.
    pub unsafe fn MakeConnection(this: *mut Self) {
        if !IsTrue((*this).sockfd_ == -1) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5055,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        GTestLog::GetStream(t_1.live()),
                        c"Condition sockfd_ == -1 failed. ".as_ptr(),
                    ),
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
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).host_name_),
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).port_num_),
            &raw const hints,
            &raw mut servinfo,
        );
        if error_num != 0 {
            {
                rt::temp!(t_2, GTestLog);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5069,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        GTestLog::GetStream(t_2.live()),
                        c"stream_result_to: getaddrinfo() failed: ".as_ptr(),
                    ),
                    gai_strerror(error_num),
                );
            }
        }
        // Loop through all the results and connect to the first we can.
        let mut cur_addr = servinfo;
        while (*this).sockfd_ == -1 && !cur_addr.is_null() {
            (*this).sockfd_ = socket((*cur_addr).ai_family, (*cur_addr).ai_socktype, (*cur_addr).ai_protocol);
            if (*this).sockfd_ != -1 {
                // Connect the client socket to the server socket.
                if connect((*this).sockfd_, (*cur_addr).ai_addr, (*cur_addr).ai_addrlen) == -1 {
                    close((*this).sockfd_);
                    (*this).sockfd_ = -1;
                }
            }
            cur_addr = (*cur_addr).ai_next;
        }
        freeaddrinfo(servinfo); // all done with this structure
        if (*this).sockfd_ == -1 {
            {
                rt::temp!(t_3, GTestLog);
                GTestLog::ctor(
                    t_3.p(),
                    GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5090,
                );
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                GTestLog::GetStream(t_3.live()),
                                c"stream_result_to: failed to connect to ".as_ptr(),
                            ),
                            &raw const (*this).host_name_,
                        ),
                        c":".as_ptr(),
                    ),
                    &raw const (*this).port_num_,
                );
            }
        }
    }
}

// End of class Streaming Listener

// class OsStackTraceGetter

pub static OsStackTraceGetterInterface_kElidedFramesMarker: rt::Const<*const i8> =
    rt::Const::new(c"... Google Test internal frames ...".as_ptr());

impl OsStackTraceGetter {
    pub unsafe fn CurrentStackTrace(ret: *mut basic_string<i8>, this: *mut Self, max_depth: i32, skip_count: i32) {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }

    pub unsafe fn UponLeavingGTest(this: *mut Self) {}
}

/// A helper class that creates the premature-exit file in its
/// constructor and deletes the file in its destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrematureExitFile {
    pub premature_exit_filepath_: basic_string<i8>,
}

impl rt::Destroy for ScopedPrematureExitFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedPrematureExitFile) { ScopedPrematureExitFile::dtor(this) }
}

impl ScopedPrematureExitFile {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, premature_exit_filepath: *const i8) {
        <basic_string<i8>>::ctor_0(
            &raw mut (*this).premature_exit_filepath_,
            if !premature_exit_filepath.is_null() { premature_exit_filepath } else { rt::EMPTY.as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        // If a path to the premature-exit file is specified...
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).premature_exit_filepath_) {
            // create the file with a single "0" character in it.  I/O
            // errors are ignored as there's nothing better we can do and we
            // don't want to fail the test because of this.
            let pfile = FOpen(
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).premature_exit_filepath_),
                c"w".as_ptr(),
            );
            if !pfile.is_null() {
                fwrite(c"0".as_ptr() as *const rt::c_void, 1, 1, pfile);
                fclose(pfile);
            } else {
                <basic_string<i8>>::clear(&raw mut (*this).premature_exit_filepath_);
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).premature_exit_filepath_) {
            let retval =
                remove(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).premature_exit_filepath_));
            if retval != 0 {
                {
                    rt::temp!(t_1, GTestLog);
                    GTestLog::ctor(
                        t_1.p(),
                        GTEST_ERROR,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        5192,
                    );
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    GTestLog::GetStream(t_1.live()),
                                    c"Failed to remove premature exit filepath \"".as_ptr(),
                                ),
                                &raw const (*this).premature_exit_filepath_,
                            ),
                            c"\" with error ".as_ptr(),
                        ),
                        retval,
                    );
                }
            }
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).premature_exit_filepath_);
    }
}

impl TestEventListeners {
    // class TestEventListeners

    pub unsafe fn ctor(this: *mut Self) {
        (*this).repeater_ = rt::new_at(
            rt::operator_new(size_of::<TestEventRepeater>()) as *mut TestEventRepeater,
            TestEventRepeater::new(),
        );
        (*this).default_result_printer_ = std::ptr::null_mut::<TestEventListener>();
        (*this).default_xml_generator_ = std::ptr::null_mut::<TestEventListener>();
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).repeater_.is_null() {
            ((**((*this).repeater_ as *const *const TestEventRepeater_vtable)).delete)((*this).repeater_);
        }
    }

    /// Appends an event listener to the end of the list. Google Test assumes
    /// the ownership of the listener (i.e. it will delete the listener when
    /// the test program finishes).
    /// Returns the standard listener responsible for the default console
    /// output.  Can be removed from the listeners list to shut down default
    /// console output.  Note that removing this object from the listener list
    /// with Release transfers its ownership to the user.
    pub unsafe fn Append(this: *mut Self, listener: *mut TestEventListener) {
        TestEventRepeater::Append((*this).repeater_, listener);
    }

    /// Removes the given event listener from the list and returns it.  It then
    /// becomes the caller's responsibility to delete the listener. Returns
    /// NULL if the listener is not found in the list.
    pub unsafe fn Release(this: *mut Self, listener: *mut TestEventListener) -> *mut TestEventListener {
        if listener == (*this).default_result_printer_ {
            (*this).default_result_printer_ = std::ptr::null_mut::<TestEventListener>();
        } else if listener == (*this).default_xml_generator_ {
            (*this).default_xml_generator_ = std::ptr::null_mut::<TestEventListener>();
        }
        TestEventRepeater::Release((*this).repeater_, listener)
    }

    /// Returns repeater that broadcasts the TestEventListener events to all
    /// subscribers.
    pub unsafe fn repeater(this: *mut Self) -> *mut TestEventListener { (*this).repeater_ as *mut TestEventListener }

    /// Sets the default_result_printer attribute to the provided listener.
    /// The listener is also added to the listener list and previous
    /// default_result_printer is removed from it and deleted. The listener can
    /// also be NULL in which case it will not be added to the list. Does
    /// nothing if the previous and the current listener objects are the same.
    pub unsafe fn SetDefaultResultPrinter(this: *mut Self, listener: *mut TestEventListener) {
        if (*this).default_result_printer_ != listener {
            // It is an error to pass this method a listener that is already in the
            // list.
            let p_1 = Self::Release(this, (*this).default_result_printer_);
            if !p_1.is_null() {
                ((**(p_1 as *const *const TestEventListener_vtable)).delete)(p_1);
            }
            (*this).default_result_printer_ = listener;
            if !listener.is_null() {
                Self::Append(this, listener);
            }
        }
    }

    /// Sets the default_xml_generator attribute to the provided listener.  The
    /// listener is also added to the listener list and previous
    /// default_xml_generator is removed from it and deleted. The listener can
    /// also be NULL in which case it will not be added to the list. Does
    /// nothing if the previous and the current listener objects are the same.
    pub unsafe fn SetDefaultXmlGenerator(this: *mut Self, listener: *mut TestEventListener) {
        if (*this).default_xml_generator_ != listener {
            // It is an error to pass this method a listener that is already in the
            // list.
            let p_1 = Self::Release(this, (*this).default_xml_generator_);
            if !p_1.is_null() {
                ((**(p_1 as *const *const TestEventListener_vtable)).delete)(p_1);
            }
            (*this).default_xml_generator_ = listener;
            if !listener.is_null() {
                Self::Append(this, listener);
            }
        }
    }

    /// Controls whether events will be forwarded by the repeater to the
    /// listeners in the list.
    pub unsafe fn EventForwardingEnabled(this: *const Self) -> bool {
        TestEventRepeater::forwarding_enabled((*this).repeater_)
    }

    /// Controls whether events will be forwarded by the repeater to the
    /// listeners in the list.
    pub unsafe fn SuppressEventForwarding(this: *mut Self, suppress: bool) {
        TestEventRepeater::set_forwarding_enabled((*this).repeater_, !suppress);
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
    /// We don't protect this under mutex_ as a user is not supposed to
    /// call this before main() starts, from which point on the return
    /// value will never change.
    pub unsafe fn GetInstance() -> *mut Self {
        if UnitTest_GetInstance_instance_guard.begin() {
            Self::ctor(UnitTest_GetInstance_instance.p());
            rt::at_exit!(UnitTest_GetInstance_instance.p());
            UnitTest_GetInstance_instance_guard.end();
        }
        UnitTest_GetInstance_instance.p()
    }
}

pub static UnitTest_GetInstance_instance: rt::Global<UnitTest> = rt::Global::zeroed();

pub static UnitTest_GetInstance_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

impl UnitTest {
    /// Gets the number of successful test suites.
    pub unsafe fn successful_test_suite_count(this: *const Self) -> i32 {
        UnitTestImpl::successful_test_suite_count(Self::impl__const(this))
    }

    /// Gets the number of failed test suites.
    pub unsafe fn failed_test_suite_count(this: *const Self) -> i32 {
        UnitTestImpl::failed_test_suite_count(Self::impl__const(this))
    }

    /// Gets the number of all test suites.
    pub unsafe fn total_test_suite_count(this: *const Self) -> i32 {
        UnitTestImpl::total_test_suite_count(Self::impl__const(this))
    }

    /// Gets the number of all test suites that contain at least one test
    /// that should run.
    pub unsafe fn test_suite_to_run_count(this: *const Self) -> i32 {
        UnitTestImpl::test_suite_to_run_count(Self::impl__const(this))
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn successful_test_case_count(this: *const Self) -> i32 {
        UnitTestImpl::successful_test_suite_count(Self::impl__const(this))
    }

    pub unsafe fn failed_test_case_count(this: *const Self) -> i32 {
        UnitTestImpl::failed_test_suite_count(Self::impl__const(this))
    }

    pub unsafe fn total_test_case_count(this: *const Self) -> i32 {
        UnitTestImpl::total_test_suite_count(Self::impl__const(this))
    }

    pub unsafe fn test_case_to_run_count(this: *const Self) -> i32 {
        UnitTestImpl::test_suite_to_run_count(Self::impl__const(this))
    }

    /// Gets the number of successful tests.
    pub unsafe fn successful_test_count(this: *const Self) -> i32 {
        UnitTestImpl::successful_test_count(Self::impl__const(this))
    }

    /// Gets the number of skipped tests.
    pub unsafe fn skipped_test_count(this: *const Self) -> i32 {
        UnitTestImpl::skipped_test_count(Self::impl__const(this))
    }

    /// Gets the number of failed tests.
    pub unsafe fn failed_test_count(this: *const Self) -> i32 {
        UnitTestImpl::failed_test_count(Self::impl__const(this))
    }

    /// Gets the number of disabled tests that will be reported in the XML report.
    pub unsafe fn reportable_disabled_test_count(this: *const Self) -> i32 {
        UnitTestImpl::reportable_disabled_test_count(Self::impl__const(this))
    }

    /// Gets the number of disabled tests.
    pub unsafe fn disabled_test_count(this: *const Self) -> i32 {
        UnitTestImpl::disabled_test_count(Self::impl__const(this))
    }

    /// Gets the number of tests to be printed in the XML report.
    pub unsafe fn reportable_test_count(this: *const Self) -> i32 {
        UnitTestImpl::reportable_test_count(Self::impl__const(this))
    }

    /// Gets the number of all tests.
    pub unsafe fn total_test_count(this: *const Self) -> i32 { UnitTestImpl::total_test_count(Self::impl__const(this)) }

    /// Gets the number of tests that should run.
    pub unsafe fn test_to_run_count(this: *const Self) -> i32 {
        UnitTestImpl::test_to_run_count(Self::impl__const(this))
    }

    /// Gets the time of the test program start, in ms from the start of the
    /// UNIX epoch.
    pub unsafe fn start_timestamp(this: *const Self) -> isize { UnitTestImpl::start_timestamp(Self::impl__const(this)) }

    /// Gets the elapsed time, in milliseconds.
    pub unsafe fn elapsed_time(this: *const Self) -> isize { UnitTestImpl::elapsed_time(Self::impl__const(this)) }

    /// Returns true if and only if the unit test passed (i.e. all test suites
    /// passed).
    pub unsafe fn Passed(this: *const Self) -> bool { UnitTestImpl::Passed(Self::impl__const(this)) }

    /// Returns true if and only if the unit test failed (i.e. some test suite
    /// failed or something outside of all tests failed).
    pub unsafe fn Failed(this: *const Self) -> bool { UnitTestImpl::Failed(Self::impl__const(this)) }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn GetTestSuite(this: *const Self, i: i32) -> *const TestSuite {
        UnitTestImpl::GetTestSuite(Self::impl__const(this), i)
    }

    //  Legacy API is deprecated but still available

    //  Legacy API is deprecated but still available

    pub unsafe fn GetTestCase(this: *const Self, i: i32) -> *const TestSuite {
        UnitTestImpl::GetTestCase(Self::impl__const(this), i)
    }

    /// Returns the TestResult containing information on test failures and
    /// properties logged outside of individual test suites.
    pub unsafe fn ad_hoc_test_result(this: *const Self) -> *const TestResult {
        UnitTestImpl::ad_hoc_test_result(Self::impl__const(this))
    }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    pub unsafe fn GetMutableTestSuite(this: *mut Self, i: i32) -> *mut TestSuite {
        UnitTestImpl::GetMutableSuiteCase(Self::impl_(this), i)
    }

    /// Invokes OsStackTrackGetterInterface::UponLeavingGTest. UponLeavingGTest()
    /// should be called immediately before Google Test calls user code. It saves
    /// some information about the current stack that CurrentStackTrace() will use
    /// to find and hide Google Test stack frames.
    pub unsafe fn UponLeavingGTest(this: *mut Self) {
        let this_1 = UnitTestImpl::os_stack_trace_getter(Self::impl_(this));
        OsStackTraceGetter::UponLeavingGTest(this_1 as *mut OsStackTraceGetter);
    }

    /// Sets the TestSuite object for the test that's currently running.
    pub unsafe fn set_current_test_suite(this: *mut Self, a_current_test_suite: *mut TestSuite) {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).mutex_.base);
        let _lock = rt::guard(lock);
        UnitTestImpl::set_current_test_suite((*this).impl_, a_current_test_suite);
    }

    /// Sets the TestInfo object for the test that's currently running.
    pub unsafe fn set_current_test_info(this: *mut Self, a_current_test_info: *mut TestInfo) {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).mutex_.base);
        let _lock = rt::guard(lock);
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
    /// We don't protect this under mutex_, as we only support calling it
    /// from the main thread.
    pub unsafe fn AddEnvironment(this: *mut Self, env: *mut Environment) -> *mut Environment {
        if env.is_null() {
            return std::ptr::null_mut::<Environment>();
        }
        vector_Environment_ptr::__Cr_push_back_T_7444b(UnitTestImpl::environments((*this).impl_), env);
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
    pub unsafe fn AddTestPartResult(
        this: *mut Self,
        result_type: TestPartResult_Type,
        file_name: basic_string_view<i8, char_traits_i8>,
        line_number: i32,
        message: *const basic_string<i8>,
        os_stack_trace: *const basic_string<i8>,
    ) {
        rt::local!(msg, Message);
        Message::ctor(msg);
        let _msg = rt::guard(msg);
        Message::op_shl_string(msg, message);
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).mutex_.base);
        let _lock = rt::guard(lock);
        if !vector_TraceInfo::empty(UnitTestImpl::gtest_trace_stack((*this).impl_)) {
            Message::op_shl_i8_array_ref::<8>(
                Message::op_shl_i8_array_ref::<12>(
                    Message::op_shl_i8_array_ref::<2>(msg, c"\n".as_ptr() as *const [i8; 2]),
                    c"Google Test".as_ptr() as *const [i8; 12],
                ),
                c" trace:".as_ptr() as *const [i8; 8],
            );
            let mut i = vector_TraceInfo::size(UnitTestImpl::gtest_trace_stack((*this).impl_));
            while i > 0 {
                let trace =
                    vector_TraceInfo::op_index(UnitTestImpl::gtest_trace_stack((*this).impl_), i.wrapping_sub(1))
                        as *const TraceInfo;
                {
                    rt::temp!(t_1, basic_string<i8>);
                    Message::op_shl_string(
                        Message::op_shl_i8_array_ref::<2>(
                            Message::op_shl_string(
                                Message::op_shl_i8_array_ref::<2>(msg, c"\n".as_ptr() as *const [i8; 2]),
                                {
                                    FormatFileLocation(t_1.p(), (*trace).file, (*trace).line);
                                    t_1.live()
                                },
                            ),
                            c" ".as_ptr() as *const [i8; 2],
                        ),
                        &raw const (*trace).message,
                    );
                }
                i = i.wrapping_sub(1);
            }
        }
        if !<basic_string<i8>>::__Cr_c_str_const_e0295(os_stack_trace).is_null()
            && !<basic_string<i8>>::__Cr_empty_const_672c8(os_stack_trace)
        {
            Message::op_shl_string(Message::op_shl_i8_array_ref::<15>(msg, kStackTraceMarker.p()), os_stack_trace);
        } else {
            Message::op_shl_i8_array_ref::<2>(msg, c"\n".as_ptr() as *const [i8; 2]);
        }
        rt::local!(result, TestPartResult);
        {
            rt::temp!(t_2, basic_string<i8>);
            Message::GetString(t_2.p(), msg);
            TestPartResult::ctor_Type(
                result,
                result_type,
                file_name,
                line_number,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(t_2.live()),
                ),
            );
        }
        let _result = rt::guard(result);
        let this_3 = UnitTestImpl::GetTestPartResultReporterForCurrentThread((*this).impl_);
        ((**(this_3 as *const *const TestPartResultReporterInterface_vtable)).ReportTestPartResult)(this_3, result);
        if result_type != TestPartResult::kSuccess && result_type != TestPartResult::kSkip {
            // gtest_break_on_failure takes precedence over
            // gtest_throw_on_failure.  This allows a user to set the latter
            // in the code (perhaps in order to use Google Test assertions
            // with another testing framework) and specify the former on the
            // command line for debugging.
            if *FLAGS_gtest_break_on_failure.p() {
                // with clang/gcc we can achieve the same effect on x86 by invoking int3
                rt::debug_break();
            } else if *FLAGS_gtest_throw_on_failure.p() {
                // We cannot call abort() as it generates a pop-up in debug mode
                // that cannot be suppressed in VC 7.1 or below.
                exit(1);
            }
        }
    }

    /// Adds a TestProperty to the current TestResult object when invoked from
    /// inside a test, to current TestSuite's ad_hoc_test_result_ when invoked
    /// from SetUpTestSuite or TearDownTestSuite, or to the global property set
    /// when invoked elsewhere.  If the result already contains a property with
    /// the same key, the value will be updated.
    pub unsafe fn RecordProperty(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
        value: basic_string_view<i8, char_traits_i8>,
    ) {
        {
            rt::temp!(t_1, TestProperty);
            UnitTestImpl::RecordProperty((*this).impl_, {
                TestProperty::ctor_string_view(t_1.p(), key, value);
                t_1.live()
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
    /// We don't protect this under mutex_, as we only support calling it
    /// from the main thread.
    pub unsafe fn Run(this: *mut Self) -> i32 {
        let in_death_test_child_process =
            !<basic_string<i8>>::__Cr_empty_const_672c8(FLAGS_gtest_internal_run_death_test.p());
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
        rt::local!(premature_exit_file, ScopedPrematureExitFile);
        ScopedPrematureExitFile::ctor(
            premature_exit_file,
            if in_death_test_child_process {
                std::ptr::null::<i8>()
            } else {
                GetEnv(c"TEST_PREMATURE_EXIT_FILE".as_ptr())
            },
        );
        let _premature_exit_file = rt::guard(premature_exit_file);
        // Captures the value of GTEST_FLAG(catch_exceptions).  This value will be
        // used for the duration of the program.
        UnitTestImpl::set_catch_exceptions(Self::impl_(this), *FLAGS_gtest_catch_exceptions.p());
        if internal_HandleExceptionsInMethodIfSupported_T_member_i8_ptr_2710_606cf::<UnitTestImpl, bool>(
            Self::impl_(this),
            rt::MemberFn::new(UnitTestImpl::RunAllTests as unsafe fn(*mut UnitTestImpl) -> bool),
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
        FilePath::c_str(&raw const (*(*this).impl_).original_working_dir_)
    }

    /// Returns the TestSuite object for the test that's currently running,
    /// or NULL if no test is running.
    pub unsafe fn current_test_suite(this: *const Self) -> *const TestSuite {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*(this as *mut Self)).mutex_.base);
        let _lock = rt::guard(lock);
        UnitTestImpl::current_test_suite((*this).impl_)
    }

    // Legacy API is still available but deprecated

    // Legacy API is still available but deprecated

    pub unsafe fn current_test_case(this: *const Self) -> *const TestSuite {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*(this as *mut Self)).mutex_.base);
        let _lock = rt::guard(lock);
        UnitTestImpl::current_test_suite((*this).impl_)
    }

    /// Returns the TestInfo object for the test that's currently running,
    /// or NULL if no test is running.
    pub unsafe fn current_test_info(this: *const Self) -> *const TestInfo {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*(this as *mut Self)).mutex_.base);
        let _lock = rt::guard(lock);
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
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const UnitTest_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex_);
        let p_1 = rt::operator_new(size_of::<UnitTestImpl>()) as *mut UnitTestImpl;
        UnitTestImpl::ctor(p_1, this);
        (*this).impl_ = p_1;
    }

    /// D'tor
    /// Destructor of UnitTest.
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UnitTest_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).impl_.is_null() {
            ((**((*this).impl_ as *const *const UnitTestImpl_vtable)).delete)((*this).impl_);
        }
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    /// Pushes a trace defined by SCOPED_TRACE() on to the per-thread
    /// Google Test trace stack.
    pub unsafe fn PushGTestTrace(this: *mut Self, trace: *const TraceInfo) {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).mutex_.base);
        let _lock = rt::guard(lock);
        vector_TraceInfo::push_back_TraceInfo_ref(UnitTestImpl::gtest_trace_stack((*this).impl_), trace);
    }

    /// Pops a trace from the per-thread Google Test trace stack.
    pub unsafe fn PopGTestTrace(this: *mut Self) {
        rt::local!(lock, GTestMutexLock);
        GTestMutexLock::ctor(lock, &raw mut (*this).mutex_.base);
        let _lock = rt::guard(lock);
        vector_TraceInfo::__Cr_pop_back_112d2(UnitTestImpl::gtest_trace_stack((*this).impl_));
    }
}

impl UnitTestImpl {
    pub unsafe fn ctor(this: *mut Self, parent: *mut UnitTest) {
        (*this).vptr = &raw const UnitTestImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent_ = parent;
        FilePath::ctor(&raw mut (*this).original_working_dir_);
        DefaultGlobalTestPartResultReporter::ctor(&raw mut (*this).default_global_test_part_result_reporter_, this);
        DefaultPerThreadTestPartResultReporter::ctor(
            &raw mut (*this).default_per_thread_test_part_result_reporter_,
            this,
        );
        (*this).global_test_part_result_reporter_ =
            &raw mut (*this).default_global_test_part_result_reporter_ as *mut TestPartResultReporterInterface;
        Mutex::ctor(&raw mut (*this).global_test_part_result_reporter_mutex_);
        (*this).per_thread_test_part_result_reporter_ =
            ThreadLocal::<*mut TestPartResultReporterInterface>::new_TestPartResultReporterInterface_ptr_ref(
                &(&raw mut (*this).default_per_thread_test_part_result_reporter_
                    as *mut TestPartResultReporterInterface),
            );
        (*this).environments_ = vector_Environment_ptr::new();
        (*this).test_suites_ = vector_TestSuite_ptr::new();
        (*this).test_suites_by_name_ = unordered_map_string_TestSuite_ptr::new();
        (*this).test_suite_indices_ = vector_i32::new();
        (*this).parameterized_test_registry_ = ParameterizedTestSuiteRegistry::new();
        TypeParameterizedTestSuiteRegistry::ctor(&raw mut (*this).type_parameterized_test_registry_);
        set_string::ctor(&raw mut (*this).ignored_parameterized_test_suites_);
        (*this).parameterized_tests_registered_ = false;
        (*this).last_death_test_suite_ = -1;
        (*this).current_test_suite_ = std::ptr::null_mut::<TestSuite>();
        (*this).current_test_info_ = std::ptr::null_mut::<TestInfo>();
        TestResult::ctor(&raw mut (*this).ad_hoc_test_result_);
        TestEventListeners::ctor(&raw mut (*this).listeners_);
        (*this).os_stack_trace_getter_ = std::ptr::null_mut::<OsStackTraceGetterInterface>();
        (*this).post_flag_parse_init_performed_ = false;
        (*this).random_seed_ = 0;
        (*this).random_ = Random::new(0);
        (*this).start_timestamp_ = 0;
        (*this).elapsed_time_ = 0;
        (*this).internal_run_death_test_flag_ = unique_ptr_InternalRunDeathTestFlag::new_157();
        (*this).death_test_factory_ = unique_ptr_DeathTestFactory::new_165(rt::new_at(
            rt::operator_new(size_of::<DefaultDeathTestFactory>()) as *mut DefaultDeathTestFactory,
            DefaultDeathTestFactory::new(),
        ) as *mut DeathTestFactory);
        (*this).gtest_trace_stack_ = ThreadLocal::<vector_TraceInfo>::internal_new_38ca7();
        (*this).catch_exceptions_ = false;
        TestEventListeners::SetDefaultResultPrinter(
            Self::listeners(this),
            rt::new_at(
                rt::operator_new(size_of::<PrettyUnitTestResultPrinter>()) as *mut PrettyUnitTestResultPrinter,
                PrettyUnitTestResultPrinter::new(),
            ) as *mut TestEventListener,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UnitTestImpl_VTABLE.0.0.slots as *const rt::Table;
        // Deletes every TestSuite.
        ForEach::<TestSuite>(&raw const (*this).test_suites_, Some(Delete_TestSuite));
        // Deletes every Environment.
        ForEach::<Environment>(&raw const (*this).environments_, Some(Delete_Environment));
        if !(*this).os_stack_trace_getter_.is_null() {
            ((**((*this).os_stack_trace_getter_ as *const *const OsStackTraceGetterInterface_vtable)).delete)(
                (*this).os_stack_trace_getter_,
            );
        }
        ThreadLocal::<vector_TraceInfo>::dtor(&raw mut (*this).gtest_trace_stack_);
        unique_ptr_DeathTestFactory::__Cr_dtor_e0b73(&raw mut (*this).death_test_factory_);
        unique_ptr_InternalRunDeathTestFlag::__Cr_dtor_cc208(&raw mut (*this).internal_run_death_test_flag_);
        TestEventListeners::dtor(&raw mut (*this).listeners_);
        TestResult::dtor(&raw mut (*this).ad_hoc_test_result_);
        set_string::__Cr_dtor_f64a5(&raw mut (*this).ignored_parameterized_test_suites_);
        TypeParameterizedTestSuiteRegistry::dtor(&raw mut (*this).type_parameterized_test_registry_);
        ParameterizedTestSuiteRegistry::dtor(&raw mut (*this).parameterized_test_registry_);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).test_suite_indices_);
        unordered_map_string_TestSuite_ptr::__Cr_dtor_6a15f(&raw mut (*this).test_suites_by_name_);
        vector_TestSuite_ptr::__Cr_dtor_6810b(&raw mut (*this).test_suites_);
        vector_Environment_ptr::__Cr_dtor_6810b(&raw mut (*this).environments_);
        ThreadLocal::<*mut TestPartResultReporterInterface>::dtor(
            &raw mut (*this).per_thread_test_part_result_reporter_,
        );
        Mutex::dtor(&raw mut (*this).global_test_part_result_reporter_mutex_);
        DefaultPerThreadTestPartResultReporter::dtor(&raw mut (*this).default_per_thread_test_part_result_reporter_);
        DefaultGlobalTestPartResultReporter::dtor(&raw mut (*this).default_global_test_part_result_reporter_);
        FilePath::dtor(&raw mut (*this).original_working_dir_);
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
    pub unsafe fn RecordProperty(this: *mut Self, test_property: *const TestProperty) {
        rt::local!(xml_element, basic_string<i8>);
        <basic_string<i8>>::ctor(xml_element);
        let _xml_element = rt::guard(xml_element);
        let test_result: *mut TestResult = if !(*this).current_test_info_.is_null() {
            <basic_string<i8>>::op_assign_i8_ptr(xml_element, c"testcase".as_ptr());
            &raw mut (*(*this).current_test_info_).result_
        } else if !(*this).current_test_suite_.is_null() {
            <basic_string<i8>>::op_assign_i8_ptr(xml_element, c"testsuite".as_ptr());
            &raw mut (*(*this).current_test_suite_).ad_hoc_test_result_
        } else {
            <basic_string<i8>>::op_assign_i8_ptr(xml_element, c"testsuites".as_ptr());
            &raw mut (*this).ad_hoc_test_result_
        }; // TestResult appropriate for property recording.
        TestResult::RecordProperty(test_result, xml_element, test_property);
    }

    /// Disables event forwarding if the control is currently in a death test
    /// subprocess. Must not be called before InitGoogleTest.
    pub unsafe fn SuppressTestEventsIfInSubprocess(this: *mut Self) {
        if !op_eq::<InternalRunDeathTestFlag, __Cr_default_delete_b7b17<InternalRunDeathTestFlag>>(
            (*this).internal_run_death_test_flag_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            TestEventListeners::SuppressEventForwarding(Self::listeners(this), true);
        }
    }

    /// Initializes the event listener performing XML output as specified by
    /// UnitTestOptions. Must not be called before InitGoogleTest.
    /// Initializes event listeners performing XML output as specified by
    /// UnitTestOptions. Must not be called before InitGoogleTest.
    pub unsafe fn ConfigureXmlOutput(this: *mut Self) {
        rt::local!(output_format, basic_string<i8>);
        UnitTestOptions::GetOutputFormat(output_format);
        let _output_format = rt::guard(output_format);
        if op_eq_i8_char_traits_i8_allocator_i8(output_format, c"xml".as_ptr()) {
            {
                rt::temp!(t_2, basic_string<i8>);
                TestEventListeners::SetDefaultXmlGenerator(
                    Self::listeners(this),
                    &raw mut (*{
                        let p_1 =
                            rt::operator_new(size_of::<XmlUnitTestResultPrinter>()) as *mut XmlUnitTestResultPrinter;
                        UnitTestOptions::GetAbsolutePathToOutputFile(t_2.p());
                        XmlUnitTestResultPrinter::ctor(p_1, <basic_string<i8>>::__Cr_c_str_const_e0295(t_2.live()));
                        p_1
                    })
                    .base
                    .base,
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(output_format, c"json".as_ptr()) {
            {
                rt::temp!(t_4, basic_string<i8>);
                TestEventListeners::SetDefaultXmlGenerator(
                    Self::listeners(this),
                    &raw mut (*{
                        let p_3 =
                            rt::operator_new(size_of::<JsonUnitTestResultPrinter>()) as *mut JsonUnitTestResultPrinter;
                        UnitTestOptions::GetAbsolutePathToOutputFile(t_4.p());
                        JsonUnitTestResultPrinter::ctor(p_3, <basic_string<i8>>::__Cr_c_str_const_e0295(t_4.live()));
                        p_3
                    })
                    .base
                    .base,
                );
            }
        } else if !<basic_string<i8>>::__Cr_empty_const_672c8(output_format) {
            {
                rt::temp!(t_5, GTestLog);
                GTestLog::ctor(
                    t_5.p(),
                    GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                    5779,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_5.live()),
                            c"WARNING: unrecognized output format \"".as_ptr(),
                        ),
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
    pub unsafe fn ConfigureStreamingOutput(this: *mut Self) {
        let target = FLAGS_gtest_stream_result_to.p() as *const basic_string<i8>;
        if !<basic_string<i8>>::__Cr_empty_const_672c8(target) {
            let pos = <basic_string<i8>>::find(target, b':' as i8, 0);
            if pos != usize::MAX {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    TestEventListeners::Append(
                        Self::listeners(this),
                        &raw mut (*rt::new_at(
                            rt::operator_new(size_of::<StreamingListener>()) as *mut StreamingListener,
                            StreamingListener::new(
                                {
                                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), target, 0, pos);
                                    t_2.live()
                                },
                                {
                                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                        t_3.p(),
                                        target,
                                        pos.wrapping_add(1),
                                        usize::MAX,
                                    );
                                    t_3.live()
                                },
                            ),
                        ))
                        .base
                        .base,
                    );
                }
            } else {
                {
                    rt::temp!(t_4, GTestLog);
                    GTestLog::ctor(
                        t_4.p(),
                        GTEST_WARNING,
                        c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                        5801,
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                GTestLog::GetStream(t_4.live()),
                                c"unrecognized streaming target \"".as_ptr(),
                            ),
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
    /// this function is also called from RunAllTests.  Since this function can be
    /// called more than once, it has to be idempotent.
    pub unsafe fn PostFlagParsingInit(this: *mut Self) {
        // Ensures that this function does not execute more than once.
        if !(*this).post_flag_parse_init_performed_ {
            (*this).post_flag_parse_init_performed_ = true;
            Self::InitDeathTestSubprocessControlInfo(this);
            Self::SuppressTestEventsIfInSubprocess(this);
            // Registers parameterized tests. This makes parameterized tests
            // available to the UnitTest reflection API without running
            // RUN_ALL_TESTS.
            Self::RegisterParameterizedTests(this);
            // Configures listeners for XML output. This makes it possible for users
            // to shut down the default XML output before invoking RUN_ALL_TESTS.
            Self::ConfigureXmlOutput(this);
            if *FLAGS_gtest_brief.p() {
                TestEventListeners::SetDefaultResultPrinter(
                    Self::listeners(this),
                    rt::new_at(
                        rt::operator_new(size_of::<BriefUnitTestResultPrinter>()) as *mut BriefUnitTestResultPrinter,
                        BriefUnitTestResultPrinter::new(),
                    ) as *mut TestEventListener,
                );
            }
            // Configures listeners for streaming test results to the specified server.
            Self::ConfigureStreamingOutput(this);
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
    pub unsafe fn GetTestSuite_string_ref(
        this: *mut Self,
        test_suite_name: *const basic_string<i8>,
        type_param: *const i8,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
    ) -> *mut TestSuite {
        // During initialization, all TestInfos for a given suite are added in
        // sequence. To optimize this case, see if the most recently added suite is
        // the one being requested now.
        if !vector_TestSuite_ptr::empty(&raw const (*this).test_suites_)
            && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (**vector_TestSuite_ptr::rbegin(&raw mut (*this).test_suites_).__Cr_op_deref_const_390b9())
                    .name_,
                test_suite_name,
            )
        {
            return *vector_TestSuite_ptr::rbegin(&raw mut (*this).test_suites_).__Cr_op_deref_const_390b9();
        }
        // Fall back to searching the collection.
        let item_it = unordered_map_string_TestSuite_ptr::__Cr_find_string_ref_58c91(
            &raw mut (*this).test_suites_by_name_,
            test_suite_name,
        );
        if !__Cr_op_eq_T_T_95895::<basic_string<i8>, *mut TestSuite>(
            item_it,
            unordered_map_string_TestSuite_ptr::end(&raw mut (*this).test_suites_by_name_),
        ) {
            return (*item_it.op_arrow()).second;
        }
        // Not found. Create a new instance.
        let new_test_suite = rt::operator_new(size_of::<TestSuite>()) as *mut TestSuite;
        TestSuite::ctor(new_test_suite, test_suite_name, type_param, set_up_tc, tear_down_tc);
        unordered_map_string_TestSuite_ptr::emplace_string_ref_TestSuite_ptr_ref(
            &raw mut (*this).test_suites_by_name_,
            test_suite_name,
            &raw const new_test_suite,
        );
        rt::local!(death_test_suite_filter, UnitTestFilter);
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), kDeathTestSuiteFilter.p() as *const i8, rt::zeroed!(allocator<i8>));
            UnitTestFilter::ctor(death_test_suite_filter, t_2.live());
        }
        let _death_test_suite_filter = rt::guard(death_test_suite_filter);
        // Is this a death test suite?
        if UnitTestFilter::MatchesName(death_test_suite_filter, test_suite_name) {
            // Yes.  Inserts the test suite after the last death test suite
            // defined so far.  This only works when the test suites haven't
            // been shuffled.  Otherwise we may end up running a death test
            // after a non-death test.
            (*this).last_death_test_suite_ = (*this).last_death_test_suite_.wrapping_add(1);
            vector_TestSuite_ptr::__Cr_insert_T_T_d1c23(
                &raw mut (*this).test_suites_,
                __wrap_iter::<*const *mut TestSuite>::new_T_56(
                    vector_TestSuite_ptr::begin(&raw mut (*this).test_suites_)
                        .__Cr_op_add_isize_const_972f5((*this).last_death_test_suite_ as isize),
                ),
                &raw const new_test_suite,
            );
        } else {
            // No.  Appends to the end of the list.
            vector_TestSuite_ptr::__Cr_push_back_T_7444b(&raw mut (*this).test_suites_, new_test_suite);
        }
        vector_i32::__Cr_push_back_T_780bf(
            &raw mut (*this).test_suite_indices_,
            vector_i32::size(&raw const (*this).test_suite_indices_) as i32,
        );
        new_test_suite
    }
}

/// Helpers for setting up / tearing down the given environment.  They
/// are for use in the ForEach() function.
pub unsafe fn SetUpEnvironment(env: *mut Environment) { ((**(env as *const *const Environment_vtable)).SetUp)(env); }

pub unsafe fn TearDownEnvironment(env: *mut Environment) {
    ((**(env as *const *const Environment_vtable)).TearDown)(env);
}

// If the environment variable TEST_WARNINGS_OUTPUT_FILE was provided, appends
// `str` to the file, creating the file if necessary.

pub unsafe fn AppendToTestWarningsOutputFile(str_: *const basic_string<i8>) {
    let filename = GetEnv(kTestWarningsOutputFile.p() as *const i8);
    if filename.is_null() {
        return;
    }
    let file = FOpen(filename, c"a".as_ptr());
    if file.is_null() {
        return;
    }
    if !IsTrue(
        fwrite(
            <basic_string<i8>>::__Cr_data_const_40dc9(str_) as *const rt::c_void,
            1,
            <basic_string<i8>>::__Cr_size_const_a6eef(str_),
            file,
        ) == <basic_string<i8>>::__Cr_size_const_a6eef(str_),
    ) {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                5926,
            );
            op_shl_char_traits_i8_i8_ptr(
                GTestLog::GetStream(t_1.live()),
                c"Condition fwrite(str.data(), 1, str.size(), file) == str.size() failed. ".as_ptr(),
            );
        }
    }
    if !IsTrue(FClose(file) == 0) {
        {
            rt::temp!(t_2, GTestLog);
            GTestLog::ctor(
                t_2.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                5927,
            );
            op_shl_char_traits_i8_i8_ptr(
                GTestLog::GetStream(t_2.live()),
                c"Condition posix::FClose(file) == 0 failed. ".as_ptr(),
            );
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
    /// parameterized tests first in RegisterParameterizedTests().
    /// All other functions called from RunAllTests() may safely assume that
    /// parameterized tests are ready to be counted and run.
    pub unsafe fn RunAllTests(this: *mut Self) -> bool {
        // True if and only if Google Test is initialized before RUN_ALL_TESTS() is
        // called.
        let gtest_is_initialized_before_run_all_tests = GTestIsInitialized();
        // Do not run any test if the --help flag was specified.
        if *g_help_flag.p() {
            return true;
        }
        // Repeats the call to the post-flag parsing initialization in case the
        // user didn't call InitGoogleTest.
        Self::PostFlagParsingInit(this);
        // Handle the case where the program has no tests linked.
        // Sometimes this is a programmer mistake, but sometimes it is intended.
        if Self::total_test_count(this) == 0 {
            let fail_if_no_test_linked = *FLAGS_gtest_fail_if_no_test_linked.p();
            ColoredPrintf(
                g_test_color::kRed,
                c"%s %s\n".as_ptr(),
                rt::va!(
                    UnitTestImpl_RunAllTests_kNoTestLinkedMessage.p() as *const i8,
                    if fail_if_no_test_linked {
                        UnitTestImpl_RunAllTests_kNoTestLinkedFatal.p() as *const i8
                    } else {
                        UnitTestImpl_RunAllTests_kNoTestLinkedWarning.p() as *const i8
                    }
                ),
            );
            if fail_if_no_test_linked {
                return false;
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3759(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3759(
                                    t_3.p(),
                                    {
                                        <basic_string<i8>>::ctor_0(
                                            t_4.p(),
                                            UnitTestImpl_RunAllTests_kNoTestLinkedMessage.p() as *const i8,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_4.live()
                                    },
                                    b' ' as i8,
                                );
                                t_3.live()
                            },
                            UnitTestImpl_RunAllTests_kNoTestLinkedWarning.p() as *const i8,
                        );
                        t_2.live()
                    },
                    b'\n' as i8,
                );
                AppendToTestWarningsOutputFile(t_1.live());
            }
        }
        // Even if sharding is not on, test runners may want to use the
        // GTEST_SHARD_STATUS_FILE to query whether the test supports the sharding
        // protocol.
        WriteToShardStatusFileIfNeeded();
        // True if and only if we are in a subprocess for running a thread-safe-style
        // death test.
        let in_subprocess_for_death_test =
            !op_eq::<InternalRunDeathTestFlag, __Cr_default_delete_b7b17<InternalRunDeathTestFlag>>(
                (*this).internal_run_death_test_flag_,
                std::ptr::null_mut::<rt::c_void>(),
            );
        let should_shard = ShouldShard(in_subprocess_for_death_test);
        // Compares the full test names with the filter to decide which
        // tests to run.
        let has_tests_to_run = Self::FilterTests(
            this,
            if should_shard { Self::HONOR_SHARDING_PROTOCOL } else { Self::IGNORE_SHARDING_PROTOCOL },
        ) > 0;
        // Lists the tests and exits if the --gtest_list_tests flag was specified.
        if *FLAGS_gtest_list_tests.p() {
            // This must be called *after* FilterTests() has been called.
            Self::ListTestsMatchingFilter(this);
            return true;
        }
        (*this).random_seed_ = GetRandomSeedFromFlag(*FLAGS_gtest_random_seed.p());
        // True if and only if at least one test has failed.
        let mut failed = false;
        let repeater = TestEventListeners::repeater(Self::listeners(this));
        (*this).start_timestamp_ = GetTimeInMillis();
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestProgramStart)(repeater, (*this).parent_);
        // How many times to repeat the tests?  We don't want to repeat them
        // when we are inside the subprocess of a death test.
        let repeat: i32 = if in_subprocess_for_death_test { 1 } else { *FLAGS_gtest_repeat.p() };
        // Repeats forever if the repeat count is negative.
        let gtest_repeat_forever = repeat < 0;
        // Should test environments be set up and torn down for each repeat, or only
        // set up on the first and torn down on the last iteration? If there is no
        // "last" iteration because the tests will repeat forever, always recreate the
        // environments to avoid leaks in case one of the environments is using
        // resources that are external to this process. Without this check there would
        // be no way to clean up those external resources automatically.
        let recreate_environments_when_repeating =
            *FLAGS_gtest_recreate_environments_when_repeating.p() || gtest_repeat_forever;
        let mut i: i32 = 0;
        while gtest_repeat_forever || i != repeat {
            // We want to preserve failures generated by ad-hoc test
            // assertions executed before RUN_ALL_TESTS().
            Self::ClearNonAdHocTestResult(this);
            let mut timer = Timer::new();
            // Shuffles test suites and tests if requested.
            if has_tests_to_run && *FLAGS_gtest_shuffle.p() {
                Random::Reseed(Self::random(this), (*this).random_seed_ as u32);
                // This should be done before calling OnTestIterationStart(),
                // such that a test event listener can see the actual test order
                // in the event.
                Self::ShuffleTests(this);
            }
            // Tells the unit test event listeners that the tests are about to start.
            ((**(repeater as *const *const TestEventListener_vtable)).OnTestIterationStart)(
                repeater,
                (*this).parent_,
                i,
            );
            // Runs each test suite if there is at least one test to run.
            if has_tests_to_run {
                // Sets up all environments beforehand. If test environments aren't
                // recreated for each iteration, only do so on the first iteration.
                if i == 0 || recreate_environments_when_repeating {
                    ((**(repeater as *const *const TestEventListener_vtable)).OnEnvironmentsSetUpStart)(
                        repeater,
                        (*this).parent_,
                    );
                    ForEach::<Environment>(&raw const (*this).environments_, Some(SetUpEnvironment));
                    ((**(repeater as *const *const TestEventListener_vtable)).OnEnvironmentsSetUpEnd)(
                        repeater,
                        (*this).parent_,
                    );
                }
                // Runs the tests only if there was no fatal failure or skip triggered
                // during global set-up.
                if Test::IsSkipped() {
                    // Emit diagnostics when global set-up calls skip, as it will not be
                    // emitted by default.
                    let test_result = Self::current_test_result(GetUnitTestImpl());
                    let mut j: i32 = 0;
                    while j < TestResult::total_part_count(test_result) {
                        let test_part_result = TestResult::GetTestPartResult(test_result, j);
                        if TestPartResult::type_(test_part_result) == TestPartResult::kSkip {
                            rt::local!(result, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                result,
                                TestPartResult::message(test_part_result),
                                rt::zeroed!(allocator<i8>),
                            );
                            let _result = rt::guard(result);
                            rt::printf(c"%s\n".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(result)));
                        }
                        j = j.wrapping_add(1);
                    }
                    fflush(*stdout.p());
                } else if !Test::HasFatalFailure() {
                    let mut test_index: i32 = 0;
                    while test_index < Self::total_test_suite_count(this) {
                        TestSuite::Run(Self::GetMutableSuiteCase(this, test_index));
                        if *FLAGS_gtest_fail_fast.p() && TestSuite::Failed(Self::GetMutableSuiteCase(this, test_index))
                        {
                            let mut j = test_index.wrapping_add(1);
                            while j < Self::total_test_suite_count(this) {
                                TestSuite::Skip(Self::GetMutableSuiteCase(this, j));
                                j = j.wrapping_add(1);
                            }
                            break;
                        }
                        test_index = test_index.wrapping_add(1);
                    }
                } else if Test::HasFatalFailure() {
                    // If there was a fatal failure during the global setup then we know we
                    // aren't going to run any tests. Explicitly mark all of the tests as
                    // skipped to make this obvious in the output.
                    let mut test_index: i32 = 0;
                    while test_index < Self::total_test_suite_count(this) {
                        TestSuite::Skip(Self::GetMutableSuiteCase(this, test_index));
                        test_index = test_index.wrapping_add(1);
                    }
                }
                // Tears down all environments in reverse order afterwards. If test
                // environments aren't recreated for each iteration, only do so on the
                // last iteration.
                if i == repeat.wrapping_sub(1) || recreate_environments_when_repeating {
                    ((**(repeater as *const *const TestEventListener_vtable)).OnEnvironmentsTearDownStart)(
                        repeater,
                        (*this).parent_,
                    );
                    for_each_0944(
                        vector_Environment_ptr::rbegin(&raw mut (*this).environments_),
                        vector_Environment_ptr::rend(&raw mut (*this).environments_),
                        Some(TearDownEnvironment),
                    );
                    ((**(repeater as *const *const TestEventListener_vtable)).OnEnvironmentsTearDownEnd)(
                        repeater,
                        (*this).parent_,
                    );
                }
            } else if *FLAGS_gtest_fail_if_no_test_selected.p() {
                // If there were no tests to run, bail if we were requested to be
                // strict.
                ColoredPrintf(
                    g_test_color::kRed,
                    c"%s\n".as_ptr(),
                    rt::va!(UnitTestImpl_RunAllTests_kNoTestsSelectedMessage.p() as *const i8),
                );
                return false;
            }
            (*this).elapsed_time_ = Timer::Elapsed(&raw mut timer);
            // Tells the unit test event listener that the tests have just finished.
            ((**(repeater as *const *const TestEventListener_vtable)).OnTestIterationEnd)(repeater, (*this).parent_, i);
            // Gets the result and clears it.
            if !Self::Passed(this) {
                failed = true;
            }
            // Restores the original test order after the iteration.  This
            // allows the user to quickly repro a failure that happens in the
            // N-th iteration without repeating the first (N - 1) iterations.
            // This is not enclosed in "if (GTEST_FLAG(shuffle)) { ... }", in
            // case the user somehow changes the value of the flag somewhere
            // (it's always safe to unshuffle the tests).
            Self::UnshuffleTests(this);
            if *FLAGS_gtest_shuffle.p() {
                // Picks a new random seed for each iteration.
                (*this).random_seed_ = GetNextRandomSeed((*this).random_seed_);
            }
            i = i.wrapping_add(1);
        }
        ((**(repeater as *const *const TestEventListener_vtable)).OnTestProgramEnd)(repeater, (*this).parent_);
        // Destroy environments in normal code, not in static teardown.
        let delete_environment_on_teardown = true;
        if delete_environment_on_teardown {
            ForEach::<Environment>(&raw const (*this).environments_, Some(Delete_Environment));
            vector_Environment_ptr::__Cr_clear_b473f(&raw mut (*this).environments_);
        }
        // Try to warn the user if no tests matched the test filter.
        if Self::ShouldWarnIfNoTestsMatchFilter(this) {
            let mut filter_warning = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_5.p(),
                    {
                        <basic_string<i8>>::ctor_0(t_6.p(), c"filter \"".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    FLAGS_gtest_filter.p(),
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut filter_warning,
                    t_5.live(),
                    c"\" did not match any test; no tests were run\n".as_ptr(),
                );
            }
            let _filter_warning = rt::guard(&raw mut filter_warning);
            ColoredPrintf(
                g_test_color::kRed,
                c"WARNING: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const filter_warning)),
            );
            AppendToTestWarningsOutputFile(&raw const filter_warning);
        }
        if !gtest_is_initialized_before_run_all_tests {
            ColoredPrintf(g_test_color::kRed, c"\nIMPORTANT NOTICE - DO NOT IGNORE:\nThis test program did NOT call testing::InitGoogleTest() before calling RUN_ALL_TESTS(). This is INVALID. Soon Google Test will start to enforce the valid usage. Please fix it ASAP, or IT WILL START TO FAIL.\n".as_ptr(), rt::va!()); // NOLINT
        }
        !failed
    }
}

pub static UnitTestImpl_RunAllTests_kNoTestLinkedMessage: rt::Const<[i8; 50]> =
    rt::Const::new(rt::chars(b"This test program does NOT link in any test case."));

pub static UnitTestImpl_RunAllTests_kNoTestLinkedFatal: rt::Const<[i8; 69]> =
    rt::Const::new(rt::chars(b"This is INVALID. Please make sure to link in at least one test case."));

pub static UnitTestImpl_RunAllTests_kNoTestLinkedWarning: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Please make sure this is intended."));

/// If there were no tests to run, bail if we were requested to be
/// strict.
pub static UnitTestImpl_RunAllTests_kNoTestsSelectedMessage: rt::Const<[i8; 345]> = rt::Const::new(rt::chars(b"No tests ran. Check that tests exist and are not disabled or filtered out.\n\nFor sharded runs, this error indicates an empty shard. This can happen if you have more shards than tests, or if --gtest_filter leaves a shard with no tests.\n\nTo permit empty shards (e.g., when debugging with a filter), specify \n--gtest_fail_if_no_test_selected=false."));

/// Reads the GTEST_SHARD_STATUS_FILE environment variable, and creates the file
/// if the variable is present. If a file already exists at this location, this
/// function will write over it. If the variable is present, but the file cannot
/// be created, prints an error and exits.
pub unsafe fn WriteToShardStatusFileIfNeeded() {
    let test_shard_file = GetEnv(kTestShardStatusFile.p() as *const i8);
    if !test_shard_file.is_null() {
        let file = FOpen(test_shard_file, c"w".as_ptr());
        if file.is_null() {
            ColoredPrintf(
                g_test_color::kRed,
                c"Could not write to the test shard status file \"%s\" specified by the %s environment variable.\n"
                    .as_ptr(),
                rt::va!(test_shard_file, kTestShardStatusFile.p() as *const i8),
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
pub unsafe fn ShouldShard(in_subprocess_for_death_test: bool) -> bool {
    if in_subprocess_for_death_test {
        return false;
    }
    let total_shards = *FLAGS_gtest_total_shards.p();
    let shard_index = *FLAGS_gtest_shard_index.p();
    if total_shards == -1 && shard_index == -1 {
        return false;
    } else if total_shards == -1 && shard_index != -1 {
        let mut msg: Message = {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Message::new(Message::op_shl_i8_array_ref::<9>(
                Message::op_shl_i8_array_ref::<19>(
                    Message::op_shl_i8_array_ref::<17>(
                        Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<4>(
                                Message::op_shl_i8_array_ref::<18>(
                                    Message::op_shl_i8_array_ref::<28>(
                                        t_1.live(),
                                        c"Invalid sharding: you have ".as_ptr() as *const [i8; 28],
                                    ),
                                    kTestShardIndex.p(),
                                ),
                                c" = ".as_ptr() as *const [i8; 4],
                            ),
                            shard_index,
                        ),
                        c", but have left ".as_ptr() as *const [i8; 17],
                    ),
                    kTestTotalShards.p(),
                ),
                c" unset.\n".as_ptr() as *const [i8; 9],
            ))
        };
        let _msg = rt::guard(&raw mut msg);
        {
            rt::temp!(t_2, basic_string<i8>);
            ColoredPrintf(
                g_test_color::kRed,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Message::GetString(t_2.p(), &raw const msg);
                    t_2.live()
                })),
            );
        }
        fflush(*stdout.p());
        exit(1);
    } else if total_shards != -1 && shard_index == -1 {
        let mut msg: Message = {
            rt::temp!(t_3, Message);
            Message::ctor(t_3.p());
            Message::new(Message::op_shl_i8_array_ref::<9>(
                Message::op_shl_i8_array_ref::<18>(
                    Message::op_shl_i8_array_ref::<17>(
                        Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<4>(
                                Message::op_shl_i8_array_ref::<19>(
                                    Message::op_shl_i8_array_ref::<28>(
                                        t_3.live(),
                                        c"Invalid sharding: you have ".as_ptr() as *const [i8; 28],
                                    ),
                                    kTestTotalShards.p(),
                                ),
                                c" = ".as_ptr() as *const [i8; 4],
                            ),
                            total_shards,
                        ),
                        c", but have left ".as_ptr() as *const [i8; 17],
                    ),
                    kTestShardIndex.p(),
                ),
                c" unset.\n".as_ptr() as *const [i8; 9],
            ))
        };
        let _msg_2 = rt::guard(&raw mut msg);
        {
            rt::temp!(t_4, basic_string<i8>);
            ColoredPrintf(
                g_test_color::kRed,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Message::GetString(t_4.p(), &raw const msg);
                    t_4.live()
                })),
            );
        }
        fflush(*stdout.p());
        exit(1);
    } else if shard_index < 0 || shard_index >= total_shards {
        let mut msg: Message = {
            rt::temp!(t_5, Message);
            Message::ctor(t_5.p());
            Message::new(Message::op_shl_i8_array_ref::<3>(
                Message::op_shl_i32(
                    Message::op_shl_i8_array_ref::<2>(
                        Message::op_shl_i8_array_ref::<19>(
                            Message::op_shl_i8_array_ref::<3>(
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<2>(
                                        Message::op_shl_i8_array_ref::<18>(
                                            Message::op_shl_i8_array_ref::<16>(
                                                Message::op_shl_i8_array_ref::<19>(
                                                    Message::op_shl_i8_array_ref::<4>(
                                                        Message::op_shl_i8_array_ref::<18>(
                                                            Message::op_shl_i8_array_ref::<35>(
                                                                t_5.live(),
                                                                c"Invalid sharding: we require 0 <= ".as_ptr()
                                                                    as *const [i8; 35],
                                                            ),
                                                            kTestShardIndex.p(),
                                                        ),
                                                        c" < ".as_ptr() as *const [i8; 4],
                                                    ),
                                                    kTestTotalShards.p(),
                                                ),
                                                c", but you have ".as_ptr() as *const [i8; 16],
                                            ),
                                            kTestShardIndex.p(),
                                        ),
                                        c"=".as_ptr() as *const [i8; 2],
                                    ),
                                    shard_index,
                                ),
                                c", ".as_ptr() as *const [i8; 3],
                            ),
                            kTestTotalShards.p(),
                        ),
                        c"=".as_ptr() as *const [i8; 2],
                    ),
                    total_shards,
                ),
                c".\n".as_ptr() as *const [i8; 3],
            ))
        };
        let _msg_3 = rt::guard(&raw mut msg);
        {
            rt::temp!(t_6, basic_string<i8>);
            ColoredPrintf(
                g_test_color::kRed,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Message::GetString(t_6.p(), &raw const msg);
                    t_6.live()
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
pub unsafe fn Int32FromEnvOrDie(var: *const i8, default_val: i32) -> i32 {
    let str_val = GetEnv(var);
    if str_val.is_null() {
        return default_val;
    }
    let mut result: i32 = 0;
    if {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        !ParseInt32(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<35>(
                    t_1.live(),
                    c"The value of environment variable ".as_ptr() as *const [i8; 35],
                ),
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
pub unsafe fn ShouldRunTestOnShard(total_shards: i32, shard_index: i32, test_id: i32) -> bool {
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
    pub unsafe fn FilterTests(this: *mut Self, shard_tests: UnitTestImpl_ReactionToSharding) -> i32 {
        let total_shards: i32 =
            if shard_tests == Self::HONOR_SHARDING_PROTOCOL { *FLAGS_gtest_total_shards.p() } else { -1 };
        let shard_index: i32 =
            if shard_tests == Self::HONOR_SHARDING_PROTOCOL { *FLAGS_gtest_shard_index.p() } else { -1 };
        rt::local!(gtest_flag_filter, PositiveAndNegativeUnitTestFilter);
        PositiveAndNegativeUnitTestFilter::ctor(gtest_flag_filter, FLAGS_gtest_filter.p());
        let _gtest_flag_filter = rt::guard(gtest_flag_filter);
        rt::local!(disable_test_filter, UnitTestFilter);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), kDisableTestFilter.p() as *const i8, rt::zeroed!(allocator<i8>));
            UnitTestFilter::ctor(disable_test_filter, t_1.live());
        }
        let _disable_test_filter = rt::guard(disable_test_filter);
        // num_runnable_tests are the number of tests that will
        // run across all shards (i.e., match filter and are not disabled).
        // num_selected_tests are the number of tests to be run on
        // this shard.
        let mut num_runnable_tests: i32 = 0;
        let mut num_selected_tests: i32 = 0;
        for test_suite in rt::values(
            vector_TestSuite_ptr::begin(&raw mut (*this).test_suites_).__i_,
            vector_TestSuite_ptr::end(&raw mut (*this).test_suites_).__i_,
        ) {
            let test_suite_name = &raw const (*test_suite).name_;
            TestSuite::set_should_run(test_suite, false);
            let range_2 = TestSuite::test_info_list(test_suite);
            for test_info in
                rt::values(vector_TestInfo_ptr::begin(range_2).__i_, vector_TestInfo_ptr::end(range_2).__i_)
            {
                let test_name = &raw const (*test_info).name_;
                // A test is disabled if test suite name or test name matches
                // kDisableTestFilter.
                let is_disabled = UnitTestFilter::MatchesName(disable_test_filter, test_suite_name)
                    || UnitTestFilter::MatchesName(disable_test_filter, test_name);
                (*test_info).is_disabled_ = is_disabled;
                let matches_filter =
                    PositiveAndNegativeUnitTestFilter::MatchesTest(gtest_flag_filter, test_suite_name, test_name);
                (*test_info).matches_filter_ = matches_filter;
                let is_runnable = (*FLAGS_gtest_also_run_disabled_tests.p() || !is_disabled) && matches_filter;
                let is_in_another_shard = shard_tests != Self::IGNORE_SHARDING_PROTOCOL
                    && !ShouldRunTestOnShard(total_shards, shard_index, num_runnable_tests);
                (*test_info).is_in_another_shard_ = is_in_another_shard;
                let is_selected = is_runnable && !is_in_another_shard;
                num_runnable_tests = num_runnable_tests.wrapping_add(is_runnable as i32);
                num_selected_tests = num_selected_tests.wrapping_add(is_selected as i32);
                (*test_info).should_run_ = is_selected;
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
    pub unsafe fn ShouldWarnIfNoTestsMatchFilter(this: *const Self) -> bool {
        if Self::total_test_count(this) == 0 {
            // No tests were linked in to program.
            // This case is handled by a different warning.
            return false;
        }
        rt::local!(gtest_flag_filter, PositiveAndNegativeUnitTestFilter);
        PositiveAndNegativeUnitTestFilter::ctor(gtest_flag_filter, FLAGS_gtest_filter.p());
        let _gtest_flag_filter = rt::guard(gtest_flag_filter);
        for test_suite in rt::values(
            vector_TestSuite_ptr::begin_const(&raw const (*this).test_suites_).__i_,
            vector_TestSuite_ptr::end_const(&raw const (*this).test_suites_).__i_,
        ) {
            let test_suite_name = &raw const (*test_suite).name_;
            let range_2 = TestSuite::test_info_list(test_suite);
            for test_info in
                rt::values(vector_TestInfo_ptr::begin(range_2).__i_, vector_TestInfo_ptr::end(range_2).__i_)
            {
                let test_name = &raw const (*test_info).name_;
                if PositiveAndNegativeUnitTestFilter::MatchesTest(gtest_flag_filter, test_suite_name, test_name) {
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
pub unsafe fn PrintOnOneLine(mut str_: *const i8, max_length: i32) {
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
    pub unsafe fn ListTestsMatchingFilter(this: *mut Self) {
        // Print at most this many characters for each type/value parameter.
        let kMaxParamLength: i32 = 250;
        for test_suite in rt::values(
            vector_TestSuite_ptr::begin(&raw mut (*this).test_suites_).__i_,
            vector_TestSuite_ptr::end(&raw mut (*this).test_suites_).__i_,
        ) {
            let mut printed_test_suite_name = false;
            let mut j: usize = 0;
            while j < vector_TestInfo_ptr::size(TestSuite::test_info_list(test_suite)) {
                let test_info =
                    *vector_TestInfo_ptr::op_index(TestSuite::test_info_list(test_suite), j) as *const TestInfo;
                if (*test_info).matches_filter_ {
                    if !printed_test_suite_name {
                        printed_test_suite_name = true;
                        rt::printf(c"%s.".as_ptr(), rt::va!(TestSuite::name(test_suite)));
                        if !TestSuite::type_param(test_suite).is_null() {
                            rt::printf(c"  # %s = ".as_ptr(), rt::va!(kTypeParamLabel.p() as *const i8));
                            // We print the type parameter on a single line to make
                            // the output easy to parse by a program.
                            PrintOnOneLine(TestSuite::type_param(test_suite), kMaxParamLength);
                        }
                        rt::printf(c"\n".as_ptr(), rt::va!());
                    }
                    rt::printf(c"  %s".as_ptr(), rt::va!(TestInfo::name(test_info)));
                    if !TestInfo::value_param(test_info).is_null() {
                        rt::printf(c"  # %s = ".as_ptr(), rt::va!(kValueParamLabel.p() as *const i8));
                        // We print the value parameter on a single line to make the
                        // output easy to parse by a program.
                        PrintOnOneLine(TestInfo::value_param(test_info), kMaxParamLength);
                    }
                    rt::printf(c"\n".as_ptr(), rt::va!());
                }
                j = j.wrapping_add(1);
            }
        }
        fflush(*stdout.p());
        rt::local!(output_format, basic_string<i8>);
        UnitTestOptions::GetOutputFormat(output_format);
        let _output_format = rt::guard(output_format);
        if op_eq_i8_char_traits_i8_allocator_i8(output_format, c"xml".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(output_format, c"json".as_ptr())
        {
            let fileout: *mut _IO_FILE = {
                rt::temp!(t_1, basic_string<i8>);
                UnitTestOptions::GetAbsolutePathToOutputFile(t_1.p());
                OpenFileForWriting(t_1.live())
            };
            rt::local!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            if op_eq_i8_char_traits_i8_allocator_i8(output_format, c"xml".as_ptr()) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, XmlUnitTestResultPrinter);
                    XmlUnitTestResultPrinter::ctor(
                        t_2.p(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            UnitTestOptions::GetAbsolutePathToOutputFile(t_3.p());
                            t_3.live()
                        }),
                    );
                    t_2.live();
                    XmlUnitTestResultPrinter::PrintXmlTestsList(
                        (stream as *mut u8).add(16) as *mut ostream,
                        &raw const (*this).test_suites_,
                    );
                }
            } else if op_eq_i8_char_traits_i8_allocator_i8(output_format, c"json".as_ptr()) {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, JsonUnitTestResultPrinter);
                    JsonUnitTestResultPrinter::ctor(
                        t_4.p(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            UnitTestOptions::GetAbsolutePathToOutputFile(t_5.p());
                            t_5.live()
                        }),
                    );
                    t_4.live();
                    JsonUnitTestResultPrinter::PrintJsonTestList(
                        (stream as *mut u8).add(16) as *mut ostream,
                        &raw const (*this).test_suites_,
                    );
                }
            }
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::fprintf(
                    fileout,
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        StringStreamToString(t_6.p(), stream);
                        t_6.live()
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
        if (*this).os_stack_trace_getter_ != getter {
            if !(*this).os_stack_trace_getter_.is_null() {
                ((**((*this).os_stack_trace_getter_ as *const *const OsStackTraceGetterInterface_vtable)).delete)(
                    (*this).os_stack_trace_getter_,
                );
            }
            (*this).os_stack_trace_getter_ = getter;
        }
    }

    /// Returns the current OS stack trace getter if it is not NULL;
    /// otherwise, creates an OsStackTraceGetter, makes it the current
    /// getter, and returns it.
    pub unsafe fn os_stack_trace_getter(this: *mut Self) -> *mut OsStackTraceGetterInterface {
        if (*this).os_stack_trace_getter_.is_null() {
            (*this).os_stack_trace_getter_ = rt::new_at(
                rt::operator_new(size_of::<OsStackTraceGetter>()) as *mut OsStackTraceGetter,
                OsStackTraceGetter::new(),
            ) as *mut OsStackTraceGetterInterface;
        }
        (*this).os_stack_trace_getter_
    }

    /// Returns the TestResult for the test that's currently running, or
    /// the TestResult for the ad hoc test if no test is running.
    /// Returns the most specific TestResult currently running.
    pub unsafe fn current_test_result(this: *mut Self) -> *mut TestResult {
        if !(*this).current_test_info_.is_null() {
            return &raw mut (*(*this).current_test_info_).result_;
        }
        if !(*this).current_test_suite_.is_null() {
            return &raw mut (*(*this).current_test_suite_).ad_hoc_test_result_;
        }
        &raw mut (*this).ad_hoc_test_result_
    }

    /// Shuffles all test suites, and the tests within each test suite,
    /// making sure that death tests are still run first.
    pub unsafe fn ShuffleTests(this: *mut Self) {
        // Shuffles the death test suites.
        ShuffleRange_i32(
            Self::random(this),
            0,
            (*this).last_death_test_suite_.wrapping_add(1),
            &raw mut (*this).test_suite_indices_,
        );
        // Shuffles the non-death test suites.
        ShuffleRange_i32(
            Self::random(this),
            (*this).last_death_test_suite_.wrapping_add(1),
            vector_TestSuite_ptr::size(&raw const (*this).test_suites_) as i32,
            &raw mut (*this).test_suite_indices_,
        );
        // Shuffles the tests inside each test suite.
        for test_suite in rt::each(
            vector_TestSuite_ptr::begin(&raw mut (*this).test_suites_).__i_,
            vector_TestSuite_ptr::end(&raw mut (*this).test_suites_).__i_,
        ) {
            TestSuite::ShuffleTests(*test_suite, Self::random(this));
        }
    }

    /// Restores the test suites and tests to their order before the first shuffle.
    pub unsafe fn UnshuffleTests(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_TestSuite_ptr::size(&raw const (*this).test_suites_) {
            // Unshuffles the tests in each test suite.
            TestSuite::UnshuffleTests(*vector_TestSuite_ptr::op_index(&raw mut (*this).test_suites_, i));
            // Resets the index of each test suite.
            *vector_i32::op_index(&raw mut (*this).test_suite_indices_, i) = i as i32;
            i = i.wrapping_add(1);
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
/// For example, if Foo() calls Bar(), which in turn calls
/// GetCurrentOsStackTraceExceptTop(..., 1), Foo() will be included in
/// the trace but Bar() and GetCurrentOsStackTraceExceptTop() won't.
#[inline(never)]
pub unsafe fn GetCurrentOsStackTraceExceptTop(ret: *mut basic_string<i8>, skip_count: i32) {
    // We pass skip_count + 1 to skip this wrapper function in addition
    // to what the user really wants to skip.
    UnitTestImpl::CurrentOsStackTraceExceptTop(ret, GetUnitTestImpl(), skip_count.wrapping_add(1));
}

pub unsafe fn IsTrue(condition: bool) -> bool { condition }

pub unsafe fn AlwaysTrue() -> bool { true }

/// If *pstr starts with the given prefix, modifies *pstr to be right
/// past the prefix and returns true; otherwise leaves *pstr unchanged
/// and returns false.  None of pstr, *pstr, and prefix can be NULL.
pub unsafe fn SkipPrefix(prefix: *const i8, pstr: *mut *const i8) -> bool {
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
pub unsafe fn ParseFlagValue(str_: *const i8, flag_name: *const i8, def_optional: bool) -> *const i8 {
    // str and flag must not be NULL.
    if str_.is_null() || flag_name.is_null() {
        return std::ptr::null::<i8>();
    }
    // The flag must start with "--" followed by GTEST_FLAG_PREFIX_.
    let mut flag_str = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), c"--".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            c"gtest_".as_ptr(),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut flag_str, t_1.live(), flag_name);
    }
    let _flag_str = rt::guard(&raw mut flag_str);
    let flag_len = <basic_string<i8>>::__Cr_length_const_f9999(&raw const flag_str);
    if strncmp(str_, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const flag_str), flag_len) != 0 {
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
pub unsafe fn ParseFlag_bool_ptr(str_: *const i8, flag_name: *const i8, value: *mut bool) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseFlagValue(str_, flag_name, true);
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
pub unsafe fn ParseFlag(str_: *const i8, flag_name: *const i8, value: *mut i32) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseFlagValue(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        ParseInt32(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<21>(t_1.live(), c"The value of flag --".as_ptr() as *const [i8; 21]),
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
pub unsafe fn ParseFlag_string(str_: *const i8, flag_name: *const i8, value: *mut basic_string<i8>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseFlagValue(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    <basic_string<i8>>::op_assign_i8_ptr(value, value_str);
    true
}

/// Determines whether a string has a prefix that Google Test uses for its
/// flags, i.e., starts with GTEST_FLAG_PREFIX_ or GTEST_FLAG_PREFIX_DASH_.
/// If Google Test detects that a command line flag has its prefix but is not
/// recognized, it will print its help message. Flags starting with
/// GTEST_INTERNAL_PREFIX_ followed by "internal_" are considered Google Test
/// internal flags and do not trigger the help message.
pub unsafe fn HasGoogleTestFlagPrefix(mut str_: *const i8) -> bool {
    (SkipPrefix(c"--".as_ptr(), &raw mut str_)
        || SkipPrefix(c"-".as_ptr(), &raw mut str_)
        || SkipPrefix(c"/".as_ptr(), &raw mut str_))
        && !SkipPrefix(c"gtest_internal_".as_ptr(), &raw mut str_)
        && (SkipPrefix(c"gtest_".as_ptr(), &raw mut str_) || SkipPrefix(c"gtest-".as_ptr(), &raw mut str_))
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
pub unsafe fn PrintColorEncoded(mut str_: *const i8) {
    let mut color = g_test_color::kDefault; // The current color.
    // Conceptually, we split the string into segments divided by escape
    // sequences.  Then we print one segment at a time.  At the end of
    // each iteration, the str pointer advances to the beginning of the
    // next segment.
    loop {
        let p = strchr_i8_ptr_i32_83a14(str_, b'@' as i32);
        if p.is_null() {
            ColoredPrintf(color, c"%s".as_ptr(), rt::va!(str_));
            return;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            ColoredPrintf(
                color,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    <basic_string<i8>>::ctor_const_i8_ptr_0(t_1.p(), str_, p, rt::zeroed!(allocator<i8>));
                    t_1.live()
                })),
            );
        }
        let ch = *p.add(1);
        str_ = p.add(2);
        if ch as u8 == b'@' {
            ColoredPrintf(color, c"@".as_ptr(), rt::va!());
        } else if ch as u8 == b'D' {
            color = g_test_color::kDefault;
        } else if ch as u8 == b'R' {
            color = g_test_color::kRed;
        } else if ch as u8 == b'G' {
            color = g_test_color::kGreen;
        } else if ch as u8 == b'Y' {
            color = g_test_color::kYellow;
        } else {
            str_ = str_.sub(1);
        }
    }
}

pub static kColorEncodedHelpMessage: rt::Const<[i8; 3184]> = rt::Const::new(rt::chars(b"This program contains tests written using Google Test. You can use the\nfollowing command line flags to control its behavior:\n\nTest Selection:\n  @G--gtest_list_tests@D\n      List the names of all tests instead of running them. The name of\n      TEST(Foo, Bar) is \"Foo.Bar\".\n  @G--gtest_filter=@YPOSITIVE_PATTERNS[@G-@YNEGATIVE_PATTERNS]@D\n      Run only the tests whose name matches one of the positive patterns but\n      none of the negative patterns. '?' matches any single character; '*'\n      matches any substring; ':' separates two patterns.\n  @G--gtest_also_run_disabled_tests@D\n      Run all disabled tests too.\n\nTest Execution:\n  @G--gtest_repeat=@Y[COUNT]@D\n      Run the tests repeatedly; use a negative count to repeat forever.\n  @G--gtest_shuffle@D\n      Randomize tests' orders on every iteration.\n  @G--gtest_random_seed=@Y[NUMBER]@D\n      Random number seed to use for shuffling test orders (between 1 and\n      99999, or 0 to use a seed based on the current time).\n  @G--gtest_recreate_environments_when_repeating@D\n      Sets up and tears down the global test environment on each repeat\n      of the test.\n  @G--gtest_fail_fast@D\n      Stop running tests after the first failure.\n  @G--gtest_fail_if_no_test_linked@D\n      Fail if no test is linked into the test program.\n\nTest Output:\n  @G--gtest_color=@Y(@Gyes@Y|@Gno@Y|@Gauto@Y)@D\n      Enable/disable colored output. The default is @Gauto@D.\n  @G--gtest_brief=1@D\n      Only print test failures.\n  @G--gtest_print_time=0@D\n      Don't print the elapsed time of each test.\n  @G--gtest_print_utf8=0@D\n      Don't print UTF-8 characters as text.\n  @G--gtest_output=@Y(@Gjson@Y|@Gxml@Y)[@G:@YDIRECTORY_PATH@G/@Y|@G:@YFILE_PATH]@D\n      Generate a JSON or XML report in the given directory or with the given\n      file name. @YFILE_PATH@D defaults to @Gtest_detail.xml@D.\n  @G--gtest_stream_result_to=@YHOST@G:@YPORT@D\n      Stream test results to the given server.\n\nAssertion Behavior:\n  @G--gtest_death_test_style=@Y(@Gfast@Y|@Gthreadsafe@Y)@D\n      Set the default death test style.\n  @G--gtest_death_test_use_fork@D\n      Use fork() instead of clone() to spawn death test child processes.\n  @G--gtest_break_on_failure@D\n      Turn assertion failures into debugger break-points.\n  @G--gtest_throw_on_failure@D\n      Turn assertion failures into C++ exceptions for use by an external\n      test framework.\n  @G--gtest_catch_exceptions=0@D\n      Do not report exceptions as test failures. Instead, allow them\n      to crash the program or throw a pop-up (on Windows).\n  @G--gtest_stack_trace_depth=@Y[NUMBER]@D\n      Maximum number of stack frames to print when an assertion fails.\n\nExcept for @G--gtest_list_tests@D, you can alternatively set the corresponding\nenvironment variable of a flag (all letters in upper-case). For example, to\ndisable colored text output, you can either specify @G--gtest_color=no@D or set\nthe @GGTEST_COLOR@D environment variable to @Gno@D.\n\nFor more information, please read the Google Test documentation at\n@Ghttps://github.com/google/googletest/@D. If you find a bug in Google Test\n(not one in your own code or tests), please report it to\n@G<googletestframework@@googlegroups.com>@D.\n"));

pub unsafe fn ParseGoogleTestFlag(arg: *const i8) -> bool {
    let mut value = *FLAGS_gtest_also_run_disabled_tests.p();
    if ParseFlag_bool_ptr(arg, c"also_run_disabled_tests".as_ptr(), &raw mut value) {
        *FLAGS_gtest_also_run_disabled_tests.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_break_on_failure.p();
    if ParseFlag_bool_ptr(arg, c"break_on_failure".as_ptr(), &raw mut value) {
        *FLAGS_gtest_break_on_failure.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_catch_exceptions.p();
    if ParseFlag_bool_ptr(arg, c"catch_exceptions".as_ptr(), &raw mut value) {
        *FLAGS_gtest_catch_exceptions.p() = value;
        return true;
    }
    {
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gtest_color.p());
        let _value = rt::guard(value);
        if ParseFlag_string(arg, c"color".as_ptr(), value) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_color.p(), value);
            return true;
        }
    }
    {
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gtest_death_test_style.p());
        let _value_2 = rt::guard(value);
        if ParseFlag_string(arg, c"death_test_style".as_ptr(), value) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_death_test_style.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_gtest_death_test_use_fork.p();
    if ParseFlag_bool_ptr(arg, c"death_test_use_fork".as_ptr(), &raw mut value) {
        *FLAGS_gtest_death_test_use_fork.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_fail_fast.p();
    if ParseFlag_bool_ptr(arg, c"fail_fast".as_ptr(), &raw mut value) {
        *FLAGS_gtest_fail_fast.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_fail_if_no_test_linked.p();
    if ParseFlag_bool_ptr(arg, c"fail_if_no_test_linked".as_ptr(), &raw mut value) {
        *FLAGS_gtest_fail_if_no_test_linked.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_fail_if_no_test_selected.p();
    if ParseFlag_bool_ptr(arg, c"fail_if_no_test_selected".as_ptr(), &raw mut value) {
        *FLAGS_gtest_fail_if_no_test_selected.p() = value;
        return true;
    }
    {
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gtest_filter.p());
        let _value_3 = rt::guard(value);
        if ParseFlag_string(arg, c"filter".as_ptr(), value) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_filter.p(), value);
            return true;
        }
    }
    {
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gtest_internal_run_death_test.p());
        let _value_4 = rt::guard(value);
        if ParseFlag_string(arg, c"internal_run_death_test".as_ptr(), value) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_internal_run_death_test.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_gtest_list_tests.p();
    if ParseFlag_bool_ptr(arg, c"list_tests".as_ptr(), &raw mut value) {
        *FLAGS_gtest_list_tests.p() = value;
        return true;
    }
    {
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gtest_output.p());
        let _value_5 = rt::guard(value);
        if ParseFlag_string(arg, c"output".as_ptr(), value) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_output.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_gtest_brief.p();
    if ParseFlag_bool_ptr(arg, c"brief".as_ptr(), &raw mut value) {
        *FLAGS_gtest_brief.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_print_time.p();
    if ParseFlag_bool_ptr(arg, c"print_time".as_ptr(), &raw mut value) {
        *FLAGS_gtest_print_time.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_print_utf8.p();
    if ParseFlag_bool_ptr(arg, c"print_utf8".as_ptr(), &raw mut value) {
        *FLAGS_gtest_print_utf8.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_random_seed.p();
    if ParseFlag(arg, c"random_seed".as_ptr(), &raw mut value) {
        *FLAGS_gtest_random_seed.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_repeat.p();
    if ParseFlag(arg, c"repeat".as_ptr(), &raw mut value) {
        *FLAGS_gtest_repeat.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_shard_index.p();
    if ParseFlag(arg, c"shard_index".as_ptr(), &raw mut value) {
        *FLAGS_gtest_shard_index.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_total_shards.p();
    if ParseFlag(arg, c"total_shards".as_ptr(), &raw mut value) {
        *FLAGS_gtest_total_shards.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_recreate_environments_when_repeating.p();
    if ParseFlag_bool_ptr(arg, c"recreate_environments_when_repeating".as_ptr(), &raw mut value) {
        *FLAGS_gtest_recreate_environments_when_repeating.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_shuffle.p();
    if ParseFlag_bool_ptr(arg, c"shuffle".as_ptr(), &raw mut value) {
        *FLAGS_gtest_shuffle.p() = value;
        return true;
    }
    let mut value = *FLAGS_gtest_stack_trace_depth.p();
    if ParseFlag(arg, c"stack_trace_depth".as_ptr(), &raw mut value) {
        *FLAGS_gtest_stack_trace_depth.p() = value;
        return true;
    }
    {
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gtest_stream_result_to.p());
        let _value_6 = rt::guard(value);
        if ParseFlag_string(arg, c"stream_result_to".as_ptr(), value) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_stream_result_to.p(), value);
            return true;
        }
    }
    let mut value = *FLAGS_gtest_throw_on_failure.p();
    if ParseFlag_bool_ptr(arg, c"throw_on_failure".as_ptr(), &raw mut value) {
        *FLAGS_gtest_throw_on_failure.p() = value;
        return true;
    }
    false
}

pub unsafe fn LoadFlagsFromFile(path: *const basic_string<i8>) {
    let flagfile = FOpen(<basic_string<i8>>::__Cr_c_str_const_e0295(path), c"r".as_ptr());
    if flagfile.is_null() {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest.cc".as_ptr(),
                6847,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Unable to open file \"".as_ptr()),
                    FLAGS_gtest_flagfile.p(),
                ),
                c"\"".as_ptr(),
            );
        }
    }
    rt::local!(contents, basic_string<i8>);
    ReadEntireFile(contents, flagfile);
    let _contents = rt::guard(contents);
    FClose(flagfile);
    let mut lines = vector_string::new();
    let _lines = rt::guard(&raw mut lines);
    SplitString(contents, b'\n' as i8, &raw mut lines);
    let mut i: usize = 0;
    while i < vector_string::size(&raw const lines) {
        'next: {
            if <basic_string<i8>>::__Cr_empty_const_672c8(vector_string::op_index(&raw mut lines, i)) {
                break 'next;
            }
            if !ParseGoogleTestFlag(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(
                &raw mut lines,
                i,
            ))) {
                *g_help_flag.p() = true;
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn ParseFlagFileFlag(arg: *const i8) -> bool {
    rt::local!(flagfile_value, basic_string<i8>);
    <basic_string<i8>>::ctor(flagfile_value);
    let _flagfile_value = rt::guard(flagfile_value);
    if !ParseFlag_string(arg, c"flagfile".as_ptr(), flagfile_value) {
        return false;
    }
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_flagfile.p(), flagfile_value);
    LoadFlagsFromFile(flagfile_value);
    true
}

/// Parses the command line for Google Test flags, without initializing
/// other parts of Google Test.  The type parameter CharType can be
/// instantiated to either char or wchar_t.
pub unsafe fn ParseGoogleTestFlagsOnlyImpl_i8(argc: *mut i32, argv: *mut *mut i8) {
    let mut i: i32 = 1;
    while i < *argc {
        {
            let mut arg_string = rt::room!(basic_string<i8>);
            StreamableToString_i8_ptr(&raw mut arg_string, argv.offset(i as isize));
            let _arg_string = rt::guard(&raw mut arg_string);
            let arg = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const arg_string);
            let mut remove_flag = false;
            if ParseGoogleTestFlag(arg) {
                remove_flag = true;
            } else if ParseFlagFileFlag(arg) {
                remove_flag = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const arg_string, c"--help".as_ptr())
                || HasGoogleTestFlagPrefix(arg)
            {
                // Both help flag and unrecognized Google Test flags (excluding
                // internal ones) trigger help display.
                *g_help_flag.p() = true;
            }
            if remove_flag {
                // Shift the remainder of the argv list left by one.
                let mut j = i.wrapping_add(1);
                while j < *argc {
                    *argv.offset(j.wrapping_sub(1) as isize) = *argv.offset(j as isize);
                    j = j.wrapping_add(1);
                }
                // Decrements the argument count.
                *argc = (*argc).wrapping_sub(1);
                // Terminate the array with nullptr.
                *argv.offset(*argc as isize) = std::ptr::null_mut::<i8>();
                // We also need to decrement the iterator as we just removed
                // an element.
                i = i.wrapping_sub(1);
            }
        }
        i = i.wrapping_add(1);
    }
    if *g_help_flag.p() {
        // We print the help here instead of in RUN_ALL_TESTS(), as the
        // latter may not be called at all if the user is using Google
        // Test with another testing framework.
        PrintColorEncoded(kColorEncodedHelpMessage.p() as *const i8);
    }
}

pub unsafe fn ParseGoogleTestFlagsOnlyImpl_i32(argc: *mut i32, argv: *mut *mut i32) {
    let mut i: i32 = 1;
    while i < *argc {
        {
            let mut arg_string = rt::room!(basic_string<i8>);
            StreamableToString_i32_ptr(&raw mut arg_string, argv.offset(i as isize));
            let _arg_string = rt::guard(&raw mut arg_string);
            let arg = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const arg_string);
            let mut remove_flag = false;
            if ParseGoogleTestFlag(arg) {
                remove_flag = true;
            } else if ParseFlagFileFlag(arg) {
                remove_flag = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const arg_string, c"--help".as_ptr())
                || HasGoogleTestFlagPrefix(arg)
            {
                // Both help flag and unrecognized Google Test flags (excluding
                // internal ones) trigger help display.
                *g_help_flag.p() = true;
            }
            if remove_flag {
                // Shift the remainder of the argv list left by one.
                let mut j = i.wrapping_add(1);
                while j < *argc {
                    *argv.offset(j.wrapping_sub(1) as isize) = *argv.offset(j as isize);
                    j = j.wrapping_add(1);
                }
                // Decrements the argument count.
                *argc = (*argc).wrapping_sub(1);
                // Terminate the array with nullptr.
                *argv.offset(*argc as isize) = std::ptr::null_mut::<i32>();
                // We also need to decrement the iterator as we just removed
                // an element.
                i = i.wrapping_sub(1);
            }
        }
        i = i.wrapping_add(1);
    }
    if *g_help_flag.p() {
        // We print the help here instead of in RUN_ALL_TESTS(), as the
        // latter may not be called at all if the user is using Google
        // Test with another testing framework.
        PrintColorEncoded(kColorEncodedHelpMessage.p() as *const i8);
    }
}

/// Parses the command line for Google Test flags, without initializing
/// other parts of Google Test. This function updates argc and argv by removing
/// flags that are known to GoogleTest (including other user flags defined using
/// ABSL_FLAG if GoogleTest is built with GTEST_USE_ABSL). Other arguments
/// remain in place. Unrecognized flags are not reported and do not cause the
/// program to exit.
pub unsafe fn ParseGoogleTestFlagsOnly(argc: *mut i32, argv: *mut *mut i8) {
    ParseGoogleTestFlagsOnlyImpl_i8(argc, argv);
}

pub unsafe fn ParseGoogleTestFlagsOnly_i32_ptr_ptr(argc: *mut i32, argv: *mut *mut i32) {
    ParseGoogleTestFlagsOnlyImpl_i32(argc, argv);
}

/// The internal implementation of InitGoogleTest().
///
/// The type parameter CharType can be instantiated to either char or
/// wchar_t.
pub unsafe fn InitGoogleTestImpl_i8(argc: *mut i32, argv: *mut *mut i8) {
    // We don't want to run the initialization code twice.
    if GTestIsInitialized() {
        return;
    }
    if *argc <= 0 {
        return;
    }
    vector_string::__Cr_clear_1091c(g_argvs.p());
    let mut i: i32 = 0;
    while i != *argc {
        {
            rt::temp!(t_1, basic_string<i8>);
            StreamableToString_i8_ptr(t_1.p(), argv.offset(i as isize));
            vector_string::__Cr_push_back_string_ref_206d1(g_argvs.p(), t_1.live());
        }
        i = i.wrapping_add(1);
    }
    ParseGoogleTestFlagsOnly(argc, argv);
    UnitTestImpl::PostFlagParsingInit(GetUnitTestImpl());
}

pub unsafe fn InitGoogleTestImpl_i32(argc: *mut i32, argv: *mut *mut i32) {
    // We don't want to run the initialization code twice.
    if GTestIsInitialized() {
        return;
    }
    if *argc <= 0 {
        return;
    }
    vector_string::__Cr_clear_1091c(g_argvs.p());
    let mut i: i32 = 0;
    while i != *argc {
        {
            rt::temp!(t_1, basic_string<i8>);
            StreamableToString_i32_ptr(t_1.p(), argv.offset(i as isize));
            vector_string::__Cr_push_back_string_ref_206d1(g_argvs.p(), t_1.live());
        }
        i = i.wrapping_add(1);
    }
    ParseGoogleTestFlagsOnly_i32_ptr_ptr(argc, argv);
    UnitTestImpl::PostFlagParsingInit(GetUnitTestImpl());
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
pub unsafe fn InitGoogleTest_i32_ptr_i8_ptr_ptr(argc: *mut i32, argv: *mut *mut i8) {
    InitGoogleTestImpl_i8(argc, argv);
}

/// This overloaded version can be used in Windows programs compiled in
/// UNICODE mode.
pub unsafe fn InitGoogleTest_i32_ptr_i32_ptr_ptr(argc: *mut i32, argv: *mut *mut i32) {
    InitGoogleTestImpl_i32(argc, argv);
}

/// This overloaded version can be used on Arduino/embedded platforms where
/// there is no argc/argv.
pub unsafe fn InitGoogleTest() {
    // Since Arduino doesn't have a command line, fake out the argc/argv arguments
    let mut argc: i32 = 1;
    let arg0: *const i8 = c"dummy".as_ptr();
    let mut argv0 = arg0 as *mut i8;
    let argv = &raw mut argv0;
    InitGoogleTestImpl_i8(&raw mut argc, argv);
}

/// Returns the value of the first environment variable that is set and contains
/// a non-empty string. If there are none, returns the "fallback" string. Adds
/// the director-separator character as a suffix if not provided in the
/// environment variable value.
pub unsafe fn GetDirFromEnv(
    ret: *mut basic_string<i8>,
    environment_variables: initializer_list<*const i8>,
    fallback: *const i8,
    separator: i8,
) {
    for variable_name in rt::values(environment_variables.begin(), environment_variables.end()) {
        let value = GetEnv(variable_name);
        if !value.is_null() && *value.add(0) != 0 {
            if *value.add(rt::strlen(value).wrapping_sub(1)) != separator {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_1.p(), value, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                        ret,
                        <basic_string<i8>>::append_usize_i8(t_1.live(), 1, separator),
                    );
                }
                return;
            }
            <basic_string<i8>>::ctor_0(ret, value, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    <basic_string<i8>>::ctor_0(ret, fallback, rt::zeroed!(allocator<i8>));
}

pub unsafe fn TempDir(ret: *mut basic_string<i8>) {
    GetDirFromEnv(
        ret,
        initializer_list::<*const i8> {
            __begin_: &[c"TEST_TMPDIR".as_ptr(), c"TMPDIR".as_ptr()] as *const [*const i8; 2] as *const *const i8,
            __size_: 2,
        },
        c"/tmp/".as_ptr(),
        b'/' as i8,
    );
}

/// Returns the directory path (including terminating separator) of the current
/// executable as derived from argv[0].
pub unsafe fn GetCurrentExecutableDirectory(ret: *mut basic_string<i8>) {
    rt::local!(argv_0, FilePath);
    {
        rt::temp!(t_2, vector_string);
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            t_1.p(),
            vector_string::op_index(
                {
                    GetArgvs(t_2.p());
                    t_2.live()
                },
                0,
            ),
        );
        FilePath::ctor_string(argv_0, t_1.live());
    }
    let _argv_0 = rt::guard(argv_0);
    {
        rt::temp!(t_3, FilePath);
        FilePath::RemoveFileName(t_3.p(), argv_0);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, FilePath::string(t_3.live()));
    }
}

pub unsafe fn SrcDir(ret: *mut basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        GetDirFromEnv(
            ret,
            initializer_list::<*const i8> {
                __begin_: &[c"TEST_SRCDIR".as_ptr()] as *const [*const i8; 1] as *const *const i8,
                __size_: 1,
            },
            <basic_string<i8>>::__Cr_c_str_const_e0295({
                GetCurrentExecutableDirectory(t_1.p());
                t_1.live()
            }),
            b'/' as i8,
        );
    }
}

impl ScopedTrace {
    // Class ScopedTrace

    /// Pushes the given source file location and message onto a per-thread
    /// trace stack maintained by Google Test.
    pub unsafe fn PushTrace(this: *mut Self, file: *const i8, line: i32, message: *mut basic_string<i8>) {
        rt::local!(trace, TraceInfo);
        TraceInfo::ctor(trace);
        let _trace = rt::guard(trace);
        (*trace).file = file;
        (*trace).line = line;
        <basic_string<i8>>::swap(&raw mut (*trace).message, message);
        UnitTest::PushGTestTrace(UnitTest::GetInstance(), trace);
    }

    /// The d'tor pops the info pushed by the c'tor.
    ///
    /// Note that the d'tor is not virtual in order to be efficient.
    /// Don't inherit from ScopedTrace!
    /// Pops the info pushed by the c'tor.
    pub unsafe fn dtor(this: *mut Self) { UnitTest::PopGTestTrace(UnitTest::GetInstance()); }
}
