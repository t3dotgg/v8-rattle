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
// From third_party/fuzztest/src/fuzztest/internal/runtime.cc, third_party/fuzztest/src/fuzztest/internal/runtime.h

use crate::imports::{
    FormatDuration, Now, ParseDuration, StrCat, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref,
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum, StrReplaceAll, ToDoubleSeconds, _Exit, __Cr_dtor_c8e9a,
    __errno_location, abort, atexit, cerr, ctor_i8_ptr_i32, ctor_i8_ptr_i32_i8_ptr, exit, fflush, getenv, getrusage,
    join, op_add_assign, op_shl, op_shl_string_view, pthread_sigmask, raise, sigaddset, sigemptyset, strerror,
};
use crate::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::lib::__atomic::atomic::{__atomic_base_bool_0, atomic_bool};
use crate::lib::__atomic::atomic_flag::atomic_flag;
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed, memory_order_release};
use crate::lib::__filesystem::path::{op_div, path};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_i32, optional_string, optional_usize};
use crate::lib::__random::seed_seq::seed_seq;
use crate::lib::__thread::this_thread::yield_;
use crate::lib::__thread::thread::thread;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::{
    absl_AnyInvocable_fn_1c00c, absl_AnyInvocable_fn_ec2af, absl_AnyInvocable_fn_fa15c,
};
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::internal_any_invocable_Impl_fn_13f61;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{Poisson_i32_BitGenRef_ref, Zipf_i32_BitGenRef_ref};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_655355;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::{
    ConvertibleToStringView, SplitIterator_77b5, Splitter_ByChar_AllowEmpty_string_view, op_ne,
};
use crate::lib::third_party::abseil_cpp::absl::strings::match_::StrContains_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::strings::str_join::StrJoin_vector_string;
use crate::lib::third_party::abseil_cpp::absl::strings::str_split::StrSplit_i8;
use crate::lib::third_party::abseil_cpp::absl::strings::string_view::NullSafeStringView;
use crate::lib::third_party::abseil_cpp::absl::strings::strip::ConsumePrefix;
use crate::lib::third_party::abseil_cpp::absl::time::clock::SleepFor;
use crate::lib::third_party::abseil_cpp::absl::time::time::{
    Duration, InfiniteDuration, InfiniteFuture, Time, ZeroDuration, op_add, op_eq_Duration, op_gt, op_gt_Duration,
    op_lt, op_lt_Duration, op_ne_Duration, op_sub,
};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::x86_64_linux_gnu::bits::resource::RUSAGE_SELF;
use crate::lib::x86_64_linux_gnu::bits::sigaction::{sigaction, sigaction_Union};
use crate::lib::x86_64_linux_gnu::bits::siginfo_consts::SI_TIMER;
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::src::copies::lib::__utility::pair::pair_string_view_string_view;
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::src::copies::lib::initializer_list::{initializer_list_f64, initializer_list_pair_string_view_string_view};
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;
use crate::test_::unittests::copies::lib::__algorithm::find_if::find_if_OldSignalHandler_ptr_Lambda;
use crate::test_::unittests::copies::lib::__algorithm::min::min_Time;
use crate::test_::unittests::copies::lib::__algorithm::shuffle::{shuffle_07aa, shuffle_105e, shuffle_efdf};
use crate::test_::unittests::copies::lib::__functional::bind_front::{
    __bind_front_t_member_Watchdog_ptr, bind_front_member_FuzzTestFuzzerImpl_ptr, bind_front_member_Watchdog_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::access::{begin_OldSignalHandler_6, end_OldSignalHandler_6};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_AnyInvocable_fn_ptr, op_eq___wrap_iter_const_AnyInvocable_fn_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    op_eq_d3b3, unique_ptr_FuzzTestFuzzer, unique_ptr_UntypedFixtureDriver,
};
use crate::test_::unittests::copies::lib::__optional::optional::{
    __optional_storage_base_CopyableAny, __optional_storage_base_Input, optional_CopyableAny, optional_IRObject,
    optional_Input, optional_vector_string,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_AnyInvocable_fn, vector_CopyableAny, vector_Input};
use crate::test_::unittests::copies::lib::deque::{
    __deque_iterator_Input_Input_ptr_e4fd, deque_Input, op_eq___deque_iterator_Input_Input_ptr_e4fd_ref,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::{
    absl_FunctionRef_fn_1218e, absl_FunctionRef_fn_60d35, absl_FunctionRef_fn_726aa, absl_FunctionRef_fn_e1379,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate_262148, FormatSpecTemplate_524292, FormatSpecTemplate_524292_524292,
    FormatSpecTemplate_524292_524292_524292_524292, FormatSpecTemplate_524292_655355_524292_524292,
    FormatSpecTemplate_655355_262148, FormatSpecTemplate_655355_524292, FormatSpecTemplate_655355_524292_524292,
    FormatSpecTemplate_655355_655355, FormatSpecTemplate_655355_655355_7cc7,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::numbers::SimpleAtoi_usize;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    FPrintF, FPrintF_const_i8_ptr, FPrintF_i32_string_view, FPrintF_string, FPrintF_string_string, FPrintF_string_view,
    FPrintF_usize, FPrintF_usize_usize, FPrintF_usize_usize_3eb7, Format, Format_i32, Format_i32_const_i8_ptr,
    Format_string, Format_string_i32_string_string, Format_string_string, Format_string_view, Format_string_view_401c,
    Format_string_view_string_view, Format_usize, Format_usize_string_view_string_view,
    StrFormat_string_view_string_view,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::{
    Minutes_i32_0, Seconds_i32_0, op_mul_i32,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_string;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase_CopyableAny, OperatorBase_InputFileComponents, OperatorBase_string,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_CopyableAny, StatusOr_InputFileComponents, StatusOr_string,
};
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::common::bazel::VerifyBazelHasEnoughTimeToRunTest;
use crate::third_party::fuzztest::src::common::crashing_input_filename::ParseCrashingInputFilename;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::corpus_database::CorpusDatabase;
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::{
    CorpusCoverage, ExecutionCoverage, GetExecutionCoverage,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{GenericPrinter, UntypedDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    UntypedFixtureDriver, UntypedFixtureDriver_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::{
    Basename, ForEachSerializedInput, ListDirectory, WriteDataToDir, WriteFile,
};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::{
    GetStderr, IsSilenceTargetEnabled, RestoreTargetStdoutAndStderr, SilenceTargetStdoutAndStderr, test_abort_message,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::print_mode;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::sanitizer_interface::FuzzTestSetSanitizerErrorSummaryCallback;
use crate::third_party::fuzztest::src::fuzztest::internal::seed_seq::GetFromEnvOrMakeSeedSeq;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{IRObject, ParseIRObject, SerializeIRObject};
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;

pub const TRAP_PERF: i32 = 6;

pub const kValueMaxPrintLength: usize = 2048;

pub static kTrimIndicator: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c" ...<value too long>".as_ptr(), __size_: 20 });

pub static kReproducerDirName: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"fuzztest_repro".as_ptr(), __size_: 14 });

// Returns a reproduction command for replaying
// `configuration.crashing_input_to_reproduce` or `reproducer_path` from a
// command line, using the `configuration.reproduction_command_template`.
pub unsafe fn GetReproductionCommand(
    ret: *mut string,
    configuration: *const Configuration,
    reproducer_path: string_view,
    test_name: string_view,
) {
    let is_reproducer_in_corpus_db: bool = !configuration.is_null()
        && optional_string::__Cr_to_bool_const_a2d0d(&raw const (*configuration).crashing_input_to_reproduce);
    {
        rt::temp!(t_1, LogMessageFatal);
        if !(!reproducer_path.__Cr_empty_const_13357() || is_reproducer_in_corpus_db) {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                105,
                c"!reproducer_path.empty() || is_reproducer_in_corpus_db".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    if configuration.is_null()
        || !optional_string::__Cr_to_bool_const_a2d0d(&raw const (*configuration).reproduction_command_template)
    {
        let reproducer: string_view = if is_reproducer_in_corpus_db {
            string::to_string_view(optional_string::__Cr_op_deref_const_87e88(
                &raw const (*configuration).crashing_input_to_reproduce,
            ))
        } else {
            reproducer_path
        };
        StrFormat_string_view_string_view(ret, &FormatSpecTemplate_524292_524292::new(c"Replay by adding:\n\n--test_filter=%s --test_env=FUZZTEST_REPLAY=%s\n\nafter `bazel test` in your original invocation.\n".as_ptr()), &raw const test_name, &raw const reproducer);
        return;
    }
    let mut command_template = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(
        &raw mut command_template,
        optional_string::__Cr_op_deref_const_87e88(&raw const (*configuration).reproduction_command_template),
    );
    let _command_template = rt::guard(&raw mut command_template);
    {
        rt::temp!(t_2, LogMessageFatal);
        if !StrContains_string_view(string::to_string_view(&raw const command_template), *kTestFilterPlaceholder.p()) {
            ctor_i8_ptr_i32_i8_ptr(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                119,
                c"absl::StrContains(command_template, kTestFilterPlaceholder)".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_2.live() as *mut LogMessage));
        }
    }
    {
        rt::temp!(t_3, LogMessageFatal);
        if !StrContains_string_view(string::to_string_view(&raw const command_template), *kExtraArgsPlaceholder.p()) {
            ctor_i8_ptr_i32_i8_ptr(
                t_3.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                120,
                c"absl::StrContains(command_template, kExtraArgsPlaceholder)".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_3.live() as *mut LogMessage));
        }
    }
    if is_reproducer_in_corpus_db {
        let mut corpus_db = string::to_string_view(&raw const (*configuration).corpus_database);
        let test_srcdir = NullSafeStringView(getenv(c"TEST_SRCDIR".as_ptr()));
        if !test_srcdir.__Cr_empty_const_13357() {
            let mut prefix = rt::room!(string);
            StrCat(&raw mut prefix, &AlphaNum::new_string_view(test_srcdir), &AlphaNum::new(c"/".as_ptr()));
            let _prefix = rt::guard(&raw mut prefix);
            ConsumePrefix(&raw mut corpus_db, string::to_string_view(&raw const prefix));
        }
        let mut extra_args = rt::room!(vector_string);
        {
            rt::temp!(t_4, [string; 1]);
            let a_5 = t_4.p() as *mut string;
            let t_6: AlphaNum = AlphaNum::new(c"--test_arg=--".as_ptr());
            let t_7: AlphaNum = AlphaNum::new(rt::EMPTY.as_ptr());
            let t_8: AlphaNum = AlphaNum::new(c"corpus_database=".as_ptr());
            let t_9: AlphaNum = AlphaNum::new_string_view(corpus_db);
            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                a_5,
                &raw const t_6,
                &raw const t_7,
                &raw const t_8,
                &raw const t_9,
            );
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut extra_args,
                initializer_list_string { __begin_: t_4.live() as *const string, __size_: 1 },
            );
        }
        let _extra_args = rt::guard(&raw mut extra_args);
        let mut test_filter = rt::room!(StatusOr_string);
        RegressionTestNameForCrashingInput(
            &raw mut test_filter,
            test_name,
            string::to_string_view(optional_string::__Cr_op_deref_const_87e88(
                &raw const (*configuration).crashing_input_to_reproduce,
            )),
        );
        let _test_filter = rt::guard(&raw mut test_filter);
        {
            rt::temp!(t_10, LogMessageFatal);
            if !StatusOr_string::ok(&raw const test_filter) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_10.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    133,
                    c"test_filter.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_10.live() as *mut LogMessage));
            }
        }
        {
            rt::temp!(t_11, string);
            StrReplaceAll(
                ret,
                string::to_string_view(&raw const command_template),
                initializer_list_pair_string_view_string_view {
                    __begin_: &[
                        pair_string_view_string_view::new_string_view_ref_string_ref_0(
                            *kTestFilterPlaceholder.p(),
                            OperatorBase_string::op_deref_const(&raw const test_filter as *const OperatorBase_string),
                        ),
                        pair_string_view_string_view::new_string_view_ref_string_0(*kExtraArgsPlaceholder.p(), {
                            StrJoin_vector_string(
                                t_11.p(),
                                &raw const extra_args,
                                string_view { __data_: c" ".as_ptr(), __size_: 1 },
                            );
                            t_11.live()
                        }),
                    ] as *const [pair_string_view_string_view; 2]
                        as *const pair_string_view_string_view,
                    __size_: 2,
                },
            );
        }
    } else {
        {
            let mut t_13 = rt::room!(AlphaNum);
            let mut t_14 = rt::room!(AlphaNum);
            let mut t_15 = rt::room!(AlphaNum);
            rt::temp!(t_12, string);
            StrReplaceAll(
                ret,
                string::to_string_view(&raw const command_template),
                initializer_list_pair_string_view_string_view {
                    __begin_: &[
                        pair_string_view_string_view::new_string_view_ref_f775(*kTestFilterPlaceholder.p(), test_name),
                        pair_string_view_string_view::new_string_view_ref_string_0(*kExtraArgsPlaceholder.p(), {
                            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                                t_12.p(),
                                {
                                    t_13 = AlphaNum::new(c"--test_env=FUZZTEST_REPLAY=".as_ptr());
                                    &raw const t_13
                                },
                                {
                                    t_14 = AlphaNum::new_string_view(reproducer_path);
                                    &raw const t_14
                                },
                                {
                                    t_15 = AlphaNum::new(c" --test_strategy=local --test_output=streamed".as_ptr());
                                    &raw const t_15
                                },
                            );
                            t_12.live()
                        }),
                    ] as *const [pair_string_view_string_view; 2]
                        as *const pair_string_view_string_view,
                    __size_: 2,
                },
            );
        }
    }
}

pub unsafe fn PrintReproductionInstructionsForUndeclaredOutputs(
    out: FormatRawSink,
    test_name: string_view,
    reproducer_path: string_view,
) {
    let file_name = Basename(reproducer_path);
    Format(out, &FormatSpecTemplate::new(c"Reproducer file was dumped under TEST_UNDECLARED_OUTPUTS_DIR.\n".as_ptr()));
    Format_string_view_401c(
        out,
        &FormatSpecTemplate_524292_524292_524292_524292::new(
            c"Make a copy of it with:\n\nmkdir -p /tmp/%s && \\\ncp -f %s /tmp/%s/%s\n\n".as_ptr(),
        ),
        kReproducerDirName.p(),
        &raw const reproducer_path,
        kReproducerDirName.p(),
        &raw const file_name,
    );
}

pub unsafe fn GetSeparator() -> string_view {
    string_view {
        __data_: c"\n=================================================================\n".as_ptr(),
        __size_: 67,
    }
}

