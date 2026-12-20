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
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{construct_with_file_and_failure_msg, format_duration, str_cat};
use crate::lib::absl::log::internal::check_op::{check_eq_impl_usize, check_ge_impl};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::time::Duration;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::functional::function_6;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalStorageBaseStringBasicString, OptionalStringBasicString};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::VectorStringAllocator;
use crate::test_::unittests::copies::lib::absl::time::time::div;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error};
use crate::third_party::abseil_cpp::absl::status::statusor::{StatusOr, StatusOrBool};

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
    pub corpus_database: basic_string<i8>,
    /// The directory path to export stats with a layout similar to
    /// `corpus_database`.
    pub stats_root: basic_string<i8>,
    /// The root directory for Centipede workdirs, with a layout similar to
    /// `corpus_database`.
    pub workdir_root: basic_string<i8>,
    /// The identifier of the test binary in the corpus database (eg.,
    /// relative/path/to/binary).
    pub binary_identifier: basic_string<i8>,
    /// The fuzz tests in the test binary.
    pub fuzz_tests: VectorStringAllocator,
    /// The fuzz tests in the current shard.
    pub fuzz_tests_in_current_shard: VectorStringAllocator,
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
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).corpus_database, &raw const (*p1).corpus_database);
        <basic_string<i8>>::construct_copy(&raw mut (*this).stats_root, &raw const (*p1).stats_root);
        <basic_string<i8>>::construct_copy(&raw mut (*this).workdir_root, &raw const (*p1).workdir_root);
        <basic_string<i8>>::construct_copy(&raw mut (*this).binary_identifier, &raw const (*p1).binary_identifier);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).fuzz_tests, &raw const (*p1).fuzz_tests);
        VectorStringAllocator::construct_copy_string(
            &raw mut (*this).fuzz_tests_in_current_shard,
            &raw const (*p1).fuzz_tests_in_current_shard,
        );
        (*this).continue_after_crash = (*p1).continue_after_crash;
        (*this).reproduce_findings_as_separate_tests = (*p1).reproduce_findings_as_separate_tests;
        (*this).replay_coverage_inputs = (*p1).replay_coverage_inputs;
        (*this).only_replay = (*p1).only_replay;
        (*this).update_corpus_database = (*p1).update_corpus_database;
        (*this).replay_in_single_process = (*p1).replay_in_single_process;
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).execution_id,
            &raw const (*p1).execution_id,
        );
        (*this).print_subprocess_log = (*p1).print_subprocess_log;
        (*this).subprocess_cleanup_timeout = (*p1).subprocess_cleanup_timeout;
        (*this).stack_limit = (*p1).stack_limit;
        (*this).rss_limit = (*p1).rss_limit;
        (*this).time_limit_per_input = (*p1).time_limit_per_input;
        (*this).time_limit = (*p1).time_limit;
        (*this).time_budget_type = (*p1).time_budget_type;
        (*this).jobs = (*p1).jobs;
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).centipede_command,
            &raw const (*p1).centipede_command,
        );
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw const (*p1).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*p1).replay_crash_attempts;
        OptionalStringBasicString::construct_copy_optional(
            &raw mut (*this).reproduction_command_template,
            &raw const (*p1).reproduction_command_template,
        );
        (*this).preprocess_crash_reproducing = function_6::new_copy(&raw const (*p1).preprocess_crash_reproducing);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).corpus_database, &raw mut (*p1).corpus_database);
        <basic_string<i8>>::construct_move(&raw mut (*this).stats_root, &raw mut (*p1).stats_root);
        <basic_string<i8>>::construct_move(&raw mut (*this).workdir_root, &raw mut (*p1).workdir_root);
        <basic_string<i8>>::construct_move(&raw mut (*this).binary_identifier, &raw mut (*p1).binary_identifier);
        (*this).fuzz_tests = VectorStringAllocator::new_move(&raw mut (*p1).fuzz_tests);
        (*this).fuzz_tests_in_current_shard =
            VectorStringAllocator::new_move(&raw mut (*p1).fuzz_tests_in_current_shard);
        (*this).continue_after_crash = (*p1).continue_after_crash;
        (*this).reproduce_findings_as_separate_tests = (*p1).reproduce_findings_as_separate_tests;
        (*this).replay_coverage_inputs = (*p1).replay_coverage_inputs;
        (*this).only_replay = (*p1).only_replay;
        (*this).update_corpus_database = (*p1).update_corpus_database;
        (*this).replay_in_single_process = (*p1).replay_in_single_process;
        OptionalStringBasicString::construct_move_string(&raw mut (*this).execution_id, &raw mut (*p1).execution_id);
        (*this).print_subprocess_log = (*p1).print_subprocess_log;
        (*this).subprocess_cleanup_timeout = (*p1).subprocess_cleanup_timeout;
        (*this).stack_limit = (*p1).stack_limit;
        (*this).rss_limit = (*p1).rss_limit;
        (*this).time_limit_per_input = (*p1).time_limit_per_input;
        (*this).time_limit = (*p1).time_limit;
        (*this).time_budget_type = (*p1).time_budget_type;
        (*this).jobs = (*p1).jobs;
        OptionalStringBasicString::construct_move_string(
            &raw mut (*this).centipede_command,
            &raw mut (*p1).centipede_command,
        );
        OptionalStringBasicString::construct_move_string(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw mut (*p1).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*p1).replay_crash_attempts;
        OptionalStringBasicString::construct_move_string(
            &raw mut (*this).reproduction_command_template,
            &raw mut (*p1).reproduction_command_template,
        );
        (*this).preprocess_crash_reproducing = function_6::new_move(&raw mut (*p1).preprocess_crash_reproducing);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_6::destroy(&raw mut (*this).preprocess_crash_reproducing);
        OptionalStringBasicString::destroy(&raw mut (*this).reproduction_command_template);
        OptionalStringBasicString::destroy(&raw mut (*this).crashing_input_to_reproduce);
        OptionalStringBasicString::destroy(&raw mut (*this).centipede_command);
        OptionalStringBasicString::destroy(&raw mut (*this).execution_id);
        VectorStringAllocator::destroy_2(&raw mut (*this).fuzz_tests_in_current_shard);
        VectorStringAllocator::destroy_2(&raw mut (*this).fuzz_tests);
        <basic_string<i8>>::destroy(&raw mut (*this).binary_identifier);
        <basic_string<i8>>::destroy(&raw mut (*this).workdir_root);
        <basic_string<i8>>::destroy(&raw mut (*this).stats_root);
        <basic_string<i8>>::destroy(&raw mut (*this).corpus_database);
    }
}

