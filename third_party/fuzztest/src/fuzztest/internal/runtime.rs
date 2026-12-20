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
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::atomic_flag::atomic_flag;
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed, memory_order_release};
use crate::lib::__filesystem::path::{op_div, path};
use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__iterator::access::{__Cr_begin_T_23_a9371, __Cr_end_T_28_6c3bd};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter_const_AnyInvocable_fn_ptr};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_FuzzTestFuzzer, unique_ptr_UntypedFixtureDriver,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_CopyableAny_0, __optional_move_base_IRObject_0,
    __optional_move_base_Input_0, __optional_move_base_vector_string_0, __optional_storage_base_CopyableAny,
    __optional_storage_base_Input, __optional_storage_base_string, optional_string,
};
use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::__random::seed_seq::seed_seq;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::this_thread::yield_;
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::pair_string_view_string_view;
use crate::lib::__vector::vector::{vector_AnyInvocable_fn, vector_CopyableAny, vector_Input, vector_f64, vector_string};
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_Input_Input_ptr_e4fd};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::{
    absl_FunctionRef_fn_1218e, absl_FunctionRef_fn_60d35, absl_FunctionRef_fn_e1379,
};
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{
    CoreImpl_0_9a01, CoreImpl_0_void_ce91, Impl, Impl_fn,
};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{Poisson_i32_BitGenRef_ref, Zipf_i32_BitGenRef_ref};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_524292_524292_524292_524292, FormatSpecTemplate_524292_655355_524292_524292,
    FormatSpecTemplate_655355_524292_524292, FormatSpecTemplate_655355_655355_7cc7,
    str_format_internal_FormatSpecTemplate_19611, str_format_internal_FormatSpecTemplate_9b98b,
};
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
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::x86_64_linux_gnu::bits::resource::RUSAGE_SELF;
use crate::lib::x86_64_linux_gnu::bits::sigaction::{sigaction, sigaction_Union};
use crate::lib::x86_64_linux_gnu::bits::siginfo_consts::SI_TIMER;
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::test_::unittests::copies::lib::__algorithm::find_if::find_if_OldSignalHandler_ptr_Lambda;
use crate::test_::unittests::copies::lib::__algorithm::min::min_Time;
use crate::test_::unittests::copies::lib::__algorithm::shuffle::{shuffle_07aa, shuffle_105e, shuffle_efdf};
use crate::test_::unittests::copies::lib::__functional::bind_front::{
    bind_front_member_FuzzTestFuzzerImpl_ptr, bind_front_member_Watchdog_ptr,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef_fn;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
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
use crate::test_::unittests::copies::lib::tuple::__tuple_impl_ca8d;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::bazel::VerifyBazelHasEnoughTimeToRunTest;
use crate::third_party::fuzztest::src::common::crashing_input_filename::{InputFileComponents, ParseCrashingInputFilename};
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

pub static kTrimIndicator: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c" ...<value too long>".as_ptr(),
        __size_: 20,
        _of: std::marker::PhantomData,
    });

pub static kReproducerDirName: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"fuzztest_repro".as_ptr(),
        __size_: 14,
        _of: std::marker::PhantomData,
    });

