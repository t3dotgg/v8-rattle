// Copyright 2023 Google LLC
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
// From third_party/fuzztest/src/fuzztest/internal/configuration.cc, third_party/fuzztest/src/fuzztest/internal/configuration.h

use crate::imports;
use crate::imports::{construct_with_file_and_failure_msg, format_duration, str_cat};
use crate::lib::absl::log::internal::check_op::{check_eq_impl_usize, check_ge_impl};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::time::Duration;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::functional::function_6;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::src::heap::memory_pool::ConstructMove;
use crate::test_::unittests::copies::lib::absl::time::time::div;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{OperatorBase, StatusOrData_2};
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TimeBudgetType {
    PerTest,
    Total,
}

/// The configuration of a fuzz test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configuration {
    /// The location of the database that contains coverage, regression, and
    /// crashing inputs for each test binary and fuzz test in the project (eg.,
    /// ~/.cache/fuzztest).
    pub corpus_database: string,
    /// The directory path to export stats with a layout similar to
    /// `corpus_database`.
    pub stats_root: string,
    /// The root directory for Centipede workdirs, with a layout similar to
    /// `corpus_database`.
    pub workdir_root: string,
    /// The identifier of the test binary in the corpus database (eg.,
    /// relative/path/to/binary).
    pub binary_identifier: string,
    /// The fuzz tests in the test binary.
    pub fuzz_tests: vector<string, allocator<string>>,
    /// The fuzz tests in the current shard.
    pub fuzz_tests_in_current_shard: vector<string, allocator<string>>,
    /// If set, continue after a crashing input is found.
    pub continue_after_crash: bool,
    /// Generate separate TESTs that replay crashing inputs for the selected fuzz
    /// tests.
    pub reproduce_findings_as_separate_tests: bool,
    /// When working on a corpus database, a few steps can be performed for each
    /// test:
    ///   1. Replaying inputs from the database, by default the regression inputs
    ///      will be used.
    ///   2. Fuzzing with generated inputs, some of which trigger crashes.
    ///   3. Updating the database with the coverage-increasing and crashing
    ///      inputs.
    ///
    /// If set, coverage inputs are included for replaying.
    pub replay_coverage_inputs: bool,
    /// If set, further steps are skipped after replaying.
    pub only_replay: bool,
    /// If set, update the corpus database. In replay mode, the coverage inputs are
    /// not updated regardless of this value.
    pub update_corpus_database: bool,
    /// If set, replay without spawning subprocesses.
    pub replay_in_single_process: bool,
    /// If set, will be used when working on a corpus database to resume
    /// the progress in case the execution got interrupted.
    pub execution_id: OptionalStringBasicString,
    /// If set, print log from subprocesses spawned by FuzzTest.
    pub print_subprocess_log: bool,
    /// The timeout for cleaning up subprocesses spawned by FuzzTest.
    pub subprocess_cleanup_timeout: Duration,
    /// Stack limit in bytes.
    pub stack_limit: usize,
    /// RSS limit in bytes. Zero indicates no limit.
    pub rss_limit: usize,
    /// Time limit per test input.
    pub time_limit_per_input: Duration,
    /// Fuzzing or corpus replay time limit.
    pub time_limit: Duration,
    /// Whether the time limit is for each test or for all tests in the binary.
    pub time_budget_type: TimeBudgetType,
    /// The number of fuzzing jobs to run in parallel. Zero indicates that the
    /// number of jobs is unspecified by the test binary.
    pub jobs: usize,
    /// If set, the Centipede command to run in separate processes as the fuzzing
    /// engine.
    pub centipede_command: OptionalStringBasicString,
    /// When set, `FuzzTestFuzzer` replays only one input (no fuzzing is done).
    pub crashing_input_to_reproduce: OptionalStringBasicString,
    /// Number of attempts to replay a crash input.
    pub replay_crash_attempts: usize,
    /// A command template that could be used to replay a crashing input.
    /// The reproduction command template must have the following place holders:
    /// - $TEST_FILTER: for replaying only a subset of the tests in a binary.
    pub reproduction_command_template: OptionalStringBasicString,
    /// Preprocessing step for reproducing crashing input.
    /// Note: This field is not serialized and deserialized.
    /// TODO(b/329709054): Consider eliminating the field.
    pub preprocess_crash_reproducing: function_6,
}