impl ConstructCopy<*mut Configuration, 0, (), (), (), (), (), (), (), (), (), (), 0> for Configuration {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Configuration::construct_move(this, p1) }
}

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
pub unsafe fn absl_parse_flag(
    text: basic_string_view<i8, CharTraitsI8>,
    mode: *mut TimeBudgetType,
    error: *mut basic_string<i8>,
) -> bool {
    if eq(
        text,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"per-test".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        *mode = TimeBudgetType::PerTest;
        return true;
    }
    if eq(
        text,
        basic_string_view::<i8, CharTraitsI8> { __data: c"total".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        *mode = TimeBudgetType::Total;
        return true;
    }
    <basic_string<i8>>::assign_str_2(error, c"unknown value for enumeration".as_ptr());
    false
}

/// Returns the TimeBudgetType from flag string values. Returns an error if the
/// string is not representing a valid TimeBudgetType.
pub unsafe fn parse_time_budget_type(ret: *mut StatusOr<TimeBudgetType>, text: basic_string_view<i8, CharTraitsI8>) {
    let mut mode = TimeBudgetType::PerTest;
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !absl_parse_flag(text, &raw mut mode, error) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                <basic_string<i8>>::to_string_view(error),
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
    <StatusOr<TimeBudgetType>>::construct_from_u_2(ret, mode);
}

/// To be used by ABSL_FLAG for stringifying TimeBudgetType.
pub unsafe fn absl_unparse_flag(ret: *mut basic_string<i8>, mode: TimeBudgetType) {
    match mode {
        TimeBudgetType::PerTest => {
            <basic_string<i8>>::construct_with_s(ret, c"per-test".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        TimeBudgetType::Total => {
            <basic_string<i8>>::construct_with_s(ret, c"total".as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn space_for<T: Copy>(p1: *const T) -> usize { size_of::<T>() }

pub unsafe fn space_for_string_view(str_: basic_string_view<i8, CharTraitsI8>) -> usize {
    space_for::<usize>(&str_.size()).wrapping_add(str_.size())
}

pub unsafe fn space_for_string(str_: *const basic_string<i8>) -> usize {
    space_for_string_view(<basic_string<i8>>::to_string_view(str_))
}

pub unsafe fn space_for_string_optional(obj: *const OptionalStringBasicString) -> usize {
    space_for::<bool>(&OptionalStorageBaseStringBasicString::has_value_2(&raw const (*obj).base.base.base.base.base))
        .wrapping_add(
            if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*obj).base.base.base.base.base) {
                space_for_string(OptionalStringBasicString::deref(obj))
            } else {
                0
            },
        )
}

pub unsafe fn space_for_string_vector(vec: *const VectorStringAllocator) -> usize {
    let mut space_for_strings: usize = 0;
    for str_ in rt::each(VectorStringAllocator::begin_const(vec).__i, VectorStringAllocator::end_const(vec).__i) {
        space_for_strings = space_for_strings.wrapping_add(space_for_string(str_));
    }
    space_for::<usize>(&VectorStringAllocator::size(vec)).wrapping_add(space_for_strings)
}

pub unsafe fn write_integral<IntT: Copy>(out: *mut basic_string<i8>, mut offset: usize, mut val: IntT) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &<basic_string<i8>>::size(out),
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
        <basic_string<i8>>::data_mut(out).add(offset) as *mut rt::c_void,
        &raw mut val as *const rt::c_void,
        space_for::<IntT>(&raw const val),
    );
    offset = offset.wrapping_add(space_for::<IntT>(&raw const val));
    offset
}

pub unsafe fn write_string(
    out: *mut basic_string<i8>,
    mut offset: usize,
    str_: basic_string_view<i8, CharTraitsI8>,
) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &<basic_string<i8>>::size(out),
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
    rt::memcpy(
        <basic_string<i8>>::data_mut(out).add(offset) as *mut rt::c_void,
        str_.data() as *const rt::c_void,
        str_.size(),
    );
    offset = offset.wrapping_add(str_.size());
    offset
}

pub unsafe fn write_optional_string(
    out: *mut basic_string<i8>,
    mut offset: usize,
    str_: *const OptionalStringBasicString,
) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &<basic_string<i8>>::size(out),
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
        OptionalStorageBaseStringBasicString::has_value_2(&raw const (*str_).base.base.base.base.base),
    );
    if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*str_).base.base.base.base.base) {
        offset = write_string(out, offset, <basic_string<i8>>::to_string_view(OptionalStringBasicString::deref(str_)));
    }
    offset
}