/// Returns a reproduction command for replaying
/// `configuration.crashing_input_to_reproduce` or `reproducer_path` from a
/// command line, using the `configuration.reproduction_command_template`.
pub unsafe fn GetReproductionCommand(
    ret: *mut basic_string<i8>,
    configuration: *const Configuration,
    reproducer_path: basic_string_view<i8, char_traits_i8>,
    test_name: basic_string_view<i8, char_traits_i8>,
) {
    let is_reproducer_in_corpus_db = !configuration.is_null()
        && optional_string::__Cr_to_bool_const_a5a8d(&raw const (*configuration).crashing_input_to_reproduce);
    {
        rt::temp!(t_1, LogMessageFatal);
        if !(!reproducer_path.empty() || is_reproducer_in_corpus_db) {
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
        || !optional_string::__Cr_to_bool_const_a5a8d(&raw const (*configuration).reproduction_command_template)
    {
        let reproducer: basic_string_view<i8, char_traits_i8> = if is_reproducer_in_corpus_db {
            <basic_string<i8>>::to_string_view(optional_string::__Cr_op_deref_const_09ebd(
                &raw const (*configuration).crashing_input_to_reproduce,
            ))
        } else {
            reproducer_path
        };
        StrFormat_string_view_string_view(ret, &str_format_internal_FormatSpecTemplate_9b98b::<524292, 524292>::new(c"Replay by adding:\n\n--test_filter=%s --test_env=FUZZTEST_REPLAY=%s\n\nafter `bazel test` in your original invocation.\n".as_ptr()), &raw const test_name, &raw const reproducer);
        return;
    }
    rt::local!(command_template, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
        command_template,
        optional_string::__Cr_op_deref_const_09ebd(&raw const (*configuration).reproduction_command_template),
    );
    let _command_template = rt::guard(command_template);
    {
        rt::temp!(t_2, LogMessageFatal);
        if !StrContains_string_view(<basic_string<i8>>::to_string_view(command_template), *kTestFilterPlaceholder.p()) {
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
        if !StrContains_string_view(<basic_string<i8>>::to_string_view(command_template), *kExtraArgsPlaceholder.p()) {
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
        let mut corpus_db = <basic_string<i8>>::to_string_view(&raw const (*configuration).corpus_database);
        let test_srcdir = NullSafeStringView(getenv(c"TEST_SRCDIR".as_ptr()));
        if !test_srcdir.empty() {
            rt::local!(prefix, basic_string<i8>);
            StrCat(prefix, &AlphaNum::new_string_view(test_srcdir), &AlphaNum::new(c"/".as_ptr()));
            let _prefix = rt::guard(prefix);
            ConsumePrefix(&raw mut corpus_db, <basic_string<i8>>::to_string_view(prefix));
        }
        rt::local!(extra_args, vector_string);
        {
            rt::temp!(t_4, [basic_string<i8>; 1]);
            let a_5 = t_4.p() as *mut basic_string<i8>;
            let t_6 = AlphaNum::new(c"--test_arg=--".as_ptr());
            let t_7 = AlphaNum::new(rt::EMPTY.as_ptr());
            let t_8 = AlphaNum::new(c"corpus_database=".as_ptr());
            let t_9 = AlphaNum::new_string_view(corpus_db);
            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                a_5,
                &raw const t_6,
                &raw const t_7,
                &raw const t_8,
                &raw const t_9,
            );
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                extra_args,
                initializer_list::<basic_string<i8>> { __begin_: t_4.live() as *const basic_string<i8>, __size_: 1 },
            );
        }
        let _extra_args = rt::guard(extra_args);
        rt::local!(test_filter, StatusOr<basic_string<i8>>);
        RegressionTestNameForCrashingInput(
            test_filter,
            test_name,
            <basic_string<i8>>::to_string_view(optional_string::__Cr_op_deref_const_09ebd(
                &raw const (*configuration).crashing_input_to_reproduce,
            )),
        );
        let _test_filter = rt::guard(test_filter);
        {
            rt::temp!(t_10, LogMessageFatal);
            if !<StatusOr<basic_string<i8>>>::absl_ok_const_2a577(test_filter) {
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
            rt::temp!(t_11, basic_string<i8>);
            StrReplaceAll(
                ret,
                <basic_string<i8>>::to_string_view(command_template),
                initializer_list::<pair_string_view_string_view> {
                    __begin_: &[
                        pair_string_view_string_view::new_string_view_ref_string_ref_0(
                            *kTestFilterPlaceholder.p(),
                            OperatorBase::<basic_string<i8>>::op_deref_const(
                                test_filter as *const OperatorBase<basic_string<i8>>,
                            ),
                        ),
                        pair_string_view_string_view::new_string_view_ref_string_0(*kExtraArgsPlaceholder.p(), {
                            StrJoin_vector_string(
                                t_11.p(),
                                extra_args,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c" ".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                },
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
            rt::temp!(t_12, basic_string<i8>);
            StrReplaceAll(
                ret,
                <basic_string<i8>>::to_string_view(command_template),
                initializer_list::<pair_string_view_string_view> {
                    __begin_: &[
                        pair_string_view_string_view::__Cr_new_T_T_155_a811d(*kTestFilterPlaceholder.p(), test_name),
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
    test_name: basic_string_view<i8, char_traits_i8>,
    reproducer_path: basic_string_view<i8, char_traits_i8>,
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

pub unsafe fn GetSeparator() -> basic_string_view<i8, char_traits_i8> {
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"\n=================================================================\n".as_ptr(),
        __size_: 67,
        _of: std::marker::PhantomData,
    }
}

pub unsafe fn GetReproducerOutputLocation(ret: *mut ReproducerOutputLocation) {
    let mut env = NullSafeStringView(getenv(c"FUZZTEST_REPRODUCERS_OUT_DIR".as_ptr()));
    if !env.empty() {
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*ret).dir_path, env, rt::zeroed!(allocator<i8>));
        (*ret).type_ = reproducer_output_location_type::kUserSpecified;
        return;
    }
    env = NullSafeStringView(getenv(c"TEST_UNDECLARED_OUTPUTS_DIR".as_ptr()));
    if !env.empty() {
        let mut path = rt::room!(path);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, path);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, path);
            path::ctor_string_ref(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_string_view_0(t_2.p(), env, rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                path::auto_format,
            );
            op_div(&raw mut path, t_1.live(), {
                path::ctor_string_ref(
                    t_3.p(),
                    {
                        <basic_string<i8>>::ctor_string_view_0(
                            t_4.p(),
                            *kReproducerDirName.p(),
                            rt::zeroed!(allocator<i8>),
                        );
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
    <basic_string<i8>>::ctor_0(&raw mut (*ret).dir_path, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    (*ret).type_ = reproducer_output_location_type::kUnspecified;
}

pub unsafe fn PrintReproducerIfRequested(
    out: FormatRawSink,
    test: *const FuzzTest,
    configuration: *const Configuration,
    reproducer_path: *mut basic_string<i8>,
) {
    let is_reproducer_in_corpus_db = !configuration.is_null()
        && optional_string::__Cr_to_bool_const_a5a8d(&raw const (*configuration).crashing_input_to_reproduce);
    if !is_reproducer_in_corpus_db {
        if <basic_string<i8>>::__Cr_empty_const_672c8(reproducer_path) {
            return;
        }
    }
    if !configuration.is_null()
        && optional_string::__Cr_to_bool_const_a5a8d(&raw const (*configuration).reproduction_command_template)
    {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s=== Reproduction command\n\n".as_ptr()),
            &GetSeparator(),
        );
    } else {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s=== Reproducer\n\n".as_ptr()),
            &GetSeparator(),
        );
    }
    rt::local!(test_name, basic_string<i8>);
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
        test_name,
        &AlphaNum::new_allocator_i8(FuzzTest::suite_name(test)),
        &AlphaNum::new(c".".as_ptr()),
        &AlphaNum::new_allocator_i8(FuzzTest::test_name(test)),
    );
    let _test_name = rt::guard(test_name);
    if !is_reproducer_in_corpus_db {
        rt::local!(out_location, ReproducerOutputLocation);
        GetReproducerOutputLocation(out_location);
        let _out_location = rt::guard(out_location);
        match (*out_location).type_ {
            reproducer_output_location_type::kUserSpecified => {
                Format_string(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                        c"Reproducer file was dumped at:\n%s\n".as_ptr(),
                    ),
                    reproducer_path,
                );
            }
            reproducer_output_location_type::kTestUndeclaredOutputs => {
                PrintReproductionInstructionsForUndeclaredOutputs(
                    out,
                    <basic_string<i8>>::to_string_view(test_name),
                    <basic_string<i8>>::to_string_view(reproducer_path),
                );
                {
                    let mut t_2 = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    rt::temp!(t_1, basic_string<i8>);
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
                            t_5 = AlphaNum::new_string_view(Basename(<basic_string<i8>>::to_string_view(
                                reproducer_path,
                            )));
                            &raw const t_5
                        },
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(reproducer_path, t_1.live());
                }
            }
            _ => {
                rt::temp!(t_6, LogMessageFatal);
                ctor_i8_ptr_i32(t_6.p(), c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(), 223);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<78>(
                    LogMessage::InternalStream(t_6.live() as *mut LogMessage),
                    c"unsupported reproducer output location type to print reproduction command for".as_ptr()
                        as *const [i8; 78],
                ));
            }
        }
    }
    {
        rt::temp!(t_7, basic_string<i8>);
        Format_string(out, &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s\n\n".as_ptr()), {
            GetReproductionCommand(
                t_7.p(),
                configuration,
                <basic_string<i8>>::to_string_view(reproducer_path),
                <basic_string<i8>>::to_string_view(test_name),
            );
            t_7.live()
        });
    }
}

pub static crash_handler_hook: rt::Global<Option<unsafe fn()>> = rt::Global::zeroed();

impl Runtime {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).external_failure_was_detected_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).should_terminate_on_non_fatal_failure_ = true;
        (*this).skipping_requested_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).termination_requested_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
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
        (*this).crash_type_ = optional_string::__Cr_new_5e35f();
        FuzzTestSetSanitizerErrorSummaryCallback(Runtime_ctor_Lambda_236::to_fn(&Runtime_ctor_Lambda_236 {
            _empty: 0,
        }));
        let crash_metadata_path = getenv(c"FUZZTEST_CRASH_METADATA_PATH".as_ptr()) as *const i8;
        if !crash_metadata_path.is_null() {
            // stack_frames
            {
                let mut t_2 = rt::room!(Runtime_ctor_Lambda_244);
                rt::temp!(t_1, AnyInvocable<Impl<CoreImpl_0_void_ce91>>);
                AnyInvocable::<Impl<CoreImpl_0_void_ce91>>::absl_ctor_Lambda_void_Lambda_ref_196_8767f(t_1.p(), {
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
            rt::temp!(t_1, basic_string<i8>);
            Runtime::SetCrashTypeIfUnset(Runtime::instance(), {
                <basic_string<i8>>::ctor_i8_ptr(t_1.p(), crash_type_data, crash_type_size, rt::zeroed!(allocator<i8>));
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
    pub unsafe fn call(
        this: *const Self,
        crash_type: basic_string_view<i8, char_traits_i8>,
        p2: Span<basic_string<i8>>,
    ) {
        WriteFile(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*this).crash_metadata_path),
            crash_type,
        );
    }
}

impl Runtime {
    /// Returns the file path of the reproducer.
    /// Returns empty string if no reproducer file is dumped.
    /// TODO(lszekeres): Return absl::StatusOr when WriteDataToDir returns StatusOr.
    pub unsafe fn DumpReproducer(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(out_location, ReproducerOutputLocation);
        GetReproducerOutputLocation(out_location);
        let _out_location = rt::guard(out_location);
        if (*out_location).type_ == reproducer_output_location_type::kUnspecified {
            FPrintF(
                GetStderr(),
                &FormatSpecTemplate::new(
                    c"[.] No reproducer output location specified - not writing the reproducer file.\n".as_ptr(),
                ),
            );
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if (*out_location).type_ == reproducer_output_location_type::kReportToController {
            FPrintF(
                GetStderr(),
                &FormatSpecTemplate::new(
                    c"[.] Reproducer will be reported to the FuzzTest controller - not writing the reproducer file.\n"
                        .as_ptr(),
                ),
            );
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*out_location).dir_path) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    267,
                    c"!out_location.dir_path.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<78>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Reproducer output directory must not be empty if not reporting to controller.".as_ptr()
                        as *const [i8; 78],
                ));
            }
        }
        rt::local!(content, basic_string<i8>);
        {
            rt::temp!(t_2, IRObject);
            UntypedDomain::SerializeCorpus(
                t_2.p(),
                (*(*this).current_args_).domain,
                (*(*this).current_args_).corpus_value,
            );
            SerializeIRObject(content, t_2.live(), true);
        }
        let _content = rt::guard(content);
        WriteDataToDir(
            ret,
            <basic_string<i8>>::to_string_view(content),
            <basic_string<i8>>::to_string_view(&raw const (*out_location).dir_path),
        );
        let _path = rt::guard(ret);
        if <basic_string<i8>>::__Cr_empty_const_672c8(ret) {
            FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Failed to write reproducer file!\n".as_ptr()));
        }
        core::mem::forget(_path);
    }

    pub unsafe fn PrintFinalStats(this: *const Self, out: FormatRawSink) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s=== Fuzzing stats\n\n".as_ptr()),
            &GetSeparator(),
        );
        let fuzzing_time = op_sub(rt::known((*this).clock_fn_)(), (*(*this).stats_).start_time);
        {
            rt::temp!(t_1, basic_string<i8>);
            Format_string(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"Elapsed time: %s\n".as_ptr()),
                {
                    FormatDuration(t_1.p(), fuzzing_time);
                    t_1.live()
                },
            );
        }
        Format_usize(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"Total runs: %d\n".as_ptr()),
            &raw const (*(*this).stats_).runs,
        );
        Format_usize(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"Edges covered: %d\n".as_ptr()),
            &raw const (*(*this).stats_).edges_covered,
        );
        Format_usize(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"Total edges: %d\n".as_ptr()),
            &raw const (*(*this).stats_).total_edges,
        );
        Format_usize(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"Corpus size: %d\n".as_ptr()),
            &raw const (*(*this).stats_).useful_inputs,
        );
        Format_usize(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"Max stack used: %d\n".as_ptr()),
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
        let mut begin_1 = vector_AnyInvocable_fn::begin_const(&raw const (*this).crash_metadata_listeners_);
        let end_1 = vector_AnyInvocable_fn::end_const(&raw const (*this).crash_metadata_listeners_);
        while !__Cr_op_eq_T_T_1f82b::<AnyInvocable<Impl<CoreImpl_0_void_ce91>>>(begin_1, end_1) {
            {
                let listener = FunctionRef_fn::new_AnyInvocable_fn_void(begin_1.op_deref());
                rt::local!(final_crash_type, basic_string<i8>);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StrCat(
                        final_crash_type,
                        &AlphaNum::new(if (*this).current_args_.is_null() {
                            c"SETUP FAILURE: ".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }),
                        &AlphaNum::new_allocator_i8({
                            optional_string::__Cr_value_or_i8_array_ref_i8_array_ref_const_557_0e1a9(
                                t_1.p(),
                                &raw const (*this).crash_type_,
                                c"Generic crash".as_ptr() as *const [i8; 14],
                            );
                            t_1.live()
                        }),
                    );
                }
                let _final_crash_type = rt::guard(final_crash_type);
                listener.base.call_T_T_const(
                    <basic_string<i8>>::to_string_view(final_crash_type),
                    <Span<basic_string<i8>>>::absl_new_a6873(),
                );
            }
            __wrap_iter_const_AnyInvocable_fn_ptr::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        if Self::run_mode(this) != run_mode::kUnitTest {
            Self::PrintFinalStats(this, out);
        }
        if !(*this).current_args_.is_null() {
            Format_string_view(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s=== BUG FOUND!\n\n".as_ptr()),
                &GetSeparator(),
            );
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
            // element_formatter=
            GenericPrinter::PrintFormattedAggregateValue(
                &raw const printer,
                (*(*this).current_args_).corpus_value,
                out,
                print_mode::kHumanReadable,
                /* prefix= */
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"The test fails with input:".as_ptr(),
                    __size_: 26,
                    _of: std::marker::PhantomData,
                },
                /* suffix= */
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"\n".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_1770d(
                    &mut Runtime_PrintReport_Lambda_327 { _empty: 0 },
                ),
            );
            // There doesn't seem to be a good way to generate a reproducer test when
            // the test uses a fixture (see b/241271658).
            if !FuzzTest::uses_fixture((*this).current_test_) {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                        c"%s=== Regression test draft\n\n".as_ptr(),
                    ),
                    &GetSeparator(),
                );
                Format_string_string(
                    out,
                    &str_format_internal_FormatSpecTemplate_9b98b::<524292, 524292>::new(
                        c"TEST(%1$s, %2$sRegression) {\n  %2$s(\n".as_ptr(),
                    ),
                    FuzzTest::suite_name((*this).current_test_),
                    FuzzTest::test_name((*this).current_test_),
                );
                // element_formatter=
                GenericPrinter::PrintFormattedAggregateValue(
                    &raw const printer,
                    (*(*this).current_args_).corpus_value,
                    out,
                    print_mode::kSourceCode,
                    /* prefix= */
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    /* suffix= */
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_ef834(
                        &mut Runtime_PrintReport_Lambda_345 { _empty: 0 },
                    ),
                );
                Format(out, &FormatSpecTemplate::new(c"\n  );\n".as_ptr()));
                Format(out, &FormatSpecTemplate::new(c"}\n".as_ptr()));
                Format(out, &FormatSpecTemplate::new(c"\nPlease note that the code generated above is best effort and is intended\nto be used as a draft regression test.\nFor reproducing findings please rely on file based reproduction.\n".as_ptr()));
            }
            rt::local!(reproducer_path, basic_string<i8>);
            Self::DumpReproducer(reproducer_path, this);
            let _reproducer_path = rt::guard(reproducer_path);
            {
                rt::temp!(t_2, basic_string<i8>);
                PrintReproducerIfRequested(out, (*this).current_test_, (*this).current_configuration_, {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), reproducer_path);
                    t_2.live()
                });
            }
        } else {
            Format_string_view(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s=== SETUP FAILURE!\n\n".as_ptr()),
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
            if !rt::load_volatile::<*const basic_string<i8>>(test_abort_message.p()).is_null() {
                Format_string(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
                    rt::load_volatile::<*const basic_string<i8>>(test_abort_message.p()),
                );
            }
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &GetSeparator(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_PrintReport_Lambda_327 {
    pub _empty: u8,
}

impl Runtime_PrintReport_Lambda_327 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        let trim = element.size() > kValueMaxPrintLength;
        Format_usize_string_view_string_view(
            out,
            &FormatSpecTemplate_655355_524292_524292::new(c"\nargument %d: %s%s".as_ptr()),
            &raw const idx,
            &if trim { element.__Cr_substr_usize_usize_const_620df(0, kValueMaxPrintLength) } else { element },
            &if trim {
                *kTrimIndicator.p()
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                }
            },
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
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx != 0 {
            Format(out, &FormatSpecTemplate::new(c",\n".as_ptr()));
        }
        let trim = element.size() > kValueMaxPrintLength;
        Format_string_view_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_9b98b::<524292, 524292>::new(c"    %s%s".as_ptr()),
            &if trim { element.__Cr_substr_usize_usize_const_620df(0, kValueMaxPrintLength) } else { element },
            &if trim {
                *kTrimIndicator.p()
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                }
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_Watchdog {
    pub watchdog_thread_started_: __Cr_atomic_d82f7<bool>,
    pub stop_requested_: __Cr_atomic_d82f7<bool>,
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
        (*this).watchdog_thread_started_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).stop_requested_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).watchdog_thread_ = thread::new();
        (*this).runtime_ = runtime;
        {
            let mut t_2 = rt::room!(rt::MemberFn);
            let mut t_3 = rt::room!(__bind_front_t<*mut Self, __tuple_impl_ca8d>);
            rt::temp!(t_1, thread);
            thread::ctor_aed3(t_1.p(), {
                t_2 = rt::MemberFn::new(Self::WatchdogLoop as unsafe fn(*mut Self));
                t_3 = bind_front_member_Watchdog_ptr(&raw mut t_2, this);
                &raw mut t_3
            });
            thread::op_assign(&raw mut (*this).watchdog_thread_, t_1.live());
        }
        while !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*this).watchdog_thread_started_.base) {
            yield_();
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*this).stop_requested_, true);
        join(&raw mut (*this).watchdog_thread_);
        __Cr_dtor_c8e9a(&raw mut (*this).watchdog_thread_);
    }

    #[inline]
    pub unsafe fn WatchdogLoop(this: *mut Self) {
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*this).watchdog_thread_started_, true);
        while !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*this).stop_requested_.base) {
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
    /// Returns a watchdog that periodically checks the time and memory limits in a
    /// separate thread. The watchdog handles the logic of starting and joining the
    /// thread. The runtime must outlive the watchdog.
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
    /// Checks time and memory limits. Aborts the process if any limit is exceeded.
    pub unsafe fn CheckWatchdogLimits(this: *mut Self) {
        // Centipede runner has its own watchdog.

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
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                FPrintF_string_string(
                    GetStderr(),
                    &str_format_internal_FormatSpecTemplate_9b98b::<524292, 524292>::new(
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
                );
            }
            (*this).watchdog_limit_exceeded_ = true;
            Runtime_Spinlock::Unlock(&raw mut (*this).watchdog_spinlock_);
            abort();
        }
        let rss_usage = GetPeakRSSBytes();
        if (*(*this).current_configuration_).rss_limit > 0 && rss_usage > (*(*this).current_configuration_).rss_limit {
            FPrintF_usize_usize(
                GetStderr(),
                &str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(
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

    /// Sets the current test and configuration.
    /// REQUIRES: Before passing null arguments, the reporter must be disabled by
    /// calling `DisableReporter()`.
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
            rt::local!(has_enough_time, Status);
            VerifyBazelHasEnoughTimeToRunTest(
                has_enough_time,
                (*this).creation_time_,
                test_time_limit,
                (*this).test_counter_ as i32,
                vector_string::size(&raw const (*configuration).fuzz_tests) as i32,
            );
            let _has_enough_time = rt::guard(has_enough_time);
            {
                rt::temp!(t_2, LogMessageFatal);
                rt::temp!(t_3, basic_string<i8>);
                if !Status::ok(has_enough_time) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        497,
                        c"has_enough_time.ok()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                        LogMessage::op_shl_i8_array_ref::<3>(
                            LogMessage::op_shl_Duration(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    op_shl(
                                        LogMessage::op_shl_i8_array_ref::<43>(
                                            LogMessage::op_shl_i8_array_ref::<40>(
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
                        has_enough_time,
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

/// Returns true if FuzzTest should not install its handler for `signame` (e.g.
/// "SIGSEGV"), as requested by the comma-separated list of signal names in the
/// FUZZTEST_DISABLE_SIGNAL_HANDLERS environment variable. This is useful for
/// targets that install their own handlers for signals they expect and recover
/// from.
///
/// This only covers FuzzTest's runtime and Centipede controller handlers and not
/// the Centipede fork server handlers.
pub unsafe fn IsSignalHandlerDisabled(signame: basic_string_view<i8, char_traits_i8>) -> bool {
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
    pub signame: basic_string_view<i8, char_traits_i8>,
    pub action: sigaction,
}

pub static signal_out: rt::Global<*mut _IO_FILE> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILESink {
    pub _empty: u8,
}

#[inline]
pub unsafe fn AbslFormatFlush(p1: *mut FILESink, v: basic_string_view<i8, char_traits_i8>) {
    rt::fprintf(*signal_out.p(), c"%.*s".as_ptr(), rt::va!(v.size() as i32, v.data()));
    fflush(*signal_out.p());
}

pub static signal_out_sink: rt::Global<FILESink> = rt::Global::zeroed();

pub static crash_handlers: rt::Global<[OldSignalHandler; 6]> = rt::Global::new([
    OldSignalHandler {
        signum: 4,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGILL".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 8,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGFPE".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 11,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGSEGV".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 7,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGBUS".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 5,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGTRAP".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 6,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGABRT".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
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
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGHUP".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 2,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGINT".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: sigaction_Union { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 15,
        signame: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SIGTERM".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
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
        __Cr_begin_T_23_a9371::<OldSignalHandler, 6>(crash_handlers.p()),
        __Cr_end_T_28_6c3bd::<OldSignalHandler, 6>(crash_handlers.p()),
        HandleCrash_Lambda { signum },
    );
    if it == __Cr_end_T_28_6c3bd::<OldSignalHandler, 6>(crash_handlers.p()) {
        // signum should never be SIGABRT at this point, but branching on it for
        // sanity.
        Format_i32_const_i8_ptr(
            FormatRawSink::new_FILESink_void(signal_out_sink.p()),
            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 262148>::new(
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
    let runtime = Runtime::instance();
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(t_1.p(), (*it).signame, rt::zeroed!(allocator<i8>));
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
        rt::local!(set, __sigset_t);
        sigemptyset(set);
        sigaddset(set, signum);
        rt::signal(signum, None);
        pthread_sigmask(1, set, std::ptr::null_mut::<__sigset_t>());
        raise(signum);
        Format_i32(
            FormatRawSink::new_FILESink_void(signal_out_sink.p()),
            &str_format_internal_FormatSpecTemplate_19611::<655355>::new(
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
        sa_mask: __sigset_t { __val: [0; 1024 / (8 * size_of::<usize>())] },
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
            &str_format_internal_FormatSpecTemplate_19611::<262148>::new(
                c"[*] FUZZTEST_DISABLE_SIGNAL_HANDLERS=%s\n".as_ptr(),
            ),
            disabled,
        );
    }
    for h in rt::each_in(crash_handlers.p()) {
        if IsSignalHandlerDisabled((*h).signame) {
            FPrintF_string_view(
                GetStderr(),
                &str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                    c"[*] Not installing handlers for: %s\n".as_ptr(),
                ),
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
                &str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                    c"[*] Not installing handlers for: %s\n".as_ptr(),
                ),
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
    InstallUnexpectedExitHandler_Lambda::call(&InstallUnexpectedExitHandler_Lambda { _empty: 0 });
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
    /// If the crash reporter is enabled, sets the crash type to unexpected-exit
    /// and aborts the process. Otherwise, does nothing.
    pub unsafe fn HandleUnexpectedExit(this: *mut Self) {
        if !(*this).reporter_enabled_ {
            return;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"unexpected-exit".as_ptr(), rt::zeroed!(allocator<i8>));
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
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"FUZZTEST_PRNG_SEED".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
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
        (*this).corpus_ = __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::new();
        discrete_distribution::ctor(&raw mut (*this).corpus_distribution_);
        (*this).corpus_out_dir_ = basic_string_view::<i8, char_traits_i8>::new();
        Time::ctor(&raw mut (*this).stats_.start_time);
        (*this).stats_.runs = 0;
        (*this).stats_.edges_covered = 0;
        (*this).stats_.total_edges = 0;
        (*this).stats_.useful_inputs = 0;
        (*this).stats_.max_stack_used = 0;
        (*this).runs_limit_ = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        (*this).time_limit_ = InfiniteFuture();
        (*this).minimal_non_fatal_counterexample_ =
            __Cr_optional_695cf::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::__Cr_new_5e35f();
        (*this).runtime_ = Runtime::instance();
        {
            rt::temp!(t_2, LogMessageFatal);
            if op_eq::<UntypedFixtureDriver, __Cr_default_delete_b7b17<UntypedFixtureDriver>>(
                (*this).fixture_driver_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    730,
                    c"fixture_driver_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                    LogMessage::op_shl_i8_array_ref::<40>(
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
            (*this).corpus_out_dir_ =
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(corpus_out_dir_chars);
        }
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_T_494ed(
            weights,
            initializer_list::<f64> { __begin_: &[100.0f64] as *const [f64; 1] as *const f64, __size_: 1 },
        );
        let _weights = rt::guard(weights);
        {
            rt::temp!(t_3, discrete_distribution);
            discrete_distribution::ctor___wrap_iter_f64_ptr(
                t_3.p(),
                vector_f64::begin(weights),
                vector_f64::end(weights),
            );
            discrete_distribution::op_assign(&raw mut (*this).corpus_distribution_, t_3.live());
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FuzzTestFuzzerImpl_VTABLE.0.0.slots as *const rt::Table;
        Runtime::DisableReporter(Runtime::instance());
        __Cr_optional_695cf::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::__Cr_dtor_47475(
            &raw mut (*this).minimal_non_fatal_counterexample_,
        );
        discrete_distribution::dtor(&raw mut (*this).corpus_distribution_);
        __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::__Cr_dtor_9cf80(&raw mut (*this).corpus_);
        CorpusCoverage::dtor(&raw mut (*this).corpus_coverage_);
        seed_seq::dtor(&raw mut (*this).seed_sequence_);
        UntypedDomain::dtor(&raw mut (*this).params_domain_);
        unique_ptr_UntypedFixtureDriver::__Cr_dtor_5aa50(&raw mut (*this).fixture_driver_);
        FuzzTestFuzzer::dtor(this as *mut FuzzTestFuzzer);
    }

    pub unsafe fn TryParse(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        data: basic_string_view<i8, char_traits_i8>,
    ) {
        rt::local!(ir_value, __Cr_optional_695cf<IRObject, __optional_move_base_IRObject_0>);
        ParseIRObject(ir_value, data);
        let _ir_value = rt::guard(ir_value);
        if !__Cr_optional_695cf::<IRObject, __optional_move_base_IRObject_0>::__Cr_to_bool_const_a5a8d(ir_value) {
            {
                rt::temp!(t_1, Status);
                InvalidArgumentError(
                    t_1.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Unexpected file format".as_ptr(),
                        __size_: 22,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        749,
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    ),
                );
                <StatusOr<CopyableAny>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
            }
            return;
        }
        let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        UntypedDomain::ParseCorpus(
            &raw mut corpus_value,
            &raw const (*this).params_domain_,
            __Cr_optional_695cf::<IRObject, __optional_move_base_IRObject_0>::__Cr_op_deref_6c06b(ir_value),
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
            &raw const corpus_value,
        ) {
            {
                rt::temp!(t_2, Status);
                InvalidArgumentError(
                    t_2.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Unexpected intermediate representation".as_ptr(),
                        __size_: 38,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        753,
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    ),
                );
                <StatusOr<CopyableAny>>::absl_ctor_Status_ref_374_99855(ret, t_2.live());
            }
            return;
        }
        let mut is_valid = rt::room!(Status);
        UntypedDomain::ValidateCorpusValue(
            &raw mut is_valid,
            &raw const (*this).params_domain_,
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _is_valid = rt::guard(&raw mut is_valid);
        if !Status::ok(&raw const is_valid) {
            {
                rt::temp!(t_3, Status);
                Prefix(
                    t_3.p(),
                    &raw const is_valid,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid corpus value".as_ptr(),
                        __size_: 20,
                        _of: std::marker::PhantomData,
                    },
                );
                <StatusOr<CopyableAny>>::absl_ctor_Status_ref_374_99855(ret, t_3.live());
            }
            return;
        }
        <StatusOr<CopyableAny>>::ctor_CopyableAny_ref_0(
            ret,
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
    }

    /// Prints a message indicating that we're replaying an input from `file_path`
    /// at `blob_idx` (if applicable) and then runs `input`.
    pub unsafe fn ReplayInput(
        this: *mut Self,
        file_path: basic_string_view<i8, char_traits_i8>,
        mut blob_idx: __Cr_optional_15d95<i32>,
        input: *const FuzzTestFuzzerImpl_Input,
    ) {
        if blob_idx.base.base.base.base.base.__Cr_has_value_const_bef97() {
            FPrintF_i32_string_view(
                GetStderr(),
                &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                    c"[.] Replaying input at index %d in %s\n".as_ptr(),
                ),
                __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut blob_idx),
                &raw const file_path,
            );
        } else {
            FPrintF_string_view(
                GetStderr(),
                &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"[.] Replaying %s\n".as_ptr()),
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
                Self::ReplayInput_plain
                    as unsafe fn(
                        *mut Self,
                        basic_string_view<i8, char_traits_i8>,
                        usize,
                        *const FuzzTestFuzzerImpl_Input,
                    ),
            ),
            this,
        );
        {
            rt::local!(file_paths, __Cr_optional_695cf<vector_string, __optional_move_base_vector_string_0>);
            Self::GetFilesToReplay(file_paths, this);
            let _file_paths = rt::guard(file_paths);
            if __Cr_optional_695cf::<vector_string, __optional_move_base_vector_string_0>::__Cr_to_bool_const_a5a8d(
                file_paths,
            ) {
                Self::ForEachInput(
                    this,
                    <Span<basic_string<i8>>>::new_T_247(__Cr_optional_695cf::<
                        vector_string,
                        __optional_move_base_vector_string_0,
                    >::__Cr_op_deref_const_09ebd(file_paths)),
                    absl_FunctionRef_fn_1218e::new_50a3(&raw mut replay_input),
                    InfiniteDuration(),
                );
                return true;
            }
        }
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*configuration).crashing_input_to_reproduce.base.base.base.base.base,
        ) {
            __Cr_function_fn_d0930::call(&raw const (*configuration).preprocess_crash_reproducing);
            {
                rt::temp!(t_1, [basic_string<i8>; 1]);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                    t_1.p() as *mut basic_string<i8>,
                    optional_string::__Cr_op_deref_const_09ebd(&raw const (*configuration).crashing_input_to_reproduce),
                );
                Self::ForEachInput(
                    this,
                    <Span<basic_string<i8>>>::new_T_302(initializer_list::<basic_string<i8>> {
                        __begin_: t_1.live() as *const basic_string<i8>,
                        __size_: 1,
                    }),
                    absl_FunctionRef_fn_1218e::new_50a3(&raw mut replay_input),
                    InfiniteDuration(),
                );
            }
            return true;
        }
        {
            rt::local!(to_minimize, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Self::ReadReproducerToMinimize(to_minimize, this);
            let _to_minimize = rt::guard(to_minimize);
            if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                to_minimize,
            ) {
                FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Looking for smaller mutations indefinitely: please terminate the process manually (Ctrl-C) after some time.\n".as_ptr()));
                rt::local!(prng, mt19937);
                mt19937::ctor_seed_seq_0(prng, &raw mut (*this).seed_sequence_);
                rt::local!(original_serialized, basic_string<i8>);
                {
                    rt::temp!(t_3, IRObject);
                    UntypedDomain::SerializeCorpus(t_3.p(), &raw const (*this).params_domain_, __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_const_09ebd(to_minimize));
                    SerializeIRObject(original_serialized, t_3.live(), true);
                }
                let _original_serialized = rt::guard(original_serialized);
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
                    let mut copy = CopyableAny::internal_new_CopyableAny_ref_11b81(__Cr_optional_695cf::<
                        CopyableAny,
                        __optional_move_base_CopyableAny_0,
                    >::__Cr_op_deref_const_09ebd(
                        to_minimize
                    ));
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
                        rt::temp!(t_4, basic_string<i8>);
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
                        op_eq_i8_char_traits_i8_allocator_i8_string_ref(t_4.live(), original_serialized)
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
                // Exit code termination.
                exit(130);
            }
        }
        false
    }

    pub unsafe fn GetFilesToReplay(
        ret: *mut __Cr_optional_695cf<vector_string, __optional_move_base_vector_string_0>,
        this: *mut Self,
    ) {
        let file_or_dir = NullSafeStringView(getenv(c"FUZZTEST_REPLAY".as_ptr()));
        if file_or_dir.empty() {
            *ret = __Cr_optional_695cf::<vector_string, __optional_move_base_vector_string_0>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        // Try as a directory path first.
        rt::local!(files, vector_string);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), file_or_dir, rt::zeroed!(allocator<i8>));
            ListDirectory(files, <basic_string<i8>>::to_string_view(t_1.live()));
        }
        let _files = rt::guard(files);
        // If not, consider it a file path.
        if vector_string::empty(files) {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(t_2.p(), file_or_dir, rt::zeroed!(allocator<i8>));
                vector_string::__Cr_push_back_string_ref_206d1(files, t_2.live());
            }
        }
        sort___wrap_iter_string_ptr(vector_string::begin(files), vector_string::end(files));
        *ret = __Cr_optional_695cf::<vector_string, __optional_move_base_vector_string_0>::__Cr_new_T_389_1142f(files);
    }

    pub unsafe fn ReadReproducerToMinimize(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *mut Self,
    ) {
        let mut file = NullSafeStringView(getenv(c"FUZZTEST_MINIMIZE_REPRODUCER".as_ptr()));
        if file.empty() {
            *ret = __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        FPrintF_string_view(
            GetStderr(),
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"[*] Minimizing reproducer: %s\n".as_ptr()),
            &raw const file,
        );
        let mut reproducer = __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_new_5e35f();
        let _reproducer = rt::guard(&raw mut reproducer);
        {
            rt::temp!(t_1, [basic_string<i8>; 1]);
            <basic_string<i8>>::ctor_string_view_0(t_1.p() as *mut basic_string<i8>, file, rt::zeroed!(allocator<i8>));
            Self::ForEachInput(
                this,
                <Span<basic_string<i8>>>::new_T_302(initializer_list::<basic_string<i8>> {
                    __begin_: t_1.live() as *const basic_string<i8>,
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
            if !__optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(
                &raw const reproducer.base.base.base.base.base,
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_3.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    864,
                    c"reproducer.has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<31>(
                    LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                    c"Failed to read minimizer file!".as_ptr() as *const [i8; 31],
                ));
            }
        }
        *ret = __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::new_CopyableAny_ref_0(
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut reproducer,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda {
    pub reproducer: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    pub file: *mut basic_string_view<i8, char_traits_i8>,
}

impl FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: __Cr_optional_15d95<i32>,
        input: *mut FuzzTestFuzzerImpl_Input,
    ) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if __optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(
                &raw const (*(*this).reproducer).base.base.base.base.base,
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    860,
                    c"!reproducer.has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                    LogMessage::op_shl_i8_array_ref::<26>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Multiple inputs found in ".as_ptr() as *const [i8; 26],
                    ),
                    *(*this).file,
                ));
            }
        }
        __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::op_assign_CopyableAny_0(
            (*this).reproducer,
            &raw mut (*input).args,
        );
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
        let mut mutations_at_once = Poisson_i32_BitGenRef_ref(&raw mut prng, 1.0).wrapping_add(1);
        while mutations_at_once > 0 {
            UntypedDomain::Mutate(
                &raw mut (*this).params_domain_,
                &raw mut (*input).args,
                prng,
                metadata,
                /* only_shrink= */ false,
            );
            mutations_at_once = mutations_at_once.wrapping_sub(1);
        }
    }

    pub unsafe fn UpdateCorpusDistribution(this: *mut Self) {
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_usize_748cc(
            weights,
            __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::size(&raw const (*this).corpus_),
        );
        let _weights = rt::guard(weights);
        let mut average_time = ZeroDuration();
        let mut begin_1 =
            __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::__Cr_begin_a401d::<12>(&raw mut (*this).corpus_);
        let end_1 = __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::__Cr_end_062c3::<12>(&raw mut (*this).corpus_);
        while !__Cr_op_eq_T_T_4611b::<FuzzTestFuzzerImpl_Input>(begin_1, end_1) {
            let mut i = begin_1.op_deref() as *const FuzzTestFuzzerImpl_Input;
            op_add_assign(&raw mut average_time, (*i).run_time);
            __deque_iterator_Input_Input_ptr_e4fd::__Cr_op_inc_f0405::<12>(&raw mut begin_1);
        }
        Duration::op_div_assign_usize_0(
            &raw mut average_time,
            __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::size(&raw const (*this).corpus_),
        );
        // Prefer faster inputs than slower inputs, the maximum bias
        // is 30x. These weights are dynamic and won't make slow-but-interesting
        // inputs neglected: As more and more "slow but touched new coverage"
        // inputs come in, the average execution time will be larger and slow input
        // will get higher weights.
        let mut i: usize = 0;
        while i < __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::size(&raw const (*this).corpus_) {
            *vector_f64::op_index(weights, i) = 1e02;
            if op_gt_Duration(
                (*__Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*this).corpus_, i)).run_time,
                op_mul_i32(average_time, 10),
            ) {
                *vector_f64::op_index(weights, i) = 1e01;
            } else if op_gt_Duration(
                (*__Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*this).corpus_, i)).run_time,
                op_mul_i32(average_time, 4),
            ) {
                *vector_f64::op_index(weights, i) = 25.0;
            } else if op_gt_Duration(
                (*__Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*this).corpus_, i)).run_time,
                op_mul_i32(average_time, 2),
            ) {
                *vector_f64::op_index(weights, i) = 5e01;
            } else if op_gt_Duration(
                op_mul_i32(
                    (*__Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*this).corpus_, i))
                        .run_time,
                    3,
                ),
                op_mul_i32(average_time, 4),
            ) {
                *vector_f64::op_index(weights, i) = 75.0;
            } else if op_lt_Duration(
                op_mul_i32(
                    (*__Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*this).corpus_, i))
                        .run_time,
                    4,
                ),
                average_time,
            ) {
                *vector_f64::op_index(weights, i) = 3e02;
            } else if op_lt_Duration(
                op_mul_i32(
                    (*__Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*this).corpus_, i))
                        .run_time,
                    3,
                ),
                average_time,
            ) {
                *vector_f64::op_index(weights, i) = 2e02;
            } else if op_lt_Duration(
                op_mul_i32(
                    (*__Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*this).corpus_, i))
                        .run_time,
                    2,
                ),
                average_time,
            ) {
                *vector_f64::op_index(weights, i) = 1.5e02;
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_1, discrete_distribution);
            discrete_distribution::ctor___wrap_iter_f64_ptr(
                t_1.p(),
                vector_f64::begin(weights),
                vector_f64::end(weights),
            );
            discrete_distribution::op_assign(&raw mut (*this).corpus_distribution_, t_1.live());
        }
    }

    /// Runs on `sample` and returns new coverage and run time. If there's new
    /// coverage, outputs updated runtime stats. Additionally, if `write_to_file`
    /// is true, tries to write the sample to a file.
    pub unsafe fn TrySample(
        this: *mut Self,
        sample: *const FuzzTestFuzzerImpl_Input,
        write_to_file: bool,
    ) -> FuzzTestFuzzerImpl_RunResult {
        let run_result = Self::RunOneInput(this, sample);
        if Runtime::external_failure_detected((*this).runtime_) {
            // We detected a non fatal failure. Record it separately to minimize it
            // locally.
            __Cr_optional_695cf::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::op_assign_Input_ref_0(
                &raw mut (*this).minimal_non_fatal_counterexample_,
                sample,
            );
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
            rt::temp!(t_1, basic_string<i8>);
            FPrintF_usize_usize_3eb7(GetStderr(), &FormatSpecTemplate_655355_655355_7cc7::new(c"[*] Corpus size: %5d | Edges covered: %6d | Fuzzing time: %16s | Total runs:  %1.2e | Runs/secs: %5d | Max stack usage: %8d\n".as_ptr()), &raw const (*this).stats_.useful_inputs, &raw const (*this).stats_.edges_covered, {
                FormatDuration(t_1.p(), fuzzing_time);
                t_1.live()
            }, &raw const (*this).stats_.runs, &raw const runs_per_sec, &raw const (*this).stats_.max_stack_used);
        }
        run_result
    }

    /// Runs on `sample` and records it into the in-memory corpus if it finds new
    /// coverage. If `write_to_file` is set, tries to write the corpus data to a
    /// file when recording it. Updates the memory dictionary on new coverage, and
    /// occasionally even if there is no new coverage.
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
        __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::push_back_Input_ref(&raw mut (*this).corpus_, sample);
        Self::UpdateCorpusDistribution(this);
    }

    /// Iterates over inputs in `files` and calls `consume` on each input.
    /// `consume` is a function that takes a file path, an optional blob index in
    /// the file (for blob files with multiple blobs), and an input in the given
    /// file at the given blob index (if applicable). When `timeout` is reached
    /// before calling the `consume` on an input, the iteration stops and the rest
    /// of the inputs won't be consumed.
    pub unsafe fn ForEachInput(
        this: *mut Self,
        files: Span<basic_string<i8>>,
        consume: absl_FunctionRef_fn_1218e,
        timeout: Duration,
    ) {
        ForEachSerializedInput(
            files,
            absl_FunctionRef_fn_e1379::absl_new_Lambda_void_Lambda_ref_111_8aabb(
                &mut FuzzTestFuzzerImpl_ForEachInput_Lambda { this_: this, consume },
            ),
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
        file_path: basic_string_view<i8, char_traits_i8>,
        blob_idx: __Cr_optional_15d95<i32>,
        data: *mut basic_string<i8>,
    ) {
        rt::local!(corpus_value, StatusOr<CopyableAny>);
        FuzzTestFuzzerImpl::TryParse(corpus_value, (*this).this_, <basic_string<i8>>::to_string_view(data));
        let _corpus_value = rt::guard(corpus_value);
        if !<StatusOr<CopyableAny>>::absl_ok_const_2a577(corpus_value) {
            *ret = Status::absl_new_Status_ref_6cf16(<StatusOr<CopyableAny>>::status_const(corpus_value));
            return;
        }
        {
            rt::temp!(t_4, FuzzTestFuzzerImpl_Input);
            *t_4.p() = FuzzTestFuzzerImpl_Input {
                args: CopyableAny::internal_new_CopyableAny_ref_1c830(
                    OperatorBase::<CopyableAny>::internal_statusor_op_deref_8e5cd(
                        corpus_value as *mut OperatorBase<CopyableAny>,
                    ),
                ),
                depth: 0,
                run_time: ZeroDuration(),
            };
            let a_3 = t_4.live();
            (*this).consume.call_string_view_optional_i32_Input_const(file_path, blob_idx, a_3);
        }
        OkStatus(ret);
    }
}