impl Configuration {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).corpus_database = string::new_copy(&raw const (*other).corpus_database);
        (*this).stats_root = string::new_copy(&raw const (*other).stats_root);
        (*this).workdir_root = string::new_copy(&raw const (*other).workdir_root);
        (*this).binary_identifier = string::new_copy(&raw const (*other).binary_identifier);
        (*this).fuzz_tests = vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*other).fuzz_tests);
        (*this).fuzz_tests_in_current_shard =
            vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*other).fuzz_tests_in_current_shard);
        (*this).continue_after_crash = (*other).continue_after_crash;
        (*this).reproduce_findings_as_separate_tests = (*other).reproduce_findings_as_separate_tests;
        (*this).replay_coverage_inputs = (*other).replay_coverage_inputs;
        (*this).only_replay = (*other).only_replay;
        (*this).update_corpus_database = (*other).update_corpus_database;
        (*this).replay_in_single_process = (*other).replay_in_single_process;
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).execution_id,
            &raw const (*other).execution_id,
        );
        (*this).print_subprocess_log = (*other).print_subprocess_log;
        (*this).subprocess_cleanup_timeout = (*other).subprocess_cleanup_timeout;
        (*this).stack_limit = (*other).stack_limit;
        (*this).rss_limit = (*other).rss_limit;
        (*this).time_limit_per_input = (*other).time_limit_per_input;
        (*this).time_limit = (*other).time_limit;
        (*this).time_budget_type = (*other).time_budget_type;
        (*this).jobs = (*other).jobs;
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).centipede_command,
            &raw const (*other).centipede_command,
        );
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw const (*other).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*other).replay_crash_attempts;
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).reproduction_command_template,
            &raw const (*other).reproduction_command_template,
        );
        (*this).preprocess_crash_reproducing = function_6::new_copy(&raw const (*other).preprocess_crash_reproducing);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).corpus_database = string::new_move(&raw mut (*other).corpus_database);
        (*this).stats_root = string::new_move(&raw mut (*other).stats_root);
        (*this).workdir_root = string::new_move(&raw mut (*other).workdir_root);
        (*this).binary_identifier = string::new_move(&raw mut (*other).binary_identifier);
        (*this).fuzz_tests = vector::<string, allocator<string>>::new_move(&raw mut (*other).fuzz_tests);
        (*this).fuzz_tests_in_current_shard =
            vector::<string, allocator<string>>::new_move(&raw mut (*other).fuzz_tests_in_current_shard);
        (*this).continue_after_crash = (*other).continue_after_crash;
        (*this).reproduce_findings_as_separate_tests = (*other).reproduce_findings_as_separate_tests;
        (*this).replay_coverage_inputs = (*other).replay_coverage_inputs;
        (*this).only_replay = (*other).only_replay;
        (*this).update_corpus_database = (*other).update_corpus_database;
        (*this).replay_in_single_process = (*other).replay_in_single_process;
        OptionalStringBasicString::construct_move(&raw mut (*this).execution_id, &raw mut (*other).execution_id);
        (*this).print_subprocess_log = (*other).print_subprocess_log;
        (*this).subprocess_cleanup_timeout = (*other).subprocess_cleanup_timeout;
        (*this).stack_limit = (*other).stack_limit;
        (*this).rss_limit = (*other).rss_limit;
        (*this).time_limit_per_input = (*other).time_limit_per_input;
        (*this).time_limit = (*other).time_limit;
        (*this).time_budget_type = (*other).time_budget_type;
        (*this).jobs = (*other).jobs;
        OptionalStringBasicString::construct_move(
            &raw mut (*this).centipede_command,
            &raw mut (*other).centipede_command,
        );
        OptionalStringBasicString::construct_move(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw mut (*other).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*other).replay_crash_attempts;
        OptionalStringBasicString::construct_move(
            &raw mut (*this).reproduction_command_template,
            &raw mut (*other).reproduction_command_template,
        );
        (*this).preprocess_crash_reproducing = function_6::new_move(&raw mut (*other).preprocess_crash_reproducing);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_6::destroy(&raw mut (*this).preprocess_crash_reproducing);
        OptionalStringBasicString::destroy(&raw mut (*this).reproduction_command_template);
        OptionalStringBasicString::destroy(&raw mut (*this).crashing_input_to_reproduce);
        OptionalStringBasicString::destroy(&raw mut (*this).centipede_command);
        OptionalStringBasicString::destroy(&raw mut (*this).execution_id);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).fuzz_tests_in_current_shard);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).fuzz_tests);
        string::destroy(&raw mut (*this).binary_identifier);
        string::destroy(&raw mut (*this).workdir_root);
        string::destroy(&raw mut (*this).stats_root);
        string::destroy(&raw mut (*this).corpus_database);
    }
}

rt::forward!(Configuration as ConstructMove<*mut Configuration, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigurationClosure {
    pub _empty: u8,
}

impl rt::Destroy for Configuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Configuration) { Configuration::destroy(this) }
}

/// To be used by ABSL_FLAG for parsing TimeBudgetType.
pub unsafe fn absl_parse_flag(text: string_view, mode: *mut TimeBudgetType, error: *mut string) -> bool {
    if eq(text, string_view::of(c"per-test")) {
        *mode = TimeBudgetType::PerTest;
        return true;
    }
    if eq(text, string_view::of(c"total")) {
        *mode = TimeBudgetType::Total;
        return true;
    }
    string::assign_str_2(error, c"unknown value for enumeration".as_ptr());
    false
}

/// Returns the TimeBudgetType from flag string values. Returns an error if the
/// string is not representing a valid TimeBudgetType.
pub unsafe fn parse_time_budget_type(ret: *mut StatusOr<TimeBudgetType>, text: string_view) {
    let mut mode = TimeBudgetType::PerTest;
    rt::scoped!(string, error = string::new());
    if !absl_parse_flag(text, &raw mut mode, &raw mut error) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                string::to_string_view(&raw const error),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    52,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            <StatusOr<TimeBudgetType>>::construct_from_status(ret, t.live());
        }
        return;
    }
    <StatusOr<TimeBudgetType>>::construct_from_u_3(ret, mode);
}