pub unsafe fn GetReproducerOutputLocation(ret: *mut ReproducerOutputLocation) {
    let mut env = NullSafeStringView(getenv(c"FUZZTEST_REPRODUCERS_OUT_DIR".as_ptr()));
    if !env.__Cr_empty_const_13357() {
        string::ctor_string_view_0(&raw mut (*ret).dir_path, env, rt::zeroed!(allocator_i8));
        (*ret).type_ = reproducer_output_location_type::kUserSpecified;
        return;
    }
    env = NullSafeStringView(getenv(c"TEST_UNDECLARED_OUTPUTS_DIR".as_ptr()));
    if !env.__Cr_empty_const_13357() {
        let mut path = rt::room!(path);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, path);
            rt::temp!(t_4, string);
            rt::temp!(t_3, path);
            path::ctor_string_ref(
                t_1.p(),
                {
                    string::ctor_string_view_0(t_2.p(), env, rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                path::auto_format,
            );
            op_div(&raw mut path, t_1.live(), {
                path::ctor_string_ref(
                    t_3.p(),
                    {
                        string::ctor_string_view_0(t_4.p(), *kReproducerDirName.p(), rt::zeroed!(allocator_i8));
                        t_4.live()
                    },
                    path::auto_format,
                );
                t_3.live()
            });
        }
        let _path = rt::guard(&raw mut path);
        path::string(&raw mut (*ret).dir_path, &raw const path);
        (*ret).type_ = reproducer_output_location_type::kTestUndeclaredOutputs;
        return;
    }
    string::ctor_0(&raw mut (*ret).dir_path, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    (*ret).type_ = reproducer_output_location_type::kUnspecified;
}

pub unsafe fn PrintReproducerIfRequested(
    out: FormatRawSink,
    test: *const FuzzTest,
    configuration: *const Configuration,
    reproducer_path: *mut string,
) {
    let is_reproducer_in_corpus_db: bool = !configuration.is_null()
        && optional_string::__Cr_to_bool_const_a2d0d(&raw const (*configuration).crashing_input_to_reproduce);
    if !is_reproducer_in_corpus_db {
        if string::empty(reproducer_path) {
            return;
        }
    }
    if !configuration.is_null()
        && optional_string::__Cr_to_bool_const_a2d0d(&raw const (*configuration).reproduction_command_template)
    {
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s=== Reproduction command\n\n".as_ptr()),
            &GetSeparator(),
        );
    } else {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s=== Reproducer\n\n".as_ptr()), &GetSeparator());
    }
    let mut test_name = rt::room!(string);
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
        &raw mut test_name,
        &AlphaNum::new_allocator_i8(FuzzTest::suite_name(test)),
        &AlphaNum::new(c".".as_ptr()),
        &AlphaNum::new_allocator_i8(FuzzTest::test_name(test)),
    );
    let _test_name = rt::guard(&raw mut test_name);
    if !is_reproducer_in_corpus_db {
        let mut out_location = rt::room!(ReproducerOutputLocation);
        GetReproducerOutputLocation(&raw mut out_location);
        let _out_location = rt::guard(&raw mut out_location);
        match out_location.type_ {
            reproducer_output_location_type::kUserSpecified => {
                Format_string(
                    out,
                    &FormatSpecTemplate_524292::new(c"Reproducer file was dumped at:\n%s\n".as_ptr()),
                    reproducer_path,
                );
            }
            reproducer_output_location_type::kTestUndeclaredOutputs => {
                PrintReproductionInstructionsForUndeclaredOutputs(
                    out,
                    string::to_string_view(&raw const test_name),
                    string::to_string_view(reproducer_path),
                );
                {
                    let mut t_2 = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    rt::temp!(t_1, string);
                    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                        t_1.p(),
                        {
                            t_2 = AlphaNum::new(c"/tmp/".as_ptr());
                            &raw const t_2
                        },
                        {
                            t_3 = AlphaNum::new_string_view(*kReproducerDirName.p());
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::new(c"/".as_ptr());
                            &raw const t_4
                        },
                        {
                            t_5 = AlphaNum::new_string_view(Basename(string::to_string_view(reproducer_path)));
                            &raw const t_5
                        },
                    );
                    string::__Cr_op_assign_string_ref_7549b(reproducer_path, t_1.live())
                };
            }
            _ => {
                rt::temp!(t_6, LogMessageFatal);
                ctor_i8_ptr_i32(t_6.p(), c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(), 223);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_78(
                    LogMessage::InternalStream(t_6.live() as *mut LogMessage),
                    c"unsupported reproducer output location type to print reproduction command for".as_ptr()
                        as *const [i8; 78],
                ));
            }
        }
    }
    {
        rt::temp!(t_7, string);
        Format_string(out, &FormatSpecTemplate_524292::new(c"%s\n\n".as_ptr()), {
            GetReproductionCommand(
                t_7.p(),
                configuration,
                string::to_string_view(reproducer_path),
                string::to_string_view(&raw const test_name),
            );
            t_7.live()
        })
    };
}

pub static crash_handler_hook: rt::Global<Option<unsafe fn()>> = rt::Global::zeroed();

impl Runtime {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).external_failure_was_detected_ = atomic_bool::new_bool(false);
        (*this).should_terminate_on_non_fatal_failure_ = true;
        (*this).skipping_requested_ = atomic_bool::new_bool(false);
        (*this).termination_requested_ = atomic_bool::new_bool(false);
        (*this).run_mode_ = run_mode::kUnitTest;
        (*this).creation_time_ = Now();
        (*this).test_counter_ = 0;
        (*this).reporter_enabled_ = false;
        (*this).current_args_ = std::ptr::null_mut::<Runtime_Args>();
        (*this).current_test_ = std::ptr::null::<FuzzTest>();
        (*this).stats_ = std::ptr::null::<RuntimeStats>();
        (*this).clock_fn_ = None;
        (*this).watchdog_spinlock_ = Runtime_Spinlock::new();
        Time::ctor(&raw mut (*this).current_iteration_start_time_);
        (*this).test_iteration_started_ = false;
        (*this).watchdog_limit_exceeded_ = false;
        (*this).crash_metadata_listeners_ = vector_AnyInvocable_fn::new();
        (*this).crash_type_ = optional_string::__Cr_new_8fc27();
        FuzzTestSetSanitizerErrorSummaryCallback(Runtime_ctor_Lambda_236::to_fn(&Runtime_ctor_Lambda_236 {
            _empty: 0,
        }));
        let crash_metadata_path = getenv(c"FUZZTEST_CRASH_METADATA_PATH".as_ptr()) as *const i8;
        if !crash_metadata_path.is_null() {
            {
                let mut t_2 = rt::room!(Runtime_ctor_Lambda_244);
                rt::temp!(t_1, absl_AnyInvocable_fn_1c00c);
                absl_AnyInvocable_fn_1c00c::ctor_Lambda_void(t_1.p(), {
                    t_2 = Runtime_ctor_Lambda_244 { crash_metadata_path };
                    &raw mut t_2
                });
                Self::RegisterCrashMetadataListener(this, t_1.live());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_ctor_Lambda_236 {
    pub _empty: u8,
}

impl Runtime_ctor_Lambda_236 {
    #[inline]
    pub unsafe fn __invoke(crash_type_data: *const i8, crash_type_size: usize) {
        Self::call(std::ptr::null::<Self>(), crash_type_data, crash_type_size);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8, usize)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, crash_type_data: *const i8, crash_type_size: usize) {
        {
            rt::temp!(t_1, string);
            Runtime::SetCrashTypeIfUnset(Runtime::instance(), {
                string::ctor_i8_ptr(t_1.p(), crash_type_data, crash_type_size, rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_ctor_Lambda_244 {
    pub crash_metadata_path: *const i8,
}

impl Runtime_ctor_Lambda_244 {
    #[inline]
    pub unsafe fn call(this: *const Self, crash_type: string_view, p2: Span_const_string) {
        WriteFile(string_view::__Cr_new_i8_ptr_1bb49((*this).crash_metadata_path), crash_type);
    }
}

impl Runtime {
    // TODO(lszekeres): Return absl::StatusOr when WriteDataToDir returns StatusOr.
    pub unsafe fn DumpReproducer(ret: *mut string, this: *const Self) {
        let mut out_location = rt::room!(ReproducerOutputLocation);
        GetReproducerOutputLocation(&raw mut out_location);
        let _out_location = rt::guard(&raw mut out_location);
        if out_location.type_ == reproducer_output_location_type::kUnspecified {
            FPrintF(
                GetStderr(),
                &FormatSpecTemplate::new(
                    c"[.] No reproducer output location specified - not writing the reproducer file.\n".as_ptr(),
                ),
            );
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        if out_location.type_ == reproducer_output_location_type::kReportToController {
            FPrintF(
                GetStderr(),
                &FormatSpecTemplate::new(
                    c"[.] Reproducer will be reported to the FuzzTest controller - not writing the reproducer file.\n"
                        .as_ptr(),
                ),
            );
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            if string::empty(&raw const out_location.dir_path) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    267,
                    c"!out_location.dir_path.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_78(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Reproducer output directory must not be empty if not reporting to controller.".as_ptr()
                        as *const [i8; 78],
                ));
            }
        }
        let mut content = rt::room!(string);
        {
            rt::temp!(t_2, IRObject);
            UntypedDomain::SerializeCorpus(
                t_2.p(),
                (*(*this).current_args_).domain,
                (*(*this).current_args_).corpus_value,
            );
            SerializeIRObject(&raw mut content, t_2.live(), true);
        }
        let _content = rt::guard(&raw mut content);
        WriteDataToDir(
            ret,
            string::to_string_view(&raw const content),
            string::to_string_view(&raw const out_location.dir_path),
        );
        let _path = rt::guard(ret);
        if string::empty(ret) {
            FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Failed to write reproducer file!\n".as_ptr()));
        }
        _path.forget();
    }

    pub unsafe fn PrintFinalStats(this: *const Self, out: FormatRawSink) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s=== Fuzzing stats\n\n".as_ptr()), &GetSeparator());
        let fuzzing_time = op_sub(rt::known((*this).clock_fn_)(), (*(*this).stats_).start_time);
        {
            rt::temp!(t_1, string);
            Format_string(out, &FormatSpecTemplate_524292::new(c"Elapsed time: %s\n".as_ptr()), {
                FormatDuration(t_1.p(), fuzzing_time);
                t_1.live()
            })
        };
        Format_usize(
            out,
            &FormatSpecTemplate_655355::new(c"Total runs: %d\n".as_ptr()),
            &raw const (*(*this).stats_).runs,
        );
        Format_usize(
            out,
            &FormatSpecTemplate_655355::new(c"Edges covered: %d\n".as_ptr()),
            &raw const (*(*this).stats_).edges_covered,
        );
        Format_usize(
            out,
            &FormatSpecTemplate_655355::new(c"Total edges: %d\n".as_ptr()),
            &raw const (*(*this).stats_).total_edges,
        );
        Format_usize(
            out,
            &FormatSpecTemplate_655355::new(c"Corpus size: %d\n".as_ptr()),
            &raw const (*(*this).stats_).useful_inputs,
        );
        Format_usize(
            out,
            &FormatSpecTemplate_655355::new(c"Max stack used: %d\n".as_ptr()),
            &raw const (*(*this).stats_).max_stack_used,
        );
    }

    pub unsafe fn PrintReport(this: *const Self, out: FormatRawSink) {
        // We don't want to try and print a fuzz report when we are not running a fuzz
        // test, even if we got a crash.
        if !(*this).reporter_enabled_ {
            return;
        }
        let coverage = GetExecutionCoverage();
        if !coverage.is_null() {
            // Turn off tracing to avoid having the report trigger more problems during
            // tracing, potentially leading to stack overflow.
            ExecutionCoverage::SetIsTracing(coverage, false);
        }
        if (*crash_handler_hook.p()).is_some() {
            rt::known(*crash_handler_hook.p())();
        }
        let mut begin_1 = vector_AnyInvocable_fn::begin(&raw const (*this).crash_metadata_listeners_);
        let end_1 = vector_AnyInvocable_fn::end_const(&raw const (*this).crash_metadata_listeners_);
        while !op_eq___wrap_iter_const_AnyInvocable_fn_ptr_ref(begin_1, end_1) {
            {
                let listener = absl_FunctionRef_fn_726aa::new_AnyInvocable_fn_void(begin_1.op_deref());
                let mut final_crash_type = rt::room!(string);
                {
                    rt::temp!(t_1, string);
                    StrCat(
                        &raw mut final_crash_type,
                        &AlphaNum::new(if (*this).current_args_.is_null() {
                            c"SETUP FAILURE: ".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }),
                        &AlphaNum::new_allocator_i8({
                            optional_string::value_or_i8_array_ref(
                                t_1.p(),
                                &raw const (*this).crash_type_,
                                c"Generic crash".as_ptr() as *const [i8; 14],
                            );
                            t_1.live()
                        }),
                    );
                }
                let _final_crash_type = rt::guard(&raw mut final_crash_type);
                listener.base.call(string::to_string_view(&raw const final_crash_type), Span_const_string::new());
            }
            __wrap_iter_const_AnyInvocable_fn_ptr::op_inc(&raw mut begin_1);
        }
        if Self::run_mode(this) != run_mode::kUnitTest {
            Self::PrintFinalStats(this, out);
        }
        if !(*this).current_args_.is_null() {
            Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s=== BUG FOUND!\n\n".as_ptr()), &GetSeparator());
            Format_string_i32_string_string(
                out,
                &FormatSpecTemplate_524292_655355_524292_524292::new(
                    c"%s:%d: Counterexample found for %s.%s.\n".as_ptr(),
                ),
                FuzzTest::file((*this).current_test_),
                &FuzzTest::line((*this).current_test_),
                FuzzTest::suite_name((*this).current_test_),
                FuzzTest::test_name((*this).current_test_),
            );
            let printer = UntypedDomain::GetPrinter((*(*this).current_args_).domain);
            GenericPrinter::PrintFormattedAggregateValue(
                &raw const printer,
                (*(*this).current_args_).corpus_value,
                out,
                print_mode::kHumanReadable,
                string_view { __data_: c"The test fails with input:".as_ptr(), __size_: 26 },
                string_view { __data_: c"\n".as_ptr(), __size_: 1 },
                absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_1770d(
                    &mut Runtime_PrintReport_Lambda_327 { _empty: 0 },
                ),
            );
            // There doesn't seem to be a good way to generate a reproducer test when
            // the test uses a fixture (see b/241271658).
            if !FuzzTest::uses_fixture((*this).current_test_) {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"%s=== Regression test draft\n\n".as_ptr()),
                    &GetSeparator(),
                );
                Format_string_string(
                    out,
                    &FormatSpecTemplate_524292_524292::new(c"TEST(%1$s, %2$sRegression) {\n  %2$s(\n".as_ptr()),
                    FuzzTest::suite_name((*this).current_test_),
                    FuzzTest::test_name((*this).current_test_),
                );
                GenericPrinter::PrintFormattedAggregateValue(
                    &raw const printer,
                    (*(*this).current_args_).corpus_value,
                    out,
                    print_mode::kSourceCode,
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_ef834(
                        &mut Runtime_PrintReport_Lambda_345 { _empty: 0 },
                    ),
                );
                Format(out, &FormatSpecTemplate::new(c"\n  );\n".as_ptr()));
                Format(out, &FormatSpecTemplate::new(c"}\n".as_ptr()));
                Format(out, &FormatSpecTemplate::new(c"\nPlease note that the code generated above is best effort and is intended\nto be used as a draft regression test.\nFor reproducing findings please rely on file based reproduction.\n".as_ptr()));
            }
            let mut reproducer_path = rt::room!(string);
            Self::DumpReproducer(&raw mut reproducer_path, this);
            let _reproducer_path = rt::guard(&raw mut reproducer_path);
            {
                rt::temp!(t_2, string);
                PrintReproducerIfRequested(out, (*this).current_test_, (*this).current_configuration_, {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const reproducer_path);
                    t_2.live()
                });
            }
        } else {
            Format_string_view(
                out,
                &FormatSpecTemplate_524292::new(c"%s=== SETUP FAILURE!\n\n".as_ptr()),
                &GetSeparator(),
            );
            Format_string_i32_string_string(
                out,
                &FormatSpecTemplate_524292_655355_524292_524292::new(
                    c"%s:%d: There was a problem with %s.%s.".as_ptr(),
                ),
                FuzzTest::file((*this).current_test_),
                &FuzzTest::line((*this).current_test_),
                FuzzTest::suite_name((*this).current_test_),
                FuzzTest::test_name((*this).current_test_),
            );
            if !rt::load_volatile::<*const string>(test_abort_message.p()).is_null() {
                Format_string(
                    out,
                    &FormatSpecTemplate_524292::new(c"%s".as_ptr()),
                    rt::load_volatile::<*const string>(test_abort_message.p()),
                );
            }
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &GetSeparator());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_PrintReport_Lambda_327 {
    pub _empty: u8,
}

impl Runtime_PrintReport_Lambda_327 {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        let trim: bool = element.__Cr_size_const_ed89c() > kValueMaxPrintLength;
        Format_usize_string_view_string_view(
            out,
            &FormatSpecTemplate_655355_524292_524292::new(c"\nargument %d: %s%s".as_ptr()),
            &raw const idx,
            &if trim { element.__Cr_substr_usize_usize_const_620df(0, kValueMaxPrintLength) } else { element },
            &if trim { *kTrimIndicator.p() } else { string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 } },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_PrintReport_Lambda_345 {
    pub _empty: u8,
}

impl Runtime_PrintReport_Lambda_345 {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx != 0 {
            Format(out, &FormatSpecTemplate::new(c",\n".as_ptr()));
        }
        let trim: bool = element.__Cr_size_const_ed89c() > kValueMaxPrintLength;
        Format_string_view_string_view(
            out,
            &FormatSpecTemplate_524292_524292::new(c"    %s%s".as_ptr()),
            &if trim { element.__Cr_substr_usize_usize_const_620df(0, kValueMaxPrintLength) } else { element },
            &if trim { *kTrimIndicator.p() } else { string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 } },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_Watchdog {
    pub watchdog_thread_started_: atomic_bool,
    pub stop_requested_: atomic_bool,
    pub watchdog_thread_: thread,
    pub runtime_: *mut Runtime,
}

impl rt::Destroy for Runtime_Watchdog {
    #[inline(always)]
    unsafe fn destroy(this: *mut Runtime_Watchdog) { Runtime_Watchdog::dtor(this) }
}

impl Runtime_Watchdog {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, runtime: *mut Runtime) {
        (*this).watchdog_thread_started_ = atomic_bool::new_bool(false);
        (*this).stop_requested_ = atomic_bool::new_bool(false);
        (*this).watchdog_thread_ = thread::new();
        (*this).runtime_ = runtime;
        {
            let mut t_2 = rt::room!(rt::MemberFn);
            let mut t_3 = rt::room!(__bind_front_t_member_Watchdog_ptr);
            rt::temp!(t_1, thread);
            thread::ctor_aed3(t_1.p(), {
                t_2 = rt::MemberFn::new(Self::WatchdogLoop as unsafe fn(*mut Self));
                t_3 = bind_front_member_Watchdog_ptr(&raw mut t_2, this);
                &raw mut t_3
            });
            thread::op_assign(&raw mut (*this).watchdog_thread_, t_1.live())
        };
        while !__atomic_base_bool_0::to_bool(&raw const (*this).watchdog_thread_started_.base) {
            yield_();
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        atomic_bool::op_assign(&raw mut (*this).stop_requested_, true);
        join(&raw mut (*this).watchdog_thread_);
        __Cr_dtor_c8e9a(&raw mut (*this).watchdog_thread_);
    }

    #[inline]
    pub unsafe fn WatchdogLoop(this: *mut Self) {
        atomic_bool::op_assign(&raw mut (*this).watchdog_thread_started_, true);
        while !__atomic_base_bool_0::to_bool(&raw const (*this).stop_requested_.base) {
            Runtime::CheckWatchdogLimits((*this).runtime_);
            Runtime_Spinlock::Lock(&raw mut (*(*this).runtime_).watchdog_spinlock_);
            if (*(*this).runtime_).watchdog_limit_exceeded_ {
                Runtime_Spinlock::Unlock(&raw mut (*(*this).runtime_).watchdog_spinlock_);
                break;
            }
            Runtime_Spinlock::Unlock(&raw mut (*(*this).runtime_).watchdog_spinlock_);
            SleepFor(Seconds_i32_0(1));
        }
    }
}

impl Runtime {
    pub unsafe fn CreateWatchdog(ret: *mut Runtime_Watchdog, this: *mut Self) { Runtime_Watchdog::ctor(ret, this); }
}

impl Runtime_Spinlock {
    pub unsafe fn Lock(this: *mut Self) {
        while atomic_flag::test_and_set(&raw mut (*this).locked_, memory_order_acq_rel) {
            yield_();
        }
    }

    pub unsafe fn Unlock(this: *mut Self) { atomic_flag::clear(&raw mut (*this).locked_, memory_order_release); }
}

pub unsafe fn GetPeakRSSBytes() -> usize {
    let mut usage = rusage {
        ru_utime: timeval { tv_sec: 0, tv_usec: 0 },
        ru_stime: timeval { tv_sec: 0, tv_usec: 0 },
        ru_maxrss: 0,
        ru_ixrss: 0,
        ru_idrss: 0,
        ru_isrss: 0,
        ru_minflt: 0,
        ru_majflt: 0,
        ru_nswap: 0,
        ru_inblock: 0,
        ru_oublock: 0,
        ru_msgsnd: 0,
        ru_msgrcv: 0,
        ru_nsignals: 0,
        ru_nvcsw: 0,
        ru_nivcsw: 0,
    };
    if getrusage(RUSAGE_SELF, &raw mut usage) != 0 {
        return 0;
    }
    // On Linux, ru_maxrss is in KiB.
    usage.ru_maxrss.wrapping_mul(1024) as usize
}

impl Runtime {
    pub unsafe fn CheckWatchdogLimits(this: *mut Self) {
        Runtime_Spinlock::Lock(&raw mut (*this).watchdog_spinlock_);
        if (*this).current_configuration_.is_null()
            || !(*this).test_iteration_started_
            || (*this).watchdog_limit_exceeded_
        {
            Runtime_Spinlock::Unlock(&raw mut (*this).watchdog_spinlock_);
            return;
        }
        let run_duration = op_sub(rt::known((*this).clock_fn_)(), (*this).current_iteration_start_time_);
        if op_gt_Duration((*(*this).current_configuration_).time_limit_per_input, ZeroDuration())
            && op_gt_Duration(run_duration, (*(*this).current_configuration_).time_limit_per_input)
        {
            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                FPrintF_string_string(
                    GetStderr(),
                    &FormatSpecTemplate_524292_524292::new(
                        c"[!] Per-input timeout exceeded: %s > %s - aborting\n".as_ptr(),
                    ),
                    {
                        FormatDuration(t_1.p(), run_duration);
                        t_1.live()
                    },
                    {
                        FormatDuration(t_2.p(), (*(*this).current_configuration_).time_limit_per_input);
                        t_2.live()
                    },
                )
            };
            (*this).watchdog_limit_exceeded_ = true;
            Runtime_Spinlock::Unlock(&raw mut (*this).watchdog_spinlock_);
            abort();
        }
        let rss_usage = GetPeakRSSBytes();
        if (*(*this).current_configuration_).rss_limit > 0 && rss_usage > (*(*this).current_configuration_).rss_limit {
            FPrintF_usize_usize(
                GetStderr(),
                &FormatSpecTemplate_655355_655355::new(
                    c"[!] RSS limit exceeded: %zu > %zu (bytes) - aborting\n".as_ptr(),
                ),
                &raw const rss_usage,
                &raw const (*(*this).current_configuration_).rss_limit,
            );
            (*this).watchdog_limit_exceeded_ = true;
            Runtime_Spinlock::Unlock(&raw mut (*this).watchdog_spinlock_);
            abort();
        }
        Runtime_Spinlock::Unlock(&raw mut (*this).watchdog_spinlock_);
    }

    pub unsafe fn SetCurrentTest(this: *mut Self, test: *const FuzzTest, configuration: *const Configuration) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !test.is_null() != !configuration.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    487,
                    c"(test != nullptr) == (configuration != nullptr)".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*this).current_test_ = test;
        (*this).current_configuration_ = configuration;
        if configuration.is_null() {
            return;
        }
        let test_time_limit = Configuration::GetTimeLimitPerTest(configuration);
        if op_lt_Duration(test_time_limit, InfiniteDuration()) {
            let mut has_enough_time = rt::room!(Status);
            VerifyBazelHasEnoughTimeToRunTest(
                &raw mut has_enough_time,
                (*this).creation_time_,
                test_time_limit,
                (*this).test_counter_ as i32,
                vector_string::__Cr_size_const_b1cb9(&raw const (*configuration).fuzz_tests) as i32,
            );
            let _has_enough_time = rt::guard(&raw mut has_enough_time);
            {
                rt::temp!(t_2, LogMessageFatal);
                rt::temp!(t_3, string);
                if !Status::ok(&raw const has_enough_time) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        497,
                        c"has_enough_time.ok()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                        LogMessage::op_shl_3(
                            LogMessage::op_shl_Duration(
                                LogMessage::op_shl_6(
                                    op_shl(
                                        LogMessage::op_shl_43(
                                            LogMessage::op_shl_40(
                                                LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                                c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                            ),
                                            c"Not enough time for running the fuzz test ".as_ptr() as *const [i8; 43],
                                        ),
                                        {
                                            FuzzTest::full_name(t_3.p(), test);
                                            t_3.live()
                                        },
                                    ),
                                    c" for ".as_ptr() as *const [i8; 6],
                                ),
                                test_time_limit,
                            ),
                            c": ".as_ptr() as *const [i8; 3],
                        ),
                        &raw const has_enough_time,
                    ));
                }
            }
        }
        (*this).test_counter_ = (*this).test_counter_.wrapping_add(1);
    }

    pub unsafe fn OnTestIterationStart(this: *mut Self, start_time: *const Time) {
        Runtime_Spinlock::Lock(&raw mut (*this).watchdog_spinlock_);
        (*this).current_iteration_start_time_ = *start_time;
        (*this).test_iteration_started_ = true;
        Runtime_Spinlock::Unlock(&raw mut (*this).watchdog_spinlock_);
    }

    pub unsafe fn OnTestIterationEnd(this: *mut Self) {
        Self::CheckWatchdogLimits(this);
        Runtime_Spinlock::Lock(&raw mut (*this).watchdog_spinlock_);
        (*this).test_iteration_started_ = false;
        Runtime_Spinlock::Unlock(&raw mut (*this).watchdog_spinlock_);
    }
}