pub unsafe fn write_vector_of_strings(
    out: *mut basic_string<i8>,
    mut offset: usize,
    vec: *const VectorStringAllocator,
) -> usize {
    loop {
        let absl_log_internal_check_op_result = check_ge_impl(
            &<basic_string<i8>>::size(out),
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
    offset = write_integral::<usize>(out, offset, VectorStringAllocator::size(vec));
    for str_ in rt::each(VectorStringAllocator::begin_const(vec).__i, VectorStringAllocator::end_const(vec).__i) {
        offset = write_string(out, offset, <basic_string<i8>>::to_string_view(str_));
    }
    offset
}

pub unsafe fn consume_bool(ret: *mut StatusOrBool, buffer: *mut basic_string_view<i8, CharTraitsI8>) {
    let mut val = false;
    if (*buffer).size() < space_for::<bool>(&raw const val) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size: 39,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    146,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOrBool::construct_from_status(ret, t.live());
        }
        return;
    }
    rt::memcpy(
        &raw mut val as *mut rt::c_void,
        (*buffer).data() as *const rt::c_void,
        space_for::<bool>(&raw const val),
    );
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(buffer, space_for::<bool>(&raw const val));
    StatusOrBool::construct_from_u_3::<bool, bool>(ret, val);
}

pub unsafe fn consume_usize(ret: *mut StatusOr<usize>, buffer: *mut basic_string_view<i8, CharTraitsI8>) {
    let mut val: usize = 0;
    if (*buffer).size() < space_for::<usize>(&raw const val) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size: 39,
                    _of: std::marker::PhantomData,
                },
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
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(buffer, space_for::<usize>(&raw const val));
    <StatusOr<usize>>::construct_from_u_2(ret, val);
}