impl FuzzTestFuzzerImpl {
    /// Returns true if we're in minimization mode.
    pub unsafe fn MinimizeCorpusIfInMinimizationMode(this: *mut Self, mut prng: BitGenRef) -> bool {
        let inputdir = NullSafeStringView(getenv(c"FUZZTEST_MINIMIZE_TESTSUITE_DIR".as_ptr()));
        if inputdir.empty() {
            return false;
        }
        rt::local!(files, vector_string);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), inputdir, rt::zeroed!(allocator<i8>));
            ListDirectory(files, <basic_string<i8>>::to_string_view(t_1.live()));
        }
        let _files = rt::guard(files);
        // Shuffle to potentially improve previously minimized corpus.
        shuffle_105e(vector_string::begin(files), vector_string::end(files), &raw mut prng);
        // file_path
        // blob_idx
        Self::ForEachInput(
            this,
            <Span<basic_string<i8>>>::new_T_247(files),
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
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: __Cr_optional_15d95<i32>,
        input: *mut FuzzTestFuzzerImpl_Input,
    ) {
        FuzzTestFuzzerImpl::TrySample((*this).this_, input, /* write_to_file= */ true);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn TryReadCorpusFromFiles(ret: *mut vector_Input, this: *mut Self) {
        *ret = vector_Input::new();
        let _inputs = rt::guard(ret);
        let inputdir = NullSafeStringView(getenv(c"FUZZTEST_TESTSUITE_IN_DIR".as_ptr()));
        if inputdir.empty() {
            core::mem::forget(_inputs);
            return;
        }
        rt::local!(files, vector_string);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), inputdir, rt::zeroed!(allocator<i8>));
            ListDirectory(files, <basic_string<i8>>::to_string_view(t_1.live()));
        }
        let _files = rt::guard(files);
        // file_path
        // blob_idx
        Self::ForEachInput(
            this,
            <Span<basic_string<i8>>>::new_T_247(files),
            absl_FunctionRef_fn_1218e::absl_new_Lambda_void_Lambda_ref_111_8be88(
                &mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda { inputs: ret },
            ),
            InfiniteDuration(),
        );
        core::mem::forget(_inputs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda {
    pub inputs: *mut vector_Input,
}

impl FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: __Cr_optional_15d95<i32>,
        input: *mut FuzzTestFuzzerImpl_Input,
    ) {
        vector_Input::push_back_Input_ref((*this).inputs, input);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn TryWriteCorpusFile(this: *mut Self, input: *const FuzzTestFuzzerImpl_Input) {
        if (*this).corpus_out_dir_.empty() {
            return;
        }
        if {
            rt::temp!(t_3, IRObject);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            WriteDataToDir(
                t_1.p(),
                <basic_string<i8>>::to_string_view({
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
            <basic_string<i8>>::__Cr_empty_const_672c8(t_1.live())
        } {
            FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Failed to write corpus file.\n".as_ptr()));
        }
    }

    pub unsafe fn InitializeCorpus(this: *mut Self, mut prng: BitGenRef) {
        rt::local!(inputs, vector_Input);
        Self::TryReadCorpusFromFiles(inputs, this);
        let _inputs = rt::guard(inputs);
        // Since inputs processed earlier have the adventage of increasing coverage
        // and being kept in corpus, shuffle the input order to make it fair.
        shuffle_07aa(vector_Input::begin(inputs), vector_Input::end(inputs), &raw mut prng);
        for input in rt::each(vector_Input::begin(inputs).__i_, vector_Input::end(inputs).__i_) {
            Self::TrySampleAndUpdateInMemoryCorpus(
                this,
                &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(input)).0,
                /* write_to_file= */ false,
            );
        }
        if __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::empty(&raw const (*this).corpus_) {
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
        if (*this).runs_limit_.base.base.base.base.base.__Cr_has_value_const_bef97()
            && (*this).stats_.runs >= *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut (*this).runs_limit_)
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
            rt::local!(range_1, vector_CopyableAny);
            let this_1 = (*this).fixture_driver_.op_arrow() as *const UntypedFixtureDriver;
            ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).GetSeeds)(range_1, this_1);
            let _range_1 = rt::guard(range_1);
            for seed in rt::each(vector_CopyableAny::begin(range_1).__i_, vector_CopyableAny::end(range_1).__i_) {
                // Dump the seed to the corpus so that it is present when the corpus is
                // used in minimization or coverage replay.
                // write_to_file=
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
        // file_path
        // blob_idx
        Self::ForEachInput(
            this,
            <Span<basic_string<i8>>>::new_T_247(corpus_files),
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
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: __Cr_optional_15d95<i32>,
        input: *mut FuzzTestFuzzerImpl_Input,
    ) {
        // Dump the seed to the corpus so that it is present when
        // the corpus is used in minimization or coverage replay.
        // write_to_file=
        FuzzTestFuzzerImpl::TrySampleAndUpdateInMemoryCorpus(
            (*this).this_,
            &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(input)).0,
            true,
        );
    }
}

pub unsafe fn PopulateLimits(configuration: *const Configuration, execution_coverage: *mut ExecutionCoverage) {
    // centipede_adaptor would populate the limits to Centipede.

    if !execution_coverage.is_null() {
        ExecutionCoverage::SetStackLimit(execution_coverage, (*configuration).stack_limit);
    }
}

impl FuzzTestFuzzerImpl {
    /// TODO(fniksic): Refactor to reduce code complexity and improve readability.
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
            rt::temp!(t_2, AnyInvocable<Impl_fn>);
            let this_1 = (*this).fixture_driver_.op_arrow();
            ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).RunFuzzTest)(this_1, {
                AnyInvocable::<Impl_fn>::absl_ctor_Lambda_void_Lambda_ref_196_c0fb5(t_2.p(), {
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
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    GetStderr(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                        c"[.] Skipping %s per request from the test setup.\n".as_ptr(),
                    ),
                    {
                        FuzzTest::full_name(t_1.p(), (*(*this).this_).test_);
                        t_1.live()
                    },
                );
            }
            return;
        }
        rt::local!(watchdog, Runtime_Watchdog);
        Runtime::CreateWatchdog(watchdog, (*(*this).this_).runtime_);
        let _watchdog = rt::guard(watchdog);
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
        rt::local!(corpus_database, CorpusDatabase);
        CorpusDatabase::ctor(corpus_database, (*this).configuration);
        let _corpus_database = rt::guard(corpus_database);
        let mut replay_input = bind_front_member_FuzzTestFuzzerImpl_ptr(
            &mut rt::MemberFn::new(
                FuzzTestFuzzerImpl::ReplayInput_plain
                    as unsafe fn(
                        *mut FuzzTestFuzzerImpl,
                        basic_string_view<i8, char_traits_i8>,
                        usize,
                        *const FuzzTestFuzzerImpl_Input,
                    ),
            ),
            (*this).this_,
        );
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, vector_string);
            FuzzTestFuzzerImpl::ForEachInput(
                (*this).this_,
                <Span<basic_string<i8>>>::new_T_247({
                    CorpusDatabase::GetRegressionInputs(
                        t_2.p(),
                        corpus_database,
                        <basic_string<i8>>::to_string_view({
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
        rt::local!(coverage_inputs, vector_string);
        {
            rt::temp!(t_4, basic_string<i8>);
            FuzzTest::full_name(t_4.p(), (*(*this).this_).test_);
            CorpusDatabase::GetCoverageInputsIfAny(
                coverage_inputs,
                corpus_database,
                <basic_string<i8>>::to_string_view(t_4.live()),
            );
        }
        let _coverage_inputs = rt::guard(coverage_inputs);
        // Replay a random subset of the coverage input until reach the timeout.
        rt::local!(prng, mt19937);
        mt19937::ctor_seed_seq_0(prng, &raw mut (*(*this).this_).seed_sequence_);
        shuffle_efdf(vector_string::begin(coverage_inputs), vector_string::end(coverage_inputs), prng);
        FuzzTestFuzzerImpl::ForEachInput(
            (*this).this_,
            <Span<basic_string<i8>>>::new_T_247(coverage_inputs),
            absl_FunctionRef_fn_1218e::new_50a3(&raw mut replay_input),
            Configuration::GetTimeLimitPerTest((*this).configuration),
        );
        Runtime::SetRunMode((*(*this).this_).runtime_, run_mode::kUnitTest);
        // If crashing inputs are reported, there's no need for a smoke test.
        if CorpusDatabase::use_crashing_inputs(corpus_database) {
            return;
        }
        FuzzTestFuzzerImpl::PopulateFromSeeds(
            (*this).this_,
            /* corpus_files= */ &rt::scoped(vector_string::new()).0,
        );
        let mut duration = Seconds_i32_0(1);
        let fuzz_for = NullSafeStringView(getenv(c"FUZZTEST_FUZZ_FOR".as_ptr()));
        if !fuzz_for.empty() {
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
                        LogMessage::op_shl_i8_array_ref::<47>(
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
            if i as usize % num_mutations_per_value < 100 - 1 {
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
                    CopyableAny::internal_op_assign_CopyableAny_ref_dd759(&raw mut mutation.args, t_6.live());
                }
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
            rt::temp!(t_2, AnyInvocable<Impl_fn>);
            let this_1 = (*this).fixture_driver_.op_arrow();
            ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).RunFuzzTestIteration)(this_1, {
                AnyInvocable::<Impl_fn>::absl_ctor_Lambda_void_Lambda_ref_196_70df3(t_2.p(), {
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
        let mut new_coverage = false;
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
                if !__optional_storage_base_Input::__Cr_has_value_const_c7ad7(
                    &raw const (*this).minimal_non_fatal_counterexample_.base.base.base.base.base,
                ) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1210,
                        c"minimal_non_fatal_counterexample_.has_value()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<57>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Caller didn't populate minimal_non_fatal_counterexample_".as_ptr() as *const [i8; 57],
                    ));
                }
            }
            let mut copy = FuzzTestFuzzerImpl_Input::internal_new_Input_ref_e3443(__Cr_optional_695cf::<
                FuzzTestFuzzerImpl_Input,
                __optional_move_base_Input_0,
            >::__Cr_op_deref_6c06b(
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
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_5, IRObject);
                rt::temp!(t_4, basic_string<i8>);
                SerializeIRObject(
                    t_2.p(),
                    {
                        UntypedDomain::SerializeCorpus(t_3.p(), &raw const (*this).params_domain_, &raw const (*__Cr_optional_695cf::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::__Cr_op_arrow_85e75(&raw mut (*this).minimal_non_fatal_counterexample_)).args);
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
                    __Cr_optional_695cf::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::op_assign_Input_0(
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

    /// TODO(fniksic): Refactor to reduce code complexity and improve readability.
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
        let mut success = false;
        let this_1 = (*this).fixture_driver_.op_arrow();
        ((**(this_1 as *const *const UntypedFixtureDriver_vtable)).RunFuzzTest)(
            this_1,
            &mut rt::scoped(AnyInvocable::<Impl_fn>::absl_new_Lambda_void_Lambda_ref_196_24055(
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
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    GetStderr(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                        c"[.] Skipping %s per request from the test setup.\n".as_ptr(),
                    ),
                    {
                        FuzzTest::full_name(t_1.p(), (*(*this).this_).test_);
                        t_1.live()
                    },
                );
            }
            *(*this).success = true;
            return;
        }
        rt::local!(watchdog, Runtime_Watchdog);
        Runtime::CreateWatchdog(watchdog, (*(*this).this_).runtime_);
        let _watchdog = rt::guard(watchdog);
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
        rt::local!(prng, mt19937);
        mt19937::ctor_seed_seq_0(prng, &raw mut (*(*this).this_).seed_sequence_);
        if FuzzTestFuzzerImpl::MinimizeCorpusIfInMinimizationMode(
            (*this).this_,
            BitGenRef::new_mt19937_ref_mt19937(prng),
        ) {
            FPrintF_usize(
                GetStderr(),
                &str_format_internal_FormatSpecTemplate_19611::<655355>::new(
                    c"[*] Selected %d corpus inputs in minimization mode - exiting.\n".as_ptr(),
                ),
                &raw const (*(*this).this_).stats_.useful_inputs,
            );
            *(*this).success = true;
            return;
        }
        rt::local!(corpus_database, CorpusDatabase);
        CorpusDatabase::ctor(corpus_database, (*this).configuration);
        let _corpus_database = rt::guard(corpus_database);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, vector_string);
            FuzzTestFuzzerImpl::PopulateFromSeeds((*this).this_, {
                CorpusDatabase::GetCoverageInputsIfAny(
                    t_2.p(),
                    corpus_database,
                    <basic_string<i8>>::to_string_view({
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
            if __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::empty(&raw const (*(*this).this_).corpus_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_4.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    1289,
                    c"!corpus_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<74>(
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
            if SimpleAtoi_usize(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(max_fuzzing_runs_env),
                &raw mut max_fuzzing_runs,
            ) {
                FPrintF_usize(
                    GetStderr(),
                    &str_format_internal_FormatSpecTemplate_19611::<655355>::new(
                        c"[.] Limiting to %d fuzzing runs.\n".as_ptr(),
                    ),
                    &raw const max_fuzzing_runs,
                );
                (*(*this).this_).runs_limit_ = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                    (*(*this).this_).stats_.runs.wrapping_add(max_fuzzing_runs),
                );
            } else {
                FPrintF(GetStderr(), &FormatSpecTemplate::new(c"[!] Failed to parse FUZZTEST_MAX_FUZZING_RUNS as non-negative integer - will not limit fuzzing runs.\n".as_ptr()));
            }
        }
        let time_limit_per_test = Configuration::GetTimeLimitPerTest((*this).configuration);
        if op_ne_Duration(time_limit_per_test, InfiniteDuration()) {
            {
                rt::temp!(t_5, basic_string<i8>);
                FPrintF_string(
                    GetStderr(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                        c"[.] Fuzzing timeout set to: %s\n".as_ptr(),
                    ),
                    {
                        FormatDuration(t_5.p(), time_limit_per_test);
                        t_5.live()
                    },
                );
            }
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
        if __optional_storage_base_Input::__Cr_has_value_const_c7ad7(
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
                __Cr_optional_695cf::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::__Cr_op_deref_6c06b(
                    &raw mut (*(*this).this_).minimal_non_fatal_counterexample_,
                ),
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
                if !(0 <= idx
                    && idx < __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::size(&raw const (*(*this).this_).corpus_))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1356,
                        c"0 <= idx && idx < corpus_.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<36>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Corpus input weights are outdated!\n".as_ptr() as *const [i8; 36],
                    ));
                }
            }
            *ret = FuzzTestFuzzerImpl_Input::internal_new_Input_ref_e3443(
                __Cr_deque_04573::<FuzzTestFuzzerImpl_Input>::op_index::<12>(&raw mut (*(*this).this_).corpus_, idx),
            );
        }
    }
}

/// Returns the name of a regression test that replays `test_name` on the
/// crashing input at `crashing_input_path`.
pub unsafe fn RegressionTestNameForCrashingInput(
    ret: *mut StatusOr<basic_string<i8>>,
    test_name: basic_string_view<i8, char_traits_i8>,
    crashing_input_path: basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(components, StatusOr<InputFileComponents>);
    ParseCrashingInputFilename(
        components,
        basic_string_view::<i8, char_traits_i8>::new_T(crashing_input_path.data(), crashing_input_path.size()),
    );
    let _components = rt::guard(components);
    if !<StatusOr<InputFileComponents>>::absl_ok_const_2a577(components) {
        {
            rt::temp!(t_1, Status);
            <StatusOr<InputFileComponents>>::absl_status_97f4b(t_1.p(), components);
            <StatusOr<basic_string<i8>>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    {
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        let mut t_5 = rt::room!(AlphaNum);
        rt::temp!(t_2, basic_string<i8>);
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
                    &raw const (*OperatorBase::<InputFileComponents>::op_arrow(
                        components as *mut OperatorBase<InputFileComponents>,
                    ))
                    .bug_id,
                );
                &raw const t_5
            },
        );
        <StatusOr<basic_string<i8>>>::ctor_string_0(ret, t_2.live());
    }
}

/// The mode in which we are running the fuzz tests.
pub type RunMode = i32;
pub mod run_mode {
    /// Run without instrumentation and coverage-guidance for a short time.
    pub const kUnitTest: i32 = 0;
    /// Run coverage-guided fuzzing until a failure is detected or the test is
    /// manually terminated.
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
    pub make_: AnyInvocable<Impl<CoreImpl_0_9a01>>,
}

impl FuzzTest {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        test_info: *mut BasicTestInfo,
        factory: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
    ) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, test_info);
        AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_ctor_AnyInvocable_fn_ref_11b32(&raw mut (*this).make_, factory);
    }

    #[inline]
    pub unsafe fn suite_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).test_info_.suite_name }

    #[inline]
    pub unsafe fn test_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).test_info_.test_name }

    #[inline]
    pub unsafe fn full_name(ret: *mut basic_string<i8>, this: *const Self) {
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            ret,
            &AlphaNum::new_allocator_i8(&raw const (*this).test_info_.suite_name),
            &AlphaNum::new(c".".as_ptr()),
            &AlphaNum::new_allocator_i8(&raw const (*this).test_info_.test_name),
        );
    }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *const basic_string<i8> { &raw const (*this).test_info_.file }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).test_info_.line }

    #[inline]
    pub unsafe fn uses_fixture(this: *const Self) -> bool { (*this).test_info_.uses_fixture }

    #[inline]
    pub unsafe fn make(this: *const Self) -> unique_ptr_FuzzTestFuzzer {
        Impl::<CoreImpl_0_9a01>::call(&raw const (*this).make_.base, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeStats {
    pub start_time: Time,
    pub runs: usize,
    pub edges_covered: usize,
    pub total_edges: usize,
    /// Number of executed inputs that increase coverage.
    pub useful_inputs: usize,
    pub max_stack_used: usize,
}

/// This class encapsulates the runtime state that is global by necessity.
/// The state is accessed by calling `Runtime::instance()`, which handles the
/// necessary initialization steps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime {
    /// Some failures are not necessarily detected by signal handlers or by
    /// sanitizers. For example, we could have test framework failures like
    /// `EXPECT_EQ` failures from GoogleTest.
    /// If such a failure is detected, the external system can set
    /// `external_failure_was_detected` to true to bubble it up.
    /// Note: Even though failures should happen within the code under test, they
    /// could be set from other threads at any moment. We make it an atomic to
    /// avoid a race condition.
    pub external_failure_was_detected_: __Cr_atomic_d82f7<bool>,
    /// To support in-process minimization for non-fatal failures we signal
    /// suppress termination until we believe minimization is complete.
    pub should_terminate_on_non_fatal_failure_: bool,
    /// If set to true in fixture setup, skips calling property functions
    /// utill the matching teardown is called; If set to true in a property
    /// function, skip adding the current input to the corpus when fuzzing.
    pub skipping_requested_: __Cr_atomic_d82f7<bool>,
    /// If true, fuzzing should terminate as soon as possible.
    /// Atomic because it is set from signal handlers.
    pub termination_requested_: __Cr_atomic_d82f7<bool>,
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
    /// A registry of crash metadata listeners.
    pub crash_metadata_listeners_: vector_AnyInvocable_fn,
    /// In case of a crash, contains the crash type.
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
        <__Cr___atomic_base_65f19<bool>>::store(
            &raw mut (*this).external_failure_was_detected_.base,
            v,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn external_failure_detected(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).external_failure_was_detected_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn SetSkippingRequested(this: *mut Self, requested: bool) {
        <__Cr___atomic_base_65f19<bool>>::store(
            &raw mut (*this).skipping_requested_.base,
            requested,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn skipping_requested(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).skipping_requested_.base,
            memory_order_relaxed,
        )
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
        <__Cr___atomic_base_65f19<bool>>::store(
            &raw mut (*this).termination_requested_.base,
            true,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn termination_requested(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).termination_requested_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn SetRunMode(this: *mut Self, run_mode: RunMode) { (*this).run_mode_ = run_mode; }

    #[inline]
    pub unsafe fn run_mode(this: *const Self) -> RunMode { (*this).run_mode_ }

    /// Enables the crash reporter.
    /// REQUIRES: `SetCurrentTest()` has been called with non-null arguments.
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

    /// Registers a crash metadata listener that will be called when crash metadata
    /// is available.
    #[inline]
    pub unsafe fn RegisterCrashMetadataListener(
        this: *mut Self,
        listener: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    ) {
        vector_AnyInvocable_fn::push_back_AnyInvocable_fn_ref(&raw mut (*this).crash_metadata_listeners_, listener);
    }

    #[inline]
    pub unsafe fn SetCrashTypeIfUnset(this: *mut Self, crash_type: *mut basic_string<i8>) {
        if !__optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*this).crash_type_.base.base.base.base.base,
        ) {
            optional_string::__Cr_op_assign_string_0_string_ref_444_a15a3(&raw mut (*this).crash_type_, crash_type);
        }
    }

    #[inline]
    pub unsafe fn ResetCrashType(this: *mut Self) {
        optional_string::__Cr_op_assign_nullopt_t_8daeb(&raw mut (*this).crash_type_, nullopt);
    }
}

/// We use a simple custom spinlock instead of absl::Mutex to reduce
/// dependencies and avoid potential issues with code instrumentation.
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
    pub dir_path: basic_string<i8>,
    pub type_: ReproducerOutputLocation_Type,
}

impl rt::Destroy for ReproducerOutputLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReproducerOutputLocation) { ReproducerOutputLocation::dtor(this) }
}