pub unsafe fn IsSignalHandlerDisabled(signame: string_view) -> bool {
    let disabled = getenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr()) as *const i8;
    if disabled.is_null() {
        return false;
    }
    let range_1 = StrSplit_i8(ConvertibleToStringView::new(disabled), b',' as i8);
    let mut begin_1 = Splitter_ByChar_AllowEmpty_string_view::begin(&raw const range_1);
    let end_1 = Splitter_ByChar_AllowEmpty_string_view::end(&raw const range_1);
    while op_ne(&raw const begin_1, &raw const end_1) {
        let name = *SplitIterator_77b5::op_deref(&raw const begin_1);
        if op_eq_i8_char_traits_i8_1(name, signame) {
            return true;
        }
        SplitIterator_77b5::op_inc(&raw mut begin_1);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldSignalHandler {
    pub signum: i32,
    pub signame: string_view,
    pub action: sigaction,
}

pub static signal_out: rt::Global<*mut _IO_FILE> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILESink {
    pub _empty: u8,
}

#[inline]
pub unsafe fn AbslFormatFlush(p1: *mut FILESink, v: string_view) {
    rt::fprintf(
        *signal_out.p(),
        c"%.*s".as_ptr(),
        rt::va!(v.__Cr_size_const_ed89c() as i32, v.__Cr_data_const_6cc5d()),
    );
    fflush(*signal_out.p());
}

pub static signal_out_sink: rt::Global<FILESink> = rt::Global::zeroed();

pub static crash_handlers: rt::Global<[OldSignalHandler; 6]> = rt::Global::new([
    OldSignalHandler {
        signum: 4,
        signame: string_view { __data_: c"SIGILL".as_ptr(), __size_: 6 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 8,
        signame: string_view { __data_: c"SIGFPE".as_ptr(), __size_: 6 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 11,
        signame: string_view { __data_: c"SIGSEGV".as_ptr(), __size_: 7 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 7,
        signame: string_view { __data_: c"SIGBUS".as_ptr(), __size_: 6 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 5,
        signame: string_view { __data_: c"SIGTRAP".as_ptr(), __size_: 7 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 6,
        signame: string_view { __data_: c"SIGABRT".as_ptr(), __size_: 7 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
]);

pub static termination_handlers: rt::Global<[OldSignalHandler; 3]> = rt::Global::new([
    OldSignalHandler {
        signum: 1,
        signame: string_view { __data_: c"SIGHUP".as_ptr(), __size_: 6 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 2,
        signame: string_view { __data_: c"SIGINT".as_ptr(), __size_: 6 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 15,
        signame: string_view { __data_: c"SIGTERM".as_ptr(), __size_: 7 },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
]);

pub unsafe fn HasCustomHandler(sigaction: *const sigaction) -> bool {
    if ((*sigaction).sa_flags & 4) != 0 {
        !(*(*sigaction).__sigaction_handler.sa_sigaction()).is_none()
    } else {
        !(*sigaction).__sigaction_handler.sa_handler.is_none()
            && !(*sigaction).__sigaction_handler.sa_handler.is_none()
            && rt::fn_address(rt::plain_callback::<_, Option<unsafe fn(i32)>>(
                (*sigaction).__sigaction_handler.sa_handler,
            )) != 1
    }
}

pub unsafe fn HandleCrash(signum: i32, info: *mut siginfo_t, ucontext: *mut rt::c_void) {
    // Find the old signal handler.
    let it = find_if_OldSignalHandler_ptr_Lambda(
        begin_OldSignalHandler_6(crash_handlers.p()),
        end_OldSignalHandler_6(crash_handlers.p()),
        HandleCrash_Lambda { signum },
    );
    if it == end_OldSignalHandler_6(crash_handlers.p()) {
        // signum should never be SIGABRT at this point, but branching on it for
        // sanity.
        Format_i32_const_i8_ptr(
            FormatRawSink::new_FILESink_void(signal_out_sink.p()),
            &FormatSpecTemplate_655355_262148::new(
                c"[!] HandleCrash called for non-crashing signal %d. This indicates an internal bug! %s".as_ptr(),
            ),
            &raw const signum,
            if signum == 6 { c"Exiting".as_ptr() } else { c"Aborting".as_ptr() },
        );
        if signum == 6 {
            _Exit(1);
        } else {
            abort();
        }
    }
    let runtime: *mut Runtime = Runtime::instance();
    {
        rt::temp!(t_1, string);
        string::ctor_string_view_0(t_1.p(), (*it).signame, rt::zeroed!(allocator_i8));
        Runtime::SetCrashTypeIfUnset(runtime, t_1.live());
    }
    let has_old_handler = HasCustomHandler(&raw const (*it).action);
    // SIGTRAP generated by perf_event_open(sigtrap=1) may be used by
    // debugging/analysis tools, so don't consider these as a crash.
    if !has_old_handler || signum != 5 || ((*info).si_code != TRAP_PERF && (*info).si_code != SI_TIMER) {
        // Dump our info first.
        Runtime::PrintReport(runtime, FormatRawSink::new_FILESink_void(signal_out_sink.p()));
        // The old signal handler might print important messages (e.g., strack
        // trace) to the original file descriptors, therefore we restore them before
        // calling them.
        if IsSilenceTargetEnabled() {
            RestoreTargetStdoutAndStderr();
        }
    }
    if !has_old_handler {
        // Unblock the signal and invoke the default action if there is no old
        // handler.
        //
        // Note that we treat SIG_IGN as same as SIG_DFL at this point since we
        // already reported the crash - if we wanted to ignore the signal we should
        // return without reporting.
        rt::large!(set, __sigset_t);
        sigemptyset(set);
        sigaddset(set, signum);
        rt::signal(signum, None);
        pthread_sigmask(1, set, std::ptr::null_mut::<__sigset_t>());
        raise(signum);
        Format_i32(
            FormatRawSink::new_FILESink_void(signal_out_sink.p()),
            &FormatSpecTemplate_655355::new(
                c"[!] The default action of crashing signal %d did not crash - aborting".as_ptr(),
            ),
            &raw const signum,
        );
        // At this point abort should be fine even if signum == SIGABRT.
        abort();
    }
    if ((*it).action.sa_flags & 4) != 0 {
        rt::known(*(*it).action.__sigaction_handler.sa_sigaction())(signum, info, ucontext);
        return;
    }
    rt::known((*it).action.__sigaction_handler.sa_handler)(signum);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleCrash_Lambda {
    pub signum: i32,
}

impl HandleCrash_Lambda {
    #[inline]
    pub unsafe fn call_OldSignalHandler(this: *const Self, h: *const OldSignalHandler) -> bool {
        (*h).signum == (*this).signum
    }
}

pub unsafe fn HandleTermination(p1: i32, p2: *mut siginfo_t, p3: *mut rt::c_void) {
    Runtime::SetTerminationRequested(Runtime::instance());
}

pub unsafe fn SetNewSigAction(
    signum: i32,
    handler: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
    old_sigact: *mut sigaction,
) {
    let mut new_sigact = sigaction {
        __sigaction_handler: sigaction_Union { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    sigemptyset(&raw mut new_sigact.sa_mask);
    *new_sigact.__sigaction_handler.sa_sigaction() = rt::c_callback(handler);
    // We make use of the SA_ONSTACK flag so that signal handlers are executed on
    // a separate stack. This is needed to properly handle cases where stack space
    // is limited and the delivery of a signal needs to be properly handled.
    new_sigact.sa_flags = 4 | 0x08000000;
    if rt::sigaction(signum, &raw const new_sigact as *const rt::c_void, old_sigact as *mut rt::c_void) == -1 {
        rt::fprintf(
            GetStderr(),
            c"Error installing signal handler: %s\n".as_ptr(),
            rt::va!(strerror(*__errno_location())),
        );
        exit(1);
    }
}

pub unsafe fn InstallSignalHandlers(out: *mut _IO_FILE) {
    if !(*signal_out.p()).is_null() {
        // Already installed. Noop.
        return;
    }
    *signal_out.p() = out;
    let disabled = getenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr()) as *const i8;
    if !disabled.is_null() {
        FPrintF_const_i8_ptr(
            GetStderr(),
            &FormatSpecTemplate_262148::new(c"[*] FUZZTEST_DISABLE_SIGNAL_HANDLERS=%s\n".as_ptr()),
            disabled,
        );
    }
    for h in rt::each_in(crash_handlers.p()) {
        if IsSignalHandlerDisabled((*h).signame) {
            FPrintF_string_view(
                GetStderr(),
                &FormatSpecTemplate_524292::new(c"[*] Not installing handlers for: %s\n".as_ptr()),
                &raw const (*h).signame,
            );
            continue;
        }
        SetNewSigAction((*h).signum, Some(HandleCrash), &raw mut (*h).action);
    }
    for h in rt::each_in(termination_handlers.p()) {
        if IsSignalHandlerDisabled((*h).signame) {
            FPrintF_string_view(
                GetStderr(),
                &FormatSpecTemplate_524292::new(c"[*] Not installing handlers for: %s\n".as_ptr()),
                &raw const (*h).signame,
            );
            continue;
        }
        SetNewSigAction((*h).signum, Some(HandleTermination), std::ptr::null_mut::<sigaction>());
    }
}

impl Runtime {
    pub unsafe fn PrintFinalStatsOnDefaultSink(this: *const Self) {
        Self::PrintFinalStats(this, FormatRawSink::new_FILESink_void(signal_out_sink.p()));
    }

    pub unsafe fn PrintReportOnDefaultSink(this: *const Self) {
        Self::PrintReport(this, FormatRawSink::new_FILESink_void(signal_out_sink.p()));
    }
}

pub unsafe fn InstallUnexpectedExitHandler() {
    // In compatibility mode we don't install the handler because libFuzzer
    // always explicitly exits, so every run would finish with an unexpected
    // exit.
    // https://github.com/llvm/llvm-project/blob/fa511cde48ea218dadfa8b35658ac06368f34607/compiler-rt/lib/fuzzer/FuzzerDriver.cpp#L930
    let installed = InstallUnexpectedExitHandler_Lambda::call(&InstallUnexpectedExitHandler_Lambda { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallUnexpectedExitHandler_Lambda {
    pub _empty: u8,
}

impl InstallUnexpectedExitHandler_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        atexit(rt::c_callback(InstallUnexpectedExitHandler_Lambda_call_Lambda::to_fn(
            &InstallUnexpectedExitHandler_Lambda_call_Lambda { _empty: 0 },
        )));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallUnexpectedExitHandler_Lambda_call_Lambda {
    pub _empty: u8,
}

impl InstallUnexpectedExitHandler_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) { Runtime::HandleUnexpectedExit(Runtime::instance()); }
}

impl Runtime {
    pub unsafe fn HandleUnexpectedExit(this: *mut Self) {
        if !(*this).reporter_enabled_ {
            return;
        }
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"unexpected-exit".as_ptr(), rt::zeroed!(allocator_i8));
            Self::SetCrashTypeIfUnset(this, t_1.live());
        }
        abort()
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn ctor(this: *mut Self, test: *const FuzzTest, mut fixture_driver: unique_ptr_UntypedFixtureDriver) {
        let _fixture_driver = rt::guard(&raw mut fixture_driver);
        *(this as *mut FuzzTestFuzzer) = FuzzTestFuzzer::new();
        (*this).base.vptr = &raw const FuzzTestFuzzerImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
        (*this).fixture_driver_ = unique_ptr_UntypedFixtureDriver::new(&raw mut fixture_driver);
        let this_1 = (*this).fixture_driver_.op_arrow() as *const UntypedFixtureDriver;
        ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).GetDomains)(&raw mut (*this).params_domain_, this_1);
        GetFromEnvOrMakeSeedSeq(
            &raw mut (*this).seed_sequence_,
            cerr.p(),
            string_view { __data_: c"FUZZTEST_PRNG_SEED".as_ptr(), __size_: 18 },
        );
        (*this).execution_coverage_ = GetExecutionCoverage();
        CorpusCoverage::ctor(
            &raw mut (*this).corpus_coverage_,
            if !(*this).execution_coverage_.is_null() {
                ExecutionCoverage::GetCounterMap((*this).execution_coverage_).size()
            } else {
                0
            },
        );
        (*this).corpus_ = deque_Input::new();
        discrete_distribution::ctor(&raw mut (*this).corpus_distribution_);
        (*this).corpus_out_dir_ = string_view::__Cr_new_41bb1();
        Time::ctor(&raw mut (*this).stats_.start_time);
        (*this).stats_.runs = 0;
        (*this).stats_.edges_covered = 0;
        (*this).stats_.total_edges = 0;
        (*this).stats_.useful_inputs = 0;
        (*this).stats_.max_stack_used = 0;
        (*this).runs_limit_ = optional_usize::new();
        (*this).time_limit_ = InfiniteFuture();
        (*this).minimal_non_fatal_counterexample_ = optional_Input::new();
        (*this).runtime_ = Runtime::instance();
        {
            rt::temp!(t_2, LogMessageFatal);
            if op_eq_d3b3((*this).fixture_driver_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    730,
                    c"fixture_driver_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_24(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Invalid fixture driver!".as_ptr() as *const [i8; 24],
                ));
            }
        }
        (*this).stats_.start_time = Now();
        let corpus_out_dir_chars = getenv(c"FUZZTEST_TESTSUITE_OUT_DIR".as_ptr()) as *const i8;
        if !corpus_out_dir_chars.is_null() {
            (*this).corpus_out_dir_ = string_view::__Cr_new_i8_ptr_1bb49(corpus_out_dir_chars);
        }
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor_initializer_list_f64(
            &raw mut weights,
            initializer_list_f64 { __begin_: &[100.0f64] as *const [f64; 1] as *const f64, __size_: 1 },
        );
        let _weights = rt::guard(&raw mut weights);
        {
            rt::temp!(t_3, discrete_distribution);
            discrete_distribution::ctor___wrap_iter_f64_ptr(
                t_3.p(),
                vector_f64::begin(&raw mut weights),
                vector_f64::end(&raw mut weights),
            );
            discrete_distribution::op_assign(&raw mut (*this).corpus_distribution_, t_3.live())
        };
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FuzzTestFuzzerImpl_VTABLE.0.0.slots as *const rt::Table;
        Runtime::DisableReporter(Runtime::instance());
        optional_Input::dtor(&raw mut (*this).minimal_non_fatal_counterexample_);
        discrete_distribution::dtor(&raw mut (*this).corpus_distribution_);
        deque_Input::dtor(&raw mut (*this).corpus_);
        CorpusCoverage::dtor(&raw mut (*this).corpus_coverage_);
        seed_seq::dtor(&raw mut (*this).seed_sequence_);
        UntypedDomain::dtor(&raw mut (*this).params_domain_);
        unique_ptr_UntypedFixtureDriver::dtor(&raw mut (*this).fixture_driver_);
        FuzzTestFuzzer::dtor(this as *mut FuzzTestFuzzer);
    }

    pub unsafe fn TryParse(ret: *mut StatusOr_CopyableAny, this: *mut Self, data: string_view) {
        let mut ir_value = rt::room!(optional_IRObject);
        ParseIRObject(&raw mut ir_value, data);
        let _ir_value = rt::guard(&raw mut ir_value);
        if !optional_IRObject::to_bool(&raw const ir_value) {
            {
                rt::temp!(t_1, Status);
                InvalidArgumentError(
                    t_1.p(),
                    string_view { __data_: c"Unexpected file format".as_ptr(), __size_: 22 },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        749,
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    ),
                );
                StatusOr_CopyableAny::ctor_Status_0(ret, t_1.live());
            }
            return;
        }
        let mut corpus_value = rt::room!(optional_CopyableAny);
        UntypedDomain::ParseCorpus(
            &raw mut corpus_value,
            &raw const (*this).params_domain_,
            optional_IRObject::op_deref(&raw mut ir_value),
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !optional_CopyableAny::to_bool(&raw const corpus_value) {
            {
                rt::temp!(t_2, Status);
                InvalidArgumentError(
                    t_2.p(),
                    string_view { __data_: c"Unexpected intermediate representation".as_ptr(), __size_: 38 },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        753,
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    ),
                );
                StatusOr_CopyableAny::ctor_Status_0(ret, t_2.live());
            }
            return;
        }
        let mut is_valid = rt::room!(Status);
        UntypedDomain::ValidateCorpusValue(
            &raw mut is_valid,
            &raw const (*this).params_domain_,
            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
        );
        let _is_valid = rt::guard(&raw mut is_valid);
        if !Status::ok(&raw const is_valid) {
            {
                rt::temp!(t_3, Status);
                Prefix(
                    t_3.p(),
                    &raw const is_valid,
                    string_view { __data_: c"Invalid corpus value".as_ptr(), __size_: 20 },
                );
                StatusOr_CopyableAny::ctor_Status_0(ret, t_3.live());
            }
            return;
        }
        StatusOr_CopyableAny::ctor_CopyableAny_ref_0(
            ret,
            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
        );
    }

    pub unsafe fn ReplayInput(
        this: *mut Self,
        file_path: string_view,
        mut blob_idx: optional_i32,
        input: *const FuzzTestFuzzerImpl_Input,
    ) {
        if blob_idx.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            FPrintF_i32_string_view(
                GetStderr(),
                &FormatSpecTemplate_655355_524292::new(c"[.] Replaying input at index %d in %s\n".as_ptr()),
                optional_i32::__Cr_op_deref_ddeea(&raw mut blob_idx),
                &raw const file_path,
            );
        } else {
            FPrintF_string_view(
                GetStderr(),
                &FormatSpecTemplate_524292::new(c"[.] Replaying %s\n".as_ptr()),
                &raw const file_path,
            );
        }
        Self::RunOneInput(this, input);
    }

    pub unsafe fn ReplayInputsIfAvailable(this: *mut Self, configuration: *const Configuration) -> bool {
        // Crashing inputs are discovered in fuzzing mode. To increase the chance of
        // reproducing the crash, fuzzing mode should be used.
        Runtime::SetRunMode((*this).runtime_, run_mode::kFuzz);
        let mut replay_input = bind_front_member_FuzzTestFuzzerImpl_ptr(
            &mut rt::MemberFn::new(
                Self::ReplayInput_plain as unsafe fn(*mut Self, string_view, usize, *const FuzzTestFuzzerImpl_Input),
            ),
            this,
        );
        {
            let mut file_paths = rt::room!(optional_vector_string);
            Self::GetFilesToReplay(&raw mut file_paths, this);
            let _file_paths = rt::guard(&raw mut file_paths);
            if optional_vector_string::to_bool(&raw const file_paths) {
                Self::ForEachInput(
                    this,
                    Span_const_string::new_vector_string_3063(optional_vector_string::op_deref(&raw const file_paths)),
                    absl_FunctionRef_fn_1218e::new_50a3(&raw mut replay_input),
                    InfiniteDuration(),
                );
                return true;
            }
        }
        if __optional_storage_base_string::__Cr_has_value_const_df46b(
            &raw const (*configuration).crashing_input_to_reproduce.base.base.base.base.base,
        ) {
            __Cr_function_fn_d0930::call(&raw const (*configuration).preprocess_crash_reproducing);
            {
                rt::temp!(t_1, [string; 1]);
                let a_2 = t_1.p() as *mut string;
                string::__Cr_ctor_string_ref_366d5(
                    a_2,
                    optional_string::__Cr_op_deref_const_87e88(&raw const (*configuration).crashing_input_to_reproduce),
                );
                Self::ForEachInput(
                    this,
                    Span_const_string::new_const_string_const_string(initializer_list_string {
                        __begin_: t_1.live() as *const string,
                        __size_: 1,
                    }),
                    absl_FunctionRef_fn_1218e::new_50a3(&raw mut replay_input),
                    InfiniteDuration(),
                );
            }
            return true;
        }
        {
            let mut to_minimize = rt::room!(optional_CopyableAny);
            Self::ReadReproducerToMinimize(&raw mut to_minimize, this);
            let _to_minimize = rt::guard(&raw mut to_minimize);
            if optional_CopyableAny::to_bool(&raw const to_minimize) {
                FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Looking for smaller mutations indefinitely: please terminate the process manually (Ctrl-C) after some time.\n".as_ptr()));
                rt::large!(prng, mt19937);
                mt19937::ctor_seed_seq_0(prng, &raw mut (*this).seed_sequence_);
                let mut original_serialized = rt::room!(string);
                {
                    rt::temp!(t_3, IRObject);
                    UntypedDomain::SerializeCorpus(
                        t_3.p(),
                        &raw const (*this).params_domain_,
                        optional_CopyableAny::op_deref_const(&raw const to_minimize),
                    );
                    SerializeIRObject(&raw mut original_serialized, t_3.live(), true);
                }
                let _original_serialized = rt::guard(&raw mut original_serialized);
                // In minimize mode we keep mutating the given reproducer value with
                // `only_shrink=true` until we crash. We drop mutations that don't
                // actually change the value.
                // That way any crash is a smaller reproduction case.
                // We start with a lot of mutations which can speed up minimization.
                // We reduce the number of mutations if we can't find a crash, similar to
                // simulated annealing.
                let mut num_mutations: i32 = 20;
                let mut counter: i32 = 0;
                while !Self::ShouldStop(this) {
                    let mut copy = CopyableAny::internal_new_CopyableAny_ref_11b81(
                        optional_CopyableAny::op_deref_const(&raw const to_minimize),
                    );
                    let _copy = rt::guard(&raw mut copy);
                    for _ in 0..num_mutations {
                        UntypedDomain::Mutate(
                            &raw mut (*this).params_domain_,
                            &raw mut copy,
                            BitGenRef::new_mt19937_ref_mt19937(prng),
                            &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                            true,
                        );
                    }
                    num_mutations = num_mutations.wrapping_sub(1).max(1);
                    // We compare the serialized version. Not very efficient but works for
                    // now.
                    if {
                        rt::temp!(t_5, IRObject);
                        rt::temp!(t_4, string);
                        SerializeIRObject(
                            t_4.p(),
                            {
                                UntypedDomain::SerializeCorpus(
                                    t_5.p(),
                                    &raw const (*this).params_domain_,
                                    &raw const copy,
                                );
                                t_5.live()
                            },
                            true,
                        );
                        op_eq_i8_char_traits_i8_allocator_i8_string_ref(t_4.live(), &raw const original_serialized)
                    } {
                        continue;
                    }
                    Self::RunOneInput(
                        this,
                        &rt::scoped(FuzzTestFuzzerImpl_Input {
                            args: CopyableAny::internal_new_CopyableAny_ref_1c830(&raw mut copy),
                            depth: 0,
                            run_time: ZeroDuration(),
                        })
                        .0,
                    );
                    counter = counter.wrapping_add(1);
                    if counter == 100000 {
                        FPrintF(GetStderr(), &FormatSpecTemplate::new(c".".as_ptr()));
                        counter = 0;
                    }
                }
                Runtime::DisableReporter((*this).runtime_);
                exit(130);
            }
        }
        false
    }

    pub unsafe fn GetFilesToReplay(ret: *mut optional_vector_string, this: *mut Self) {
        let file_or_dir = NullSafeStringView(getenv(c"FUZZTEST_REPLAY".as_ptr()));
        if file_or_dir.__Cr_empty_const_13357() {
            *ret = optional_vector_string::new(nullopt);
            return;
        }
        // Try as a directory path first.
        let mut files = rt::room!(vector_string);
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), file_or_dir, rt::zeroed!(allocator_i8));
            ListDirectory(&raw mut files, string::to_string_view(t_1.live()));
        }
        let _files = rt::guard(&raw mut files);
        // If not, consider it a file path.
        if vector_string::__Cr_empty_const_18faa(&raw const files) {
            {
                rt::temp!(t_2, string);
                string::ctor_string_view_0(t_2.p(), file_or_dir, rt::zeroed!(allocator_i8));
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut files, t_2.live());
            }
        }
        sort___wrap_iter_string_ptr(
            vector_string::__Cr_begin_03773(&raw mut files),
            vector_string::__Cr_end_a9b74(&raw mut files),
        );
        *ret = optional_vector_string::new_vector_string_0(&raw mut files);
    }

    pub unsafe fn ReadReproducerToMinimize(ret: *mut optional_CopyableAny, this: *mut Self) {
        let mut file = NullSafeStringView(getenv(c"FUZZTEST_MINIMIZE_REPRODUCER".as_ptr()));
        if file.__Cr_empty_const_13357() {
            *ret = optional_CopyableAny::new_nullopt_t(nullopt);
            return;
        }
        FPrintF_string_view(
            GetStderr(),
            &FormatSpecTemplate_524292::new(c"[*] Minimizing reproducer: %s\n".as_ptr()),
            &raw const file,
        );
        let mut reproducer = optional_CopyableAny::new();
        let _reproducer = rt::guard(&raw mut reproducer);
        {
            rt::temp!(t_1, [string; 1]);
            let a_2 = t_1.p() as *mut string;
            string::ctor_string_view_0(a_2, file, rt::zeroed!(allocator_i8));
            Self::ForEachInput(
                this,
                Span_const_string::new_const_string_const_string(initializer_list_string {
                    __begin_: t_1.live() as *const string,
                    __size_: 1,
                }),
                absl_FunctionRef_fn_1218e::absl_new_Lambda_void_Lambda_ref_111_fc783(
                    &mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda {
                        reproducer: &raw mut reproducer,
                        file: &raw mut file,
                    },
                ),
                InfiniteDuration(),
            );
        }
        {
            rt::temp!(t_3, LogMessageFatal);
            if !__optional_storage_base_CopyableAny::has_value(&raw const reproducer.base.base.base.base.base) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_3.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    864,
                    c"reproducer.has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_31(
                    LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                    c"Failed to read minimizer file!".as_ptr() as *const [i8; 31],
                ));
            }
        }
        *ret =
            optional_CopyableAny::new_CopyableAny_ref_0(optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut reproducer));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda {
    pub reproducer: *mut optional_CopyableAny,
    pub file: *mut string_view,
}

impl FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: string_view, p2: optional_i32, input: *mut FuzzTestFuzzerImpl_Input) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if __optional_storage_base_CopyableAny::has_value(&raw const (*(*this).reproducer).base.base.base.base.base)
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    860,
                    c"!reproducer.has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                    LogMessage::op_shl_26(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Multiple inputs found in ".as_ptr() as *const [i8; 26],
                    ),
                    *(*this).file,
                ));
            }
        }
        optional_CopyableAny::op_assign_CopyableAny_0((*this).reproducer, &raw mut (*input).args);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn MutateValue(
        this: *mut Self,
        input: *mut FuzzTestFuzzerImpl_Input,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
    ) {
        // Do a random number of mutations on the value at once, skewed
        // towards 1 and decreasing probability as we go up.
        // Doing multiple smaller mutations at once allows reaching states that
        // require larger mutations.
        // The current implementation with a Poisson distribution has
        // probabilities:
        // - 1 mutation:  0.368
        // - 2 mutations: 0.368
        // - 3 mutations: 0.184
        // - 4 mutations: 0.061
        // - 5 mutations: 0.015
        // - 6 mutations: 0.003
        // ...
        // The distribution and parameters have not been benchmarked or
        // optimized in any significant way.
        let mut mutations_at_once: i32 = Poisson_i32_BitGenRef_ref(&raw mut prng, 1.0).wrapping_add(1);
        while mutations_at_once > 0 {
            UntypedDomain::Mutate(&raw mut (*this).params_domain_, &raw mut (*input).args, prng, metadata, false);
            mutations_at_once = mutations_at_once.wrapping_sub(1);
        }
    }

    pub unsafe fn UpdateCorpusDistribution(this: *mut Self) {
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor(&raw mut weights, deque_Input::size(&raw const (*this).corpus_));
        let _weights = rt::guard(&raw mut weights);
        let mut average_time = ZeroDuration();
        let mut begin_1 = deque_Input::begin(&raw mut (*this).corpus_);
        let end_1 = deque_Input::end(&raw mut (*this).corpus_);
        while !op_eq___deque_iterator_Input_Input_ptr_e4fd_ref(begin_1, end_1) {
            let mut i: *const FuzzTestFuzzerImpl_Input = begin_1.op_deref();
            op_add_assign(&raw mut average_time, (*i).run_time);
            __deque_iterator_Input_Input_ptr_e4fd::op_inc(&raw mut begin_1);
        }
        Duration::op_div_assign_usize_0(&raw mut average_time, deque_Input::size(&raw const (*this).corpus_));
        // Prefer faster inputs than slower inputs, the maximum bias
        // is 30x. These weights are dynamic and won't make slow-but-interesting
        // inputs neglected: As more and more "slow but touched new coverage"
        // inputs come in, the average execution time will be larger and slow input
        // will get higher weights.
        let mut i: usize = 0;
        while i < deque_Input::size(&raw const (*this).corpus_) {
            *vector_f64::op_index(&raw mut weights, i) = 1e02;
            if op_gt_Duration(
                (*deque_Input::op_index(&raw mut (*this).corpus_, i)).run_time,
                op_mul_i32(average_time, 10),
            ) {
                *vector_f64::op_index(&raw mut weights, i) = 1e01;
            } else if op_gt_Duration(
                (*deque_Input::op_index(&raw mut (*this).corpus_, i)).run_time,
                op_mul_i32(average_time, 4),
            ) {
                *vector_f64::op_index(&raw mut weights, i) = 25.0;
            } else if op_gt_Duration(
                (*deque_Input::op_index(&raw mut (*this).corpus_, i)).run_time,
                op_mul_i32(average_time, 2),
            ) {
                *vector_f64::op_index(&raw mut weights, i) = 5e01;
            } else if op_gt_Duration(
                op_mul_i32((*deque_Input::op_index(&raw mut (*this).corpus_, i)).run_time, 3),
                op_mul_i32(average_time, 4),
            ) {
                *vector_f64::op_index(&raw mut weights, i) = 75.0;
            } else if op_lt_Duration(
                op_mul_i32((*deque_Input::op_index(&raw mut (*this).corpus_, i)).run_time, 4),
                average_time,
            ) {
                *vector_f64::op_index(&raw mut weights, i) = 3e02;
            } else if op_lt_Duration(
                op_mul_i32((*deque_Input::op_index(&raw mut (*this).corpus_, i)).run_time, 3),
                average_time,
            ) {
                *vector_f64::op_index(&raw mut weights, i) = 2e02;
            } else if op_lt_Duration(
                op_mul_i32((*deque_Input::op_index(&raw mut (*this).corpus_, i)).run_time, 2),
                average_time,
            ) {
                *vector_f64::op_index(&raw mut weights, i) = 1.5e02;
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_1, discrete_distribution);
            discrete_distribution::ctor___wrap_iter_f64_ptr(
                t_1.p(),
                vector_f64::begin(&raw mut weights),
                vector_f64::end(&raw mut weights),
            );
            discrete_distribution::op_assign(&raw mut (*this).corpus_distribution_, t_1.live())
        };
    }

    pub unsafe fn TrySample(
        this: *mut Self,
        sample: *const FuzzTestFuzzerImpl_Input,
        write_to_file: bool,
    ) -> FuzzTestFuzzerImpl_RunResult {
        let run_result = Self::RunOneInput(this, sample);
        if Runtime::external_failure_detected((*this).runtime_) {
            // We detected a non fatal failure. Record it separately to minimize it
            // locally.
            optional_Input::op_assign_Input_ref_0(&raw mut (*this).minimal_non_fatal_counterexample_, sample);
        }
        if !run_result.new_coverage {
            return run_result;
        }
        if write_to_file {
            Self::TryWriteCorpusFile(this, sample);
        }
        (*this).stats_.useful_inputs = (*this).stats_.useful_inputs.wrapping_add(1);
        (*this).stats_.edges_covered = CorpusCoverage::GetNumberOfCoveredEdges(&raw const (*this).corpus_coverage_);
        let fuzzing_time = op_sub(Now(), (*this).stats_.start_time);
        let runs_per_sec: i32 = rt::f64_to_i32((*this).stats_.runs as f64 / ToDoubleSeconds(fuzzing_time));
        {
            rt::temp!(t_1, string);
            FPrintF_usize_usize_3eb7(GetStderr(), &FormatSpecTemplate_655355_655355_7cc7::new(c"[*] Corpus size: %5d | Edges covered: %6d | Fuzzing time: %16s | Total runs:  %1.2e | Runs/secs: %5d | Max stack usage: %8d\n".as_ptr()), &raw const (*this).stats_.useful_inputs, &raw const (*this).stats_.edges_covered, {
                FormatDuration(t_1.p(), fuzzing_time);
                t_1.live()
            }, &raw const (*this).stats_.runs, &raw const runs_per_sec, &raw const (*this).stats_.max_stack_used)
        };
        run_result
    }

    pub unsafe fn TrySampleAndUpdateInMemoryCorpus(
        this: *mut Self,
        sample: *mut FuzzTestFuzzerImpl_Input,
        write_to_file: bool,
    ) {
        let parts = Self::TrySample(this, sample, write_to_file);
        if !(*this).execution_coverage_.is_null() && ((*this).stats_.runs % 4096 == 0 || parts.new_coverage) {
            let coverage = GetExecutionCoverage();
            UntypedDomain::UpdateMemoryDictionary(
                &raw mut (*this).params_domain_,
                &raw const (*sample).args,
                if coverage.is_null() {
                    std::ptr::null_mut::<TablesOfRecentCompares>()
                } else {
                    ExecutionCoverage::GetTablesOfRecentCompares(coverage)
                },
            );
        }
        if !parts.new_coverage {
            return;
        }
        // New coverage, update corpus and weights.
        (*sample).run_time = parts.run_time;
        deque_Input::push_back(&raw mut (*this).corpus_, sample);
        Self::UpdateCorpusDistribution(this);
    }

    pub unsafe fn ForEachInput(
        this: *mut Self,
        files: Span_const_string,
        consume: absl_FunctionRef_fn_1218e,
        timeout: Duration,
    ) {
        ForEachSerializedInput(
            files,
            absl_FunctionRef_fn_e1379::new_Lambda_void(&mut FuzzTestFuzzerImpl_ForEachInput_Lambda {
                this_: this,
                consume,
            }),
            timeout,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_ForEachInput_Lambda {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub consume: absl_FunctionRef_fn_1218e,
}

impl FuzzTestFuzzerImpl_ForEachInput_Lambda {
    #[inline]
    pub unsafe fn call(
        ret: *mut Status,
        this: *const Self,
        file_path: string_view,
        blob_idx: optional_i32,
        data: *mut string,
    ) {
        let mut corpus_value = rt::room!(StatusOr_CopyableAny);
        FuzzTestFuzzerImpl::TryParse(&raw mut corpus_value, (*this).this_, string::to_string_view(data));
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !StatusOr_CopyableAny::ok(&raw const corpus_value) {
            *ret = Status::absl_new_Status_ref_6cf16(StatusOr_CopyableAny::status_const(&raw const corpus_value));
            return;
        }
        {
            rt::temp!(t_4, FuzzTestFuzzerImpl_Input);
            *t_4.p() = FuzzTestFuzzerImpl_Input {
                args: CopyableAny::internal_new_CopyableAny_ref_1c830(OperatorBase_CopyableAny::op_deref(
                    &raw mut corpus_value as *mut OperatorBase_CopyableAny,
                )),
                depth: 0,
                run_time: ZeroDuration(),
            };
            let a_3 = t_4.live();
            (*this).consume.call(file_path, blob_idx, a_3);
        }
        OkStatus(ret);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn MinimizeCorpusIfInMinimizationMode(this: *mut Self, mut prng: BitGenRef) -> bool {
        let inputdir = NullSafeStringView(getenv(c"FUZZTEST_MINIMIZE_TESTSUITE_DIR".as_ptr()));
        if inputdir.__Cr_empty_const_13357() {
            return false;
        }
        let mut files = rt::room!(vector_string);
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), inputdir, rt::zeroed!(allocator_i8));
            ListDirectory(&raw mut files, string::to_string_view(t_1.live()));
        }
        let _files = rt::guard(&raw mut files);
        // Shuffle to potentially improve previously minimized corpus.
        shuffle_105e(
            vector_string::__Cr_begin_03773(&raw mut files),
            vector_string::__Cr_end_a9b74(&raw mut files),
            &raw mut prng,
        );
        Self::ForEachInput(
            this,
            Span_const_string::new_vector_string_3063(&raw const files),
            absl_FunctionRef_fn_1218e::absl_new_Lambda_void_Lambda_ref_111_973d1(
                &mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda { this_: this },
            ),
            InfiniteDuration(),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda {
    pub this_: *mut FuzzTestFuzzerImpl,
}

impl FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: string_view, p2: optional_i32, input: *mut FuzzTestFuzzerImpl_Input) {
        FuzzTestFuzzerImpl::TrySample((*this).this_, input, true);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn TryReadCorpusFromFiles(ret: *mut vector_Input, this: *mut Self) {
        *ret = vector_Input::new();
        let _inputs = rt::guard(ret);
        let inputdir = NullSafeStringView(getenv(c"FUZZTEST_TESTSUITE_IN_DIR".as_ptr()));
        if inputdir.__Cr_empty_const_13357() {
            _inputs.forget();
            return;
        }
        let mut files = rt::room!(vector_string);
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), inputdir, rt::zeroed!(allocator_i8));
            ListDirectory(&raw mut files, string::to_string_view(t_1.live()));
        }
        let _files = rt::guard(&raw mut files);
        Self::ForEachInput(
            this,
            Span_const_string::new_vector_string_3063(&raw const files),
            absl_FunctionRef_fn_1218e::absl_new_Lambda_void_Lambda_ref_111_8be88(
                &mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda { inputs: ret },
            ),
            InfiniteDuration(),
        );
        _inputs.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda {
    pub inputs: *mut vector_Input,
}

impl FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: string_view, p2: optional_i32, input: *mut FuzzTestFuzzerImpl_Input) {
        vector_Input::push_back((*this).inputs, input);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn TryWriteCorpusFile(this: *mut Self, input: *const FuzzTestFuzzerImpl_Input) {
        if (*this).corpus_out_dir_.__Cr_empty_const_13357() {
            return;
        }
        if {
            rt::temp!(t_3, IRObject);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            WriteDataToDir(
                t_1.p(),
                string::to_string_view({
                    SerializeIRObject(
                        t_2.p(),
                        {
                            UntypedDomain::SerializeCorpus(
                                t_3.p(),
                                &raw const (*this).params_domain_,
                                &raw const (*input).args,
                            );
                            t_3.live()
                        },
                        true,
                    );
                    t_2.live()
                }),
                (*this).corpus_out_dir_,
            );
            string::empty(t_1.live())
        } {
            FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Failed to write corpus file.\n".as_ptr()));
        }
    }

