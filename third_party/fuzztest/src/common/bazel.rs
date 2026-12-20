// Copyright 2024 The Centipede Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/common/bazel.cc, third_party/fuzztest/src/common/bazel.h

use crate::imports;
use crate::imports::{construct_with_file_and_failure_msg, getenv, now, str_append_with_b_and_c};
use crate::lib::absl::log::internal::check_op::{check_eq_impl, check_gt_impl};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::stringify_sink::StringifySink;
use crate::lib::absl::strings::numbers::simple_atoi;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::time::{Duration, Time, infinite_duration, le, sub, sub_time};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::lib::absl::strings::str_cat::str_append;
use crate::test_::unittests::copies::lib::absl::time::time::{mul, mul_f32, seconds_i32};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status, resource_exhausted_error};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShard {
    pub index: i32,
    pub total_shards: i32,
}

impl TestShard {
    #[inline]
    pub unsafe fn new() -> Self { Self { index: 0, total_shards: 1 } }
}

pub unsafe fn get_bazel_test_timeout() -> Duration {
    let test_timeout_env = getenv(c"TEST_TIMEOUT".as_ptr()) as *const i8;
    if test_timeout_env.is_null() {
        return infinite_duration();
    }
    // When using `bazel run`, `TEST_TIMEOUT` is set but not used, and we should
    // ignore the timeout. We detect this by the presence of
    // `BUILD_WORKSPACE_DIRECTORY`
    // (https://bazel.build/docs/user-manual#running-executables).
    if !getenv(c"BUILD_WORKSPACE_DIRECTORY".as_ptr()).is_null() {
        return infinite_duration();
    }
    let mut timeout_s: i32 = 0;
    {
        rt::temp!(t, LogMessageFatal);
        if !simple_atoi::<i32>(basic_string_view::<i8, CharTraitsI8>::from_s(test_timeout_env), &raw mut timeout_s) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                43,
                c"absl::SimpleAtoi(test_timeout_env, &timeout_s)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                LogMessage::shl_v_str(
                    LogMessage::shl_i8::<32>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Failed to parse TEST_TIMEOUT: \"\0"),
                    ),
                    &raw const test_timeout_env,
                ),
                rt::literal(b"\"\0"),
            ));
        }
    }
    seconds_i32(timeout_s)
}

/// Get Bazel sharding information based on
/// https://bazel.build/reference/test-encyclopedia#initial-conditions
pub unsafe fn get_bazel_test_shard() -> TestShard {
    if CACHED_TEST_SHARD_GUARD.begin() {
        *CACHED_TEST_SHARD.p() = GetBazelTestShardClosure::call(&GetBazelTestShardClosure { _empty: 0 });
        CACHED_TEST_SHARD_GUARD.end();
    }
    *CACHED_TEST_SHARD.p()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetBazelTestShardClosure {
    pub _empty: u8,
}

pub static CACHED_TEST_SHARD: rt::Global<TestShard> = rt::Global::zeroed();

pub static CACHED_TEST_SHARD_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl GetBazelTestShardClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TestShard {
        let mut test_shard = TestShard::new();
        let test_total_shards_env = getenv(c"TEST_TOTAL_SHARDS".as_ptr()) as *const i8;
        if !test_total_shards_env.is_null() {
            {
                rt::temp!(t, LogMessageFatal);
                if !simple_atoi::<i32>(
                    basic_string_view::<i8, CharTraitsI8>::from_s(test_total_shards_env),
                    &raw mut test_shard.total_shards,
                ) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        56,
                        c"absl::SimpleAtoi(test_total_shards_env, &test_shard.total_shards)".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                        LogMessage::shl_v_str(
                            LogMessage::shl_i8::<51>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"Failed to parse TEST_TOTAL_SHARDS as an integer: \"\0"),
                            ),
                            &raw const test_total_shards_env,
                        ),
                        rt::literal(b"\"\0"),
                    ));
                }
            }
            loop {
                let absl_log_internal_check_op_result =
                    check_gt_impl(test_shard.total_shards, 0, c"test_shard.total_shards > 0".as_ptr());
                if absl_log_internal_check_op_result.is_null() {
                    break;
                }
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        59,
                        absl_log_internal_check_op_result,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<42>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"TEST_TOTAL_SHARDS must be greater than 0.\0"),
                    ));
                }
            }
        }
        let test_shard_index_env = getenv(c"TEST_SHARD_INDEX".as_ptr()) as *const i8;
        if !test_shard_index_env.is_null() {
            {
                rt::temp!(t, LogMessageFatal);
                if !simple_atoi::<i32>(
                    basic_string_view::<i8, CharTraitsI8>::from_s(test_shard_index_env),
                    &raw mut test_shard.index,
                ) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        64,
                        c"absl::SimpleAtoi(test_shard_index_env, &test_shard.index)".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                        LogMessage::shl_v_str(
                            LogMessage::shl_i8::<50>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"Failed to parse TEST_SHARD_INDEX as an integer: \"\0"),
                            ),
                            &raw const test_shard_index_env,
                        ),
                        rt::literal(b"\"\0"),
                    ));
                }
            }
            {
                rt::temp!(t, LogMessageFatal);
                if !(0 <= test_shard.index && test_shard.index < test_shard.total_shards) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        68,
                        c"0 <= test_shard.index && test_shard.index < test_shard.total_shards".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<3>(
                        LogMessage::shl_i32(
                            LogMessage::shl_i8::<43>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"TEST_SHARD_INDEX must be in the range [0, \0"),
                            ),
                            test_shard.total_shards,
                        ),
                        rt::literal(b").\0"),
                    ));
                }
            }
        }
        test_shard
    }
}