impl ReproducerOutputLocation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).dir_path); }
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
    pub corpus_: __Cr_deque_04573<FuzzTestFuzzerImpl_Input>,
    /// Corpus distribution is only used in Fuzzing mode.
    pub corpus_distribution_: discrete_distribution,
    pub corpus_out_dir_: basic_string_view<i8, char_traits_i8>,
    pub stats_: RuntimeStats,
    pub runs_limit_: __Cr_optional_15d95<usize>,
    pub time_limit_: Time,
    pub minimal_non_fatal_counterexample_: __Cr_optional_695cf<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>,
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
    pub unsafe fn ReplayInput_plain(
        p0: *mut Self,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: usize,
        p3: *const FuzzTestFuzzerImpl_Input,
    ) {
        Self::ReplayInput(p0, p1, rt::same_bytes(p2), p3)
    }
}

/// A reproduction command template will include these placeholders. These
/// placeholders then will be replaced by the proper test filter when creating
/// the final reproduction command from the template.
pub static kTestFilterPlaceholder: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"$TEST_FILTER".as_ptr(),
        __size_: 12,
        _of: std::marker::PhantomData,
    });

pub static kExtraArgsPlaceholder: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"$EXTRA_ARGS".as_ptr(),
        __size_: 11,
        _of: std::marker::PhantomData,
    });
