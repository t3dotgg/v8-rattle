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
use crate::lib::absl::log::internal::check_op::check_eq_impl_usize;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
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
use crate::test_::unittests::copies::lib::absl::time::time::div;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{OperatorBase, StatusOrData_2};
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::logging::fuzztest_check_ge;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().corpus_database = string::new_copy(other.corpus_database.p());
        self.m().stats_root = string::new_copy(other.stats_root.p());
        self.m().workdir_root = string::new_copy(other.workdir_root.p());
        self.m().binary_identifier = string::new_copy(other.binary_identifier.p());
        self.m().fuzz_tests = vector::new_copy_vector(other.fuzz_tests.p());
        self.m().fuzz_tests_in_current_shard = vector::new_copy_vector(other.fuzz_tests_in_current_shard.p());
        self.m().continue_after_crash = other.continue_after_crash;
        self.m().reproduce_findings_as_separate_tests = other.reproduce_findings_as_separate_tests;
        self.m().replay_coverage_inputs = other.replay_coverage_inputs;
        self.m().only_replay = other.only_replay;
        self.m().update_corpus_database = other.update_corpus_database;
        self.m().replay_in_single_process = other.replay_in_single_process;
        self.execution_id.construct_copy_optional(other.execution_id.p());
        self.m().print_subprocess_log = other.print_subprocess_log;
        self.m().subprocess_cleanup_timeout = other.subprocess_cleanup_timeout;
        self.m().stack_limit = other.stack_limit;
        self.m().rss_limit = other.rss_limit;
        self.m().time_limit_per_input = other.time_limit_per_input;
        self.m().time_limit = other.time_limit;
        self.m().time_budget_type = other.time_budget_type;
        self.m().jobs = other.jobs;
        self.centipede_command.construct_copy_optional(other.centipede_command.p());
        self.crashing_input_to_reproduce.construct_copy_optional(other.crashing_input_to_reproduce.p());
        self.m().replay_crash_attempts = other.replay_crash_attempts;
        self.reproduction_command_template.construct_copy_optional(other.reproduction_command_template.p());
        self.m().preprocess_crash_reproducing = function_6::new_copy(other.preprocess_crash_reproducing.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().corpus_database = string::new_move(other.corpus_database.p());
        self.m().stats_root = string::new_move(other.stats_root.p());
        self.m().workdir_root = string::new_move(other.workdir_root.p());
        self.m().binary_identifier = string::new_move(other.binary_identifier.p());
        self.m().fuzz_tests = vector::new_move(other.fuzz_tests.p());
        self.m().fuzz_tests_in_current_shard = vector::new_move(other.fuzz_tests_in_current_shard.p());
        self.m().continue_after_crash = other.continue_after_crash;
        self.m().reproduce_findings_as_separate_tests = other.reproduce_findings_as_separate_tests;
        self.m().replay_coverage_inputs = other.replay_coverage_inputs;
        self.m().only_replay = other.only_replay;
        self.m().update_corpus_database = other.update_corpus_database;
        self.m().replay_in_single_process = other.replay_in_single_process;
        self.execution_id.construct_move(other.execution_id.p());
        self.m().print_subprocess_log = other.print_subprocess_log;
        self.m().subprocess_cleanup_timeout = other.subprocess_cleanup_timeout;
        self.m().stack_limit = other.stack_limit;
        self.m().rss_limit = other.rss_limit;
        self.m().time_limit_per_input = other.time_limit_per_input;
        self.m().time_limit = other.time_limit;
        self.m().time_budget_type = other.time_budget_type;
        self.m().jobs = other.jobs;
        self.centipede_command.construct_move(other.centipede_command.p());
        self.crashing_input_to_reproduce.construct_move(other.crashing_input_to_reproduce.p());
        self.m().replay_crash_attempts = other.replay_crash_attempts;
        self.reproduction_command_template.construct_move(other.reproduction_command_template.p());
        self.m().preprocess_crash_reproducing = function_6::new_move(other.preprocess_crash_reproducing.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.preprocess_crash_reproducing.destroy();
        self.reproduction_command_template.destroy();
        self.crashing_input_to_reproduce.destroy();
        self.centipede_command.destroy();
        self.execution_id.destroy();
        self.fuzz_tests_in_current_shard.destroy_2();
        self.fuzz_tests.destroy_2();
        self.binary_identifier.destroy();
        self.workdir_root.destroy();
        self.stats_root.destroy();
        self.corpus_database.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigurationClosure {
    pub _empty: u8,
}

impl rt::Destroy for Configuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Configuration) { Configuration::destroy(&*this) }
}