    pub unsafe fn InitializeCorpus(this: *mut Self, mut prng: BitGenRef) {
        let mut inputs = rt::room!(vector_Input);
        Self::TryReadCorpusFromFiles(&raw mut inputs, this);
        let _inputs = rt::guard(&raw mut inputs);
        // Since inputs processed earlier have the adventage of increasing coverage
        // and being kept in corpus, shuffle the input order to make it fair.
        shuffle_07aa(vector_Input::begin(&raw mut inputs), vector_Input::end(&raw mut inputs), &raw mut prng);
        for input in rt::each(vector_Input::begin(&raw mut inputs).__i_, vector_Input::end(&raw mut inputs).__i_) {
            Self::TrySampleAndUpdateInMemoryCorpus(
                this,
                &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(input)).0,
                false,
            );
        }
        if deque_Input::empty(&raw const (*this).corpus_) {
            {
                rt::temp!(t_1, FuzzTestFuzzerImpl_Input);
                let v_2 = t_1.p();
                UntypedDomain::Init(&raw mut (*v_2).args, &raw mut (*this).params_domain_, prng);
                (*v_2).depth = 0;
                (*v_2).run_time = ZeroDuration();
                Self::TrySampleAndUpdateInMemoryCorpus(this, t_1.live(), true);
            }
        }
    }

    pub unsafe fn ShouldStop(this: *mut Self) -> bool {
        if (*this).runs_limit_.base.base.base.base.base.__Cr_has_value_const_914d6()
            && (*this).stats_.runs >= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).runs_limit_)
        {
            return true;
        }
        if crate::lib::third_party::abseil_cpp::absl::time::time::op_ne((*this).time_limit_, InfiniteFuture())
            && op_gt(Now(), (*this).time_limit_)
        {
            return true;
        }
        Runtime::termination_requested((*this).runtime_)
    }

    pub unsafe fn PopulateFromSeeds(this: *mut Self, corpus_files: *const vector_string) {
        {
            let mut range_1 = rt::room!(vector_CopyableAny);
            let this_1 = (*this).fixture_driver_.op_arrow() as *const UntypedFixtureDriver;
            ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).GetSeeds)(&raw mut range_1, this_1);
            let ___range2 = rt::guard(&raw mut range_1);
            for seed in rt::each(
                vector_CopyableAny::begin(&raw mut range_1).__i_,
                vector_CopyableAny::end(&raw mut range_1).__i_,
            ) {
                Self::TrySampleAndUpdateInMemoryCorpus(
                    this,
                    &mut rt::scoped(FuzzTestFuzzerImpl_Input {
                        args: CopyableAny::internal_new_CopyableAny_ref_11b81(seed),
                        depth: 0,
                        run_time: ZeroDuration(),
                    })
                    .0,
                    true,
                );
            }
        }
        Self::ForEachInput(
            this,
            Span_const_string::new_vector_string_3063(corpus_files),
            absl_FunctionRef_fn_1218e::absl_new_Lambda_void_Lambda_ref_111_c8c81(
                &mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda { this_: this },
            ),
            InfiniteDuration(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda {
    pub this_: *mut FuzzTestFuzzerImpl,
}

impl FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: string_view, p2: optional_i32, input: *mut FuzzTestFuzzerImpl_Input) {
        FuzzTestFuzzerImpl::TrySampleAndUpdateInMemoryCorpus(
            (*this).this_,
            &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(input)).0,
            true,
        );
    }
}

