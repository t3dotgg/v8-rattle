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

use crate::imports::{
    Now, StrAppend, absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7, ctor_i8_ptr_i32_i8_ptr,
    getenv,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::{Check_EQImpl, Check_GTImpl};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::stringify_sink::StringifySink;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::time::time::{
    Duration, InfiniteDuration, Time, op_le, op_sub, op_sub_Duration,
};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::numbers::SimpleAtoi_i32;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_cat::StrAppend_i8_array;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::{
    Seconds_i32_0, op_mul_f32, op_mul_i32,
};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, ResourceExhaustedError, Status};

pub unsafe fn GetBazelTestTimeout() -> Duration {
    let test_timeout_env = getenv(c"TEST_TIMEOUT".as_ptr()) as *const i8;
    if test_timeout_env.is_null() {
        return InfiniteDuration();
    }
    // When using `bazel run`, `TEST_TIMEOUT` is set but not used, and we should
    // ignore the timeout. We detect this by the presence of
    // `BUILD_WORKSPACE_DIRECTORY`
    // (https://bazel.build/docs/user-manual#running-executables).
    if !getenv(c"BUILD_WORKSPACE_DIRECTORY".as_ptr()).is_null() {
        return InfiniteDuration();
    }
    let mut timeout_s: i32 = 0;
    {
        rt::temp!(t_1, LogMessageFatal);
        if !SimpleAtoi_i32(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(test_timeout_env),
            &raw mut timeout_s,
        ) {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                43,
                c"absl::SimpleAtoi(test_timeout_env, &timeout_s)".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                LogMessage::op_shl_const_i8_ptr(
                    LogMessage::op_shl_i8_array_ref::<32>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Failed to parse TEST_TIMEOUT: \"".as_ptr() as *const [i8; 32],
                    ),
                    &raw const test_timeout_env,
                ),
                c"\"".as_ptr() as *const [i8; 2],
            ));
        }
    }
    Seconds_i32_0(timeout_s)
}