pub unsafe fn consume_string(ret: *mut StatusOr<basic_string<i8>>, buffer: *mut basic_string_view<i8, CharTraitsI8>) {
    let mut size = rt::room!(StatusOr<usize>);
    consume_usize(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !<StatusOr<usize>>::ok(&raw const size) {
        {
            rt::temp!(t, Status);
            <StatusOr<usize>>::status_mut(t.p(), &raw mut size);
            <StatusOr<basic_string<i8>>>::construct_from_status(ret, t.live());
        }
        return;
    }
    if (*buffer).size() < *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size: 39,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    157,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            <StatusOr<basic_string<i8>>>::construct_from_status(ret, t.live());
        }
        return;
    }
    rt::object!(
        basic_string<i8>,
        str_ = <basic_string<i8>>::construct_with_s_and_n(
            (*buffer).data(),
            *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>),
            rt::zeroed!(allocator<i8>)
        )
    );
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(
        buffer,
        *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>),
    );
    <StatusOr<basic_string<i8>>>::construct_from_u_3::<*mut basic_string<i8>, basic_string<i8>>(ret, str_);
}

pub unsafe fn consume_optional_string(
    ret: *mut StatusOr<OptionalStringBasicString>,
    buffer: *mut basic_string_view<i8, CharTraitsI8>,
) {
    let mut has_value = rt::room!(StatusOrBool);
    consume_bool(&raw mut has_value, buffer);
    let _has_value = rt::guard(&raw mut has_value);
    if !StatusOrBool::ok_2(&raw const has_value) {
        {
            rt::temp!(t, Status);
            StatusOrBool::status_mut_2(t.p(), &raw mut has_value);
            <StatusOr<OptionalStringBasicString>>::construct_from_status(ret, t.live());
        }
        return;
    }
    if !*OperatorBase::<bool>::deref_mut_bool(&raw mut has_value as *mut OperatorBase<bool>) {
        <StatusOr<OptionalStringBasicString>>::construct_from_u_string(ret, NULLOPT);
        return;
    }
    {
        rt::temp!(t, StatusOr<basic_string<i8>>);
        consume_string(t.p(), buffer);
        <StatusOr<OptionalStringBasicString>>::construct::<basic_string<i8>>(ret, t.live());
    }
}