pub unsafe fn PopulateLimits(configuration: *const Configuration, execution_coverage: *mut ExecutionCoverage) {
    if !execution_coverage.is_null() {
        ExecutionCoverage::SetStackLimit(execution_coverage, (*configuration).stack_limit);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn RunInUnitTestMode(this: *mut Self, configuration: *const Configuration) -> bool {
        Runtime::SetCurrentTest((*this).runtime_, (*this).test_, configuration);
        Runtime::EnableReporter(
            (*this).runtime_,
            &raw const (*this).stats_,
            FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1074::to_fn(
                &FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1074 { _empty: 0 },
            ),
        );
        Runtime::SetSkippingRequested((*this).runtime_, false);
        {
            let mut t_3 = rt::room!(FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076);
            rt::temp!(t_2, absl_AnyInvocable_fn_fa15c);
            let this_1 = (*this).fixture_driver_.op_arrow();
            ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).RunFuzzTest)(this_1, {
                absl_AnyInvocable_fn_fa15c::absl_ctor_Lambda_void_Lambda_ref_196_c0fb5(t_2.p(), {
                    t_3 = FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076 { this_: this, configuration };
                    &raw mut t_3
                });
                t_2.live()
            });
        }
        Runtime::DisableReporter((*this).runtime_);
        Runtime::SetCurrentTest((*this).runtime_, std::ptr::null::<FuzzTest>(), std::ptr::null::<Configuration>());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1074 {
    pub _empty: u8,
}

impl FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1074 {
    #[inline]
    pub unsafe fn __invoke() -> Time { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> Time> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> Time { Now() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076 {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub configuration: *const Configuration,
}

impl FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if Runtime::skipping_requested((*(*this).this_).runtime_) {
            {
                rt::temp!(t_1, string);
                FPrintF_string(
                    GetStderr(),
                    &FormatSpecTemplate_524292::new(c"[.] Skipping %s per request from the test setup.\n".as_ptr()),
                    {
                        FuzzTest::full_name(t_1.p(), (*(*this).this_).test_);
                        t_1.live()
                    },
                )
            };
            return;
        }
        let mut watchdog = rt::room!(Runtime_Watchdog);
        Runtime::CreateWatchdog(&raw mut watchdog, (*(*this).this_).runtime_);
        let _watchdog = rt::guard(&raw mut watchdog);
        PopulateLimits((*this).configuration, (*(*this).this_).execution_coverage_);
        // TODO(sbenzaquen): Currently, some infrastructure code assumes that replay
        // works in unit test mode, so we support it. However, we would like to
        // limit replaying to fuzzing mode only, where we can guarantee that only
        // a single FUZZ_TEST is selected to run. Once we make sure that no
        // existing infra tries to replay in unit test mode, we can remove this.
        if FuzzTestFuzzerImpl::ReplayInputsIfAvailable((*this).this_, (*this).configuration) {
            // If ReplayInputs returns, it means the replay didn't crash.
            // In replay mode, we only replay.
            return;
        }
        let mut corpus_database = rt::room!(CorpusDatabase);
        CorpusDatabase::ctor(&raw mut corpus_database, (*this).configuration);
        let _corpus_database = rt::guard(&raw mut corpus_database);
        let mut replay_input = bind_front_member_FuzzTestFuzzerImpl_ptr(
            &mut rt::MemberFn::new(
                FuzzTestFuzzerImpl::ReplayInput_plain
                    as unsafe fn(*mut FuzzTestFuzzerImpl, string_view, usize, *const FuzzTestFuzzerImpl_Input),
            ),
            (*this).this_,
        );
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, vector_string);
            FuzzTestFuzzerImpl::ForEachInput(
                (*this).this_,
                Span_const_string::new_vector_string_3063({
                    CorpusDatabase::GetRegressionInputs(
                        t_2.p(),
                        &raw const corpus_database,
                        string::to_string_view({
                            FuzzTest::full_name(t_3.p(), (*(*this).this_).test_);
                            t_3.live()
                        }),
                    );
                    t_2.live()
                }),
                absl_FunctionRef_fn_1218e::new_50a3(&raw mut replay_input),
                InfiniteDuration(),
            );
        }
        let mut coverage_inputs = rt::room!(vector_string);
        {
            rt::temp!(t_4, string);
            FuzzTest::full_name(t_4.p(), (*(*this).this_).test_);
            CorpusDatabase::GetCoverageInputsIfAny(
                &raw mut coverage_inputs,
                &raw const corpus_database,
                string::to_string_view(t_4.live()),
            );
        }
        let _coverage_inputs = rt::guard(&raw mut coverage_inputs);
        // Replay a random subset of the coverage input until reach the timeout.
        rt::large!(prng, mt19937);
        mt19937::ctor_seed_seq_0(prng, &raw mut (*(*this).this_).seed_sequence_);
        shuffle_efdf(
            vector_string::__Cr_begin_03773(&raw mut coverage_inputs),
            vector_string::__Cr_end_a9b74(&raw mut coverage_inputs),
            prng,
        );
        FuzzTestFuzzerImpl::ForEachInput(
            (*this).this_,
            Span_const_string::new_vector_string_3063(&raw const coverage_inputs),
            absl_FunctionRef_fn_1218e::new_50a3(&raw mut replay_input),
            Configuration::GetTimeLimitPerTest((*this).configuration),
        );
        Runtime::SetRunMode((*(*this).this_).runtime_, run_mode::kUnitTest);
        // If crashing inputs are reported, there's no need for a smoke test.
        if CorpusDatabase::use_crashing_inputs(&raw const corpus_database) {
            return;
        }
        FuzzTestFuzzerImpl::PopulateFromSeeds((*this).this_, &rt::scoped(vector_string::__Cr_new_5aa64()).0);
        let mut duration = Seconds_i32_0(1);
        let fuzz_for = NullSafeStringView(getenv(c"FUZZTEST_FUZZ_FOR".as_ptr()));
        if !fuzz_for.__Cr_empty_const_13357() {
            {
                rt::temp!(t_5, LogMessageFatal);
                if !ParseDuration(fuzz_for, &raw mut duration) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_5.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1119,
                        c"absl::ParseDuration(fuzz_for, &duration)".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                        LogMessage::op_shl_47(
                            LogMessage::InternalStream(t_5.live() as *mut LogMessage),
                            c"Could not parse duration in FUZZTEST_FUZZ_FOR=".as_ptr() as *const [i8; 47],
                        ),
                        fuzz_for,
                    ));
                }
            }
        }
        let time_limit = op_add((*(*this).this_).stats_.start_time, duration);
        let mut mutation = rt::room!(FuzzTestFuzzerImpl_Input);
        UntypedDomain::Init(
            &raw mut mutation.args,
            &raw mut (*(*this).this_).params_domain_,
            BitGenRef::new_mt19937_ref_mt19937(prng),
        );
        mutation.depth = 0;
        mutation.run_time = ZeroDuration();
        let _mutation = rt::guard(&raw mut mutation);
        let max_iterations = if op_eq_Duration(duration, ZeroDuration()) { 0i32 } else { 10000i32 } as usize;
        let mut i: i32 = 0;
        while (i as usize) < max_iterations {
            Runtime::SetExternalFailureDetected((*(*this).this_).runtime_, false);
            FuzzTestFuzzerImpl::RunOneInput((*this).this_, &raw const mutation);
            if Runtime::external_failure_detected((*(*this).this_).runtime_) {
                break;
            }
            // We mutate the value, except that every num_mutations_per_value we
            // generate a new one through Init.
            let num_mutations_per_value: usize = 100;
            if i as usize % num_mutations_per_value < num_mutations_per_value.wrapping_sub(1) {
                FuzzTestFuzzerImpl::MutateValue(
                    (*this).this_,
                    &raw mut mutation,
                    BitGenRef::new_mt19937_ref_mt19937(prng),
                    &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                );
            } else {
                {
                    rt::temp!(t_6, CopyableAny);
                    UntypedDomain::Init(
                        t_6.p(),
                        &raw mut (*(*this).this_).params_domain_,
                        BitGenRef::new_mt19937_ref_mt19937(prng),
                    );
                    CopyableAny::internal_op_assign_CopyableAny_ref_dd759(&raw mut mutation.args, t_6.live())
                };
            }
            if op_gt(Now(), time_limit) {
                // Break the test after 1 second of running to avoid time outs on
                // unittests when the fuzz test is doing a lot of work in a single
                // iteration.
                break;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn RunOneInput(this: *mut Self, input: *const FuzzTestFuzzerImpl_Input) -> FuzzTestFuzzerImpl_RunResult {
        (*this).stats_.runs = (*this).stats_.runs.wrapping_add(1);
        let mut untyped_args = rt::room!(MoveOnlyAny);
        UntypedDomain::GetValue(&raw mut untyped_args, &raw const (*this).params_domain_, &raw const (*input).args);
        let _untyped_args = rt::guard(&raw mut untyped_args);
        let mut debug_args =
            Runtime_Args { corpus_value: &raw const (*input).args, domain: &raw mut (*this).params_domain_ };
        Runtime::SetCurrentArgs((*this).runtime_, &raw mut debug_args);
        // Reset and observe the coverage map and start tracing in
        // the tightest scope possible. In particular, we can't include the call
        // to GetValue in the scope as it will run user code.
        if !(*this).execution_coverage_.is_null() {
            ExecutionCoverage::ResetState((*this).execution_coverage_);
        }
        let start = Now();
        Runtime::OnTestIterationStart((*this).runtime_, &raw const start);
        // Set tracing after absl::Now(), otherwise it will make
        // FuzzingModeTest.MinimizesDuplicatedCorpustest flaky because
        // randomness in absl::Now() being traced by cmp coverage.
        if !(*this).execution_coverage_.is_null() {
            ExecutionCoverage::SetIsTracing((*this).execution_coverage_, true);
        }
        Runtime::SetSkippingRequested((*this).runtime_, false);
        {
            let mut t_3 = rt::room!(FuzzTestFuzzerImpl_RunOneInput_Lambda);
            rt::temp!(t_2, absl_AnyInvocable_fn_fa15c);
            let this_1 = (*this).fixture_driver_.op_arrow();
            ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).RunFuzzTestIteration)(this_1, {
                absl_AnyInvocable_fn_fa15c::absl_ctor_Lambda_void_Lambda_ref_196_70df3(t_2.p(), {
                    t_3 = FuzzTestFuzzerImpl_RunOneInput_Lambda { this_: this, untyped_args: &raw mut untyped_args };
                    &raw mut t_3
                });
                t_2.live()
            });
        }
        if !(*this).execution_coverage_.is_null() {
            ExecutionCoverage::SetIsTracing((*this).execution_coverage_, false);
        }
        let run_time = op_sub(Now(), start);
        let mut new_coverage: bool = false;
        if !(*this).execution_coverage_.is_null() && !Runtime::skipping_requested((*this).runtime_) {
            new_coverage = CorpusCoverage::Update(&raw mut (*this).corpus_coverage_, (*this).execution_coverage_);
            (*this).stats_.max_stack_used =
                (*this).stats_.max_stack_used.max(ExecutionCoverage::MaxStackUsed((*this).execution_coverage_));
        }
        Runtime::OnTestIterationEnd((*this).runtime_);
        Runtime::UnsetCurrentArgs((*this).runtime_);
        FuzzTestFuzzerImpl_RunResult { new_coverage, run_time }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunOneInput_Lambda {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub untyped_args: *mut MoveOnlyAny,
}

impl FuzzTestFuzzerImpl_RunOneInput_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Runtime::skipping_requested((*(*this).this_).runtime_) {
            let this_1 = (*(*this).this_).fixture_driver_.op_arrow() as *const UntypedFixtureDriver;
            ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).Test)(this_1, (*this).untyped_args);
        }
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn MinimizeNonFatalFailureLocally(this: *mut Self, mut prng: BitGenRef) {
        // We try to minimize the counterexample until we reach a point where no new
        // failures are found.
        // We stop when run kMaxTriedWithoutFailure consecutive runs without finding a
        // smaller failure, but also add a time limit in case each iteration takes too
        // long.
        let deadline = *min_Time(&op_add(Now(), Minutes_i32_0(1)), &raw const (*this).time_limit_);
        let mut tries_without_failure: i32 = 0;
        let kMaxTriedWithoutFailure: i32 = 10000;
        while tries_without_failure < kMaxTriedWithoutFailure && op_lt(Now(), deadline) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if !__optional_storage_base_Input::has_value(
                    &raw const (*this).minimal_non_fatal_counterexample_.base.base.base.base.base,
                ) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1210,
                        c"minimal_non_fatal_counterexample_.has_value()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_57(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Caller didn't populate minimal_non_fatal_counterexample_".as_ptr() as *const [i8; 57],
                    ));
                }
            }
            let mut copy = FuzzTestFuzzerImpl_Input::internal_new_Input_ref_e3443(optional_Input::op_deref(
                &raw mut (*this).minimal_non_fatal_counterexample_,
            ));
            let _copy = rt::guard(&raw mut copy);
            // Mutate a random number of times, in case one is not enough to
            // reach another failure, but prefer a low number of mutations (thus Zipf).
            let mut num_mutations = Zipf_i32_BitGenRef_ref(&raw mut prng, 10, 2.0, 1.0);
            while num_mutations >= 0 {
                UntypedDomain::Mutate(
                    &raw mut (*this).params_domain_,
                    &raw mut copy.args,
                    prng,
                    &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                    true,
                );
                num_mutations = num_mutations.wrapping_sub(1);
            }
            // Only run it if it actually is different. Random mutations might
            // not actually change the value, or we have reached a minimum that can't be
            // minimized anymore.
            if {
                rt::temp!(t_3, IRObject);
                rt::temp!(t_2, string);
                rt::temp!(t_5, IRObject);
                rt::temp!(t_4, string);
                SerializeIRObject(
                    t_2.p(),
                    {
                        UntypedDomain::SerializeCorpus(
                            t_3.p(),
                            &raw const (*this).params_domain_,
                            &raw const (*optional_Input::op_arrow(&raw mut (*this).minimal_non_fatal_counterexample_))
                                .args,
                        );
                        t_3.live()
                    },
                    true,
                );
                !op_eq_i8_char_traits_i8_allocator_i8_string_ref(t_2.live(), {
                    SerializeIRObject(
                        t_4.p(),
                        {
                            UntypedDomain::SerializeCorpus(
                                t_5.p(),
                                &raw const (*this).params_domain_,
                                &raw const copy.args,
                            );
                            t_5.live()
                        },
                        true,
                    );
                    t_4.live()
                })
            } {
                Runtime::SetExternalFailureDetected((*this).runtime_, false);
                Self::RunOneInput(this, &raw const copy);
                if Runtime::external_failure_detected((*this).runtime_) {
                    // Found a smaller one, record it and reset the counter.
                    optional_Input::op_assign_Input_0(
                        &raw mut (*this).minimal_non_fatal_counterexample_,
                        &raw mut copy,
                    );
                    tries_without_failure = 0;
                    continue;
                }
            }
            tries_without_failure = tries_without_failure.wrapping_add(1);
        }
    }

    pub unsafe fn RunInFuzzingMode(
        this: *mut Self,
        p1: *mut i32,
        p2: *mut *mut *mut i8,
        configuration: *const Configuration,
    ) -> bool {
        if IsSilenceTargetEnabled() {
            SilenceTargetStdoutAndStderr();
        }
        Runtime::SetCurrentTest((*this).runtime_, (*this).test_, configuration);
        Runtime::EnableReporter(
            (*this).runtime_,
            &raw const (*this).stats_,
            FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1242::to_fn(&FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1242 {
                _empty: 0,
            }),
        );
        Runtime::SetSkippingRequested((*this).runtime_, false);
        let mut success: bool = false;
        let this_1 = (*this).fixture_driver_.op_arrow();
        ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).RunFuzzTest)(
            this_1,
            &mut rt::scoped(absl_AnyInvocable_fn_fa15c::new_Lambda_void(
                &mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245 {
                    this_: this,
                    success: &raw mut success,
                    configuration,
                },
            ))
            .0,
        );
        Runtime::DisableReporter((*this).runtime_);
        Runtime::SetCurrentTest((*this).runtime_, std::ptr::null::<FuzzTest>(), std::ptr::null::<Configuration>());
        success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1242 {
    pub _empty: u8,
}