/// To be used by ABSL_FLAG for stringifying TimeBudgetType.
pub unsafe fn absl_unparse_flag(ret: *mut string, mode: TimeBudgetType) {
    match mode {
        TimeBudgetType::PerTest => {
            *ret = string::with_s(c"per-test".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        TimeBudgetType::Total => {
            *ret = string::with_s(c"total".as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn space_for<T: Copy>(p1: *const T) -> usize { size_of::<T>() }

pub unsafe fn space_for_string_view(str_: string_view) -> usize {
    space_for::<usize>(&str_.size()).wrapping_add(str_.size())
}

pub unsafe fn space_for_string(str_: *const string) -> usize { space_for_string_view(string::to_string_view(str_)) }

pub unsafe fn space_for_string_optional(obj: *const OptionalStringBasicString) -> usize {
    space_for::<bool>(&__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
        &raw const (*obj).base.base.base.base.base,
    ))
    .wrapping_add(
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*obj).base.base.base.base.base,
        ) {
            space_for_string(OptionalStringBasicString::deref(obj))
        } else {
            0
        },
    )
}

pub unsafe fn space_for_string_vector(vec: *const vector<string, allocator<string>>) -> usize {
    let mut space_for_strings: usize = 0;
    for str_ in
        rt::each(vector::<string, allocator<string>>::begin(vec).__i, vector::<string, allocator<string>>::end(vec).__i)
    {
        space_for_strings = space_for_strings.wrapping_add(space_for_string(str_));
    }
    space_for::<usize>(&vector::<string, allocator<string>>::size(vec)).wrapping_add(space_for_strings)
}

pub unsafe fn write_integral<IntT: Copy>(out: *mut string, mut offset: usize, mut val: IntT) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &string::size(out),
            &offset.wrapping_add(space_for::<IntT>(&raw const val)),
            c"out.size() >= offset + SpaceFor(val)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                102,
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    rt::memcpy(
        string::data_mut(out).add(offset) as *mut rt::c_void,
        &raw mut val as *const rt::c_void,
        space_for::<IntT>(&raw const val),
    );
    offset = offset.wrapping_add(space_for::<IntT>(&raw const val));
    offset
}

pub unsafe fn write_string(out: *mut string, mut offset: usize, str_: string_view) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &string::size(out),
            &offset.wrapping_add(space_for_string_view(str_)),
            c"out.size() >= offset + SpaceFor(str)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                109,
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    offset = write_integral::<usize>(out, offset, str_.size());
    rt::memcpy(string::data_mut(out).add(offset) as *mut rt::c_void, str_.data() as *const rt::c_void, str_.size());
    offset = offset.wrapping_add(str_.size());
    offset
}

pub unsafe fn write_optional_string(
    out: *mut string,
    mut offset: usize,
    str_: *const OptionalStringBasicString,
) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &string::size(out),
            &offset.wrapping_add(space_for_string_optional(str_)),
            c"out.size() >= offset + SpaceFor(str)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                118,
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    offset = write_integral::<bool>(
        out,
        offset,
        __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*str_).base.base.base.base.base,
        ),
    );
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
        &raw const (*str_).base.base.base.base.base,
    ) {
        offset = write_string(out, offset, string::to_string_view(OptionalStringBasicString::deref(str_)));
    }
    offset
}

pub unsafe fn write_vector_of_strings(
    out: *mut string,
    mut offset: usize,
    vec: *const vector<string, allocator<string>>,
) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &string::size(out),
            &offset.wrapping_add(space_for_string_vector(vec)),
            c"out.size() >= offset + SpaceFor(vec)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                128,
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    offset = write_integral::<usize>(out, offset, vector::<string, allocator<string>>::size(vec));
    for str_ in
        rt::each(vector::<string, allocator<string>>::begin(vec).__i, vector::<string, allocator<string>>::end(vec).__i)
    {
        offset = write_string(out, offset, string::to_string_view(str_));
    }
    offset
}

pub unsafe fn consume_bool(ret: *mut StatusOr<bool, StatusOrData_2<bool>>, buffer: *mut string_view) {
    let mut val = false;
    if (*buffer).size() < space_for::<bool>(&raw const val) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                string_view::of(c"Couldn't consume a value from a buffer."),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    146,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr::<bool, StatusOrData_2<bool>>::construct_from_status(ret, t.live());
        }
        return;
    }
    rt::memcpy(
        &raw mut val as *mut rt::c_void,
        (*buffer).data() as *const rt::c_void,
        space_for::<bool>(&raw const val),
    );
    string_view::remove_prefix(buffer, space_for::<bool>(&raw const val));
    StatusOr::<bool, StatusOrData_2<bool>>::construct_from_u_2::<bool, bool>(ret, val);
}