pub unsafe fn consume_vector_of_strings(
    ret: *mut StatusOr<VectorStringAllocator>,
    buffer: *mut basic_string_view<i8, CharTraitsI8>,
) {
    let mut size = rt::room!(StatusOr<usize>);
    consume_usize(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !<StatusOr<usize>>::ok(&raw const size) {
        {
            rt::temp!(t, Status);
            <StatusOr<usize>>::status_mut(t.p(), &raw mut size);
            <StatusOr<VectorStringAllocator>>::construct_from_status(ret, t.live());
        }
        return;
    }
    if (*buffer).size() < *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>) {
        {
            rt::temp!(t, Status);
            invalid_argument_error(
                t.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size: 39,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    176,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            <StatusOr<VectorStringAllocator>>::construct_from_status(ret, t.live());
        }
        return;
    }
    rt::scoped!(VectorStringAllocator, vec = VectorStringAllocator::new());
    VectorStringAllocator::reserve(
        &raw mut vec,
        *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>),
    );
    let mut i: usize = 0;
    while i < *OperatorBase::<usize>::deref_mut(&raw mut size as *mut OperatorBase<usize>) {
        {
            rt::object!(StatusOr<basic_string<i8>>, str_ = consume_string(buffer));
            if !<StatusOr<basic_string<i8>>>::ok(str_) {
                {
                    rt::temp!(t, Status);
                    <StatusOr<basic_string<i8>>>::status_mut(t.p(), str_);
                    <StatusOr<VectorStringAllocator>>::construct_from_status(ret, t.live());
                }
                return;
            }
            VectorStringAllocator::push_back_move_string_basic_string(
                &raw mut vec,
                OperatorBase::<basic_string<i8>>::deref_mut_2(str_ as *mut OperatorBase<basic_string<i8>>),
            );
        }
        i += 1;
    }
    <StatusOr<VectorStringAllocator>>::construct_from_u(ret, &raw mut vec);
}