/// To be used by ABSL_FLAG for parsing TimeBudgetType.
pub unsafe fn absl_parse_flag(text: string_view, mode: Ptr<TimeBudgetType>, error: Ptr<string>) -> bool {
    if eq(text, string_view::of(c"per-test")) {
        *mode.m() = TimeBudgetType::PerTest;
        return true;
    }
    if eq(text, string_view::of(c"total")) {
        *mode.m() = TimeBudgetType::Total;
        return true;
    }
    error.assign_str_2(c"unknown value for enumeration".p());
    false
}

/// Returns the TimeBudgetType from flag string values. Returns an error if the
/// string is not representing a valid TimeBudgetType.
pub unsafe fn parse_time_budget_type(ret: Ptr<StatusOr<TimeBudgetType>>, text: string_view) {
    let mut mode = TimeBudgetType::PerTest;
    rt::scoped!(string, error = string::new());
    if !absl_parse_flag(text, mode.p(), error.p()) {
        {
            rt::object!(
                Status,
                t = invalid_argument_error(
                    error.to_basic_string_view(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        52,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".p()
                    )
                )
            );
            ret.construct_from_status(t);
        }
        return;
    }
    ret.construct_from_value_3(mode);
}

/// To be used by ABSL_FLAG for stringifying TimeBudgetType.
pub unsafe fn absl_unparse_flag(ret: Ptr<string>, mode: TimeBudgetType) {
    match mode {
        TimeBudgetType::PerTest => {
            *ret.m() = string::with_value(c"per-test".p(), rt::zeroed!(allocator<i8>));
        }
        TimeBudgetType::Total => {
            *ret.m() = string::with_value(c"total".p(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn space_for<T: Copy>(p1: Ptr<T>) -> usize { size_of::<T>() }

pub unsafe fn space_for_string_view(str_: string_view) -> usize {
    space_for(Ptr::to(&mut str_.size())).wrapping_add(str_.size())
}

pub unsafe fn space_for_string(str_: Ptr<string>) -> usize { space_for_string_view(str_.to_basic_string_view()) }

pub unsafe fn space_for_string_optional(obj: Ptr<OptionalStringBasicString>) -> usize {
    space_for(Ptr::to(&mut __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&obj.base)))
        .wrapping_add(if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&obj.base) {
            space_for_string((*obj).deref())
        } else {
            0
        })
}

pub unsafe fn space_for_string_vector(vec: Ptr<vector<string, allocator<string>>>) -> usize {
    let mut space_for_strings: usize = 0;
    for str_ in rt::each(vec.begin().__i, vec.end().__i) {
        space_for_strings = space_for_strings.wrapping_add(space_for_string(str_));
    }
    space_for(Ptr::to(&mut vec.size())).wrapping_add(space_for_strings)
}

pub unsafe fn write_integral<IntT: Copy>(out: Ptr<string>, mut offset: usize, mut val: IntT) -> usize {
    fuzztest_check_ge!(
        out.size(),
        offset.wrapping_add(space_for(val.p())),
        c"out.size() >= offset + SpaceFor(val)",
        102
    );
    rt::memcpy(out.data_mut().add(offset).cast::<rt::c_void>(), val.p().cast::<rt::c_void>(), space_for(val.p()));
    offset = offset.wrapping_add(space_for(val.p()));
    offset
}

pub unsafe fn write_string(out: Ptr<string>, mut offset: usize, str_: string_view) -> usize {
    fuzztest_check_ge!(
        out.size(),
        offset.wrapping_add(space_for_string_view(str_)),
        c"out.size() >= offset + SpaceFor(str)",
        109
    );
    offset = write_integral(out, offset, str_.size());
    rt::memcpy(out.data_mut().add(offset).cast::<rt::c_void>(), str_.data().cast::<rt::c_void>(), str_.size());
    offset = offset.wrapping_add(str_.size());
    offset
}

pub unsafe fn write_optional_string(
    out: Ptr<string>,
    mut offset: usize,
    str_: Ptr<OptionalStringBasicString>,
) -> usize {
    fuzztest_check_ge!(
        out.size(),
        offset.wrapping_add(space_for_string_optional(str_)),
        c"out.size() >= offset + SpaceFor(str)",
        118
    );
    offset = write_integral(
        out,
        offset,
        __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&str_.base),
    );
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&str_.base) {
        offset = write_string(out, offset, (*str_).deref().to_basic_string_view());
    }
    offset
}

pub unsafe fn write_vector_of_strings(
    out: Ptr<string>,
    mut offset: usize,
    vec: Ptr<vector<string, allocator<string>>>,
) -> usize {
    fuzztest_check_ge!(
        out.size(),
        offset.wrapping_add(space_for_string_vector(vec)),
        c"out.size() >= offset + SpaceFor(vec)",
        128
    );
    offset = write_integral(out, offset, vec.size());
    for str_ in rt::each(vec.begin().__i, vec.end().__i) {
        offset = write_string(out, offset, str_.to_basic_string_view());
    }
    offset
}

pub unsafe fn consume_bool(ret: Ptr<StatusOr<bool, StatusOrData_2<bool>>>, buffer: Ptr<string_view>) {
    let mut val = false;
    if buffer.size() < space_for(val.p()) {
        {
            rt::object!(
                Status,
                t = invalid_argument_error(
                    string_view::of(c"Couldn't consume a value from a buffer."),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        146,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".p()
                    )
                )
            );
            ret.construct_from_status_bool(t);
        }
        return;
    }
    rt::memcpy(val.p().cast::<rt::c_void>(), buffer.data().cast::<rt::c_void>(), space_for(val.p()));
    buffer.remove_prefix(space_for(val.p()));
    ret.construct_from_value_3(val);
}