impl FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1242 {
    #[inline]
    pub unsafe fn __invoke() -> Time { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> Time> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> Time { Now() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245 {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub success: *mut bool,
    pub configuration: *const Configuration,
}

impl FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if Runtime::skipping_requested((*(*this).this_).runtime_) {
            {
                rt::temp!(t_1, string);
                FPrintF_string(
                    GetStderr(),
                    &FormatSpecTemplate_524292::new(c"[.] Skipping %s per request from the test setup.\n".as_ptr()),
                    {
                        FuzzTest::full_name(t_1.p(), (*(*this).this_).test_);
                        t_1.live()
                    },
                )
            };
            *(*this).success = true;
            return;
        }
        let mut watchdog = rt::room!(Runtime_Watchdog);
        Runtime::CreateWatchdog(&raw mut watchdog, (*(*this).this_).runtime_);
        let _watchdog = rt::guard(&raw mut watchdog);
        PopulateLimits((*this).configuration, (*(*this).this_).execution_coverage_);
        Runtime::SetRunMode((*(*this).this_).runtime_, run_mode::kFuzz);
        if FuzzTestFuzzerImpl::ReplayInputsIfAvailable((*this).this_, (*this).configuration) {
            // If ReplayInputs returns, it means the replay didn't crash.
            // We don't want to actually run the fuzzer so exit now.
            *(*this).success = true;
            return;
        }
        if (*(*this).this_).execution_coverage_.is_null() {
            FPrintF(
                GetStderr(),
                &FormatSpecTemplate::new(c"\n\n[!] To fuzz, please build with --config=fuzztest.\n\n\n".as_ptr()),
            );
            return;
        }
        (*(*this).this_).stats_.total_edges =
            ExecutionCoverage::GetCounterMap((*(*this).this_).execution_coverage_).size();
        rt::large!(prng, mt19937);
        mt19937::ctor_seed_seq_0(prng, &raw mut (*(*this).this_).seed_sequence_);
        if FuzzTestFuzzerImpl::MinimizeCorpusIfInMinimizationMode(
            (*this).this_,
            BitGenRef::new_mt19937_ref_mt19937(prng),
        ) {
            FPrintF_usize(
                GetStderr(),
                &FormatSpecTemplate_655355::new(
                    c"[*] Selected %d corpus inputs in minimization mode - exiting.\n".as_ptr(),
                ),
                &raw const (*(*this).this_).stats_.useful_inputs,
            );
            *(*this).success = true;
            return;
        }
        let mut corpus_database = rt::room!(CorpusDatabase);
        CorpusDatabase::ctor(&raw mut corpus_database, (*this).configuration);
        let _corpus_database = rt::guard(&raw mut corpus_database);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, vector_string);
            FuzzTestFuzzerImpl::PopulateFromSeeds((*this).this_, {
                CorpusDatabase::GetCoverageInputsIfAny(
                    t_2.p(),
                    &raw const corpus_database,
                    string::to_string_view({
                        FuzzTest::full_name(t_3.p(), (*(*this).this_).test_);
                        t_3.live()
                    }),
                );
                t_2.live()
            });
        }
        FuzzTestFuzzerImpl::InitializeCorpus((*this).this_, BitGenRef::new_mt19937_ref_mt19937(prng));
        {
            rt::temp!(t_4, LogMessageFatal);
            if deque_Input::empty(&raw const (*(*this).this_).corpus_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_4.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    1289,
                    c"!corpus_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_74(
                    LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                    c"No seed input coverage registered. Test function might be uninstrumented?".as_ptr()
                        as *const [i8; 74],
                ));
            }
        }
        let kRunsPerInit: usize = 32000;
        let mut next_init = kRunsPerInit;
        let max_fuzzing_runs_env = getenv(c"FUZZTEST_MAX_FUZZING_RUNS".as_ptr()) as *const i8;
        if !max_fuzzing_runs_env.is_null() {
            let mut max_fuzzing_runs: usize = 0;
            if SimpleAtoi_usize(string_view::__Cr_new_i8_ptr_1bb49(max_fuzzing_runs_env), &raw mut max_fuzzing_runs) {
                FPrintF_usize(
                    GetStderr(),
                    &FormatSpecTemplate_655355::new(c"[.] Limiting to %d fuzzing runs.\n".as_ptr()),
                    &raw const max_fuzzing_runs,
                );
                (*(*this).this_).runs_limit_ = optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(
                    (*(*this).this_).stats_.runs.wrapping_add(max_fuzzing_runs),
                );
            } else {
                FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Failed to parse FUZZTEST_MAX_FUZZING_RUNS as non-negative integer - will not limit fuzzing runs.\n".as_ptr()));
            }
        }
        let time_limit_per_test = Configuration::GetTimeLimitPerTest((*this).configuration);
        if op_ne_Duration(time_limit_per_test, InfiniteDuration()) {
            {
                rt::temp!(t_5, string);
                FPrintF_string(
                    GetStderr(),
                    &FormatSpecTemplate_524292::new(c"[.] Fuzzing timeout set to: %s\n".as_ptr()),
                    {
                        FormatDuration(t_5.p(), time_limit_per_test);
                        t_5.live()
                    },
                )
            };
            (*(*this).this_).time_limit_ = op_add((*(*this).this_).stats_.start_time, time_limit_per_test);
        }
        Runtime::SetShouldTerminateOnNonFatalFailure((*(*this).this_).runtime_, false);
        let try_input_and_process_counterexample =
            FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1318 { this_: (*this).this_, prng };
        // First briefly try the initial values to account for seeded domains and
        // possible special values.
        let kInitialValuesToTry: i32 = 32;
        let mut i: i32 = 0;
        while i < kInitialValuesToTry && !FuzzTestFuzzerImpl::ShouldStop((*this).this_) {
            {
                rt::temp!(t_6, FuzzTestFuzzerImpl_Input);
                let v_7 = t_6.p();
                UntypedDomain::Init(
                    &raw mut (*v_7).args,
                    &raw mut (*(*this).this_).params_domain_,
                    BitGenRef::new_mt19937_ref_mt19937(prng),
                );
                (*v_7).depth = 0;
                (*v_7).run_time = ZeroDuration();
                FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1318::call(
                    &raw const try_input_and_process_counterexample,
                    t_6.live(),
                );
            }
            i = i.wrapping_add(1);
        }
        let mut mutation_metadata = MutationMetadata::new();
        let coverage = GetExecutionCoverage();
        if !coverage.is_null() {
            mutation_metadata.cmp_tables = ExecutionCoverage::GetTablesOfRecentCompares(coverage);
        }
        // Fuzz corpus elements in round robin fashion.
        while !FuzzTestFuzzerImpl::ShouldStop((*this).this_) {
            let mut input_to_mutate = rt::room!(FuzzTestFuzzerImpl_Input);
            FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1348::call(
                &raw mut input_to_mutate,
                &FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1348 {
                    this_: (*this).this_,
                    next_init: &raw mut next_init,
                    prng,
                },
            );
            let _input_to_mutate = rt::guard(&raw mut input_to_mutate);
            let kMutationsPerInput: i32 = 32;
            for _ in 0..kMutationsPerInput {
                if FuzzTestFuzzerImpl::ShouldStop((*this).this_) {
                    break;
                }
                let mut mutation = FuzzTestFuzzerImpl_Input::internal_new_Input_ref_e3443(&raw const input_to_mutate);
                let _mutation = rt::guard(&raw mut mutation);
                FuzzTestFuzzerImpl::MutateValue(
                    (*this).this_,
                    &raw mut mutation,
                    BitGenRef::new_mt19937_ref_mt19937(prng),
                    &raw const mutation_metadata,
                );
                FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1318::call(
                    &raw const try_input_and_process_counterexample,
                    &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(&raw mut mutation)).0,
                );
            }
        }
        FPrintF(GetStderr(), &FormatSpecTemplate::new(c"\n[.] Fuzzing was terminated.\n".as_ptr()));
        Runtime::PrintFinalStatsOnDefaultSink((*(*this).this_).runtime_);
        FPrintF(GetStderr(), &FormatSpecTemplate::new(c"\n".as_ptr()));
        *(*this).success = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1318 {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub prng: *mut mt19937,
}