pub unsafe fn consume_usize(ret: *mut StatusOr<usize>, buffer: *mut string_view) {
    let mut val: usize = 0;
    if (*buffer).size() < space_for::<usize>(&raw const val) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                string_view::of(c"Couldn't consume a value from a buffer."),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    146,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            <StatusOr<usize>>::construct_from_status(ret, t.live());
        }
        return;
    }
    rt::memcpy(
        &raw mut val as *mut rt::c_void,
        (*buffer).data() as *const rt::c_void,
        space_for::<usize>(&raw const val),
    );
    string_view::remove_prefix(buffer, space_for::<usize>(&raw const val));
    <StatusOr<usize>>::construct_from_u_3(ret, val);
}

pub unsafe fn consume_string(ret: *mut StatusOr<string>, buffer: *mut string_view) {
    let mut size = rt::room!(StatusOr<usize>);
    consume_usize(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !<StatusOr<usize>>::ok(&raw const size) {
        {
            rt::temp!(t, Status);
            <StatusOr<usize>>::status_move(t.p(), &raw mut size);
            <StatusOr<string>>::construct_from_status(ret, t.live());
        }
        return;
    }
    if (*buffer).size() < *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                string_view::of(c"Couldn't consume a value from a buffer."),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    157,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            <StatusOr<string>>::construct_from_status(ret, t.live());
        }
        return;
    }
    rt::scoped!(
        string,
        str_ = string::with_s_and_n(
            (*buffer).data(),
            *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>),
            rt::zeroed!(allocator<i8>)
        )
    );
    string_view::remove_prefix(buffer, *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>));
    <StatusOr<string>>::construct_from_u(ret, &raw mut str_);
}

pub unsafe fn consume_optional_string(ret: *mut StatusOr<OptionalStringBasicString>, buffer: *mut string_view) {
    let mut has_value = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
    consume_bool(&raw mut has_value, buffer);
    let _has_value = rt::guard(&raw mut has_value);
    if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const has_value) {
        {
            rt::temp!(t, Status);
            StatusOr::<bool, StatusOrData_2<bool>>::status_move(t.p(), &raw mut has_value);
            <StatusOr<OptionalStringBasicString>>::construct_from_status(ret, t.live());
        }
        return;
    }
    if !*OperatorBase::<bool>::deref_mut_bool(&raw mut has_value as *mut OperatorBase<bool>) {
        <StatusOr<OptionalStringBasicString>>::construct_from_u_string(ret, NULLOPT);
        return;
    }
    {
        rt::temp!(t, StatusOr<string>);
        consume_string(t.p(), buffer);
        <StatusOr<OptionalStringBasicString>>::construct::<string>(ret, t.live());
    }
}