/// Returns Ok if there is enough time left to run a single test for
/// `test_time_limit` given `target_start_time` and timeout and sharding
/// information from Bazel, or returns an error status otherwise. It uses
/// `executed_tests_in_shard` and `fuzz_test_count` to include suggestions into
/// the error status message.
pub unsafe fn verify_bazel_has_enough_time_to_run_test(
    ret: *mut Status,
    target_start_time: Time,
    test_time_limit: Duration,
    executed_tests_in_shard: i32,
    fuzz_test_count: i32,
) {
    if BAZEL_TEST_TIMEOUT_GUARD.begin() {
        *BAZEL_TEST_TIMEOUT.start() = get_bazel_test_timeout();
        BAZEL_TEST_TIMEOUT_GUARD.end();
    }
    let shard_count = get_bazel_test_shard().total_shards;
    let timeout_safety_factor: f32 = 1.2;
    let required_test_time = mul_f32(timeout_safety_factor, test_time_limit);
    let remaining_duration = sub(*BAZEL_TEST_TIMEOUT.p(), sub_time(now(), target_start_time));
    if le(required_test_time, remaining_duration) {
        ok_status(ret);
        return;
    }
    rt::object!(
        basic_string<i8>,
        error = <basic_string<i8>>::construct_with_s(
            c"Cannot fuzz a fuzz test within the given timeout. Please ".as_ptr(),
            rt::zeroed!(allocator<i8>)
        )
    );
    if executed_tests_in_shard == 0 {
        // Increasing number of shards won't help.
        let suggested_timeout =
            mul(required_test_time, rt::div(fuzz_test_count.wrapping_sub(1), shard_count).wrapping_add(1));
        {
            rt::temp!(t, StringifySink);
            str_append_with_b_and_c(
                error,
                &AlphaNum::new(c"set the `timeout` to ".as_ptr()),
                &AlphaNum::with_v(suggested_timeout, {
                    StringifySink::construct(t.p());
                    t.live()
                }),
                &AlphaNum::new(c" or reduce the fuzzing time, ".as_ptr()),
            );
        }
    } else {
        let max_shard_count: i32 = 50;
        let suggested_shard_count: i32 =
            rt::div(fuzz_test_count.wrapping_sub(1), executed_tests_in_shard).wrapping_add(1).min(max_shard_count);
        let suggested_tests_per_shard: i32 =
            rt::div(fuzz_test_count.wrapping_sub(1), suggested_shard_count).wrapping_add(1);
        if suggested_tests_per_shard > executed_tests_in_shard {
            // We wouldn't be able to execute the suggested number of tests without
            // timeout. This case can only happen if we would in fact need more than
            // `kMaxShardCount` shards, indicating that there are simply too many fuzz
            // tests in a binary.
            loop {
                let absl_log_internal_check_op_result = check_eq_impl(
                    suggested_shard_count,
                    max_shard_count,
                    c"suggested_shard_count == kMaxShardCount".as_ptr(),
                );
                if absl_log_internal_check_op_result.is_null() {
                    break;
                }
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        107,
                        absl_log_internal_check_op_result,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
                }
            }
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                str_append(
                    error,
                    &AlphaNum::new(
                        c"split the fuzz tests into several test binaries where each binary has at most ".as_ptr(),
                    ),
                    {
                        AlphaNum::construct(t, executed_tests_in_shard.wrapping_mul(max_shard_count));
                        t
                    },
                    &AlphaNum::new(c"tests ".as_ptr()),
                    &AlphaNum::new(c"with `shard_count` = ".as_ptr()),
                    {
                        AlphaNum::construct(t_2, max_shard_count);
                        t_2
                    },
                    rt::literal(b", \0"),
                );
            }
        } else {
            // In this case, `suggested_shard_count` must be greater than
            // `shard_count`, otherwise we would have already executed all the tests
            // without a timeout.
            loop {
                let absl_log_internal_check_op_result =
                    check_gt_impl(suggested_shard_count, shard_count, c"suggested_shard_count > shard_count".as_ptr());
                if absl_log_internal_check_op_result.is_null() {
                    break;
                }
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        117,
                        absl_log_internal_check_op_result,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
                }
            }
            {
                rt::local!(t, AlphaNum);
                str_append_with_b_and_c(
                    error,
                    &AlphaNum::new(c"increase the `shard_count` to ".as_ptr()),
                    {
                        AlphaNum::construct(t, suggested_shard_count);
                        t
                    },
                    &AlphaNum::new(c", ".as_ptr()),
                );
            }
        }
    }
    imports::str_append(error, &AlphaNum::new(c"to avoid this issue. ".as_ptr()));
    imports::str_append(
        error,
        &AlphaNum::new(c"(https://bazel.build/reference/be/common-definitions#common-attributes-tests)".as_ptr()),
    );
    resource_exhausted_error(
        ret,
        <basic_string<i8>>::to_string_view(error),
        SourceLocation::current(
            rt::zeroed!(PrivateTag),
            126,
            c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
        ),
    );
}

pub static BAZEL_TEST_TIMEOUT: rt::Late<Duration> = rt::Late::zeroed();

pub static BAZEL_TEST_TIMEOUT_GUARD: rt::StaticGuard = rt::StaticGuard::new();