/// Get Bazel sharding information based on
/// https://bazel.build/reference/test-encyclopedia#initial-conditions
pub unsafe fn GetBazelTestShard() -> TestShard {
    if GetBazelTestShard_cached_test_shard_guard.begin() {
        *GetBazelTestShard_cached_test_shard.p() =
            GetBazelTestShard_Lambda::call(&GetBazelTestShard_Lambda { _empty: 0 });
        GetBazelTestShard_cached_test_shard_guard.end();
    }
    *GetBazelTestShard_cached_test_shard.p()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetBazelTestShard_Lambda {
    pub _empty: u8,
}

pub static GetBazelTestShard_cached_test_shard: rt::Global<TestShard> = rt::Global::zeroed();

pub static GetBazelTestShard_cached_test_shard_guard: rt::StaticGuard = rt::StaticGuard::new();

impl GetBazelTestShard_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TestShard {
        let mut test_shard = TestShard::new();
        let test_total_shards_env = getenv(c"TEST_TOTAL_SHARDS".as_ptr()) as *const i8;
        if !test_total_shards_env.is_null() {
            {
                rt::temp!(t_1, LogMessageFatal);
                if !SimpleAtoi_i32(
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(test_total_shards_env),
                    &raw mut test_shard.total_shards,
                ) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        56,
                        c"absl::SimpleAtoi(test_total_shards_env, &test_shard.total_shards)".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                        LogMessage::op_shl_const_i8_ptr(
                            LogMessage::op_shl_i8_array_ref::<51>(
                                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                c"Failed to parse TEST_TOTAL_SHARDS as an integer: \"".as_ptr() as *const [i8; 51],
                            ),
                            &raw const test_total_shards_env,
                        ),
                        c"\"".as_ptr() as *const [i8; 2],
                    ));
                }
            }
            loop {
                let absl_log_internal_check_op_result =
                    Check_GTImpl(test_shard.total_shards, 0, c"test_shard.total_shards > 0".as_ptr());
                if absl_log_internal_check_op_result.is_null() {
                    break;
                }
                {
                    rt::temp!(t_2, LogMessageFatal);
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        59,
                        absl_log_internal_check_op_result,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"TEST_TOTAL_SHARDS must be greater than 0.".as_ptr() as *const [i8; 42],
                    ));
                }
            }
        }
        let test_shard_index_env = getenv(c"TEST_SHARD_INDEX".as_ptr()) as *const i8;
        if !test_shard_index_env.is_null() {
            {
                rt::temp!(t_3, LogMessageFatal);
                if !SimpleAtoi_i32(
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(test_shard_index_env),
                    &raw mut test_shard.index,
                ) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_3.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        64,
                        c"absl::SimpleAtoi(test_shard_index_env, &test_shard.index)".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                        LogMessage::op_shl_const_i8_ptr(
                            LogMessage::op_shl_i8_array_ref::<50>(
                                LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                                c"Failed to parse TEST_SHARD_INDEX as an integer: \"".as_ptr() as *const [i8; 50],
                            ),
                            &raw const test_shard_index_env,
                        ),
                        c"\"".as_ptr() as *const [i8; 2],
                    ));
                }
            }
            {
                rt::temp!(t_4, LogMessageFatal);
                if !(0 <= test_shard.index && test_shard.index < test_shard.total_shards) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_4.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        68,
                        c"0 <= test_shard.index && test_shard.index < test_shard.total_shards".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<3>(
                        LogMessage::op_shl_i32(
                            LogMessage::op_shl_i8_array_ref::<43>(
                                LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                                c"TEST_SHARD_INDEX must be in the range [0, ".as_ptr() as *const [i8; 43],
                            ),
                            test_shard.total_shards,
                        ),
                        c").".as_ptr() as *const [i8; 3],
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
pub unsafe fn VerifyBazelHasEnoughTimeToRunTest(
    ret: *mut Status,
    target_start_time: Time,
    test_time_limit: Duration,
    executed_tests_in_shard: i32,
    fuzz_test_count: i32,
) {
    if VerifyBazelHasEnoughTimeToRunTest_bazel_test_timeout_guard.begin() {
        *VerifyBazelHasEnoughTimeToRunTest_bazel_test_timeout.start() = GetBazelTestTimeout();
        VerifyBazelHasEnoughTimeToRunTest_bazel_test_timeout_guard.end();
    }
    let shard_count = GetBazelTestShard().total_shards;
    let kTimeoutSafetyFactor: f32 = 1.2;
    let required_test_time = op_mul_f32(kTimeoutSafetyFactor, test_time_limit);
    let remaining_duration =
        op_sub_Duration(*VerifyBazelHasEnoughTimeToRunTest_bazel_test_timeout.p(), op_sub(Now(), target_start_time));
    if op_le(required_test_time, remaining_duration) {
        OkStatus(ret);
        return;
    }
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor_0(
        error,
        c"Cannot fuzz a fuzz test within the given timeout. Please ".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    let _error = rt::guard(error);
    if executed_tests_in_shard == 0 {
        // Increasing number of shards won't help.
        let suggested_timeout =
            op_mul_i32(required_test_time, rt::div(fuzz_test_count.wrapping_sub(1), shard_count).wrapping_add(1));
        {
            rt::temp!(t_1, StringifySink);
            absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
                error,
                &AlphaNum::new(c"set the `timeout` to ".as_ptr()),
                &AlphaNum::new_Duration_void(suggested_timeout, {
                    StringifySink::ctor(t_1.p());
                    t_1.live()
                }),
                &AlphaNum::new(c" or reduce the fuzzing time, ".as_ptr()),
            );
        }
    } else {
        let kMaxShardCount: i32 = 50;
        let suggested_shard_count: i32 =
            rt::div(fuzz_test_count.wrapping_sub(1), executed_tests_in_shard).wrapping_add(1).min(kMaxShardCount);
        let suggested_tests_per_shard: i32 =
            rt::div(fuzz_test_count.wrapping_sub(1), suggested_shard_count).wrapping_add(1);
        if suggested_tests_per_shard > executed_tests_in_shard {
            // We wouldn't be able to execute the suggested number of tests without
            // timeout. This case can only happen if we would in fact need more than
            // `kMaxShardCount` shards, indicating that there are simply too many fuzz
            // tests in a binary.
            loop {
                let absl_log_internal_check_op_result = Check_EQImpl(
                    suggested_shard_count,
                    kMaxShardCount,
                    c"suggested_shard_count == kMaxShardCount".as_ptr(),
                );
                if absl_log_internal_check_op_result.is_null() {
                    break;
                }
                {
                    rt::temp!(t_2, LogMessageFatal);
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        107,
                        absl_log_internal_check_op_result,
                    );
                    rt::zeroed!(Voidify)
                        .op_land_LogMessage_ref(LogMessage::InternalStream(t_2.live() as *mut LogMessage));
                }
            }
            {
                rt::local!(t_3, AlphaNum);
                rt::local!(t_4, AlphaNum);
                StrAppend_i8_array(
                    error,
                    &AlphaNum::new(
                        c"split the fuzz tests into several test binaries where each binary has at most ".as_ptr(),
                    ),
                    {
                        AlphaNum::ctor(t_3, executed_tests_in_shard.wrapping_mul(kMaxShardCount));
                        t_3
                    },
                    &AlphaNum::new(c"tests ".as_ptr()),
                    &AlphaNum::new(c"with `shard_count` = ".as_ptr()),
                    {
                        AlphaNum::ctor(t_4, kMaxShardCount);
                        t_4
                    },
                    c", ".as_ptr() as *const [i8; 3],
                );
            }
        } else {
            // In this case, `suggested_shard_count` must be greater than
            // `shard_count`, otherwise we would have already executed all the tests
            // without a timeout.
            loop {
                let absl_log_internal_check_op_result =
                    Check_GTImpl(suggested_shard_count, shard_count, c"suggested_shard_count > shard_count".as_ptr());
                if absl_log_internal_check_op_result.is_null() {
                    break;
                }
                {
                    rt::temp!(t_5, LogMessageFatal);
                    ctor_i8_ptr_i32_i8_ptr(
                        t_5.p(),
                        c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
                        117,
                        absl_log_internal_check_op_result,
                    );
                    rt::zeroed!(Voidify)
                        .op_land_LogMessage_ref(LogMessage::InternalStream(t_5.live() as *mut LogMessage));
                }
            }
            {
                rt::local!(t_6, AlphaNum);
                absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
                    error,
                    &AlphaNum::new(c"increase the `shard_count` to ".as_ptr()),
                    {
                        AlphaNum::ctor(t_6, suggested_shard_count);
                        t_6
                    },
                    &AlphaNum::new(c", ".as_ptr()),
                );
            }
        }
    }
    StrAppend(error, &AlphaNum::new(c"to avoid this issue. ".as_ptr()));
    StrAppend(
        error,
        &AlphaNum::new(c"(https://bazel.build/reference/be/common-definitions#common-attributes-tests)".as_ptr()),
    );
    ResourceExhaustedError(
        ret,
        <basic_string<i8>>::to_string_view(error),
        SourceLocation::current(
            rt::zeroed!(SourceLocation_PrivateTag),
            126,
            c"../../third_party/fuzztest/src/common/bazel.cc".as_ptr(),
        ),
    );
}

pub static VerifyBazelHasEnoughTimeToRunTest_bazel_test_timeout: rt::Late<Duration> = rt::Late::zeroed();

pub static VerifyBazelHasEnoughTimeToRunTest_bazel_test_timeout_guard: rt::StaticGuard = rt::StaticGuard::new();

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