pub unsafe fn consume_vector_of_strings(
    ret: *mut StatusOr<vector<string, allocator<string>>>,
    buffer: *mut string_view,
) {
    let mut size = rt::room!(StatusOr<usize>);
    consume_usize(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !<StatusOr<usize>>::ok(&raw const size) {
        {
            rt::temp!(t, Status);
            <StatusOr<usize>>::status_move(t.p(), &raw mut size);
            <StatusOr<vector<string, allocator<string>>>>::construct_from_status(ret, t.live());
        }
        return;
    }
    if (*buffer).size() < *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                string_view::of(c"Couldn't consume a value from a buffer."),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    176,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            <StatusOr<vector<string, allocator<string>>>>::construct_from_status(ret, t.live());
        }
        return;
    }
    rt::scoped!(vector<string, allocator<string>>, vec = vector::<string, allocator<string>>::new());
    vector::<string, allocator<string>>::reserve(
        &raw mut vec,
        *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>),
    );
    let mut i: usize = 0;
    while i < *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>) {
        {
            rt::object!(StatusOr<string>, str_ = consume_string(buffer));
            if !<StatusOr<string>>::ok(str_) {
                {
                    rt::temp!(t, Status);
                    <StatusOr<string>>::status_move(t.p(), str_);
                    <StatusOr<vector<string, allocator<string>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            vector::<string, allocator<string>>::push_back(
                &raw mut vec,
                OperatorBase::<string>::deref_move(str_ as *mut OperatorBase<string>),
            );
        }
        i += 1;
    }
    <StatusOr<vector<string, allocator<string>>>>::construct_from_u(ret, &raw mut vec);
}

pub unsafe fn parse_duration(ret: *mut StatusOr<Duration>, duration: string_view) {
    rt::local!(result = Duration::construct());
    if !imports::parse_duration(duration, result) {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            rt::temp!(t_4, Status);
            status::invalid_argument_error(
                t_4.p(),
                {
                    str_cat(
                        t_2.p(),
                        {
                            t = AlphaNum::new(c"Couldn't parse a duration: ".as_ptr());
                            &raw const t
                        },
                        {
                            t_3 = AlphaNum::from_string_view(duration);
                            &raw const t_3
                        },
                    );
                    t_2.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    191,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            <StatusOr<Duration>>::construct_from_status(ret, t_4.live());
        }
        return;
    }
    <StatusOr<Duration>>::construct_from_u_3(ret, *result);
}

impl Configuration {
    pub unsafe fn serialize(ret: *mut string, this: *const Self) {
        rt::object!(string, subprocess_cleanup_timeout_str = format_duration((*this).subprocess_cleanup_timeout));
        rt::object!(string, time_limit_per_input_str = format_duration((*this).time_limit_per_input));
        rt::object!(string, time_limit_str = format_duration((*this).time_limit));
        rt::object!(string, time_budget_type_str = absl_unparse_flag((*this).time_budget_type));
        *ret = string::new();
        let _out = rt::guard(ret);
        string::resize(
            ret,
            space_for_string(&raw const (*this).corpus_database)
                .wrapping_add(space_for_string(&raw const (*this).stats_root))
                .wrapping_add(space_for_string(&raw const (*this).workdir_root))
                .wrapping_add(space_for_string(&raw const (*this).binary_identifier))
                .wrapping_add(space_for_string_vector(&raw const (*this).fuzz_tests))
                .wrapping_add(space_for_string_vector(&raw const (*this).fuzz_tests_in_current_shard))
                .wrapping_add(space_for::<bool>(&raw const (*this).continue_after_crash))
                .wrapping_add(space_for::<bool>(&raw const (*this).reproduce_findings_as_separate_tests))
                .wrapping_add(space_for::<bool>(&raw const (*this).replay_coverage_inputs))
                .wrapping_add(space_for::<bool>(&raw const (*this).only_replay))
                .wrapping_add(space_for::<bool>(&raw const (*this).update_corpus_database))
                .wrapping_add(space_for::<bool>(&raw const (*this).replay_in_single_process))
                .wrapping_add(space_for_string_optional(&raw const (*this).execution_id))
                .wrapping_add(space_for::<bool>(&raw const (*this).print_subprocess_log))
                .wrapping_add(space_for_string(subprocess_cleanup_timeout_str))
                .wrapping_add(space_for::<usize>(&raw const (*this).stack_limit))
                .wrapping_add(space_for::<usize>(&raw const (*this).rss_limit))
                .wrapping_add(space_for_string(time_limit_per_input_str))
                .wrapping_add(space_for_string(time_limit_str))
                .wrapping_add(space_for_string(time_budget_type_str))
                .wrapping_add(space_for::<usize>(&raw const (*this).jobs))
                .wrapping_add(space_for_string_optional(&raw const (*this).centipede_command))
                .wrapping_add(space_for_string_optional(&raw const (*this).crashing_input_to_reproduce))
                .wrapping_add(space_for::<usize>(&raw const (*this).replay_crash_attempts))
                .wrapping_add(space_for_string_optional(&raw const (*this).reproduction_command_template)),
        );
        let mut offset: usize = 0;
        offset = write_string(ret, offset, string::to_string_view(&raw const (*this).corpus_database));
        offset = write_string(ret, offset, string::to_string_view(&raw const (*this).stats_root));
        offset = write_string(ret, offset, string::to_string_view(&raw const (*this).workdir_root));
        offset = write_string(ret, offset, string::to_string_view(&raw const (*this).binary_identifier));
        offset = write_vector_of_strings(ret, offset, &raw const (*this).fuzz_tests);
        offset = write_vector_of_strings(ret, offset, &raw const (*this).fuzz_tests_in_current_shard);
        offset = write_integral::<bool>(ret, offset, (*this).continue_after_crash);
        offset = write_integral::<bool>(ret, offset, (*this).reproduce_findings_as_separate_tests);
        offset = write_integral::<bool>(ret, offset, (*this).replay_coverage_inputs);
        offset = write_integral::<bool>(ret, offset, (*this).only_replay);
        offset = write_integral::<bool>(ret, offset, (*this).update_corpus_database);
        offset = write_integral::<bool>(ret, offset, (*this).replay_in_single_process);
        offset = write_optional_string(ret, offset, &raw const (*this).execution_id);
        offset = write_integral::<bool>(ret, offset, (*this).print_subprocess_log);
        offset = write_string(ret, offset, string::to_string_view(subprocess_cleanup_timeout_str));
        offset = write_integral::<usize>(ret, offset, (*this).stack_limit);
        offset = write_integral::<usize>(ret, offset, (*this).rss_limit);
        offset = write_string(ret, offset, string::to_string_view(time_limit_per_input_str));
        offset = write_string(ret, offset, string::to_string_view(time_limit_str));
        offset = write_string(ret, offset, string::to_string_view(time_budget_type_str));
        offset = write_integral::<usize>(ret, offset, (*this).jobs);
        offset = write_optional_string(ret, offset, &raw const (*this).centipede_command);
        offset = write_optional_string(ret, offset, &raw const (*this).crashing_input_to_reproduce);
        offset = write_integral::<usize>(ret, offset, (*this).replay_crash_attempts);
        offset = write_optional_string(ret, offset, &raw const (*this).reproduction_command_template);
        loop {
            let absl_log_internal_check_op_result =
                check_eq_impl_usize(&{ offset }, &string::size(ret), c"offset == out.size()".as_ptr());
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                    248,
                    absl_log_internal_check_op_result,
                );
                rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
            }
        }
        core::mem::forget(_out);
    }

    pub unsafe fn deserialize(ret: *mut StatusOr<Self>, serialized: string_view) {
        DeserializeClosure::call(ret, &mut DeserializeClosure { serialized });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeClosure {
    pub serialized: string_view,
}

impl DeserializeClosure {
    #[inline]
    pub unsafe fn call(ret: *mut StatusOr<Configuration>, this: *mut Self) {
        rt::object!(StatusOr<string>, corpus_database = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(corpus_database) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), corpus_database);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<string>, stats_root = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(stats_root) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), stats_root);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<string>, workdir_root = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(workdir_root) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), workdir_root);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<string>, binary_identifier = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(binary_identifier) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), binary_identifier);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<vector<string, allocator<string>>>,
            fuzz_tests = consume_vector_of_strings(&raw mut (*this).serialized)
        );
        if !<StatusOr<vector<string, allocator<string>>>>::ok(fuzz_tests) {
            {
                rt::temp!(t, Status);
                <StatusOr<vector<string, allocator<string>>>>::status_move(t.p(), fuzz_tests);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<vector<string, allocator<string>>>,
            fuzz_tests_in_current_shard = consume_vector_of_strings(&raw mut (*this).serialized)
        );
        if !<StatusOr<vector<string, allocator<string>>>>::ok(fuzz_tests_in_current_shard) {
            {
                rt::temp!(t, Status);
                <StatusOr<vector<string, allocator<string>>>>::status_move(t.p(), fuzz_tests_in_current_shard);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut continue_after_crash = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
        consume_bool(&raw mut continue_after_crash, &raw mut (*this).serialized);
        let _continue_after_crash = rt::guard(&raw mut continue_after_crash);
        if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const continue_after_crash) {
            {
                rt::temp!(t, Status);
                StatusOr::<bool, StatusOrData_2<bool>>::status_move(t.p(), &raw mut continue_after_crash);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut reproduce_findings_as_separate_tests = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
        consume_bool(&raw mut reproduce_findings_as_separate_tests, &raw mut (*this).serialized);
        let _reproduce_findings_as_separate_tests = rt::guard(&raw mut reproduce_findings_as_separate_tests);
        if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const reproduce_findings_as_separate_tests) {
            {
                rt::temp!(t, Status);
                StatusOr::<bool, StatusOrData_2<bool>>::status_move(
                    t.p(),
                    &raw mut reproduce_findings_as_separate_tests,
                );
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut replay_coverage_inputs = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
        consume_bool(&raw mut replay_coverage_inputs, &raw mut (*this).serialized);
        let _replay_coverage_inputs = rt::guard(&raw mut replay_coverage_inputs);
        if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const replay_coverage_inputs) {
            {
                rt::temp!(t, Status);
                StatusOr::<bool, StatusOrData_2<bool>>::status_move(t.p(), &raw mut replay_coverage_inputs);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut only_replay = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
        consume_bool(&raw mut only_replay, &raw mut (*this).serialized);
        let _only_replay = rt::guard(&raw mut only_replay);
        if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const only_replay) {
            {
                rt::temp!(t, Status);
                StatusOr::<bool, StatusOrData_2<bool>>::status_move(t.p(), &raw mut only_replay);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut update_corpus_database = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
        consume_bool(&raw mut update_corpus_database, &raw mut (*this).serialized);
        let _update_corpus_database = rt::guard(&raw mut update_corpus_database);
        if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const update_corpus_database) {
            {
                rt::temp!(t, Status);
                StatusOr::<bool, StatusOrData_2<bool>>::status_move(t.p(), &raw mut update_corpus_database);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut replay_in_single_process = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
        consume_bool(&raw mut replay_in_single_process, &raw mut (*this).serialized);
        let _replay_in_single_process = rt::guard(&raw mut replay_in_single_process);
        if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const replay_in_single_process) {
            {
                rt::temp!(t, Status);
                StatusOr::<bool, StatusOrData_2<bool>>::status_move(t.p(), &raw mut replay_in_single_process);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<OptionalStringBasicString>,
            execution_id = consume_optional_string(&raw mut (*this).serialized)
        );
        if !<StatusOr<OptionalStringBasicString>>::ok(execution_id) {
            {
                rt::temp!(t, Status);
                <StatusOr<OptionalStringBasicString>>::status_move(t.p(), execution_id);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut print_subprocess_log = rt::room!(StatusOr<bool, StatusOrData_2<bool>>);
        consume_bool(&raw mut print_subprocess_log, &raw mut (*this).serialized);
        let _print_subprocess_log = rt::guard(&raw mut print_subprocess_log);
        if !StatusOr::<bool, StatusOrData_2<bool>>::ok(&raw const print_subprocess_log) {
            {
                rt::temp!(t, Status);
                StatusOr::<bool, StatusOrData_2<bool>>::status_move(t.p(), &raw mut print_subprocess_log);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<string>, subprocess_cleanup_timeout_str = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(subprocess_cleanup_timeout_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), subprocess_cleanup_timeout_str);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut stack_limit = rt::room!(StatusOr<usize>);
        consume_usize(&raw mut stack_limit, &raw mut (*this).serialized);
        let _stack_limit = rt::guard(&raw mut stack_limit);
        if !<StatusOr<usize>>::ok(&raw const stack_limit) {
            {
                rt::temp!(t, Status);
                <StatusOr<usize>>::status_move(t.p(), &raw mut stack_limit);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut rss_limit = rt::room!(StatusOr<usize>);
        consume_usize(&raw mut rss_limit, &raw mut (*this).serialized);
        let _rss_limit = rt::guard(&raw mut rss_limit);
        if !<StatusOr<usize>>::ok(&raw const rss_limit) {
            {
                rt::temp!(t, Status);
                <StatusOr<usize>>::status_move(t.p(), &raw mut rss_limit);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<string>, time_limit_per_input_str = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(time_limit_per_input_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), time_limit_per_input_str);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<string>, time_limit_str = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(time_limit_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), time_limit_str);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<string>, time_budget_type_str = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<string>>::ok(time_budget_type_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<string>>::status_move(t.p(), time_budget_type_str);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut jobs = rt::room!(StatusOr<usize>);
        consume_usize(&raw mut jobs, &raw mut (*this).serialized);
        let _jobs = rt::guard(&raw mut jobs);
        if !<StatusOr<usize>>::ok(&raw const jobs) {
            {
                rt::temp!(t, Status);
                <StatusOr<usize>>::status_move(t.p(), &raw mut jobs);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<OptionalStringBasicString>,
            centipede_command = consume_optional_string(&raw mut (*this).serialized)
        );
        if !<StatusOr<OptionalStringBasicString>>::ok(centipede_command) {
            {
                rt::temp!(t, Status);
                <StatusOr<OptionalStringBasicString>>::status_move(t.p(), centipede_command);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<OptionalStringBasicString>,
            crashing_input_to_reproduce = consume_optional_string(&raw mut (*this).serialized)
        );
        if !<StatusOr<OptionalStringBasicString>>::ok(crashing_input_to_reproduce) {
            {
                rt::temp!(t, Status);
                <StatusOr<OptionalStringBasicString>>::status_move(t.p(), crashing_input_to_reproduce);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut replay_crash_attempts = rt::room!(StatusOr<usize>);
        consume_usize(&raw mut replay_crash_attempts, &raw mut (*this).serialized);
        let _replay_crash_attempts = rt::guard(&raw mut replay_crash_attempts);
        if !<StatusOr<usize>>::ok(&raw const replay_crash_attempts) {
            {
                rt::temp!(t, Status);
                <StatusOr<usize>>::status_move(t.p(), &raw mut replay_crash_attempts);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<OptionalStringBasicString>,
            reproduction_command_template = consume_optional_string(&raw mut (*this).serialized)
        );
        if !<StatusOr<OptionalStringBasicString>>::ok(reproduction_command_template) {
            {
                rt::temp!(t, Status);
                <StatusOr<OptionalStringBasicString>>::status_move(t.p(), reproduction_command_template);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        if !(*this).serialized.empty() {
            {
                rt::temp!(t, Status);
                invalid_argument_error(
                    t.p(),
                    string_view::of(c"Buffer is not empty after consuming a serialized configuration."),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        285,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                    ),
                );
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            subprocess_cleanup_timeout = parse_duration(string::to_string_view(OperatorBase::<string>::deref_mut(
                subprocess_cleanup_timeout_str as *mut OperatorBase<string>
            )))
        );
        if !<StatusOr<Duration>>::ok(subprocess_cleanup_timeout) {
            {
                rt::temp!(t, Status);
                <StatusOr<Duration>>::status_move(t.p(), subprocess_cleanup_timeout);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            time_limit_per_input = parse_duration(string::to_string_view(OperatorBase::<string>::deref_mut(
                time_limit_per_input_str as *mut OperatorBase<string>
            )))
        );
        if !<StatusOr<Duration>>::ok(time_limit_per_input) {
            {
                rt::temp!(t, Status);
                <StatusOr<Duration>>::status_move(t.p(), time_limit_per_input);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            time_limit = parse_duration(string::to_string_view(OperatorBase::<string>::deref_mut(
                time_limit_str as *mut OperatorBase<string>
            )))
        );
        if !<StatusOr<Duration>>::ok(time_limit) {
            {
                rt::temp!(t, Status);
                <StatusOr<Duration>>::status_move(t.p(), time_limit);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<TimeBudgetType>,
            time_budget_type = parse_time_budget_type(string::to_string_view(OperatorBase::<string>::deref_mut(
                time_budget_type_str as *mut OperatorBase<string>
            )))
        );
        if !<StatusOr<TimeBudgetType>>::ok(time_budget_type) {
            {
                rt::temp!(t, Status);
                <StatusOr<TimeBudgetType>>::status_move(t.p(), time_budget_type);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, Configuration);
            let v = t.p();
            (*v).corpus_database =
                string::new_move(OperatorBase::<string>::deref_move(corpus_database as *mut OperatorBase<string>));
            (*v).stats_root =
                string::new_move(OperatorBase::<string>::deref_move(stats_root as *mut OperatorBase<string>));
            (*v).workdir_root =
                string::new_move(OperatorBase::<string>::deref_move(workdir_root as *mut OperatorBase<string>));
            (*v).binary_identifier =
                string::new_move(OperatorBase::<string>::deref_move(binary_identifier as *mut OperatorBase<string>));
            (*v).fuzz_tests = vector::<string, allocator<string>>::new_move(OperatorBase::<
                vector<string, allocator<string>>,
            >::deref_move(
                fuzz_tests as *mut OperatorBase<vector<string, allocator<string>>>,
            ));
            (*v).fuzz_tests_in_current_shard = vector::<string, allocator<string>>::new_move(OperatorBase::<
                vector<string, allocator<string>>,
            >::deref_move(
                fuzz_tests_in_current_shard as *mut OperatorBase<vector<string, allocator<string>>>,
            ));
            (*v).continue_after_crash =
                *OperatorBase::<bool>::deref_mut_bool(&raw mut continue_after_crash as *mut OperatorBase<bool>);
            (*v).reproduce_findings_as_separate_tests = *OperatorBase::<bool>::deref_mut_bool(
                &raw mut reproduce_findings_as_separate_tests as *mut OperatorBase<bool>,
            );
            (*v).replay_coverage_inputs =
                *OperatorBase::<bool>::deref_mut_bool(&raw mut replay_coverage_inputs as *mut OperatorBase<bool>);
            (*v).only_replay = *OperatorBase::<bool>::deref_mut_bool(&raw mut only_replay as *mut OperatorBase<bool>);
            (*v).update_corpus_database =
                *OperatorBase::<bool>::deref_mut_bool(&raw mut update_corpus_database as *mut OperatorBase<bool>);
            (*v).replay_in_single_process =
                *OperatorBase::<bool>::deref_mut_bool(&raw mut replay_in_single_process as *mut OperatorBase<bool>);
            OptionalStringBasicString::construct_move(
                &raw mut (*v).execution_id,
                OperatorBase::<OptionalStringBasicString>::deref_move(
                    execution_id as *mut OperatorBase<OptionalStringBasicString>,
                ),
            );
            (*v).print_subprocess_log =
                *OperatorBase::<bool>::deref_mut_bool(&raw mut print_subprocess_log as *mut OperatorBase<bool>);
            (*v).subprocess_cleanup_timeout =
                *OperatorBase::<Duration>::deref_mut(subprocess_cleanup_timeout as *mut OperatorBase<Duration>);
            (*v).stack_limit = *OperatorBase::<usize>::deref_mut(&raw mut stack_limit as *mut OperatorBase<usize>);
            (*v).rss_limit = *OperatorBase::<usize>::deref_mut(&raw mut rss_limit as *mut OperatorBase<usize>);
            (*v).time_limit_per_input =
                *OperatorBase::<Duration>::deref_mut(time_limit_per_input as *mut OperatorBase<Duration>);
            (*v).time_limit = *OperatorBase::<Duration>::deref_mut(time_limit as *mut OperatorBase<Duration>);
            (*v).time_budget_type =
                *OperatorBase::<TimeBudgetType>::deref_mut(time_budget_type as *mut OperatorBase<TimeBudgetType>);
            (*v).jobs = *OperatorBase::<usize>::deref_mut(&raw mut jobs as *mut OperatorBase<usize>);
            OptionalStringBasicString::construct_move(
                &raw mut (*v).centipede_command,
                OperatorBase::<OptionalStringBasicString>::deref_move(
                    centipede_command as *mut OperatorBase<OptionalStringBasicString>,
                ),
            );
            OptionalStringBasicString::construct_move(
                &raw mut (*v).crashing_input_to_reproduce,
                OperatorBase::<OptionalStringBasicString>::deref_move(
                    crashing_input_to_reproduce as *mut OperatorBase<OptionalStringBasicString>,
                ),
            );
            (*v).replay_crash_attempts =
                *OperatorBase::<usize>::deref_mut(&raw mut replay_crash_attempts as *mut OperatorBase<usize>);
            OptionalStringBasicString::construct_move(
                &raw mut (*v).reproduction_command_template,
                OperatorBase::<OptionalStringBasicString>::deref_move(
                    reproduction_command_template as *mut OperatorBase<OptionalStringBasicString>,
                ),
            );
            function_6::construct::<ConfigurationClosure>(
                &raw mut (*v).preprocess_crash_reproducing,
                ConfigurationClosure { _empty: 0 },
            );
            <StatusOr<Configuration>>::construct_from_u_2::<*mut Configuration, Configuration>(ret, t.live());
        }
    }
}

impl Configuration {
    pub unsafe fn get_time_limit_per_test(this: *const Self) -> Duration {
        match (*this).time_budget_type {
            TimeBudgetType::PerTest => (*this).time_limit,
            TimeBudgetType::Total => div(
                (*this).time_limit,
                vector::<string, allocator<string>>::size(&raw const (*this).fuzz_tests_in_current_shard),
            ),
        }
    }
}