pub unsafe fn consume_usize(ret: Ptr<StatusOr<usize>>, buffer: Ptr<string_view>) {
    let mut val: usize = 0;
    if buffer.size() < space_for(val.p()) {
        {
            rt::object!(
                Status,
                t = invalid_argument_error(
                    string_view::of(c"Couldn't consume a value from a buffer."),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        146,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".p()
                    )
                )
            );
            ret.construct_from_status(t);
        }
        return;
    }
    rt::memcpy(val.p().cast::<rt::c_void>(), buffer.data().cast::<rt::c_void>(), space_for(val.p()));
    buffer.remove_prefix(space_for(val.p()));
    ret.construct_from_value_3(val);
}

pub unsafe fn consume_string(ret: Ptr<StatusOr<string>>, buffer: Ptr<string_view>) {
    rt::object!(StatusOr<usize>, mut size = consume_usize(buffer));
    if !size.ok() {
        {
            rt::object!(Status, t = size.status_move());
            ret.construct_from_status(t);
        }
        return;
    }
    if buffer.size() < *(*size.p().cast::<OperatorBase<usize>>()).deref_mut() {
        {
            rt::object!(
                Status,
                t = invalid_argument_error(
                    string_view::of(c"Couldn't consume a value from a buffer."),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        157,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".p()
                    )
                )
            );
            ret.construct_from_status(t);
        }
        return;
    }
    rt::scoped!(
        string,
        str_ = string::with_value_and_n(
            buffer.data(),
            *(*size.p().cast::<OperatorBase<usize>>()).deref_mut(),
            rt::zeroed!(allocator<i8>)
        )
    );
    buffer.remove_prefix(*(*size.p().cast::<OperatorBase<usize>>()).deref_mut());
    ret.construct_from_value(str_.p());
}

pub unsafe fn consume_optional_string(ret: Ptr<StatusOr<OptionalStringBasicString>>, buffer: Ptr<string_view>) {
    rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut has_value = consume_bool(buffer));
    if !has_value.ok() {
        {
            rt::object!(Status, t = has_value.status_move());
            ret.construct_from_status(t);
        }
        return;
    }
    if !*(*has_value.p().cast::<OperatorBase<bool>>()).deref_mut_bool() {
        ret.construct_from_value_nullopt_t(NULLOPT);
        return;
    }
    rt::object!(StatusOr<string>, t = consume_string(buffer));
    ret.construct(t);
}