impl FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1318 {
    #[inline]
    pub unsafe fn call(this: *const Self, input: *mut FuzzTestFuzzerImpl_Input) {
        FuzzTestFuzzerImpl::TrySampleAndUpdateInMemoryCorpus(
            (*this).this_,
            &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(input)).0,
            true,
        );
        if __optional_storage_base_Input::has_value(
            &raw const (*(*this).this_).minimal_non_fatal_counterexample_.base.base.base.base.base,
        ) {
            // We found a failure, let's minimize it here.
            FuzzTestFuzzerImpl::MinimizeNonFatalFailureLocally(
                (*this).this_,
                BitGenRef::new_mt19937_ref_mt19937((*this).prng),
            );
            // Once we have minimized enough, let it crash with the best sample we
            // got.
            // TODO(sbenzaquen): Consider a different approach where we don't retry
            // the failing sample to force a crash. Instead, we could store the
            // information from the first failure and generate a report manually.
            Runtime::SetShouldTerminateOnNonFatalFailure((*(*this).this_).runtime_, true);
            Runtime::SetExternalFailureDetected((*(*this).this_).runtime_, false);
            FuzzTestFuzzerImpl::RunOneInput(
                (*this).this_,
                optional_Input::op_deref(&raw mut (*(*this).this_).minimal_non_fatal_counterexample_),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1348 {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub next_init: *mut usize,
    pub prng: *mut mt19937,
}

impl FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_call_Lambda_1348 {
    #[inline]
    pub unsafe fn call(ret: *mut FuzzTestFuzzerImpl_Input, this: *const Self) {
        // Try a brand new random element every now and then.
        // Otherwise, go to next corpus element in queue.
        if (*(*this).this_).stats_.runs > *(*this).next_init {
            *(*this).next_init = (*(*this).this_).stats_.runs.wrapping_add(32000);
            UntypedDomain::Init(
                &raw mut (*ret).args,
                &raw mut (*(*this).this_).params_domain_,
                BitGenRef::new_mt19937_ref_mt19937((*this).prng),
            );
            (*ret).depth = 0;
            (*ret).run_time = ZeroDuration();
        } else {
            let idx = discrete_distribution::call_mt19937(&raw mut (*(*this).this_).corpus_distribution_, (*this).prng)
                as usize;
            {
                rt::temp!(t_1, LogMessageFatal);
                if !(0 <= idx && idx < deque_Input::size(&raw const (*(*this).this_).corpus_)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1356,
                        c"0 <= idx && idx < corpus_.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_36(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Corpus input weights are outdated!\n".as_ptr() as *const [i8; 36],
                    ));
                }
            }
            *ret = FuzzTestFuzzerImpl_Input::internal_new_Input_ref_e3443(deque_Input::op_index(
                &raw mut (*(*this).this_).corpus_,
                idx,
            ));
        }
    }
}

pub unsafe fn RegressionTestNameForCrashingInput(
    ret: *mut StatusOr_string,
    test_name: string_view,
    crashing_input_path: string_view,
) {
    let mut components = rt::room!(StatusOr_InputFileComponents);
    ParseCrashingInputFilename(
        &raw mut components,
        string_view::new_i8_ptr_usize(
            crashing_input_path.__Cr_data_const_6cc5d(),
            crashing_input_path.__Cr_size_const_ed89c(),
        ),
    );
    let _components = rt::guard(&raw mut components);
    if !StatusOr_InputFileComponents::ok(&raw const components) {
        {
            rt::temp!(t_1, Status);
            StatusOr_InputFileComponents::status(t_1.p(), &raw mut components);
            StatusOr_string::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    {
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        let mut t_5 = rt::room!(AlphaNum);
        rt::temp!(t_2, string);
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            t_2.p(),
            {
                t_3 = AlphaNum::new_string_view(test_name);
                &raw const t_3
            },
            {
                t_4 = AlphaNum::new(c"/Regression/".as_ptr());
                &raw const t_4
            },
            {
                t_5 = AlphaNum::new_allocator_i8(
                    &raw const (*OperatorBase_InputFileComponents::op_arrow(
                        &raw mut components as *mut OperatorBase_InputFileComponents,
                    ))
                    .bug_id,
                );
                &raw const t_5
            },
        );
        StatusOr_string::ctor_string_0(ret, t_2.live());
    }
}

// The mode in which we are running the fuzz tests.
pub type RunMode = i32;
pub mod run_mode {
    pub const kUnitTest: i32 = 0;
    pub const kFuzz: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzer_vtable {
    pub destroy: unsafe fn(*mut FuzzTestFuzzer),
    pub delete: unsafe fn(*mut FuzzTestFuzzer),
    pub RunInUnitTestMode: unsafe fn(*mut FuzzTestFuzzer, *const Configuration) -> bool,
    pub RunInFuzzingMode: unsafe fn(*mut FuzzTestFuzzer, *mut i32, *mut *mut *mut i8, *const Configuration) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzer {
    pub vptr: *const rt::Table,
}

pub static FuzzTestFuzzer_VTABLE: rt::Const<(rt::VTable<FuzzTestFuzzer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuzzTestFuzzer_vtable {
        destroy: FuzzTestFuzzer::dtor,
        delete: |p0| unsafe {
            FuzzTestFuzzer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunInUnitTestMode: |p0, p1| rt::pure_virtual(),
        RunInFuzzingMode: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

impl FuzzTestFuzzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const FuzzTestFuzzer_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTest {
    pub test_info_: BasicTestInfo,
    pub make_: absl_AnyInvocable_fn_ec2af,
}

impl FuzzTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, test_info: *mut BasicTestInfo, factory: *mut absl_AnyInvocable_fn_ec2af) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, test_info);
        absl_AnyInvocable_fn_ec2af::ctor(&raw mut (*this).make_, factory);
    }

    #[inline]
    pub unsafe fn suite_name(this: *const Self) -> *const string { &raw const (*this).test_info_.suite_name }

    #[inline]
    pub unsafe fn test_name(this: *const Self) -> *const string { &raw const (*this).test_info_.test_name }

    #[inline]
    pub unsafe fn full_name(ret: *mut string, this: *const Self) {
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            ret,
            &AlphaNum::new_allocator_i8(&raw const (*this).test_info_.suite_name),
            &AlphaNum::new(c".".as_ptr()),
            &AlphaNum::new_allocator_i8(&raw const (*this).test_info_.test_name),
        );
    }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *const string { &raw const (*this).test_info_.file }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).test_info_.line }