pub unsafe fn parse_duration(ret: *mut StatusOr<Duration>, duration: basic_string_view<i8, CharTraitsI8>) {
    rt::local!(result = Duration::construct());
    if !imports::parse_duration(duration, result) {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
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
    <StatusOr<Duration>>::construct_from_u_2(ret, *result);
}

impl Configuration {
    pub unsafe fn serialize(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(
            basic_string<i8>,
            subprocess_cleanup_timeout_str = format_duration((*this).subprocess_cleanup_timeout)
        );
        rt::object!(basic_string<i8>, time_limit_per_input_str = format_duration((*this).time_limit_per_input));
        rt::object!(basic_string<i8>, time_limit_str = format_duration((*this).time_limit));
        rt::object!(basic_string<i8>, time_budget_type_str = absl_unparse_flag((*this).time_budget_type));
        <basic_string<i8>>::construct(ret);
        let _out = rt::guard(ret);
        <basic_string<i8>>::resize(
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
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(&raw const (*this).corpus_database));
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(&raw const (*this).stats_root));
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(&raw const (*this).workdir_root));
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(&raw const (*this).binary_identifier));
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
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(subprocess_cleanup_timeout_str));
        offset = write_integral::<usize>(ret, offset, (*this).stack_limit);
        offset = write_integral::<usize>(ret, offset, (*this).rss_limit);
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(time_limit_per_input_str));
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(time_limit_str));
        offset = write_string(ret, offset, <basic_string<i8>>::to_string_view(time_budget_type_str));
        offset = write_integral::<usize>(ret, offset, (*this).jobs);
        offset = write_optional_string(ret, offset, &raw const (*this).centipede_command);
        offset = write_optional_string(ret, offset, &raw const (*this).crashing_input_to_reproduce);
        offset = write_integral::<usize>(ret, offset, (*this).replay_crash_attempts);
        offset = write_optional_string(ret, offset, &raw const (*this).reproduction_command_template);
        loop {
            let absl_log_internal_check_op_result =
                check_eq_impl_usize(&{ offset }, &<basic_string<i8>>::size(ret), c"offset == out.size()".as_ptr());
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

    pub unsafe fn deserialize(ret: *mut StatusOr<Self>, serialized: basic_string_view<i8, CharTraitsI8>) {
        DeserializeClosure::call(ret, &mut DeserializeClosure { serialized });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeClosure {
    pub serialized: basic_string_view<i8, CharTraitsI8>,
}

impl DeserializeClosure {
    #[inline]
    pub unsafe fn call(ret: *mut StatusOr<Configuration>, this: *mut Self) {
        rt::object!(StatusOr<basic_string<i8>>, corpus_database = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<basic_string<i8>>>::ok(corpus_database) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), corpus_database);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<basic_string<i8>>, stats_root = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<basic_string<i8>>>::ok(stats_root) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), stats_root);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<basic_string<i8>>, workdir_root = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<basic_string<i8>>>::ok(workdir_root) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), workdir_root);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<basic_string<i8>>, binary_identifier = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<basic_string<i8>>>::ok(binary_identifier) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), binary_identifier);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<VectorStringAllocator>,
            fuzz_tests = consume_vector_of_strings(&raw mut (*this).serialized)
        );
        if !<StatusOr<VectorStringAllocator>>::ok(fuzz_tests) {
            {
                rt::temp!(t, Status);
                <StatusOr<VectorStringAllocator>>::status_mut(t.p(), fuzz_tests);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<VectorStringAllocator>,
            fuzz_tests_in_current_shard = consume_vector_of_strings(&raw mut (*this).serialized)
        );
        if !<StatusOr<VectorStringAllocator>>::ok(fuzz_tests_in_current_shard) {
            {
                rt::temp!(t, Status);
                <StatusOr<VectorStringAllocator>>::status_mut(t.p(), fuzz_tests_in_current_shard);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut continue_after_crash = rt::room!(StatusOrBool);
        consume_bool(&raw mut continue_after_crash, &raw mut (*this).serialized);
        let _continue_after_crash = rt::guard(&raw mut continue_after_crash);
        if !StatusOrBool::ok_2(&raw const continue_after_crash) {
            {
                rt::temp!(t, Status);
                StatusOrBool::status_mut_2(t.p(), &raw mut continue_after_crash);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut reproduce_findings_as_separate_tests = rt::room!(StatusOrBool);
        consume_bool(&raw mut reproduce_findings_as_separate_tests, &raw mut (*this).serialized);
        let _reproduce_findings_as_separate_tests = rt::guard(&raw mut reproduce_findings_as_separate_tests);
        if !StatusOrBool::ok_2(&raw const reproduce_findings_as_separate_tests) {
            {
                rt::temp!(t, Status);
                StatusOrBool::status_mut_2(t.p(), &raw mut reproduce_findings_as_separate_tests);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut replay_coverage_inputs = rt::room!(StatusOrBool);
        consume_bool(&raw mut replay_coverage_inputs, &raw mut (*this).serialized);
        let _replay_coverage_inputs = rt::guard(&raw mut replay_coverage_inputs);
        if !StatusOrBool::ok_2(&raw const replay_coverage_inputs) {
            {
                rt::temp!(t, Status);
                StatusOrBool::status_mut_2(t.p(), &raw mut replay_coverage_inputs);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut only_replay = rt::room!(StatusOrBool);
        consume_bool(&raw mut only_replay, &raw mut (*this).serialized);
        let _only_replay = rt::guard(&raw mut only_replay);
        if !StatusOrBool::ok_2(&raw const only_replay) {
            {
                rt::temp!(t, Status);
                StatusOrBool::status_mut_2(t.p(), &raw mut only_replay);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut update_corpus_database = rt::room!(StatusOrBool);
        consume_bool(&raw mut update_corpus_database, &raw mut (*this).serialized);
        let _update_corpus_database = rt::guard(&raw mut update_corpus_database);
        if !StatusOrBool::ok_2(&raw const update_corpus_database) {
            {
                rt::temp!(t, Status);
                StatusOrBool::status_mut_2(t.p(), &raw mut update_corpus_database);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut replay_in_single_process = rt::room!(StatusOrBool);
        consume_bool(&raw mut replay_in_single_process, &raw mut (*this).serialized);
        let _replay_in_single_process = rt::guard(&raw mut replay_in_single_process);
        if !StatusOrBool::ok_2(&raw const replay_in_single_process) {
            {
                rt::temp!(t, Status);
                StatusOrBool::status_mut_2(t.p(), &raw mut replay_in_single_process);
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
                <StatusOr<OptionalStringBasicString>>::status_mut(t.p(), execution_id);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut print_subprocess_log = rt::room!(StatusOrBool);
        consume_bool(&raw mut print_subprocess_log, &raw mut (*this).serialized);
        let _print_subprocess_log = rt::guard(&raw mut print_subprocess_log);
        if !StatusOrBool::ok_2(&raw const print_subprocess_log) {
            {
                rt::temp!(t, Status);
                StatusOrBool::status_mut_2(t.p(), &raw mut print_subprocess_log);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<basic_string<i8>>,
            subprocess_cleanup_timeout_str = consume_string(&raw mut (*this).serialized)
        );
        if !<StatusOr<basic_string<i8>>>::ok(subprocess_cleanup_timeout_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), subprocess_cleanup_timeout_str);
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
                <StatusOr<usize>>::status_mut(t.p(), &raw mut stack_limit);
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
                <StatusOr<usize>>::status_mut(t.p(), &raw mut rss_limit);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<basic_string<i8>>, time_limit_per_input_str = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<basic_string<i8>>>::ok(time_limit_per_input_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), time_limit_per_input_str);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<basic_string<i8>>, time_limit_str = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<basic_string<i8>>>::ok(time_limit_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), time_limit_str);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(StatusOr<basic_string<i8>>, time_budget_type_str = consume_string(&raw mut (*this).serialized));
        if !<StatusOr<basic_string<i8>>>::ok(time_budget_type_str) {
            {
                rt::temp!(t, Status);
                <StatusOr<basic_string<i8>>>::status_mut(t.p(), time_budget_type_str);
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
                <StatusOr<usize>>::status_mut(t.p(), &raw mut jobs);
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
                <StatusOr<OptionalStringBasicString>>::status_mut(t.p(), centipede_command);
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
                <StatusOr<OptionalStringBasicString>>::status_mut(t.p(), crashing_input_to_reproduce);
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
                <StatusOr<usize>>::status_mut(t.p(), &raw mut replay_crash_attempts);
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
                <StatusOr<OptionalStringBasicString>>::status_mut(t.p(), reproduction_command_template);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        if !(*this).serialized.empty() {
            {
                rt::temp!(t, Status);
                invalid_argument_error(
                    t.p(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Buffer is not empty after consuming a serialized configuration.".as_ptr(),
                        __size: 63,
                        _of: std::marker::PhantomData,
                    },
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
            subprocess_cleanup_timeout =
                parse_duration(<basic_string<i8>>::to_string_view(OperatorBase::<basic_string<i8>>::deref_mut(
                    subprocess_cleanup_timeout_str as *mut OperatorBase<basic_string<i8>>
                )))
        );
        if !<StatusOr<Duration>>::ok(subprocess_cleanup_timeout) {
            {
                rt::temp!(t, Status);
                <StatusOr<Duration>>::status_mut(t.p(), subprocess_cleanup_timeout);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            time_limit_per_input =
                parse_duration(<basic_string<i8>>::to_string_view(OperatorBase::<basic_string<i8>>::deref_mut(
                    time_limit_per_input_str as *mut OperatorBase<basic_string<i8>>
                )))
        );
        if !<StatusOr<Duration>>::ok(time_limit_per_input) {
            {
                rt::temp!(t, Status);
                <StatusOr<Duration>>::status_mut(t.p(), time_limit_per_input);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<Duration>,
            time_limit = parse_duration(<basic_string<i8>>::to_string_view(
                OperatorBase::<basic_string<i8>>::deref_mut(time_limit_str as *mut OperatorBase<basic_string<i8>>)
            ))
        );
        if !<StatusOr<Duration>>::ok(time_limit) {
            {
                rt::temp!(t, Status);
                <StatusOr<Duration>>::status_mut(t.p(), time_limit);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        rt::object!(
            StatusOr<TimeBudgetType>,
            time_budget_type = parse_time_budget_type(<basic_string<i8>>::to_string_view(OperatorBase::<
                basic_string<i8>,
            >::deref_mut(
                time_budget_type_str as *mut OperatorBase<basic_string<i8>>
            )))
        );
        if !<StatusOr<TimeBudgetType>>::ok(time_budget_type) {
            {
                rt::temp!(t, Status);
                <StatusOr<TimeBudgetType>>::status_mut(t.p(), time_budget_type);
                <StatusOr<Configuration>>::construct_from_status(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, Configuration);
            let v = t.p();
            <basic_string<i8>>::construct_move(
                &raw mut (*v).corpus_database,
                OperatorBase::<basic_string<i8>>::deref_mut_2(corpus_database as *mut OperatorBase<basic_string<i8>>),
            );
            <basic_string<i8>>::construct_move(
                &raw mut (*v).stats_root,
                OperatorBase::<basic_string<i8>>::deref_mut_2(stats_root as *mut OperatorBase<basic_string<i8>>),
            );
            <basic_string<i8>>::construct_move(
                &raw mut (*v).workdir_root,
                OperatorBase::<basic_string<i8>>::deref_mut_2(workdir_root as *mut OperatorBase<basic_string<i8>>),
            );
            <basic_string<i8>>::construct_move(
                &raw mut (*v).binary_identifier,
                OperatorBase::<basic_string<i8>>::deref_mut_2(binary_identifier as *mut OperatorBase<basic_string<i8>>),
            );
            (*v).fuzz_tests = VectorStringAllocator::new_move(OperatorBase::<VectorStringAllocator>::deref_mut_2(
                fuzz_tests as *mut OperatorBase<VectorStringAllocator>,
            ));
            (*v).fuzz_tests_in_current_shard =
                VectorStringAllocator::new_move(OperatorBase::<VectorStringAllocator>::deref_mut_2(
                    fuzz_tests_in_current_shard as *mut OperatorBase<VectorStringAllocator>,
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
            OptionalStringBasicString::construct_move_string(
                &raw mut (*v).execution_id,
                OperatorBase::<OptionalStringBasicString>::deref_mut_2(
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
            OptionalStringBasicString::construct_move_string(
                &raw mut (*v).centipede_command,
                OperatorBase::<OptionalStringBasicString>::deref_mut_2(
                    centipede_command as *mut OperatorBase<OptionalStringBasicString>,
                ),
            );
            OptionalStringBasicString::construct_move_string(
                &raw mut (*v).crashing_input_to_reproduce,
                OperatorBase::<OptionalStringBasicString>::deref_mut_2(
                    crashing_input_to_reproduce as *mut OperatorBase<OptionalStringBasicString>,
                ),
            );
            (*v).replay_crash_attempts =
                *OperatorBase::<usize>::deref_mut(&raw mut replay_crash_attempts as *mut OperatorBase<usize>);
            OptionalStringBasicString::construct_move_string(
                &raw mut (*v).reproduction_command_template,
                OperatorBase::<OptionalStringBasicString>::deref_mut_2(
                    reproduction_command_template as *mut OperatorBase<OptionalStringBasicString>,
                ),
            );
            function_6::construct::<ConfigurationClosure>(
                &raw mut (*v).preprocess_crash_reproducing,
                ConfigurationClosure { _empty: 0 },
            );
            <StatusOr<Configuration>>::construct_from_u_3::<*mut Configuration, Configuration>(ret, t.live());
        }
    }
}

impl Configuration {
    pub unsafe fn get_time_limit_per_test(this: *const Self) -> Duration {
        match (*this).time_budget_type {
            TimeBudgetType::PerTest => (*this).time_limit,
            TimeBudgetType::Total => {
                div((*this).time_limit, VectorStringAllocator::size(&raw const (*this).fuzz_tests_in_current_shard))
            }
        }
    }
}