pub unsafe fn consume_vector_of_strings(
    ret: Ptr<StatusOr<vector<string, allocator<string>>>>,
    buffer: Ptr<string_view>,
) {
    rt::object!(StatusOr<usize>, mut size = consume_usize(buffer));
    if !size.ok() {
        {
            rt::object!(Status, t = size.status_move());
            ret.construct_from_status(t);
        }
        return;
    }
    if buffer.size() < *(*size.p().cast::<OperatorBase<usize>>()).deref_mut() {
        {
            rt::object!(
                Status,
                t = invalid_argument_error(
                    string_view::of(c"Couldn't consume a value from a buffer."),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        176,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".p()
                    )
                )
            );
            ret.construct_from_status(t);
        }
        return;
    }
    rt::scoped!(vector<string, allocator<string>>, vec = vector::<string, allocator<string>>::new());
    vec.reserve(*(*size.p().cast::<OperatorBase<usize>>()).deref_mut());
    let mut i: usize = 0;
    while i < *(*size.p().cast::<OperatorBase<usize>>()).deref_mut() {
        {
            rt::object!(StatusOr<string>, str_ = consume_string(buffer));
            if !str_.ok() {
                {
                    rt::object!(Status, t = str_.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            vec.push_back((*str_.cast::<OperatorBase<string>>()).deref_move());
        }
        i += 1;
    }
    ret.construct_from_value(vec.p());
}

pub unsafe fn parse_duration(ret: Ptr<StatusOr<Duration>>, duration: string_view) {
    rt::local!(result = Duration::construct());
    if !imports::parse_duration(rt::same_bytes(duration), result.raw()) {
        {
            let mut t = AlphaNum::new(c"Couldn't parse a duration: ".p());
            let mut t_3 = AlphaNum::from_string_view(duration);
            rt::temp!(t_2, string);
            str_cat(t_2.p().raw(), t.p().raw(), t_3.p().raw());
            rt::object!(
                Status,
                t_4 = status::invalid_argument_error(
                    t_2.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        191,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_4);
        }
        return;
    }
    ret.construct_from_value_3(*result);
}

impl Configuration {
    pub unsafe fn serialize(&self, ret: Ptr<string>) {
        rt::local!(subprocess_cleanup_timeout_str, string);
        format_duration(subprocess_cleanup_timeout_str.raw(), self.subprocess_cleanup_timeout);
        let _subprocess_cleanup_timeout_str = rt::guard(subprocess_cleanup_timeout_str);
        rt::local!(time_limit_per_input_str, string);
        format_duration(time_limit_per_input_str.raw(), self.time_limit_per_input);
        let _time_limit_per_input_str = rt::guard(time_limit_per_input_str);
        rt::local!(time_limit_str, string);
        format_duration(time_limit_str.raw(), self.time_limit);
        let _time_limit_str = rt::guard(time_limit_str);
        rt::object!(string, time_budget_type_str = absl_unparse_flag(self.time_budget_type));
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        ret.resize(
            space_for_string(self.corpus_database.p())
                .wrapping_add(space_for_string(self.stats_root.p()))
                .wrapping_add(space_for_string(self.workdir_root.p()))
                .wrapping_add(space_for_string(self.binary_identifier.p()))
                .wrapping_add(space_for_string_vector(self.fuzz_tests.p()))
                .wrapping_add(space_for_string_vector(self.fuzz_tests_in_current_shard.p()))
                .wrapping_add(space_for(self.continue_after_crash.p()))
                .wrapping_add(space_for(self.reproduce_findings_as_separate_tests.p()))
                .wrapping_add(space_for(self.replay_coverage_inputs.p()))
                .wrapping_add(space_for(self.only_replay.p()))
                .wrapping_add(space_for(self.update_corpus_database.p()))
                .wrapping_add(space_for(self.replay_in_single_process.p()))
                .wrapping_add(space_for_string_optional(self.execution_id.p()))
                .wrapping_add(space_for(self.print_subprocess_log.p()))
                .wrapping_add(space_for_string(subprocess_cleanup_timeout_str))
                .wrapping_add(space_for(self.stack_limit.p()))
                .wrapping_add(space_for(self.rss_limit.p()))
                .wrapping_add(space_for_string(time_limit_per_input_str))
                .wrapping_add(space_for_string(time_limit_str))
                .wrapping_add(space_for_string(time_budget_type_str))
                .wrapping_add(space_for(self.jobs.p()))
                .wrapping_add(space_for_string_optional(self.centipede_command.p()))
                .wrapping_add(space_for_string_optional(self.crashing_input_to_reproduce.p()))
                .wrapping_add(space_for(self.replay_crash_attempts.p()))
                .wrapping_add(space_for_string_optional(self.reproduction_command_template.p())),
        );
        let mut offset: usize = 0;
        offset = write_string(ret, offset, self.corpus_database.to_basic_string_view());
        offset = write_string(ret, offset, self.stats_root.to_basic_string_view());
        offset = write_string(ret, offset, self.workdir_root.to_basic_string_view());
        offset = write_string(ret, offset, self.binary_identifier.to_basic_string_view());
        offset = write_vector_of_strings(ret, offset, self.fuzz_tests.p());
        offset = write_vector_of_strings(ret, offset, self.fuzz_tests_in_current_shard.p());
        offset = write_integral(ret, offset, self.continue_after_crash);
        offset = write_integral(ret, offset, self.reproduce_findings_as_separate_tests);
        offset = write_integral(ret, offset, self.replay_coverage_inputs);
        offset = write_integral(ret, offset, self.only_replay);
        offset = write_integral(ret, offset, self.update_corpus_database);
        offset = write_integral(ret, offset, self.replay_in_single_process);
        offset = write_optional_string(ret, offset, self.execution_id.p());
        offset = write_integral(ret, offset, self.print_subprocess_log);
        offset = write_string(ret, offset, subprocess_cleanup_timeout_str.to_basic_string_view());
        offset = write_integral(ret, offset, self.stack_limit);
        offset = write_integral(ret, offset, self.rss_limit);
        offset = write_string(ret, offset, time_limit_per_input_str.to_basic_string_view());
        offset = write_string(ret, offset, time_limit_str.to_basic_string_view());
        offset = write_string(ret, offset, time_budget_type_str.to_basic_string_view());
        offset = write_integral(ret, offset, self.jobs);
        offset = write_optional_string(ret, offset, self.centipede_command.p());
        offset = write_optional_string(ret, offset, self.crashing_input_to_reproduce.p());
        offset = write_integral(ret, offset, self.replay_crash_attempts);
        offset = write_optional_string(ret, offset, self.reproduction_command_template.p());
        loop {
            let absl_log_internal_check_op_result =
                check_eq_impl_usize(Ptr::to(&mut { offset }), Ptr::to(&mut ret.size()), c"offset == out.size()".p());
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                248,
                absl_log_internal_check_op_result.raw(),
            );
            rt::zeroed!(Voidify).and(t.live().internal_stream());
        }
        core::mem::forget(_out);
    }

    pub unsafe fn deserialize(ret: Ptr<StatusOr<Self>>, serialized: string_view) {
        Ptr::to(&mut DeserializeClosure { serialized }).call(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeClosure {
    pub serialized: string_view,
}

impl DeserializeClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<StatusOr<Configuration>>) {
        rt::object!(StatusOr<string>, corpus_database = consume_string(self.serialized.p()));
        if !corpus_database.ok() {
            {
                rt::object!(Status, t = corpus_database.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<string>, stats_root = consume_string(self.serialized.p()));
        if !stats_root.ok() {
            {
                rt::object!(Status, t = stats_root.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<string>, workdir_root = consume_string(self.serialized.p()));
        if !workdir_root.ok() {
            {
                rt::object!(Status, t = workdir_root.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<string>, binary_identifier = consume_string(self.serialized.p()));
        if !binary_identifier.ok() {
            {
                rt::object!(Status, t = binary_identifier.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<vector<string, allocator<string>>>,
            fuzz_tests = consume_vector_of_strings(self.serialized.p())
        );
        if !fuzz_tests.ok() {
            {
                rt::object!(Status, t = fuzz_tests.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<vector<string, allocator<string>>>,
            fuzz_tests_in_current_shard = consume_vector_of_strings(self.serialized.p())
        );
        if !fuzz_tests_in_current_shard.ok() {
            {
                rt::object!(Status, t = fuzz_tests_in_current_shard.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut continue_after_crash = consume_bool(self.serialized.p()));
        if !continue_after_crash.ok() {
            {
                rt::object!(Status, t = continue_after_crash.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut reproduce_findings_as_separate_tests = consume_bool(self.serialized.p()));
        if !reproduce_findings_as_separate_tests.ok() {
            {
                rt::object!(Status, t = reproduce_findings_as_separate_tests.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut replay_coverage_inputs = consume_bool(self.serialized.p()));
        if !replay_coverage_inputs.ok() {
            {
                rt::object!(Status, t = replay_coverage_inputs.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut only_replay = consume_bool(self.serialized.p()));
        if !only_replay.ok() {
            {
                rt::object!(Status, t = only_replay.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut update_corpus_database = consume_bool(self.serialized.p()));
        if !update_corpus_database.ok() {
            {
                rt::object!(Status, t = update_corpus_database.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut replay_in_single_process = consume_bool(self.serialized.p()));
        if !replay_in_single_process.ok() {
            {
                rt::object!(Status, t = replay_in_single_process.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<OptionalStringBasicString>, execution_id = consume_optional_string(self.serialized.p()));
        if !execution_id.ok() {
            {
                rt::object!(Status, t = execution_id.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<bool, StatusOrData_2<bool>>, mut print_subprocess_log = consume_bool(self.serialized.p()));
        if !print_subprocess_log.ok() {
            {
                rt::object!(Status, t = print_subprocess_log.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<string>, subprocess_cleanup_timeout_str = consume_string(self.serialized.p()));
        if !subprocess_cleanup_timeout_str.ok() {
            {
                rt::object!(Status, t = subprocess_cleanup_timeout_str.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<usize>, mut stack_limit = consume_usize(self.serialized.p()));
        if !stack_limit.ok() {
            {
                rt::object!(Status, t = stack_limit.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<usize>, mut rss_limit = consume_usize(self.serialized.p()));
        if !rss_limit.ok() {
            {
                rt::object!(Status, t = rss_limit.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<string>, time_limit_per_input_str = consume_string(self.serialized.p()));
        if !time_limit_per_input_str.ok() {
            {
                rt::object!(Status, t = time_limit_per_input_str.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<string>, time_limit_str = consume_string(self.serialized.p()));
        if !time_limit_str.ok() {
            {
                rt::object!(Status, t = time_limit_str.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<string>, time_budget_type_str = consume_string(self.serialized.p()));
        if !time_budget_type_str.ok() {
            {
                rt::object!(Status, t = time_budget_type_str.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<usize>, mut jobs = consume_usize(self.serialized.p()));
        if !jobs.ok() {
            {
                rt::object!(Status, t = jobs.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<OptionalStringBasicString>,
            centipede_command = consume_optional_string(self.serialized.p())
        );
        if !centipede_command.ok() {
            {
                rt::object!(Status, t = centipede_command.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<OptionalStringBasicString>,
            crashing_input_to_reproduce = consume_optional_string(self.serialized.p())
        );
        if !crashing_input_to_reproduce.ok() {
            {
                rt::object!(Status, t = crashing_input_to_reproduce.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(StatusOr<usize>, mut replay_crash_attempts = consume_usize(self.serialized.p()));
        if !replay_crash_attempts.ok() {
            {
                rt::object!(Status, t = replay_crash_attempts.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<OptionalStringBasicString>,
            reproduction_command_template = consume_optional_string(self.serialized.p())
        );
        if !reproduction_command_template.ok() {
            {
                rt::object!(Status, t = reproduction_command_template.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        if !self.serialized.empty() {
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Buffer is not empty after consuming a serialized configuration."),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            285,
                            c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            subprocess_cleanup_timeout = parse_duration(
                (*subprocess_cleanup_timeout_str.cast::<OperatorBase<string>>()).deref_mut().to_basic_string_view()
            )
        );
        if !subprocess_cleanup_timeout.ok() {
            {
                rt::object!(Status, t = subprocess_cleanup_timeout.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            time_limit_per_input = parse_duration(
                (*time_limit_per_input_str.cast::<OperatorBase<string>>()).deref_mut().to_basic_string_view()
            )
        );
        if !time_limit_per_input.ok() {
            {
                rt::object!(Status, t = time_limit_per_input.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            time_limit =
                parse_duration((*time_limit_str.cast::<OperatorBase<string>>()).deref_mut().to_basic_string_view())
        );
        if !time_limit.ok() {
            {
                rt::object!(Status, t = time_limit.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            StatusOr<TimeBudgetType>,
            time_budget_type = parse_time_budget_type(
                (*time_budget_type_str.cast::<OperatorBase<string>>()).deref_mut().to_basic_string_view()
            )
        );
        if !time_budget_type.ok() {
            {
                rt::object!(Status, t = time_budget_type.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::temp!(t, Configuration);
        ret.construct_from_value_2({
            let v = t.p();
            v.m().corpus_database = string::new_move((*corpus_database.cast::<OperatorBase<string>>()).deref_move());
            v.m().stats_root = string::new_move((*stats_root.cast::<OperatorBase<string>>()).deref_move());
            v.m().workdir_root = string::new_move((*workdir_root.cast::<OperatorBase<string>>()).deref_move());
            v.m().binary_identifier =
                string::new_move((*binary_identifier.cast::<OperatorBase<string>>()).deref_move());
            v.m().fuzz_tests =
                vector::new_move((*fuzz_tests.cast::<OperatorBase<vector<string, allocator<string>>>>()).deref_move());
            v.m().fuzz_tests_in_current_shard = vector::new_move(
                (*fuzz_tests_in_current_shard.cast::<OperatorBase<vector<string, allocator<string>>>>()).deref_move(),
            );
            v.m().continue_after_crash = *(*continue_after_crash.p().cast::<OperatorBase<bool>>()).deref_mut_bool();
            v.m().reproduce_findings_as_separate_tests =
                *(*reproduce_findings_as_separate_tests.p().cast::<OperatorBase<bool>>()).deref_mut_bool();
            v.m().replay_coverage_inputs = *(*replay_coverage_inputs.p().cast::<OperatorBase<bool>>()).deref_mut_bool();
            v.m().only_replay = *(*only_replay.p().cast::<OperatorBase<bool>>()).deref_mut_bool();
            v.m().update_corpus_database = *(*update_corpus_database.p().cast::<OperatorBase<bool>>()).deref_mut_bool();
            v.m().replay_in_single_process =
                *(*replay_in_single_process.p().cast::<OperatorBase<bool>>()).deref_mut_bool();
            v.execution_id
                .construct_move((*execution_id.cast::<OperatorBase<OptionalStringBasicString>>()).deref_move());
            v.m().print_subprocess_log = *(*print_subprocess_log.p().cast::<OperatorBase<bool>>()).deref_mut_bool();
            v.m().subprocess_cleanup_timeout =
                *(*subprocess_cleanup_timeout.cast::<OperatorBase<Duration>>()).deref_mut();
            v.m().stack_limit = *(*stack_limit.p().cast::<OperatorBase<usize>>()).deref_mut();
            v.m().rss_limit = *(*rss_limit.p().cast::<OperatorBase<usize>>()).deref_mut();
            v.m().time_limit_per_input = *(*time_limit_per_input.cast::<OperatorBase<Duration>>()).deref_mut();
            v.m().time_limit = *(*time_limit.cast::<OperatorBase<Duration>>()).deref_mut();
            v.m().time_budget_type = *(*time_budget_type.cast::<OperatorBase<TimeBudgetType>>()).deref_mut();
            v.m().jobs = *(*jobs.p().cast::<OperatorBase<usize>>()).deref_mut();
            v.centipede_command
                .construct_move((*centipede_command.cast::<OperatorBase<OptionalStringBasicString>>()).deref_move());
            v.crashing_input_to_reproduce.construct_move(
                (*crashing_input_to_reproduce.cast::<OperatorBase<OptionalStringBasicString>>()).deref_move(),
            );
            v.m().replay_crash_attempts = *(*replay_crash_attempts.p().cast::<OperatorBase<usize>>()).deref_mut();
            v.reproduction_command_template.construct_move(
                (*reproduction_command_template.cast::<OperatorBase<OptionalStringBasicString>>()).deref_move(),
            );
            v.preprocess_crash_reproducing.construct(ConfigurationClosure { _empty: 0 });
            t.live()
        });
    }
}

impl Configuration {
    pub unsafe fn get_time_limit_per_test(&self) -> Duration {
        match self.time_budget_type {
            TimeBudgetType::PerTest => self.time_limit,
            TimeBudgetType::Total => div(self.time_limit, self.fuzz_tests_in_current_shard.size()),
        }
    }
}