    #[inline]
    pub unsafe fn uses_fixture(this: *const Self) -> bool { (*this).test_info_.uses_fixture }

    #[inline]
    pub unsafe fn make(this: *const Self) -> unique_ptr_FuzzTestFuzzer {
        internal_any_invocable_Impl_fn_13f61::call(&raw const (*this).make_.base, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeStats {
    pub start_time: Time,
    pub runs: usize,
    pub edges_covered: usize,
    pub total_edges: usize,
    // Number of executed inputs that increase coverage.
    pub useful_inputs: usize,
    pub max_stack_used: usize,
}

// This class encapsulates the runtime state that is global by necessity.
// The state is accessed by calling `Runtime::instance()`, which handles the
// necessary initialization steps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime {
    // Some failures are not necessarily detected by signal handlers or by
    // sanitizers. For example, we could have test framework failures like
    // `EXPECT_EQ` failures from GoogleTest.
    // If such a failure is detected, the external system can set
    // `external_failure_was_detected` to true to bubble it up.
    // Note: Even though failures should happen within the code under test, they
    // could be set from other threads at any moment. We make it an atomic to
    // avoid a race condition.
    pub external_failure_was_detected_: atomic_bool,
    // To support in-process minimization for non-fatal failures we signal
    // suppress termination until we believe minimization is complete.
    pub should_terminate_on_non_fatal_failure_: bool,
    // If set to true in fixture setup, skips calling property functions
    // utill the matching teardown is called; If set to true in a property
    // function, skip adding the current input to the corpus when fuzzing.
    pub skipping_requested_: atomic_bool,
    // If true, fuzzing should terminate as soon as possible.
    // Atomic because it is set from signal handlers.
    pub termination_requested_: atomic_bool,
    pub run_mode_: RunMode,
    pub creation_time_: Time,
    pub test_counter_: usize,
    pub reporter_enabled_: bool,
    pub current_args_: *mut Runtime_Args,
    pub current_test_: *const FuzzTest,
    pub current_configuration_: *const Configuration,
    pub stats_: *const RuntimeStats,
    pub clock_fn_: Option<unsafe fn() -> Time>,
    pub watchdog_spinlock_: Runtime_Spinlock,
    pub current_iteration_start_time_: Time,
    pub test_iteration_started_: bool,
    pub watchdog_limit_exceeded_: bool,
    // A registry of crash metadata listeners.
    pub crash_metadata_listeners_: vector_AnyInvocable_fn,
    // In case of a crash, contains the crash type.
    pub crash_type_: optional_string,
}

impl Runtime {
    #[inline]
    pub unsafe fn instance() -> *mut Self {
        if Runtime_instance_runtime_guard.begin() {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1);
            *Runtime_instance_runtime.p() = p_1;
            Runtime_instance_runtime_guard.end();
        }
        *Runtime_instance_runtime.p()
    }
}

pub static Runtime_instance_runtime: rt::Global<*mut Runtime> = rt::Global::zeroed();

pub static Runtime_instance_runtime_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Runtime {
    #[inline]
    pub unsafe fn SetExternalFailureDetected(this: *mut Self, v: bool) {
        __atomic_base_bool_0::store(&raw mut (*this).external_failure_was_detected_.base, v, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn external_failure_detected(this: *const Self) -> bool {
        __atomic_base_bool_0::load(&raw const (*this).external_failure_was_detected_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn SetSkippingRequested(this: *mut Self, requested: bool) {
        __atomic_base_bool_0::store(&raw mut (*this).skipping_requested_.base, requested, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn skipping_requested(this: *const Self) -> bool {
        __atomic_base_bool_0::load(&raw const (*this).skipping_requested_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn SetShouldTerminateOnNonFatalFailure(this: *mut Self, v: bool) {
        (*this).should_terminate_on_non_fatal_failure_ = v;
    }

    #[inline]
    pub unsafe fn should_terminate_on_non_fatal_failure(this: *const Self) -> bool {
        (*this).should_terminate_on_non_fatal_failure_
    }

    #[inline]
    pub unsafe fn SetTerminationRequested(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).termination_requested_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn termination_requested(this: *const Self) -> bool {
        __atomic_base_bool_0::load(&raw const (*this).termination_requested_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn SetRunMode(this: *mut Self, run_mode: RunMode) { (*this).run_mode_ = run_mode; }

    #[inline]
    pub unsafe fn run_mode(this: *const Self) -> RunMode { (*this).run_mode_ }

    // Enables the crash reporter.
    // REQUIRES: `SetCurrentTest()` has been called with non-null arguments.
    #[inline]
    pub unsafe fn EnableReporter(this: *mut Self, stats: *const RuntimeStats, clock_fn: Option<unsafe fn() -> Time>) {
        (*this).reporter_enabled_ = true;
        (*this).stats_ = stats;
        (*this).clock_fn_ = clock_fn;
        // In case we have not installed them yet, do so now.
        InstallSignalHandlers(GetStderr());
        InstallUnexpectedExitHandler();
        Self::ResetCrashType(this);
    }

    #[inline]
    pub unsafe fn DisableReporter(this: *mut Self) { (*this).reporter_enabled_ = false; }

    #[inline]
    pub unsafe fn reporter_enabled(this: *const Self) -> bool { (*this).reporter_enabled_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_Args {
    pub corpus_value: *const CopyableAny,
    pub domain: *mut UntypedDomain,
}

impl Runtime {
    #[inline]
    pub unsafe fn SetCurrentArgs(this: *mut Self, args: *mut Runtime_Args) { (*this).current_args_ = args; }

    #[inline]
    pub unsafe fn UnsetCurrentArgs(this: *mut Self) { (*this).current_args_ = std::ptr::null_mut::<Runtime_Args>(); }

    // Registers a crash metadata listener that will be called when crash metadata
    // is available.
    #[inline]
    pub unsafe fn RegisterCrashMetadataListener(this: *mut Self, listener: *mut absl_AnyInvocable_fn_1c00c) {
        vector_AnyInvocable_fn::push_back(&raw mut (*this).crash_metadata_listeners_, listener);
    }

    #[inline]
    pub unsafe fn SetCrashTypeIfUnset(this: *mut Self, crash_type: *mut string) {
        if !__optional_storage_base_string::__Cr_has_value_const_df46b(
            &raw const (*this).crash_type_.base.base.base.base.base,
        ) {
            optional_string::__Cr_op_assign_string_0_string_ref_444_a15a3(&raw mut (*this).crash_type_, crash_type);
        }
    }

    #[inline]
    pub unsafe fn ResetCrashType(this: *mut Self) {
        optional_string::__Cr_op_assign_nullopt_t_4202e(&raw mut (*this).crash_type_, nullopt);
    }
}

// We use a simple custom spinlock instead of absl::Mutex to reduce
// dependencies and avoid potential issues with code instrumentation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_Spinlock {
    pub locked_: atomic_flag,
}

impl Runtime_Spinlock {
    #[inline]
    pub unsafe fn new() -> Self { Self { locked_: atomic_flag::new(false) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReproducerOutputLocation {
    pub dir_path: string,
    pub type_: ReproducerOutputLocation_Type,
}

impl rt::Destroy for ReproducerOutputLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReproducerOutputLocation) { ReproducerOutputLocation::dtor(this) }
}

impl ReproducerOutputLocation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).dir_path); }
}

pub type ReproducerOutputLocation_Type = i32;
pub mod reproducer_output_location_type {
    pub const kUnspecified: i32 = 0;
    pub const kUserSpecified: i32 = 1;
    pub const kTestUndeclaredOutputs: i32 = 2;
    pub const kReportToController: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl {
    pub base: FuzzTestFuzzer,
    pub test_: *const FuzzTest,
    pub fixture_driver_: unique_ptr_UntypedFixtureDriver,
    pub params_domain_: UntypedDomain,
    pub seed_sequence_: seed_seq,
    pub execution_coverage_: *mut ExecutionCoverage,
    pub corpus_coverage_: CorpusCoverage,
    pub corpus_: deque_Input,
    // Corpus distribution is only used in Fuzzing mode.
    pub corpus_distribution_: discrete_distribution,
    pub corpus_out_dir_: string_view,
    pub stats_: RuntimeStats,
    pub runs_limit_: optional_usize,
    pub time_limit_: Time,
    pub minimal_non_fatal_counterexample_: optional_Input,
    pub runtime_: *mut Runtime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_vtable {
    pub destroy: unsafe fn(*mut FuzzTestFuzzerImpl),
    pub delete: unsafe fn(*mut FuzzTestFuzzerImpl),
    pub RunInUnitTestMode: unsafe fn(*mut FuzzTestFuzzerImpl, *const Configuration) -> bool,
    pub RunInFuzzingMode: unsafe fn(*mut FuzzTestFuzzerImpl, *mut i32, *mut *mut *mut i8, *const Configuration) -> bool,
}

pub static FuzzTestFuzzerImpl_VTABLE: rt::Const<(rt::VTable<FuzzTestFuzzerImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FuzzTestFuzzerImpl_vtable {
            destroy: FuzzTestFuzzerImpl::dtor,
            delete: |p0| unsafe {
                FuzzTestFuzzerImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunInUnitTestMode: FuzzTestFuzzerImpl::RunInUnitTestMode,
            RunInFuzzingMode: FuzzTestFuzzerImpl::RunInFuzzingMode,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_Input {
    pub args: CopyableAny,
    pub depth: usize,
    pub run_time: Duration,
}

impl rt::Destroy for FuzzTestFuzzerImpl_Input {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuzzTestFuzzerImpl_Input) { FuzzTestFuzzerImpl_Input::dtor(this) }
}

impl FuzzTestFuzzerImpl_Input {
    #[inline]
    pub unsafe fn internal_new_Input_ref_e3443(p1: *const Self) -> Self {
        Self {
            args: CopyableAny::internal_new_CopyableAny_ref_11b81(&raw const (*p1).args),
            depth: (*p1).depth,
            run_time: (*p1).run_time,
        }
    }

    #[inline]
    pub unsafe fn internal_new_Input_ref_b036a(p1: *mut Self) -> Self {
        Self {
            args: CopyableAny::internal_new_CopyableAny_ref_1c830(&raw mut (*p1).args),
            depth: (*p1).depth,
            run_time: (*p1).run_time,
        }
    }

    #[inline]
    pub unsafe fn internal_op_assign_Input_ref_7c482(this: *mut Self, p1: *const Self) -> *mut Self {
        CopyableAny::internal_op_assign_CopyableAny_ref_e5c9b(&raw mut (*this).args, &raw const (*p1).args);
        (*this).depth = (*p1).depth;
        (*this).run_time = (*p1).run_time;
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_Input_ref_9045d(this: *mut Self, p1: *mut Self) -> *mut Self {
        CopyableAny::internal_op_assign_CopyableAny_ref_dd759(&raw mut (*this).args, &raw mut (*p1).args);
        (*this).depth = (*p1).depth;
        (*this).run_time = (*p1).run_time;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CopyableAny::dtor(&raw mut (*this).args); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_RunResult {
    pub new_coverage: bool,
    pub run_time: Duration,
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn ReplayInput_plain(p0: *mut Self, p1: string_view, p2: usize, p3: *const FuzzTestFuzzerImpl_Input) {
        Self::ReplayInput(p0, p1, rt::same_bytes(p2), p3)
    }
}

// A reproduction command template will include these placeholders. These
// placeholders then will be replaced by the proper test filter when creating
// the final reproduction command from the template.
pub static kTestFilterPlaceholder: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"$TEST_FILTER".as_ptr(), __size_: 12 });

pub static kExtraArgsPlaceholder: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"$EXTRA_ARGS".as_ptr(), __size_: 11 });
