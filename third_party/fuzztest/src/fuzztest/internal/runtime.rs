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

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    __errno_location, _exit, abort, add_assign, atexit, cerr, construct_with_file, construct_with_file_and_failure_msg,
    dispose_46, exit, fflush, format_duration, getenv, getrusage, join, now, parse_duration, pthread_sigmask, raise,
    shl, shl_string_view, sigaddset, sigemptyset, str_cat, str_cat_with_alpha_num,
    str_cat_with_alpha_num_and_alpha_num, str_replace_all, strerror, to_double_seconds,
};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::any_invocable::{AnyInvocable, AnyInvocable_2};
use crate::lib::absl::functional::function_ref::FunctionRef_2;
use crate::lib::absl::functional::internal::any_invocable::{Impl, Impl_3};
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::absl::random::distributions::{poisson, zipf};
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3, FormatSpecTemplate4, FormatSpecTemplate655355,
};
use crate::lib::absl::strings::internal::str_format::output::AbslFormatFlush;
use crate::lib::absl::strings::internal::str_split_internal::{ConvertibleToStringView, ne};
use crate::lib::absl::strings::match_::str_contains;
use crate::lib::absl::strings::numbers::simple_atoi;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_format::{
    FormatRawSink, format_with_2_args, format_with_4_args, format_with_arg, fprintf_with_2_args, fprintf_with_arg,
    str_format_with_2_args,
};
use crate::lib::absl::strings::str_join::str_join;
use crate::lib::absl::strings::str_split::str_split;
use crate::lib::absl::strings::string_view::null_safe_string_view;
use crate::lib::absl::strings::strip::consume_prefix;
use crate::lib::absl::time::time;
use crate::lib::absl::time::clock::sleep_for;
use crate::lib::absl::time::time::{
    Duration, Time, add, eq_duration, gt, gt_time, infinite_duration, infinite_future, lt, lt_duration, ne_time,
    sub_time, zero_duration,
};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::{__unwrap_iter_impl, min, shuffle, sort};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
    __cxx_atomic_base_impl, atomic_flag,
};
use crate::lib::deque::deque;
use crate::lib::filesystem::{div, path};
use crate::lib::functional::{__bind_front_t, bind_front};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin, end, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalCopyableAny, OptionalFuzzTestFuzzerImplInput, OptionalIRObject, OptionalStringBasicString,
    OptionalStringVector, __optional_destruct_base, __optional_storage_base, optional_2,
};
use crate::lib::random::{Mt19937, seed_seq};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::thread::{thread, yield_};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::resource::RUSAGE_SELF;
use crate::lib::x86_64_linux_gnu::bits::sigaction::{SigactionUnion, sigaction};
use crate::lib::x86_64_linux_gnu::bits::siginfo_consts::SI_TIMER;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::test_::unittests::copies::lib::absl::functional::function_ref::FunctionRef;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    format_format_raw_sink, format_i32, format_usize, fprintf_io_file, fprintf_str, fprintf_usize,
};
use crate::test_::unittests::copies::lib::absl::time::time::{minutes, mul, seconds_i32};
use crate::test_::unittests::copies::lib::algorithm::find_if;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::bazel::verify_bazel_has_enough_time_to_run_test;
use crate::third_party::fuzztest::src::common::crashing_input_filename::{
    InputFileComponents, parse_crashing_input_filename,
};
use crate::third_party::fuzztest::src::common::logging::fuzztest_check;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::corpus_database::CorpusDatabase;
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::{
    CorpusCoverage, ExecutionCoverage, get_execution_coverage,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::UntypedDomain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::UntypedFixtureDriver;
use crate::third_party::fuzztest::src::fuzztest::internal::io::{
    basename, for_each_serialized_input, list_directory, write_data_to_dir, write_file,
};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::{
    TEST_ABORT_MESSAGE, get_stderr, is_silence_target_enabled, restore_target_stdout_and_stderr,
    silence_target_stdout_and_stderr,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::sanitizer_interface::fuzz_test_set_sanitizer_error_summary_callback;
use crate::third_party::fuzztest::src::fuzztest::internal::seed_seq::get_from_env_or_make_seed_seq;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{IRObject, parse_ir_object, serialize_ir_object};
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use rt::{Place as _, Ptr, Text as _};

/// The mode in which we are running the fuzz tests.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    /// Run without instrumentation and coverage-guidance for a short time.
    UnitTest,
    /// Run coverage-guided fuzzing until a failure is detected or the test is
    /// manually terminated.
    Fuzz,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzer {
    pub vptr: Ptr<rt::Table>,
}

impl FuzzTestFuzzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(FUZZ_TEST_FUZZER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FuzzTestFuzzerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerVtable {
    pub destroy: unsafe fn(*mut FuzzTestFuzzer),
    pub delete: unsafe fn(*mut FuzzTestFuzzer),
    pub run_in_unit_test_mode: unsafe fn(*mut FuzzTestFuzzer, *const Configuration) -> bool,
    pub run_in_fuzzing_mode: unsafe fn(*mut FuzzTestFuzzer, *mut i32, *mut Ptr<Ptr<i8>>, *const Configuration) -> bool,
}

pub static FUZZ_TEST_FUZZER_VTABLE: rt::Const<(rt::VTable<FuzzTestFuzzerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuzzTestFuzzerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_in_unit_test_mode: |p0, p1| rt::pure_virtual(),
        run_in_fuzzing_mode: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTest {
    pub test_info: BasicTestInfo,
    pub make: AnyInvocable<Impl_3>,
}

impl FuzzTest {
    #[inline]
    pub unsafe fn construct(&self, test_info: Ptr<BasicTestInfo>, factory: Ptr<AnyInvocable<Impl_3>>) {
        self.m().test_info = BasicTestInfo::new_move(test_info);
        self.make.construct_move(factory);
    }

    #[inline]
    pub unsafe fn suite_name(&self) -> Ptr<string> { self.test_info.suite_name.p() }

    #[inline]
    pub unsafe fn test_name(&self) -> Ptr<string> { self.test_info.test_name.p() }

    #[inline]
    pub unsafe fn full_name(&self, ret: Ptr<string>) {
        str_cat_with_alpha_num(
            ret.raw(),
            Ptr::to(&mut AlphaNum::from_string(self.test_info.suite_name.p())).raw(),
            Ptr::to(&mut AlphaNum::new(c".".p())).raw(),
            Ptr::to(&mut AlphaNum::from_string(self.test_info.test_name.p())).raw(),
        );
    }

    #[inline]
    pub unsafe fn file(&self) -> Ptr<string> { self.test_info.file.p() }

    #[inline]
    pub unsafe fn line(&self) -> i32 { self.test_info.line }

    #[inline]
    pub unsafe fn uses_fixture(&self) -> bool { self.test_info.uses_fixture }

    #[inline]
    pub unsafe fn make(&self) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> { self.make.call(self.p()) }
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
    pub external_failure_was_detected: AtomicBool,
    /// To support in-process minimization for non-fatal failures we signal
    /// suppress termination until we believe minimization is complete.
    pub should_terminate_on_non_fatal_failure: bool,
    /// If set to true in fixture setup, skips calling property functions
    /// utill the matching teardown is called; If set to true in a property
    /// function, skip adding the current input to the corpus when fuzzing.
    pub skipping_requested: AtomicBool,
    /// If true, fuzzing should terminate as soon as possible.
    /// Atomic because it is set from signal handlers.
    pub termination_requested: AtomicBool,
    pub run_mode: RunMode,
    pub creation_time: Time,
    pub test_counter: usize,
    pub reporter_enabled: bool,
    pub current_args: Ptr<RuntimeArgs>,
    pub current_test: Ptr<FuzzTest>,
    pub current_configuration: Ptr<Configuration>,
    pub stats: Ptr<RuntimeStats>,
    pub clock_fn: Option<unsafe fn() -> Time>,
    pub watchdog_spinlock: RuntimeSpinlock,
    pub current_iteration_start_time: Time,
    pub test_iteration_started: bool,
    pub watchdog_limit_exceeded: bool,
    /// A registry of crash metadata listeners.
    pub crash_metadata_listeners: vector<AnyInvocable_2, allocator<AnyInvocable_2>>,
    /// In case of a crash, contains the crash type.
    pub crash_type: OptionalStringBasicString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeArgs {
    pub corpus_value: Ptr<CopyableAny>,
    pub domain: Ptr<UntypedDomain>,
}

/// We use a simple custom spinlock instead of absl::Mutex to reduce
/// dependencies and avoid potential issues with code instrumentation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeSpinlock {
    pub locked: atomic_flag,
}

impl RuntimeSpinlock {
    #[inline]
    pub unsafe fn new() -> Self { Self { locked: atomic_flag::new(false) } }
}

impl Runtime {
    #[inline]
    pub unsafe fn instance() -> Ptr<Self> {
        if INSTANCE_RUNTIME_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct();
            *INSTANCE_RUNTIME.p().m() = p;
            INSTANCE_RUNTIME_GUARD.end();
        }
        *INSTANCE_RUNTIME.p()
    }
}

pub static INSTANCE_RUNTIME: rt::Global<Ptr<Runtime>> = rt::Global::zeroed();

pub static INSTANCE_RUNTIME_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Runtime {
    #[inline]
    pub unsafe fn set_external_failure_detected(&self, v: bool) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.external_failure_was_detected,
            v,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn external_failure_detected(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &self.external_failure_was_detected,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_skipping_requested(&self, requested: bool) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.skipping_requested,
            requested,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn skipping_requested(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.skipping_requested, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_should_terminate_on_non_fatal_failure(&self, v: bool) {
        self.m().should_terminate_on_non_fatal_failure = v;
    }

    #[inline]
    pub unsafe fn should_terminate_on_non_fatal_failure(&self) -> bool { self.should_terminate_on_non_fatal_failure }

    #[inline]
    pub unsafe fn set_termination_requested(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.termination_requested,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn termination_requested(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.termination_requested, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_run_mode(&self, run_mode: RunMode) { self.m().run_mode = run_mode; }

    #[inline]
    pub unsafe fn run_mode(&self) -> RunMode { self.run_mode }

    /// Enables the crash reporter.
    /// REQUIRES: `set_current_test()` has been called with non-null arguments.
    #[inline]
    pub unsafe fn enable_reporter(&self, stats: Ptr<RuntimeStats>, clock_fn: Option<unsafe fn() -> Time>) {
        self.m().reporter_enabled = true;
        self.m().stats = stats;
        self.m().clock_fn = clock_fn;
        // In case we have not installed them yet, do so now.
        install_signal_handlers(get_stderr());
        install_unexpected_exit_handler();
        self.reset_crash_type();
    }

    #[inline]
    pub unsafe fn disable_reporter(&self) { self.m().reporter_enabled = false; }

    #[inline]
    pub unsafe fn reporter_enabled(&self) -> bool { self.reporter_enabled }

    #[inline]
    pub unsafe fn set_current_args(&self, args: Ptr<RuntimeArgs>) { self.m().current_args = args; }

    #[inline]
    pub unsafe fn unset_current_args(&self) { self.m().current_args = Ptr::null(); }

    /// Registers a crash metadata listener that will be called when crash metadata
    /// is available.
    #[inline]
    pub unsafe fn register_crash_metadata_listener(&self, listener: Ptr<AnyInvocable_2>) {
        self.crash_metadata_listeners.push_back_move_2(listener);
    }

    #[inline]
    pub unsafe fn set_crash_type_if_unset(&self, crash_type: Ptr<string>) {
        if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.crash_type.base) {
            self.crash_type.assign_value_string_basic_string_2(crash_type);
        }
    }

    #[inline]
    pub unsafe fn reset_crash_type(&self) { self.crash_type.assign(NULLOPT); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReproducerOutputLocation {
    pub dir_path: string,
    pub type_: ReproducerOutputLocationType,
}

impl ReproducerOutputLocation {
    #[inline]
    pub unsafe fn destroy(&self) { self.dir_path.destroy(); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReproducerOutputLocationType {
    Unspecified,
    UserSpecified,
    TestUndeclaredOutputs,
    ReportToController,
}

impl rt::Destroy for ReproducerOutputLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReproducerOutputLocation) { ReproducerOutputLocation::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl {
    pub base: FuzzTestFuzzer,
    pub test: Ptr<FuzzTest>,
    pub fixture_driver: unique_ptr<UntypedFixtureDriver, default_delete<UntypedFixtureDriver>>,
    pub params_domain: UntypedDomain,
    pub seed_sequence: seed_seq,
    pub execution_coverage: Ptr<ExecutionCoverage>,
    pub corpus_coverage: CorpusCoverage,
    pub corpus: deque<FuzzTestFuzzerImplInput>,
    /// Corpus distribution is only used in Fuzzing mode.
    pub corpus_distribution: discrete_distribution,
    pub corpus_out_dir: string_view,
    pub stats: RuntimeStats,
    pub runs_limit: optional_2<usize>,
    pub time_limit: Time,
    pub minimal_non_fatal_counterexample: OptionalFuzzTestFuzzerImplInput,
    pub runtime: Ptr<Runtime>,
}

rt::derives!(FuzzTestFuzzerImpl, base: FuzzTestFuzzer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplInput {
    pub args: CopyableAny,
    pub depth: usize,
    pub run_time: Duration,
}

impl rt::Destroy for FuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuzzTestFuzzerImplInput) { FuzzTestFuzzerImplInput::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunResult {
    pub new_coverage: bool,
    pub run_time: Duration,
}

impl FuzzTestFuzzerImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FuzzTestFuzzerImplVtable>>()).delete)(self.p().raw()) }
}

impl FuzzTestFuzzerImplInput {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { args: CopyableAny::new_move(other.args.p()), depth: other.depth, run_time: other.run_time }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { args: CopyableAny::new_copy(other.args.p()), depth: other.depth, run_time: other.run_time }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.args.assign_move(other.args.p());
        self.m().depth = other.depth;
        self.m().run_time = other.run_time;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.args.assign(other.args.p());
        self.m().depth = other.depth;
        self.m().run_time = other.run_time;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.args.destroy(); }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn replay_input_plain(p0: *mut Self, p1: string_view, p2: usize, p3: *const FuzzTestFuzzerImplInput) {
        (*p0).replay_input(p1, rt::same_bytes(p2), Ptr::new(p3))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplVtable {
    pub destroy: unsafe fn(*mut FuzzTestFuzzerImpl),
    pub delete: unsafe fn(*mut FuzzTestFuzzerImpl),
    pub run_in_unit_test_mode: unsafe fn(*mut FuzzTestFuzzerImpl, *const Configuration) -> bool,
    pub run_in_fuzzing_mode:
        unsafe fn(*mut FuzzTestFuzzerImpl, *mut i32, *mut Ptr<Ptr<i8>>, *const Configuration) -> bool,
}

pub static FUZZ_TEST_FUZZER_IMPL_VTABLE: rt::Const<(rt::VTable<FuzzTestFuzzerImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FuzzTestFuzzerImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_in_unit_test_mode: |p0, p1| unsafe { (*p0).run_in_unit_test_mode(Ptr::new(p1)) },
            run_in_fuzzing_mode: |p0, p1, p2, p3| unsafe {
                (*p0).run_in_fuzzing_mode(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
            },
        },
    },));

rt::forward!(FuzzTestFuzzerImplInput as NewWithZone<Ptr<FuzzTestFuzzerImplInput>, false, (), (), (), false>: new(other: Ptr<FuzzTestFuzzerImplInput>) -> Self = Self::new_copy);

/// A reproduction command template will include these placeholders. These
/// placeholders then will be replaced by the proper test filter when creating
/// the final reproduction command from the template.
pub static TEST_FILTER_PLACEHOLDER: rt::Const<string_view> = rt::Const::new(string_view::of(c"$TEST_FILTER"));

pub static EXTRA_ARGS_PLACEHOLDER: rt::Const<string_view> = rt::Const::new(string_view::of(c"$EXTRA_ARGS"));

pub const TRAP_PERF: i32 = 6;

pub const VALUE_MAX_PRINT_LENGTH: usize = 2048;

pub static TRIM_INDICATOR: rt::Const<string_view> = rt::Const::new(string_view::of(c" ...<value too long>"));

pub static REPRODUCER_DIR_NAME: rt::Const<string_view> = rt::Const::new(string_view::of(c"fuzztest_repro"));

/// Returns a reproduction command for replaying
/// `configuration.crashing_input_to_reproduce` or `reproducer_path` from a
/// command line, using the `configuration.reproduction_command_template`.
pub unsafe fn get_reproduction_command(
    ret: Ptr<string>,
    configuration: Ptr<Configuration>,
    reproducer_path: string_view,
    test_name: string_view,
) {
    let is_reproducer_in_corpus_db = !configuration.is_null() && configuration.crashing_input_to_reproduce.to_bool();
    fuzztest_check!(
        !reproducer_path.empty() || is_reproducer_in_corpus_db,
        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc",
        105,
        c"!reproducer_path.empty() || is_reproducer_in_corpus_db"
    );
    if configuration.is_null() || !configuration.reproduction_command_template.to_bool() {
        let reproducer: string_view = if is_reproducer_in_corpus_db {
            configuration.crashing_input_to_reproduce.deref().to_basic_string_view()
        } else {
            reproducer_path
        };
        str_format_with_2_args(ret, Ptr::to(&mut FormatSpecTemplate2::<524292, 524292>::new(c"Replay by adding:\n\n--test_filter=%s --test_env=FUZZTEST_REPLAY=%s\n\nafter `bazel test` in your original invocation.\n".p())), test_name.p(), reproducer.p());
        return;
    }
    rt::scoped!(string, command_template = string::new_copy(configuration.reproduction_command_template.deref()));
    fuzztest_check!(
        str_contains(command_template.to_basic_string_view(), *TEST_FILTER_PLACEHOLDER.p()),
        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc",
        119,
        c"absl::StrContains(command_template, kTestFilterPlaceholder)"
    );
    fuzztest_check!(
        str_contains(command_template.to_basic_string_view(), *EXTRA_ARGS_PLACEHOLDER.p()),
        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc",
        120,
        c"absl::StrContains(command_template, kExtraArgsPlaceholder)"
    );
    if is_reproducer_in_corpus_db {
        let mut corpus_db = configuration.corpus_database.to_basic_string_view();
        let test_srcdir = null_safe_string_view(Ptr::new(getenv(c"TEST_SRCDIR".as_ptr())));
        if !test_srcdir.empty() {
            rt::local!(prefix, string);
            str_cat(
                prefix.raw(),
                Ptr::to(&mut AlphaNum::from_string_view(test_srcdir)).raw(),
                Ptr::to(&mut AlphaNum::new(c"/".p())).raw(),
            );
            let _prefix = rt::guard(prefix);
            consume_prefix(corpus_db.p(), prefix.to_basic_string_view());
        }
        rt::scoped!(vector<string, allocator<string>>, extra_args = {
            rt::temp!(t, [string; 1]);
            let a = t.p().cast::<string>();
            let mut t_2 = AlphaNum::new(c"--test_arg=--".p());
            let mut t_3 = AlphaNum::new(Ptr::new(rt::EMPTY.as_ptr()));
            let mut t_4 = AlphaNum::new(c"corpus_database=".p());
            let mut t_5 = AlphaNum::from_string_view(corpus_db);
            str_cat_with_alpha_num_and_alpha_num(a.raw(), t_2.p().raw(), t_3.p().raw(), t_4.p().raw(), t_5.p().raw());
            vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()))
        });
        rt::object!(
            StatusOr<string>,
            test_filter = regression_test_name_for_crashing_input(
                test_name,
                configuration.crashing_input_to_reproduce.deref().to_basic_string_view()
            )
        );
        fuzztest_check!(
            test_filter.ok(),
            c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc",
            133,
            c"test_filter.ok()"
        );
        rt::temp!(t, string);
        str_replace_all(
            ret.raw(),
            rt::same_bytes(command_template.to_basic_string_view()),
            rt::same_bytes(initializer_list::of(&[
                pair::with_u1_string_view(
                    *TEST_FILTER_PLACEHOLDER.p(),
                    (*test_filter.cast::<OperatorBase<string>>()).deref(),
                ),
                pair::with_u1_string_view(*EXTRA_ARGS_PLACEHOLDER.p(), {
                    str_join(t.p(), extra_args.p(), string_view::of(c" "));
                    t.live()
                }),
            ])),
        );
    } else {
        let mut t = rt::room!(AlphaNum);
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_4, string);
        str_replace_all(
            ret.raw(),
            rt::same_bytes(command_template.to_basic_string_view()),
            rt::same_bytes(initializer_list::of(&[
                pair::with_u1(*TEST_FILTER_PLACEHOLDER.p(), test_name),
                pair::with_u1_string_view(*EXTRA_ARGS_PLACEHOLDER.p(), {
                    t = AlphaNum::new(c"--test_env=FUZZTEST_REPLAY=".p());
                    t_2 = AlphaNum::from_string_view(reproducer_path);
                    t_3 = AlphaNum::new(c" --test_strategy=local --test_output=streamed".p());
                    str_cat_with_alpha_num(t_4.p().raw(), t.p().raw(), t_2.p().raw(), t_3.p().raw());
                    t_4.live()
                }),
            ])),
        );
    }
}

pub unsafe fn print_reproduction_instructions_for_undeclared_outputs(
    out: FormatRawSink,
    test_name: string_view,
    reproducer_path: string_view,
) {
    let file_name = basename(reproducer_path);
    format_format_raw_sink(
        out,
        Ptr::to(&mut FormatSpecTemplate0::new(c"Reproducer file was dumped under TEST_UNDECLARED_OUTPUTS_DIR.\n".p())),
    );
    format_with_4_args(
        out,
        Ptr::to(&mut FormatSpecTemplate4::<524292, 524292, 524292>::new(
            c"Make a copy of it with:\n\nmkdir -p /tmp/%s && \\\ncp -f %s /tmp/%s/%s\n\n".p(),
        )),
        REPRODUCER_DIR_NAME.p(),
        reproducer_path.p(),
        REPRODUCER_DIR_NAME.p(),
        file_name.p(),
    );
}

pub unsafe fn get_separator() -> string_view {
    string_view::of(c"\n=================================================================\n")
}

pub unsafe fn get_reproducer_output_location(ret: Ptr<ReproducerOutputLocation>) {
    let mut env = null_safe_string_view(Ptr::new(getenv(c"FUZZTEST_REPRODUCERS_OUT_DIR".as_ptr())));
    if !env.empty() {
        *ret.m() = ReproducerOutputLocation {
            dir_path: string::with_string_view(env, rt::zeroed!(allocator<i8>)),
            type_: ReproducerOutputLocationType::UserSpecified,
        };
        return;
    }
    env = null_safe_string_view(Ptr::new(getenv(c"TEST_UNDECLARED_OUTPUTS_DIR".as_ptr())));
    if !env.empty() {
        rt::object!(path, mut path = div(Ptr::to(&mut rt::scoped(path::from_string(Ptr::to(&mut rt::scoped(string::with_string_view(env, rt::zeroed!(allocator<i8>))).0))).0), Ptr::to(&mut rt::scoped(path::from_string(Ptr::to(&mut rt::scoped(string::with_string_view(*REPRODUCER_DIR_NAME.p(), rt::zeroed!(allocator<i8>))).0))).0)));
        path.string(ret.dir_path.p());
        ret.m().type_ = ReproducerOutputLocationType::TestUndeclaredOutputs;
        return;
    }
    *ret.m() = ReproducerOutputLocation {
        dir_path: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
        type_: ReproducerOutputLocationType::Unspecified,
    };
}

pub unsafe fn print_reproducer_if_requested(
    out: FormatRawSink,
    test: Ptr<FuzzTest>,
    configuration: Ptr<Configuration>,
    reproducer_path: Ptr<string>,
) {
    let is_reproducer_in_corpus_db = !configuration.is_null() && configuration.crashing_input_to_reproduce.to_bool();
    if !is_reproducer_in_corpus_db {
        if reproducer_path.empty() {
            return;
        }
    }
    if !configuration.is_null() && configuration.reproduction_command_template.to_bool() {
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s=== Reproduction command\n\n".p())),
            Ptr::to(&mut get_separator()),
        );
    } else {
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s=== Reproducer\n\n".p())),
            Ptr::to(&mut get_separator()),
        );
    }
    rt::local!(test_name, string);
    str_cat_with_alpha_num(
        test_name.raw(),
        Ptr::to(&mut AlphaNum::from_string(test.suite_name())).raw(),
        Ptr::to(&mut AlphaNum::new(c".".p())).raw(),
        Ptr::to(&mut AlphaNum::from_string(test.test_name())).raw(),
    );
    let _test_name = rt::guard(test_name);
    if !is_reproducer_in_corpus_db {
        rt::object!(ReproducerOutputLocation, out_location = get_reproducer_output_location());
        match out_location.type_ {
            ReproducerOutputLocationType::UserSpecified => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"Reproducer file was dumped at:\n%s\n".p())),
                    reproducer_path,
                );
            }
            ReproducerOutputLocationType::TestUndeclaredOutputs => {
                print_reproduction_instructions_for_undeclared_outputs(
                    out,
                    test_name.to_basic_string_view(),
                    reproducer_path.to_basic_string_view(),
                );
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, string);
                reproducer_path.assign_move({
                    t = AlphaNum::new(c"/tmp/".p());
                    t_2 = AlphaNum::from_string_view(*REPRODUCER_DIR_NAME.p());
                    t_3 = AlphaNum::new(c"/".p());
                    t_4 = AlphaNum::from_string_view(basename(reproducer_path.to_basic_string_view()));
                    str_cat_with_alpha_num_and_alpha_num(
                        t_5.p().raw(),
                        t.p().raw(),
                        t_2.p().raw(),
                        t_3.p().raw(),
                        t_4.p().raw(),
                    );
                    t_5.live()
                });
            }
            _ => {
                rt::temp!(t, LogMessageFatal);
                construct_with_file(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    223,
                );
                rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<78>(Ptr::new(rt::literal(
                    b"unsupported reproducer output location type to print reproduction command for\0",
                ))));
            }
        }
    }
    rt::temp!(t, string);
    format_with_arg::<string, _>(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s\n\n".p())), {
        get_reproduction_command(
            t.p(),
            configuration,
            reproducer_path.to_basic_string_view(),
            test_name.to_basic_string_view(),
        );
        t.live()
    });
}

pub static CRASH_HANDLER_HOOK: rt::Global<Option<unsafe fn()>> = rt::Global::zeroed();

impl Runtime {
    pub unsafe fn construct(&self) {
        self.m().external_failure_was_detected = AtomicBool::from_value(false);
        self.m().should_terminate_on_non_fatal_failure = true;
        self.m().skipping_requested = AtomicBool::from_value(false);
        self.m().termination_requested = AtomicBool::from_value(false);
        self.m().run_mode = RunMode::UnitTest;
        self.m().creation_time = now();
        self.m().test_counter = 0;
        self.m().reporter_enabled = false;
        self.m().current_args = Ptr::null();
        self.m().current_test = Ptr::null();
        self.m().stats = Ptr::null();
        self.m().clock_fn = None;
        self.m().watchdog_spinlock = RuntimeSpinlock::new();
        self.current_iteration_start_time.construct();
        self.m().test_iteration_started = false;
        self.m().watchdog_limit_exceeded = false;
        self.m().crash_metadata_listeners = vector::<AnyInvocable_2, allocator<AnyInvocable_2>>::new();
        self.m().crash_type = OptionalStringBasicString::new();
        fuzz_test_set_sanitizer_error_summary_callback(Some(|crash_type_data: *const i8, crash_type_size: usize| {
            let crash_type_data = Ptr::new(crash_type_data);
            Self::instance().set_crash_type_if_unset(Ptr::to(
                &mut rt::scoped(string::with_value_and_n(crash_type_data, crash_type_size, rt::zeroed!(allocator<i8>)))
                    .0,
            ));
        }));
        let crash_metadata_path = Ptr::new(getenv(c"FUZZTEST_CRASH_METADATA_PATH".as_ptr()));
        if !crash_metadata_path.is_null() {
            // stack_frames
            let mut t = rt::room!(RuntimeClosure);
            rt::object!(
                t_2 = AnyInvocable_2::construct({
                    t = RuntimeClosure { crash_metadata_path };
                    t.p()
                })
            );
            self.register_crash_metadata_listener(t_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeClosure {
    pub crash_metadata_path: Ptr<i8>,
}

impl RuntimeClosure {
    #[inline]
    pub unsafe fn call(&self, crash_type: string_view, p2: Span<string>) {
        write_file(string_view::from_value(self.crash_metadata_path), crash_type);
    }
}

impl Runtime {
    /// Returns the file path of the reproducer.
    /// Returns empty string if no reproducer file is dumped.
    /// TODO(lszekeres): Return absl::StatusOr when write_data_to_dir returns StatusOr.
    pub unsafe fn dump_reproducer(&self, ret: Ptr<string>) {
        rt::object!(ReproducerOutputLocation, out_location = get_reproducer_output_location());
        if matches!(out_location.type_, ReproducerOutputLocationType::Unspecified) {
            fprintf_io_file(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate0::new(
                    c"[.] No reproducer output location specified - not writing the reproducer file.\n".p(),
                )),
            );
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        if matches!(out_location.type_, ReproducerOutputLocationType::ReportToController) {
            fprintf_io_file(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate0::new(
                    c"[.] Reproducer will be reported to the FuzzTest controller - not writing the reproducer file.\n"
                        .p(),
                )),
            );
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        if !!out_location.dir_path.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                267,
                c"!out_location.dir_path.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<78>(Ptr::new(rt::literal(
                b"Reproducer output directory must not be empty if not reporting to controller.\0",
            ))));
        }
        rt::local!(content, string);
        {
            rt::object!(IRObject, t = self.current_args.domain.serialize_corpus(self.current_args.corpus_value));
            serialize_ir_object(content, t, true);
        }
        let _content = rt::guard(content);
        write_data_to_dir(ret, content.to_basic_string_view(), out_location.dir_path.to_basic_string_view());
        let _path = rt::guard(ret);
        if ret.empty() {
            fprintf_io_file(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate0::new(c"[!] Failed to write reproducer file!\n".p())),
            );
        }
        core::mem::forget(_path);
    }

    pub unsafe fn print_final_stats(&self, out: FormatRawSink) {
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s=== Fuzzing stats\n\n".p())),
            Ptr::to(&mut get_separator()),
        );
        let fuzzing_time = sub_time(rt::known(self.clock_fn)(), self.stats.start_time);
        {
            rt::temp!(t, string);
            format_with_arg::<string, _>(
                out,
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"Elapsed time: %s\n".p())),
                {
                    format_duration(t.p().raw(), fuzzing_time);
                    t.live()
                },
            );
        }
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"Total runs: %d\n".p())),
            self.stats.runs.p(),
        );
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"Edges covered: %d\n".p())),
            self.stats.edges_covered.p(),
        );
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"Total edges: %d\n".p())),
            self.stats.total_edges.p(),
        );
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"Corpus size: %d\n".p())),
            self.stats.useful_inputs.p(),
        );
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"Max stack used: %d\n".p())),
            self.stats.max_stack_used.p(),
        );
    }

    pub unsafe fn print_report(&self, out: FormatRawSink) {
        // We don't want to try and print a fuzz report when we are not running a fuzz
        // test, even if we got a crash.
        if !self.reporter_enabled {
            return;
        }
        let coverage = get_execution_coverage();
        if !coverage.is_null() {
            // Turn off tracing to avoid having the report trigger more problems during
            // tracing, potentially leading to stack overflow.
            coverage.set_is_tracing(false);
        }
        if (*CRASH_HANDLER_HOOK.p()).is_some() {
            rt::known(*CRASH_HANDLER_HOOK.p())();
        }
        let begin = self.crash_metadata_listeners.begin();
        let end = self.crash_metadata_listeners.end();
        while !eq_wrap_iter(begin, end) {
            {
                let listener = FunctionRef::new(begin.deref());
                rt::local!(final_crash_type, string);
                {
                    rt::temp!(t, string);
                    str_cat(
                        final_crash_type.raw(),
                        Ptr::to(&mut AlphaNum::new(if self.current_args.is_null() {
                            c"SETUP FAILURE: ".p()
                        } else {
                            Ptr::new(rt::EMPTY.as_ptr())
                        }))
                        .raw(),
                        Ptr::to(&mut AlphaNum::from_string({
                            self.crash_type.value_or_i8(t.p(), Ptr::new(rt::literal(b"Generic crash\0")));
                            t.live()
                        }))
                        .raw(),
                    );
                }
                let _final_crash_type = rt::guard(final_crash_type);
                listener.call_4(final_crash_type.to_basic_string_view(), Span::<string>::new());
            }
            begin.inc();
        }
        if !matches!(self.run_mode(), RunMode::UnitTest) {
            self.print_final_stats(out);
        }
        if !self.current_args.is_null() {
            format_with_arg(
                out,
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s=== BUG FOUND!\n\n".p())),
                Ptr::to(&mut get_separator()),
            );
            format_with_4_args(
                out,
                Ptr::to(&mut FormatSpecTemplate4::<524292, 655355, 524292>::new(
                    c"%s:%d: Counterexample found for %s.%s.\n".p(),
                )),
                self.current_test.file(),
                Ptr::to(&mut self.current_test.line()),
                self.current_test.suite_name(),
                self.current_test.test_name(),
            );
            let printer = self.current_args.domain.get_printer();
            // element_formatter=
            printer.print_formatted_aggregate_value(
                self.current_args.corpus_value,
                out,
                PrintMode::HumanReadable,
                /* prefix= */ string_view::of(c"The test fails with input:"),
                /* suffix= */ string_view::of(c"\n"),
                rt::function_ref!(|out: FormatRawSink, idx: usize, element: string_view| {
                    let trim = element.size() > VALUE_MAX_PRINT_LENGTH;
                    format_usize(
                        out,
                        Ptr::to(&mut FormatSpecTemplate3::<655355, 524292, 524292>::new(c"\nargument %d: %s%s".p())),
                        idx.p(),
                        Ptr::to(&mut if trim { element.substr_i8(0, VALUE_MAX_PRINT_LENGTH) } else { element }),
                        Ptr::to(&mut if trim {
                            *TRIM_INDICATOR.p()
                        } else {
                            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
                        }),
                    );
                }),
            );
            // There doesn't seem to be a good way to generate a reproducer test when
            // the test uses a fixture (see b/241271658).
            if !self.current_test.uses_fixture() {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s=== Regression test draft\n\n".p())),
                    Ptr::to(&mut get_separator()),
                );
                format_with_2_args(
                    out,
                    Ptr::to(&mut FormatSpecTemplate2::<524292, 524292>::new(
                        c"TEST(%1$s, %2$sRegression) {\n  %2$s(\n".p(),
                    )),
                    self.current_test.suite_name(),
                    self.current_test.test_name(),
                );
                // element_formatter=
                printer.print_formatted_aggregate_value(
                    self.current_args.corpus_value,
                    out,
                    PrintMode::SourceCode,
                    /* prefix= */
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    /* suffix= */
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    rt::function_ref!(|out: FormatRawSink, idx: usize, element: string_view| {
                        if idx != 0 {
                            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c",\n".p())));
                        }
                        let trim = element.size() > VALUE_MAX_PRINT_LENGTH;
                        format_with_2_args::<string_view, string_view, _, _>(
                            out,
                            Ptr::to(&mut FormatSpecTemplate2::<524292, 524292>::new(c"    %s%s".p())),
                            Ptr::to(&mut if trim { element.substr_i8(0, VALUE_MAX_PRINT_LENGTH) } else { element }),
                            Ptr::to(&mut if trim {
                                *TRIM_INDICATOR.p()
                            } else {
                                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
                            }),
                        );
                    }),
                );
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"\n  );\n".p())));
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"\nPlease note that the code generated above is best effort and is intended\nto be used as a draft regression test.\nFor reproducing findings please rely on file based reproduction.\n".p())));
            }
            rt::object!(string, reproducer_path = self.dump_reproducer());
            print_reproducer_if_requested(
                out,
                self.current_test,
                self.current_configuration,
                Ptr::to(&mut rt::scoped(string::new_copy(reproducer_path)).0),
            );
        } else {
            format_with_arg(
                out,
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s=== SETUP FAILURE!\n\n".p())),
                Ptr::to(&mut get_separator()),
            );
            format_with_4_args(
                out,
                Ptr::to(&mut FormatSpecTemplate4::<524292, 655355, 524292>::new(
                    c"%s:%d: There was a problem with %s.%s.".p(),
                )),
                self.current_test.file(),
                Ptr::to(&mut self.current_test.line()),
                self.current_test.suite_name(),
                self.current_test.test_name(),
            );
            if !rt::load_volatile::<Ptr<string>>(TEST_ABORT_MESSAGE.p()).is_null() {
                format_with_arg::<string, _>(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())),
                    rt::load_volatile::<Ptr<string>>(TEST_ABORT_MESSAGE.p()),
                );
            }
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), Ptr::to(&mut get_separator()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWatchdog {
    pub watchdog_thread_started: AtomicBool,
    pub stop_requested: AtomicBool,
    pub watchdog_thread: thread,
    pub runtime: Ptr<Runtime>,
}

impl RuntimeWatchdog {
    #[inline]
    pub unsafe fn construct(&self, runtime: Ptr<Runtime>) {
        self.m().watchdog_thread_started = AtomicBool::from_value(false);
        self.m().stop_requested = AtomicBool::from_value(false);
        self.m().watchdog_thread = thread::new();
        self.m().runtime = runtime;
        {
            let mut t = rt::room!(rt::MemberFn);
            let mut t_2 = rt::room!(__bind_front_t<Ptr<Self>>);
            rt::object!(
                t_3 = thread::construct_from_member_bind_front_t({
                    t = rt::MemberFn::new(Self::watchdog_loop_plain as unsafe fn(*mut Self));
                    t_2 = bind_front(t.p(), self.p());
                    t_2.p()
                })
            );
            self.watchdog_thread.assign_move(t_3);
        }
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.watchdog_thread_started) {
            yield_();
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.stop_requested.assign(true);
        join(self.watchdog_thread.p().raw());
        dispose_46(self.watchdog_thread.p().raw());
    }

    #[inline]
    pub unsafe fn watchdog_loop(&self) {
        self.watchdog_thread_started.assign(true);
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.stop_requested) {
            self.runtime.check_watchdog_limits();
            self.runtime.watchdog_spinlock.lock();
            if self.runtime.watchdog_limit_exceeded {
                self.runtime.watchdog_spinlock.unlock();
                break;
            }
            self.runtime.watchdog_spinlock.unlock();
            sleep_for(seconds_i32(1));
        }
    }

    pub unsafe fn watchdog_loop_plain(p0: *mut Self) { (*p0).watchdog_loop() }
}

impl rt::Destroy for RuntimeWatchdog {
    #[inline(always)]
    unsafe fn destroy(this: *mut RuntimeWatchdog) { RuntimeWatchdog::destroy(&*this) }
}

impl Runtime {
    /// Returns a watchdog that periodically checks the time and memory limits in a
    /// separate thread. The watchdog handles the logic of starting and joining the
    /// thread. The runtime must outlive the watchdog.
    pub unsafe fn create_watchdog(&self, ret: Ptr<RuntimeWatchdog>) { ret.construct(self.p()); }
}

impl RuntimeSpinlock {
    pub unsafe fn lock(&self) {
        while self.locked.test_and_set(MEMORY_ORDER_ACQ_REL) {
            yield_();
        }
    }

    pub unsafe fn unlock(&self) { self.locked.clear(MEMORY_ORDER_RELEASE); }
}

pub unsafe fn get_peak_rss_bytes() -> usize {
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
    if getrusage(RUSAGE_SELF, usage.p().raw()) != 0 {
        return 0;
    }
    // On Linux, ru_maxrss is in KiB.
    usage.ru_maxrss.wrapping_mul(1024) as usize
}

impl Runtime {
    /// Checks time and memory limits. Aborts the process if any limit is exceeded.
    pub unsafe fn check_watchdog_limits(&self) {
        // Centipede runner has its own watchdog.

        self.watchdog_spinlock.lock();
        if self.current_configuration.is_null() || !self.test_iteration_started || self.watchdog_limit_exceeded {
            self.watchdog_spinlock.unlock();
            return;
        }
        let run_duration = sub_time(rt::known(self.clock_fn)(), self.current_iteration_start_time);
        if gt(self.current_configuration.time_limit_per_input, zero_duration())
            && gt(run_duration, self.current_configuration.time_limit_per_input)
        {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<string>>(
                    get_stderr(),
                    Ptr::to(&mut FormatSpecTemplate2::<524292, 524292>::new(
                        c"[!] Per-input timeout exceeded: %s > %s - aborting\n".p(),
                    )),
                    {
                        format_duration(t.p().raw(), run_duration);
                        t.live()
                    },
                    {
                        format_duration(t_2.p().raw(), self.current_configuration.time_limit_per_input);
                        t_2.live()
                    },
                );
            }
            self.m().watchdog_limit_exceeded = true;
            self.watchdog_spinlock.unlock();
            abort();
        }
        let rss_usage = get_peak_rss_bytes();
        if self.current_configuration.rss_limit > 0 && rss_usage > self.current_configuration.rss_limit {
            fprintf_with_2_args(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(
                    c"[!] RSS limit exceeded: %zu > %zu (bytes) - aborting\n".p(),
                )),
                rss_usage.p(),
                self.current_configuration.rss_limit.p(),
            );
            self.m().watchdog_limit_exceeded = true;
            self.watchdog_spinlock.unlock();
            abort();
        }
        self.watchdog_spinlock.unlock();
    }

    /// Sets the current test and configuration.
    /// REQUIRES: Before passing null arguments, the reporter must be disabled by
    /// calling `disable_reporter()`.
    pub unsafe fn set_current_test(&self, test: Ptr<FuzzTest>, configuration: Ptr<Configuration>) {
        fuzztest_check!(
            !test.is_null() == !configuration.is_null(),
            c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc",
            487,
            c"(test != nullptr) == (configuration != nullptr)"
        );
        self.m().current_test = test;
        self.m().current_configuration = configuration;
        if configuration.is_null() {
            return;
        }
        let test_time_limit = configuration.get_time_limit_per_test();
        if lt_duration(test_time_limit, infinite_duration()) {
            rt::object!(
                Status,
                has_enough_time = verify_bazel_has_enough_time_to_run_test(
                    self.creation_time,
                    test_time_limit,
                    self.test_counter as i32,
                    configuration.fuzz_tests.size() as i32
                )
            );
            if !has_enough_time.ok() {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    497,
                    c"has_enough_time.ok()".as_ptr(),
                );
                let a = t
                    .live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<43>(Ptr::new(rt::literal(b"Not enough time for running the fuzz test \0")))
                    .raw();
                rt::object!(string, t_2 = test.full_name());
                rt::zeroed!(Voidify).and(
                    (*shl(a, t_2.raw()))
                        .shl_i8::<6>(Ptr::new(rt::literal(b" for \0")))
                        .shl_value_3(test_time_limit)
                        .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                        .shl_value_3(has_enough_time),
                );
            }
        }
        self.m().test_counter = self.test_counter.wrapping_add(1);
    }

    pub unsafe fn on_test_iteration_start(&self, start_time: Ptr<Time>) {
        self.watchdog_spinlock.lock();
        self.m().current_iteration_start_time = *start_time;
        self.m().test_iteration_started = true;
        self.watchdog_spinlock.unlock();
    }

    pub unsafe fn on_test_iteration_end(&self) {
        self.check_watchdog_limits();
        self.watchdog_spinlock.lock();
        self.m().test_iteration_started = false;
        self.watchdog_spinlock.unlock();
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
pub unsafe fn is_signal_handler_disabled(signame: string_view) -> bool {
    let disabled = Ptr::new(getenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr()));
    if disabled.is_null() {
        return false;
    }
    let range = str_split(ConvertibleToStringView::new(disabled), b',' as i8);
    let begin = range.begin();
    let end = range.end();
    while ne(begin.p(), end.p()) {
        let name = *begin.deref();
        if eq(name, signame) {
            return true;
        }
        begin.inc();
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

pub static SIGNAL_OUT: rt::Global<Ptr<IOFILE>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILESink {
    pub _empty: u8,
}

#[inline]
pub unsafe fn absl_format_flush(p1: Ptr<FILESink>, v: string_view) {
    rt::fprintf(*SIGNAL_OUT.p(), c"%.*s".p(), rt::va!(v.size() as i32, v.data()));
    fflush((*SIGNAL_OUT.p()).raw());
}

rt::forward!(Ptr<FILESink> as AbslFormatFlush: absl_format_flush(p1: Self, v: string_view) = absl_format_flush);

pub static SIGNAL_OUT_SINK: rt::Global<FILESink> = rt::Global::zeroed();

pub static CRASH_HANDLERS: rt::Global<[OldSignalHandler; 6]> = rt::Global::new([
    OldSignalHandler {
        signum: 4,
        signame: string_view::of(c"SIGILL"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 8,
        signame: string_view::of(c"SIGFPE"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 11,
        signame: string_view::of(c"SIGSEGV"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 7,
        signame: string_view::of(c"SIGBUS"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 5,
        signame: string_view::of(c"SIGTRAP"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 6,
        signame: string_view::of(c"SIGABRT"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
]);

pub static TERMINATION_HANDLERS: rt::Global<[OldSignalHandler; 3]> = rt::Global::new([
    OldSignalHandler {
        signum: 1,
        signame: string_view::of(c"SIGHUP"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 2,
        signame: string_view::of(c"SIGINT"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 15,
        signame: string_view::of(c"SIGTERM"),
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
]);

pub unsafe fn has_custom_handler(sigaction: Ptr<sigaction>) -> bool {
    if (sigaction.sa_flags & 4) != 0 {
        (*sigaction.__sigaction_handler.sa_sigaction()).is_some()
    } else {
        sigaction.__sigaction_handler.sa_handler.is_some()
            && sigaction.__sigaction_handler.sa_handler.is_some()
            && rt::fn_address(rt::plain_callback::<_, Option<unsafe fn(i32)>>(sigaction.__sigaction_handler.sa_handler))
                != 1
    }
}

pub unsafe fn handle_crash_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
    handle_crash(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn handle_crash(signum: i32, info: Ptr<siginfo_t>, ucontext: Ptr<rt::c_void>) {
    // Find the old signal handler.
    let it = find_if(
        begin::<OldSignalHandler, 6>(CRASH_HANDLERS.p()),
        end::<OldSignalHandler, 6>(CRASH_HANDLERS.p()),
        HandleCrashClosure { signum },
    );
    if it == end::<OldSignalHandler, 6>(CRASH_HANDLERS.p()) {
        // signum should never be SIGABRT at this point, but branching on it for
        // sanity.
        format_i32(
            FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()),
            Ptr::to(&mut FormatSpecTemplate2::<655355, 262148>::new(
                c"[!] HandleCrash called for non-crashing signal %d. This indicates an internal bug! %s".p(),
            )),
            signum.p(),
            if signum == 6 { c"Exiting".p() } else { c"Aborting".p() },
        );
        if signum == 6 {
            _exit(1);
        } else {
            abort();
        }
    }
    let runtime = Runtime::instance();
    runtime.set_crash_type_if_unset(Ptr::to(
        &mut rt::scoped(string::with_string_view(it.signame, rt::zeroed!(allocator<i8>))).0,
    ));
    let has_old_handler = has_custom_handler(it.action.p());
    // SIGTRAP generated by perf_event_open(sigtrap=1) may be used by
    // debugging/analysis tools, so don't consider these as a crash.
    if !has_old_handler || signum != 5 || (info.si_code != TRAP_PERF && info.si_code != SI_TIMER) {
        // Dump our info first.
        runtime.print_report(FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()));
        // The old signal handler might print important messages (e.g., strack
        // trace) to the original file descriptors, therefore we restore them before
        // calling them.
        if is_silence_target_enabled() {
            restore_target_stdout_and_stderr();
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
        sigemptyset(set.raw());
        sigaddset(set.raw(), signum);
        rt::signal(signum, None);
        pthread_sigmask(1, set.raw(), ptr::null_mut());
        raise(signum);
        format_with_arg(
            FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()),
            Ptr::to(&mut FormatSpecTemplate::<655355>::new(
                c"[!] The default action of crashing signal %d did not crash - aborting".p(),
            )),
            signum.p(),
        );
        // At this point abort should be fine even if signum == SIGABRT.
        abort();
    }
    if (it.action.sa_flags & 4) != 0 {
        rt::known(*it.action.__sigaction_handler.sa_sigaction())(signum, info.raw(), ucontext.raw());
        return;
    }
    rt::known(it.action.__sigaction_handler.sa_handler)(signum);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleCrashClosure {
    pub signum: i32,
}

impl HandleCrashClosure {
    #[inline]
    pub unsafe fn call(&self, h: Ptr<OldSignalHandler>) -> bool { h.signum == self.signum }
}

pub unsafe fn handle_termination_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
    handle_termination(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn handle_termination(p1: i32, p2: Ptr<siginfo_t>, p3: Ptr<rt::c_void>) {
    Runtime::instance().set_termination_requested();
}

pub unsafe fn set_new_sig_action(
    signum: i32,
    handler: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
    old_sigact: Ptr<sigaction>,
) {
    let mut new_sigact = sigaction {
        __sigaction_handler: SigactionUnion { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 1024 / (8 * size_of::<usize>())] },
        sa_flags: 0,
        sa_restorer: None,
    };
    sigemptyset(new_sigact.sa_mask.p().raw());
    *new_sigact.__sigaction_handler.sa_sigaction().m() = rt::c_callback(handler);
    // We make use of the SA_ONSTACK flag so that signal handlers are executed on
    // a separate stack. This is needed to properly handle cases where stack space
    // is limited and the delivery of a signal needs to be properly handled.
    new_sigact.sa_flags = 4 | 0x08000000;
    if rt::sigaction(signum, new_sigact.p().raw() as *mut rt::c_void, old_sigact.raw() as *mut rt::c_void) == -1 {
        rt::fprintf(
            get_stderr(),
            c"Error installing signal handler: %s\n".p(),
            rt::va!(Ptr::new(strerror(*__errno_location()))),
        );
        exit(1);
    }
}

pub unsafe fn install_signal_handlers(out: Ptr<IOFILE>) {
    if !(*SIGNAL_OUT.p()).is_null() {
        // Already installed. Noop.
        return;
    }
    *SIGNAL_OUT.p().m() = out;
    let disabled = Ptr::new(getenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr()));
    if !disabled.is_null() {
        fprintf_str(
            get_stderr(),
            Ptr::to(&mut FormatSpecTemplate::<262148>::new(c"[*] FUZZTEST_DISABLE_SIGNAL_HANDLERS=%s\n".p())),
            disabled,
        );
    }
    for h in rt::each_in(CRASH_HANDLERS.p()) {
        if is_signal_handler_disabled(h.signame) {
            fprintf_with_arg(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[*] Not installing handlers for: %s\n".p())),
                h.signame.p(),
            );
            continue;
        }
        set_new_sig_action(h.signum, Some(handle_crash_plain), h.action.p());
    }
    for h in rt::each_in(TERMINATION_HANDLERS.p()) {
        if is_signal_handler_disabled(h.signame) {
            fprintf_with_arg(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[*] Not installing handlers for: %s\n".p())),
                h.signame.p(),
            );
            continue;
        }
        set_new_sig_action(h.signum, Some(handle_termination_plain), Ptr::null());
    }
}

impl Runtime {
    pub unsafe fn print_final_stats_on_default_sink(&self) {
        self.print_final_stats(FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()));
    }

    pub unsafe fn print_report_on_default_sink(&self) {
        self.print_report(FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()));
    }
}

pub unsafe fn install_unexpected_exit_handler() {
    // In compatibility mode we don't install the handler because libFuzzer
    // always explicitly exits, so every run would finish with an unexpected
    // exit.
    // https://github.com/llvm/llvm-project/blob/fa511cde48ea218dadfa8b35658ac06368f34607/compiler-rt/lib/fuzzer/FuzzerDriver.cpp#L930
    atexit(rt::c_callback(InstallUnexpectedExitHandlerClosure { _empty: 0 }.to_fn()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallUnexpectedExitHandlerClosure {
    pub _empty: u8,
}

impl InstallUnexpectedExitHandlerClosure {
    #[inline]
    pub unsafe fn __invoke() { rt::zeroed!(Self).call(); }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(&self) { Runtime::instance().handle_unexpected_exit(); }
}

impl Runtime {
    /// If the crash reporter is enabled, sets the crash type to unexpected-exit
    /// and aborts the process. Otherwise, does nothing.
    pub unsafe fn handle_unexpected_exit(&self) {
        if !self.reporter_enabled {
            return;
        }
        self.set_crash_type_if_unset(Ptr::to(
            &mut rt::scoped(string::with_value(c"unexpected-exit".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        abort()
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn construct(
        &self,
        test: Ptr<FuzzTest>,
        mut fixture_driver: unique_ptr<UntypedFixtureDriver, default_delete<UntypedFixtureDriver>>,
    ) {
        let _fixture_driver = rt::guard(fixture_driver.p());
        *self.p().cast::<FuzzTestFuzzer>().m() = FuzzTestFuzzer::new();
        self.m().vptr = Ptr::new(rt::table!(FUZZ_TEST_FUZZER_IMPL_VTABLE));
        self.m().test = test;
        self.m().fixture_driver = unique_ptr::new_move(fixture_driver.p());
        self.fixture_driver.get_domains(self.params_domain.p());
        get_from_env_or_make_seed_seq(self.seed_sequence.p(), cerr.p(), string_view::of(c"FUZZTEST_PRNG_SEED"));
        self.m().execution_coverage = get_execution_coverage();
        self.corpus_coverage.construct(if !self.execution_coverage.is_null() {
            self.execution_coverage.get_counter_map().size()
        } else {
            0
        });
        self.m().corpus = deque::<FuzzTestFuzzerImplInput>::new();
        self.corpus_distribution.construct();
        self.m().corpus_out_dir = string_view::new();
        self.stats.start_time.construct();
        self.m().stats.runs = 0;
        self.m().stats.edges_covered = 0;
        self.m().stats.total_edges = 0;
        self.m().stats.useful_inputs = 0;
        self.m().stats.max_stack_used = 0;
        self.m().runs_limit = optional_2::<usize>::new();
        self.m().time_limit = infinite_future();
        self.m().minimal_non_fatal_counterexample = OptionalFuzzTestFuzzerImplInput::new();
        self.m().runtime = Runtime::instance();
        if !!eq_unique_ptr(self.fixture_driver, Ptr::null()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                730,
                c"fixture_driver_ != nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<24>(Ptr::new(rt::literal(b"Invalid fixture driver!\0"))),
            );
        }
        self.m().stats.start_time = now();
        let corpus_out_dir_chars = Ptr::new(getenv(c"FUZZTEST_TESTSUITE_OUT_DIR".as_ptr()));
        if !corpus_out_dir_chars.is_null() {
            self.m().corpus_out_dir = string_view::from_value(corpus_out_dir_chars);
        }
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::from_initializer_list(initializer_list::<f64>::of(&[100.0])));
        rt::object!(t = discrete_distribution::construct_with_begin(weights.begin_mut(), weights.end_mut()));
        self.corpus_distribution.assign_move(t);
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FUZZ_TEST_FUZZER_IMPL_VTABLE));
        Runtime::instance().disable_reporter();
        self.minimal_non_fatal_counterexample.destroy();
        self.corpus_distribution.destroy();
        self.corpus.destroy_2::<12, 12>();
        self.corpus_coverage.destroy();
        self.seed_sequence.destroy();
        self.params_domain.destroy();
        self.fixture_driver.destroy::<(), (), (), ()>();
        FuzzTestFuzzer::destroy(self);
    }

    pub unsafe fn try_parse(&self, ret: Ptr<StatusOr<CopyableAny>>, data: string_view) {
        rt::object!(OptionalIRObject, ir_value = parse_ir_object(data));
        if !ir_value.to_bool() {
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Unexpected file format"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            749,
                            c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(OptionalCopyableAny, mut corpus_value = self.params_domain.parse_corpus((*ir_value).deref_mut()));
        if !corpus_value.to_bool() {
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Unexpected intermediate representation"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            753,
                            c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(Status, mut is_valid = self.params_domain.validate_corpus_value(corpus_value.deref_mut()));
        if !is_valid.ok() {
            {
                rt::object!(Status, t = prefix(is_valid.p(), string_view::of(c"Invalid corpus value")));
                ret.construct_from_status(t);
            }
            return;
        }
        ret.construct_from_value_copyable_any(corpus_value.deref_mut());
    }

    /// Prints a message indicating that we're replaying an input from `file_path`
    /// at `blob_idx` (if applicable) and then runs `input`.
    pub unsafe fn replay_input(
        &self,
        file_path: string_view,
        blob_idx: optional_2<i32>,
        input: Ptr<FuzzTestFuzzerImplInput>,
    ) {
        if blob_idx.has_value() {
            fprintf_with_2_args(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(
                    c"[.] Replaying input at index %d in %s\n".p(),
                )),
                blob_idx.deref_mut(),
                file_path.p(),
            );
        } else {
            fprintf_with_arg(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[.] Replaying %s\n".p())),
                file_path.p(),
            );
        }
        self.run_one_input(input);
    }

    pub unsafe fn replay_inputs_if_available(&self, configuration: Ptr<Configuration>) -> bool {
        // Crashing inputs are discovered in fuzzing mode. To increase the chance of
        // reproducing the crash, fuzzing mode should be used.
        self.runtime.set_run_mode(RunMode::Fuzz);
        let mut replay_input = bind_front(
            Ptr::to(&mut rt::MemberFn::new(
                Self::replay_input_plain as unsafe fn(*mut Self, string_view, usize, *const FuzzTestFuzzerImplInput),
            )),
            self.p(),
        );
        {
            rt::object!(OptionalStringVector, file_paths = self.get_files_to_replay());
            if file_paths.to_bool() {
                self.for_each_input(
                    Span::from_vector((*file_paths).deref()),
                    function_ref::FunctionRef::new::<Ptr<__bind_front_t<Ptr<Self>>>, _>(replay_input.p()),
                    infinite_duration(),
                );
                return true;
            }
        }
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &configuration.crashing_input_to_reproduce.base,
        ) {
            configuration.preprocess_crash_reproducing.call();
            self.for_each_input(
                Span::from_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([string::new_copy(configuration.crashing_input_to_reproduce.deref())]).0,
                )),
                function_ref::FunctionRef::new::<Ptr<__bind_front_t<Ptr<Self>>>, _>(replay_input.p()),
                infinite_duration(),
            );
            return true;
        }
        {
            rt::object!(OptionalCopyableAny, to_minimize = self.read_reproducer_to_minimize());
            if to_minimize.to_bool() {
                fprintf_io_file(get_stderr(), Ptr::to(&mut FormatSpecTemplate0::new(c"[!] Looking for smaller mutations indefinitely: please terminate the process manually (Ctrl-C) after some time.\n".p())));
                rt::local!(prng = Mt19937::construct_from_seed_seq(self.seed_sequence.p()));
                rt::local!(original_serialized, string);
                {
                    rt::object!(IRObject, t = self.params_domain.serialize_corpus((*to_minimize).deref()));
                    serialize_ir_object(original_serialized, t, true);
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
                while !self.should_stop() {
                    rt::scoped!(CopyableAny, copy = CopyableAny::new_copy((*to_minimize).deref()));
                    for _ in 0..num_mutations {
                        self.params_domain.mutate(
                            copy.p(),
                            BitGenRef::new(prng),
                            Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                            true,
                        );
                    }
                    num_mutations = num_mutations.wrapping_sub(1).max(1);
                    // We compare the serialized version. Not very efficient but works for
                    // now.
                    if {
                        rt::object!(IRObject, t = self.params_domain.serialize_corpus(copy.p()));
                        rt::object!(string, t_2 = serialize_ir_object(t, true));
                        crate::lib::string::eq(t_2, original_serialized)
                    } {
                        continue;
                    }
                    self.run_one_input(Ptr::to(
                        &mut rt::scoped(FuzzTestFuzzerImplInput {
                            args: CopyableAny::new_move(copy.p()),
                            depth: 0,
                            run_time: zero_duration(),
                        })
                        .0,
                    ));
                    counter = counter.wrapping_add(1);
                    if counter == 100000 {
                        fprintf_io_file(get_stderr(), Ptr::to(&mut FormatSpecTemplate0::new(c".".p())));
                        counter = 0;
                    }
                }
                self.runtime.disable_reporter();
                // Exit code termination.
                exit(130);
            }
        }
        false
    }

    pub unsafe fn get_files_to_replay(&self, ret: Ptr<OptionalStringVector>) {
        let file_or_dir = null_safe_string_view(Ptr::new(getenv(c"FUZZTEST_REPLAY".as_ptr())));
        if file_or_dir.empty() {
            *ret.m() = OptionalStringVector::from_nullopt_t(NULLOPT);
            return;
        }
        // Try as a directory path first.
        rt::object!(vector<string, allocator<string>>, files = list_directory(rt::scoped(string::with_string_view(file_or_dir, rt::zeroed!(allocator<i8>))).0.to_basic_string_view()));
        // If not, consider it a file path.
        if files.empty() {
            files.push_back(Ptr::to(
                &mut rt::scoped(string::with_string_view(file_or_dir, rt::zeroed!(allocator<i8>))).0,
            ));
        }
        sort::<_, Ptr<string>, _, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>>(files.begin_mut(), files.end_mut());
        *ret.m() = OptionalStringVector::from_value(files);
    }

    pub unsafe fn read_reproducer_to_minimize(&self, ret: Ptr<OptionalCopyableAny>) {
        let mut file = null_safe_string_view(Ptr::new(getenv(c"FUZZTEST_MINIMIZE_REPRODUCER".as_ptr())));
        if file.empty() {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
            return;
        }
        fprintf_with_arg(
            get_stderr(),
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[*] Minimizing reproducer: %s\n".p())),
            file.p(),
        );
        rt::scoped!(OptionalCopyableAny, reproducer = OptionalCopyableAny::new());
        self.for_each_input(
            Span::from_initializer_list(initializer_list::<string>::of(
                &rt::scoped([string::with_string_view(file, rt::zeroed!(allocator<i8>))]).0,
            )),
            function_ref::FunctionRef::new::<ReadReproducerToMinimizeClosure, _>(Ptr::to(
                &mut ReadReproducerToMinimizeClosure { reproducer: reproducer.p(), file: file.p() },
            )),
            infinite_duration(),
        );
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(&reproducer.base) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                864,
                c"reproducer.has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live().internal_stream().shl_i8::<31>(Ptr::new(rt::literal(b"Failed to read minimizer file!\0"))),
            );
        }
        *ret.m() = OptionalCopyableAny::from_value_copyable_any(reproducer.deref_mut());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadReproducerToMinimizeClosure {
    pub reproducer: Ptr<OptionalCopyableAny>,
    pub file: Ptr<string_view>,
}

impl ReadReproducerToMinimizeClosure {
    #[inline]
    pub unsafe fn call(&self, p1: string_view, p2: optional_2<i32>, input: Ptr<FuzzTestFuzzerImplInput>) {
        if !!__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            &self.reproducer.base,
        ) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                860,
                c"!reproducer.has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(Ptr::new(shl_string_view(
                t.live().internal_stream().shl_i8::<26>(Ptr::new(rt::literal(b"Multiple inputs found in \0"))).raw(),
                rt::same_bytes(*self.file),
            )));
        }
        self.reproducer.assign_value(input.args.p());
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn mutate_value(
        &self,
        input: Ptr<FuzzTestFuzzerImplInput>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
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
        let mut mutations_at_once = poisson(prng.p(), 1.0).wrapping_add(1);
        while mutations_at_once > 0 {
            self.params_domain.mutate(input.args.p(), prng, metadata, /* only_shrink= */ false);
            mutations_at_once -= 1;
        }
    }

    pub unsafe fn update_corpus_distribution(&self) {
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::with_n(self.corpus.size()));
        let mut average_time = zero_duration();
        let begin = self.corpus.begin_mut::<12>();
        let end = self.corpus.end_mut::<12>();
        while !crate::lib::deque::eq(begin, end) {
            let mut i = begin.deref();
            add_assign(average_time.p().raw(), i.run_time);
            begin.inc::<12>();
        }
        average_time.div_assign(self.corpus.size());
        // Prefer faster inputs than slower inputs, the maximum bias
        // is 30x. These weights are dynamic and won't make slow-but-interesting
        // inputs neglected: As more and more "slow but touched new coverage"
        // inputs come in, the average execution time will be larger and slow input
        // will get higher weights.
        let mut i: usize = 0;
        while i < self.corpus.size() {
            *weights.index_mut(i).m() = 1e02;
            if gt(self.corpus.index_mut::<12>(i).run_time, mul(average_time, 10)) {
                *weights.index_mut(i).m() = 1e01;
            } else if gt(self.corpus.index_mut::<12>(i).run_time, mul(average_time, 4)) {
                *weights.index_mut(i).m() = 25.0;
            } else if gt(self.corpus.index_mut::<12>(i).run_time, mul(average_time, 2)) {
                *weights.index_mut(i).m() = 5e01;
            } else if gt(mul(self.corpus.index_mut::<12>(i).run_time, 3), mul(average_time, 4)) {
                *weights.index_mut(i).m() = 75.0;
            } else if lt_duration(mul(self.corpus.index_mut::<12>(i).run_time, 4), average_time) {
                *weights.index_mut(i).m() = 3e02;
            } else if lt_duration(mul(self.corpus.index_mut::<12>(i).run_time, 3), average_time) {
                *weights.index_mut(i).m() = 2e02;
            } else if lt_duration(mul(self.corpus.index_mut::<12>(i).run_time, 2), average_time) {
                *weights.index_mut(i).m() = 1.5e02;
            }
            i += 1;
        }
        rt::object!(t = discrete_distribution::construct_with_begin(weights.begin_mut(), weights.end_mut()));
        self.corpus_distribution.assign_move(t);
    }

    /// Runs on `sample` and returns new coverage and run time. If there's new
    /// coverage, outputs updated runtime stats. Additionally, if `write_to_file`
    /// is true, tries to write the sample to a file.
    pub unsafe fn try_sample(&self, sample: Ptr<FuzzTestFuzzerImplInput>, write_to_file: bool) -> RunResult {
        let run_result = self.run_one_input(sample);
        if self.runtime.external_failure_detected() {
            // We detected a non fatal failure. Record it separately to minimize it
            // locally.
            self.minimal_non_fatal_counterexample.assign_value(sample);
        }
        if !run_result.new_coverage {
            return run_result;
        }
        if write_to_file {
            self.try_write_corpus_file(sample);
        }
        self.m().stats.useful_inputs = self.stats.useful_inputs.wrapping_add(1);
        self.m().stats.edges_covered = self.corpus_coverage.get_number_of_covered_edges();
        let fuzzing_time = sub_time(now(), self.stats.start_time);
        let runs_per_sec: i32 = rt::f64_to_i32(self.stats.runs as f64 / to_double_seconds(fuzzing_time));
        {
            rt::temp!(t, string);
            fprintf_usize(get_stderr(), Ptr::to(&mut FormatSpecTemplate655355::<655355, 524292, 655355>::new(c"[*] Corpus size: %5d | Edges covered: %6d | Fuzzing time: %16s | Total runs:  %1.2e | Runs/secs: %5d | Max stack usage: %8d\n".p())), self.stats.useful_inputs.p(), self.stats.edges_covered.p(), {
                format_duration(t.p().raw(), fuzzing_time);
                t.live()
            }, self.stats.runs.p(), runs_per_sec.p(), self.stats.max_stack_used.p());
        }
        run_result
    }

    /// Runs on `sample` and records it into the in-memory corpus if it finds new
    /// coverage. If `write_to_file` is set, tries to write the corpus data to a
    /// file when recording it. Updates the memory dictionary on new coverage, and
    /// occasionally even if there is no new coverage.
    pub unsafe fn try_sample_and_update_in_memory_corpus(
        &self,
        sample: Ptr<FuzzTestFuzzerImplInput>,
        write_to_file: bool,
    ) {
        let RunResult { new_coverage, run_time } = self.try_sample(sample, write_to_file);
        if !self.execution_coverage.is_null() && (self.stats.runs % 4096 == 0 || new_coverage) {
            let coverage = get_execution_coverage();
            self.params_domain.update_memory_dictionary(
                sample.args.p(),
                if coverage.is_null() { Ptr::null() } else { coverage.get_tables_of_recent_compares() },
            );
        }
        if !new_coverage {
            return;
        }
        // New coverage, update corpus and weights.
        sample.m().run_time = run_time;
        self.corpus.push_back::<12>(sample);
        self.update_corpus_distribution();
    }

    /// Iterates over inputs in `files` and calls `consume` on each input.
    /// `consume` is a function that takes a file path, an optional blob index in
    /// the file (for blob files with multiple blobs), and an input in the given
    /// file at the given blob index (if applicable). When `timeout` is reached
    /// before calling the `consume` on an input, the iteration stops and the rest
    /// of the inputs won't be consumed.
    pub unsafe fn for_each_input(
        &self,
        files: Span<string>,
        consume: function_ref::FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)>,
        timeout: Duration,
    ) {
        for_each_serialized_input(
            files,
            FunctionRef_2::new::<ForEachInputClosure, _>(Ptr::to(&mut ForEachInputClosure {
                this_: self.p(),
                consume,
            })),
            timeout,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachInputClosure {
    pub this_: Ptr<FuzzTestFuzzerImpl>,
    pub consume: function_ref::FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)>,
}

impl ForEachInputClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Status>, file_path: string_view, blob_idx: optional_2<i32>, data: Ptr<string>) {
        rt::object!(StatusOr<CopyableAny>, corpus_value = self.this_.try_parse(data.to_basic_string_view()));
        if !corpus_value.ok() {
            *ret.m() = Status::new_copy(corpus_value.status());
            return;
        }
        {
            let file_path_2 = file_path;
            let blob_idx_2 = blob_idx;
            rt::scoped!(
                FuzzTestFuzzerImplInput,
                t = FuzzTestFuzzerImplInput {
                    args: CopyableAny::new_move((*corpus_value.cast::<OperatorBase<CopyableAny>>()).deref_move()),
                    depth: 0,
                    run_time: zero_duration()
                }
            );
            self.consume.call_string_view_fuzz_test_fuzzer_impl_input(file_path_2, blob_idx_2, t.p());
        }
        ok_status(ret);
    }
}

impl FuzzTestFuzzerImpl {
    /// Returns true if we're in minimization mode.
    pub unsafe fn minimize_corpus_if_in_minimization_mode(&self, mut prng: BitGenRef) -> bool {
        let inputdir = null_safe_string_view(Ptr::new(getenv(c"FUZZTEST_MINIMIZE_TESTSUITE_DIR".as_ptr())));
        if inputdir.empty() {
            return false;
        }
        rt::object!(vector<string, allocator<string>>, files = list_directory(rt::scoped(string::with_string_view(inputdir, rt::zeroed!(allocator<i8>))).0.to_basic_string_view()));
        // Shuffle to potentially improve previously minimized corpus.
        shuffle::<_, _, usize>(files.begin_mut(), files.end_mut(), prng.p());
        // file_path
        // blob_idx
        self.for_each_input(
            Span::from_vector(files),
            function_ref::FunctionRef::new::<MinimizeCorpusIfInMinimizationModeClosure, _>(Ptr::to(
                &mut MinimizeCorpusIfInMinimizationModeClosure { this_: self.p() },
            )),
            infinite_duration(),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizeCorpusIfInMinimizationModeClosure {
    pub this_: Ptr<FuzzTestFuzzerImpl>,
}

impl MinimizeCorpusIfInMinimizationModeClosure {
    #[inline]
    pub unsafe fn call(&self, p1: string_view, p2: optional_2<i32>, input: Ptr<FuzzTestFuzzerImplInput>) {
        self.this_.try_sample(input, /* write_to_file= */ true);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn try_read_corpus_from_files(
        &self,
        ret: Ptr<vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>>,
    ) {
        *ret.m() = vector::new();
        let _inputs = rt::guard(ret);
        let inputdir = null_safe_string_view(Ptr::new(getenv(c"FUZZTEST_TESTSUITE_IN_DIR".as_ptr())));
        if inputdir.empty() {
            core::mem::forget(_inputs);
            return;
        }
        rt::object!(vector<string, allocator<string>>, files = list_directory(rt::scoped(string::with_string_view(inputdir, rt::zeroed!(allocator<i8>))).0.to_basic_string_view()));
        // file_path
        // blob_idx
        self.for_each_input(
            Span::from_vector(files),
            function_ref::FunctionRef::new::<TryReadCorpusFromFilesClosure, _>(Ptr::to(
                &mut TryReadCorpusFromFilesClosure { inputs: ret },
            )),
            infinite_duration(),
        );
        core::mem::forget(_inputs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryReadCorpusFromFilesClosure {
    pub inputs: Ptr<vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>>,
}

impl TryReadCorpusFromFilesClosure {
    #[inline]
    pub unsafe fn call(&self, p1: string_view, p2: optional_2<i32>, input: Ptr<FuzzTestFuzzerImplInput>) {
        self.inputs.push_back_move_2(input);
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn try_write_corpus_file(&self, input: Ptr<FuzzTestFuzzerImplInput>) {
        if self.corpus_out_dir.empty() {
            return;
        }
        if {
            rt::object!(IRObject, t = self.params_domain.serialize_corpus(input.args.p()));
            rt::object!(string, t_2 = serialize_ir_object(t, true));
            rt::object!(string, t_3 = write_data_to_dir(t_2.to_basic_string_view(), self.corpus_out_dir));
            t_3.empty()
        } {
            fprintf_io_file(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate0::new(c"[!] Failed to write corpus file.\n".p())),
            );
        }
    }

    pub unsafe fn initialize_corpus(&self, mut prng: BitGenRef) {
        rt::object!(vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>, inputs = self.try_read_corpus_from_files());
        // Since inputs processed earlier have the adventage of increasing coverage
        // and being kept in corpus, shuffle the input order to make it fair.
        shuffle::<_, _, usize>(inputs.begin_mut(), inputs.end_mut(), prng.p());
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            self.try_sample_and_update_in_memory_corpus(
                Ptr::to(&mut rt::scoped(FuzzTestFuzzerImplInput::new_move(input)).0),
                /* write_to_file= */ false,
            );
        }
        if self.corpus.empty() {
            rt::temp!(t, FuzzTestFuzzerImplInput);
            self.try_sample_and_update_in_memory_corpus(
                {
                    let v = t.p();
                    self.params_domain.init(v.args.p(), prng);
                    v.m().depth = 0;
                    v.m().run_time = zero_duration();
                    t.live()
                },
                true,
            );
        }
    }

    pub unsafe fn should_stop(&self) -> bool {
        if self.runs_limit.has_value() && self.stats.runs >= *self.runs_limit.deref_mut() {
            return true;
        }
        if ne_time(self.time_limit, infinite_future()) && gt_time(now(), self.time_limit) {
            return true;
        }
        self.runtime.termination_requested()
    }

    pub unsafe fn populate_from_seeds(&self, corpus_files: Ptr<vector<string, allocator<string>>>) {
        {
            rt::local!(range, vector<CopyableAny, allocator<CopyableAny>>);
            self.fixture_driver.get_seeds(range);
            let _range = rt::guard(range);
            for seed in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                // Dump the seed to the corpus so that it is present when the corpus is
                // used in minimization or coverage replay.
                // write_to_file=
                self.try_sample_and_update_in_memory_corpus(
                    Ptr::to(
                        &mut rt::scoped(FuzzTestFuzzerImplInput {
                            args: CopyableAny::new_copy(seed),
                            depth: 0,
                            run_time: zero_duration(),
                        })
                        .0,
                    ),
                    true,
                );
            }
        }
        // file_path
        // blob_idx
        self.for_each_input(
            Span::from_vector(corpus_files),
            function_ref::FunctionRef::new::<PopulateFromSeedsClosure, _>(Ptr::to(&mut PopulateFromSeedsClosure {
                this_: self.p(),
            })),
            infinite_duration(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopulateFromSeedsClosure {
    pub this_: Ptr<FuzzTestFuzzerImpl>,
}

impl PopulateFromSeedsClosure {
    #[inline]
    pub unsafe fn call(&self, p1: string_view, p2: optional_2<i32>, input: Ptr<FuzzTestFuzzerImplInput>) {
        // Dump the seed to the corpus so that it is present when
        // the corpus is used in minimization or coverage replay.
        // write_to_file=
        self.this_.try_sample_and_update_in_memory_corpus(
            Ptr::to(&mut rt::scoped(FuzzTestFuzzerImplInput::new_move(input)).0),
            true,
        );
    }
}

pub unsafe fn populate_limits(configuration: Ptr<Configuration>, execution_coverage: Ptr<ExecutionCoverage>) {
    // centipede_adaptor would populate the limits to Centipede.

    if !execution_coverage.is_null() {
        execution_coverage.set_stack_limit(configuration.stack_limit);
    }
}

impl FuzzTestFuzzerImpl {
    /// TODO(fniksic): Refactor to reduce code complexity and improve readability.
    pub unsafe fn run_in_unit_test_mode(&self, configuration: Ptr<Configuration>) -> bool {
        self.runtime.set_current_test(self.test, configuration);
        self.runtime.enable_reporter(self.stats.p(), Some(|| now()));
        self.runtime.set_skipping_requested(false);
        {
            let mut t = rt::room!(RunInUnitTestModeClosure);
            let a = self.fixture_driver.arrow();
            rt::object!(
                AnyInvocable<Impl>,
                t_2 = AnyInvocable::<Impl>::construct::<RunInUnitTestModeClosure>({
                    t = RunInUnitTestModeClosure { this_: self.p(), configuration };
                    t.p()
                })
            );
            a.dyn_run_fuzz_test(t_2);
        }
        self.runtime.disable_reporter();
        self.runtime.set_current_test(Ptr::null(), Ptr::null());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInUnitTestModeClosure {
    pub this_: Ptr<FuzzTestFuzzerImpl>,
    pub configuration: Ptr<Configuration>,
}

impl RunInUnitTestModeClosure {
    #[inline]
    pub unsafe fn call(&self) {
        if self.this_.runtime.skipping_requested() {
            {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    get_stderr(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(
                        c"[.] Skipping %s per request from the test setup.\n".p(),
                    )),
                    {
                        self.this_.test.full_name(t.p());
                        t.live()
                    },
                );
            }
            return;
        }
        rt::object!(RuntimeWatchdog, watchdog = self.this_.runtime.create_watchdog());
        populate_limits(self.configuration, self.this_.execution_coverage);
        // TODO(sbenzaquen): Currently, some infrastructure code assumes that replay
        // works in unit test mode, so we support it. However, we would like to
        // limit replaying to fuzzing mode only, where we can guarantee that only
        // a single FUZZ_TEST is selected to run. Once we make sure that no
        // existing infra tries to replay in unit test mode, we can remove this.
        if self.this_.replay_inputs_if_available(self.configuration) {
            // If ReplayInputs returns, it means the replay didn't crash.
            // In replay mode, we only replay.
            return;
        }
        rt::object!(corpus_database = CorpusDatabase::construct(self.configuration));
        let mut replay_input = bind_front(
            Ptr::to(&mut rt::MemberFn::new(
                FuzzTestFuzzerImpl::replay_input_plain
                    as unsafe fn(*mut FuzzTestFuzzerImpl, string_view, usize, *const FuzzTestFuzzerImplInput),
            )),
            self.this_,
        );
        {
            rt::temp!(t, string);
            rt::temp!(t_2, vector<string, allocator<string>>);
            self.this_.for_each_input(
                Span::from_vector({
                    self.this_.test.full_name(t.p());
                    corpus_database.get_regression_inputs(t_2.p(), t.live().to_basic_string_view());
                    t_2.live()
                }),
                function_ref::FunctionRef::new::<Ptr<__bind_front_t<Ptr<FuzzTestFuzzerImpl>>>, _>(replay_input.p()),
                infinite_duration(),
            );
        }
        rt::local!(coverage_inputs, vector<string, allocator<string>>);
        {
            rt::object!(string, t = self.this_.test.full_name());
            corpus_database.get_coverage_inputs_if_any(coverage_inputs, t.to_basic_string_view());
        }
        let _coverage_inputs = rt::guard(coverage_inputs);
        // Replay a random subset of the coverage input until reach the timeout.
        rt::local!(prng = Mt19937::construct_from_seed_seq(self.this_.seed_sequence.p()));
        shuffle::<_, _, usize>(coverage_inputs.begin_mut(), coverage_inputs.end_mut(), prng);
        self.this_.for_each_input(
            Span::from_vector(coverage_inputs),
            function_ref::FunctionRef::new::<Ptr<__bind_front_t<Ptr<FuzzTestFuzzerImpl>>>, _>(replay_input.p()),
            self.configuration.get_time_limit_per_test(),
        );
        self.this_.runtime.set_run_mode(RunMode::UnitTest);
        // If crashing inputs are reported, there's no need for a smoke test.
        if corpus_database.use_crashing_inputs() {
            return;
        }
        self.this_.populate_from_seeds(
            /* corpus_files= */ Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
        let mut duration = seconds_i32(1);
        let fuzz_for = null_safe_string_view(Ptr::new(getenv(c"FUZZTEST_FUZZ_FOR".as_ptr())));
        if !fuzz_for.empty() {
            if !parse_duration(rt::same_bytes(fuzz_for), duration.p().raw()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    1119,
                    c"absl::ParseDuration(fuzz_for, &duration)".as_ptr(),
                );
                rt::zeroed!(Voidify).and(Ptr::new(shl_string_view(
                    t.live()
                        .internal_stream()
                        .shl_i8::<47>(Ptr::new(rt::literal(b"Could not parse duration in FUZZTEST_FUZZ_FOR=\0")))
                        .raw(),
                    rt::same_bytes(fuzz_for),
                )));
            }
        }
        let time_limit = add(self.this_.stats.start_time, duration);
        let mut mutation = rt::room!(FuzzTestFuzzerImplInput);
        self.this_.params_domain.init(mutation.args.p(), BitGenRef::new(prng));
        mutation.depth = 0;
        mutation.run_time = zero_duration();
        let _mutation = rt::guard(mutation.p());
        let max_iterations = if eq_duration(duration, zero_duration()) { 0i32 } else { 10000i32 } as usize;
        let mut i: i32 = 0;
        while (i as usize) < max_iterations {
            self.this_.runtime.set_external_failure_detected(false);
            self.this_.run_one_input(mutation.p());
            if self.this_.runtime.external_failure_detected() {
                break;
            }
            // We mutate the value, except that every num_mutations_per_value we
            // generate a new one through Init.
            let num_mutations_per_value: usize = 100;
            if i as usize % num_mutations_per_value < 100 - 1 {
                self.this_.mutate_value(
                    mutation.p(),
                    BitGenRef::new(prng),
                    Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                );
            } else {
                rt::object!(CopyableAny, t = self.this_.params_domain.init(BitGenRef::new(prng)));
                mutation.args.assign_move(t);
            }
            if gt_time(now(), time_limit) {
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
    pub unsafe fn run_one_input(&self, input: Ptr<FuzzTestFuzzerImplInput>) -> RunResult {
        self.m().stats.runs = self.stats.runs.wrapping_add(1);
        rt::object!(MoveOnlyAny, mut untyped_args = self.params_domain.get_value(input.args.p()));
        let mut debug_args = RuntimeArgs { corpus_value: input.args.p(), domain: self.params_domain.p() };
        self.runtime.set_current_args(debug_args.p());
        // Reset and observe the coverage map and start tracing in
        // the tightest scope possible. In particular, we can't include the call
        // to GetValue in the scope as it will run user code.
        if !self.execution_coverage.is_null() {
            self.execution_coverage.reset_state();
        }
        let start = now();
        self.runtime.on_test_iteration_start(start.p());
        // Set tracing after absl::now(), otherwise it will make
        // FuzzingModeTest.MinimizesDuplicatedCorpustest flaky because
        // randomness in absl::now() being traced by cmp coverage.
        if !self.execution_coverage.is_null() {
            self.execution_coverage.set_is_tracing(true);
        }
        self.runtime.set_skipping_requested(false);
        {
            let mut t = rt::room!(RunOneInputClosure);
            let a = self.fixture_driver.arrow();
            rt::object!(
                AnyInvocable<Impl>,
                t_2 = AnyInvocable::<Impl>::construct::<RunOneInputClosure>({
                    t = RunOneInputClosure { this_: self.p(), untyped_args: untyped_args.p() };
                    t.p()
                })
            );
            a.dyn_run_fuzz_test_iteration(t_2);
        }
        if !self.execution_coverage.is_null() {
            self.execution_coverage.set_is_tracing(false);
        }
        let run_time = sub_time(now(), start);
        let mut new_coverage = false;
        if !self.execution_coverage.is_null() && !self.runtime.skipping_requested() {
            new_coverage = self.corpus_coverage.update(self.execution_coverage);
            self.m().stats.max_stack_used = self.stats.max_stack_used.max(self.execution_coverage.max_stack_used());
        }
        self.runtime.on_test_iteration_end();
        self.runtime.unset_current_args();
        RunResult { new_coverage, run_time }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunOneInputClosure {
    pub this_: Ptr<FuzzTestFuzzerImpl>,
    pub untyped_args: Ptr<MoveOnlyAny>,
}

impl RunOneInputClosure {
    #[inline]
    pub unsafe fn call(&self) {
        if !self.this_.runtime.skipping_requested() {
            self.this_.fixture_driver.test(self.untyped_args);
        }
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn minimize_non_fatal_failure_locally(&self, mut prng: BitGenRef) {
        // We try to minimize the counterexample until we reach a point where no new
        // failures are found.
        // We stop when run kMaxTriedWithoutFailure consecutive runs without finding a
        // smaller failure, but also add a time limit in case each iteration takes too
        // long.
        let deadline = *min(Ptr::to(&mut add(now(), minutes(1))), self.time_limit.p());
        let mut tries_without_failure: i32 = 0;
        let max_tried_without_failure: i32 = 10000;
        while tries_without_failure < max_tried_without_failure && lt(now(), deadline) {
            if !__optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::has_value(&self.minimal_non_fatal_counterexample.base) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(t.p().raw(), c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(), 1210, c"minimal_non_fatal_counterexample_.has_value()".as_ptr());
                rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<57>(Ptr::new(rt::literal(b"Caller didn't populate minimal_non_fatal_counterexample_\0"))));
            }
            rt::scoped!(
                FuzzTestFuzzerImplInput,
                copy = FuzzTestFuzzerImplInput::new_copy(self.minimal_non_fatal_counterexample.deref_mut())
            );
            // Mutate a random number of times, in case one is not enough to
            // reach another failure, but prefer a low number of mutations (thus Zipf).
            let mut num_mutations = zipf::<i32>(prng.p(), 10, 2.0, 1.0);
            while num_mutations >= 0 {
                self.params_domain.mutate(
                    copy.args.p(),
                    prng,
                    Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                    true,
                );
                num_mutations -= 1;
            }
            // Only run it if it actually is different. Random mutations might
            // not actually change the value, or we have reached a minimum that can't be
            // minimized anymore.
            if {
                rt::object!(
                    IRObject,
                    t = self
                        .params_domain
                        .serialize_corpus(self.minimal_non_fatal_counterexample.arrow_mut_2().args.p())
                );
                rt::object!(string, t_2 = serialize_ir_object(t, true));
                rt::object!(IRObject, t_3 = self.params_domain.serialize_corpus(copy.args.p()));
                rt::object!(string, t_4 = serialize_ir_object(t_3, true));
                !crate::lib::string::eq(t_2, t_4)
            } {
                self.runtime.set_external_failure_detected(false);
                self.run_one_input(copy.p());
                if self.runtime.external_failure_detected() {
                    // Found a smaller one, record it and reset the counter.
                    self.minimal_non_fatal_counterexample.assign_value_fuzz_test_fuzzer_impl_input(copy.p());
                    tries_without_failure = 0;
                    continue;
                }
            }
            tries_without_failure = tries_without_failure.wrapping_add(1);
        }
    }

    /// TODO(fniksic): Refactor to reduce code complexity and improve readability.
    pub unsafe fn run_in_fuzzing_mode(
        &self,
        p1: Ptr<i32>,
        p2: Ptr<Ptr<Ptr<i8>>>,
        configuration: Ptr<Configuration>,
    ) -> bool {
        if is_silence_target_enabled() {
            silence_target_stdout_and_stderr();
        }
        self.runtime.set_current_test(self.test, configuration);
        self.runtime.enable_reporter(self.stats.p(), Some(|| now()));
        self.runtime.set_skipping_requested(false);
        let mut success = false;
        self.fixture_driver.dyn_run_fuzz_test(Ptr::to(
            &mut rt::scoped(AnyInvocable::<Impl>::new(Ptr::to(&mut RunInFuzzingModeClosure {
                this_: self.p(),
                success: success.p(),
                configuration,
            })))
            .0,
        ));
        self.runtime.disable_reporter();
        self.runtime.set_current_test(Ptr::null(), Ptr::null());
        success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInFuzzingModeClosure {
    pub this_: Ptr<FuzzTestFuzzerImpl>,
    pub success: Ptr<bool>,
    pub configuration: Ptr<Configuration>,
}

impl RunInFuzzingModeClosure {
    #[inline]
    pub unsafe fn call(&self) {
        if self.this_.runtime.skipping_requested() {
            {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    get_stderr(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(
                        c"[.] Skipping %s per request from the test setup.\n".p(),
                    )),
                    {
                        self.this_.test.full_name(t.p());
                        t.live()
                    },
                );
            }
            *self.success.m() = true;
            return;
        }
        rt::object!(RuntimeWatchdog, watchdog = self.this_.runtime.create_watchdog());
        populate_limits(self.configuration, self.this_.execution_coverage);
        self.this_.runtime.set_run_mode(RunMode::Fuzz);
        if self.this_.replay_inputs_if_available(self.configuration) {
            // If ReplayInputs returns, it means the replay didn't crash.
            // We don't want to actually run the fuzzer so exit now.
            *self.success.m() = true;
            return;
        }
        if self.this_.execution_coverage.is_null() {
            fprintf_io_file(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate0::new(
                    c"\n\n[!] To fuzz, please build with --config=fuzztest.\n\n\n".p(),
                )),
            );
            return;
        }
        self.this_.m().stats.total_edges = self.this_.execution_coverage.get_counter_map().size();
        rt::local!(prng = Mt19937::construct_from_seed_seq(self.this_.seed_sequence.p()));
        if self.this_.minimize_corpus_if_in_minimization_mode(BitGenRef::new(prng)) {
            fprintf_with_arg(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate::<655355>::new(
                    c"[*] Selected %d corpus inputs in minimization mode - exiting.\n".p(),
                )),
                self.this_.stats.useful_inputs.p(),
            );
            *self.success.m() = true;
            return;
        }
        rt::object!(corpus_database = CorpusDatabase::construct(self.configuration));
        {
            rt::temp!(t, string);
            rt::temp!(t_2, vector<string, allocator<string>>);
            self.this_.populate_from_seeds({
                self.this_.test.full_name(t.p());
                corpus_database.get_coverage_inputs_if_any(t_2.p(), t.live().to_basic_string_view());
                t_2.live()
            });
        }
        self.this_.initialize_corpus(BitGenRef::new(prng));
        if !!self.this_.corpus.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                1289,
                c"!corpus_.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<74>(Ptr::new(rt::literal(
                b"No seed input coverage registered. Test function might be uninstrumented?\0",
            ))));
        }
        let runs_per_init: usize = 32000;
        let mut next_init = runs_per_init;
        let max_fuzzing_runs_env = Ptr::new(getenv(c"FUZZTEST_MAX_FUZZING_RUNS".as_ptr()));
        if !max_fuzzing_runs_env.is_null() {
            let mut max_fuzzing_runs: usize = 0;
            if simple_atoi(string_view::from_value(max_fuzzing_runs_env), max_fuzzing_runs.p()) {
                fprintf_with_arg(
                    get_stderr(),
                    Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"[.] Limiting to %d fuzzing runs.\n".p())),
                    max_fuzzing_runs.p(),
                );
                self.this_.m().runs_limit =
                    optional_2::from_value(self.this_.stats.runs.wrapping_add(max_fuzzing_runs));
            } else {
                fprintf_io_file(get_stderr(), Ptr::to(&mut FormatSpecTemplate0::new(c"[!] Failed to parse FUZZTEST_MAX_FUZZING_RUNS as non-negative integer - will not limit fuzzing runs.\n".p())));
            }
        }
        let time_limit_per_test = self.configuration.get_time_limit_per_test();
        if time::ne(time_limit_per_test, infinite_duration()) {
            {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    get_stderr(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[.] Fuzzing timeout set to: %s\n".p())),
                    {
                        format_duration(t.p().raw(), time_limit_per_test);
                        t.live()
                    },
                );
            }
            self.this_.m().time_limit = add(self.this_.stats.start_time, time_limit_per_test);
        }
        self.this_.runtime.set_should_terminate_on_non_fatal_failure(false);
        let try_input_and_process_counterexample = move |input: Ptr<FuzzTestFuzzerImplInput>| {
            self.this_.try_sample_and_update_in_memory_corpus(
                Ptr::to(&mut rt::scoped(FuzzTestFuzzerImplInput::new_move(input)).0),
                true,
            );
            if __optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::has_value(&self.this_.minimal_non_fatal_counterexample.base) {
                // We found a failure, let's minimize it here.
                self.this_.minimize_non_fatal_failure_locally(BitGenRef::new(prng));
                // Once we have minimized enough, let it crash with the best sample we
                // got.
                // TODO(sbenzaquen): Consider a different approach where we don't retry
                // the failing sample to force a crash. Instead, we could store the
                // information from the first failure and generate a report manually.
                self.this_.runtime.set_should_terminate_on_non_fatal_failure(true);
                self.this_.runtime.set_external_failure_detected(false);
                self.this_.run_one_input(self.this_.minimal_non_fatal_counterexample.deref_mut());
            }
        };
        // First briefly try the initial values to account for seeded domains and
        // possible special values.
        let initial_values_to_try: i32 = 32;
        let mut i: i32 = 0;
        while i < initial_values_to_try && !self.this_.should_stop() {
            {
                rt::temp!(t, FuzzTestFuzzerImplInput);
                let v = t.p();
                self.this_.params_domain.init(v.args.p(), BitGenRef::new(prng));
                v.m().depth = 0;
                v.m().run_time = zero_duration();
                try_input_and_process_counterexample(t.live());
            }
            i += 1;
        }
        let mut mutation_metadata = MutationMetadata::new();
        let coverage = get_execution_coverage();
        if !coverage.is_null() {
            mutation_metadata.cmp_tables = coverage.get_tables_of_recent_compares();
        }
        // Fuzz corpus elements in round robin fashion.
        while !self.this_.should_stop() {
            let mut input_to_mutate = rt::room!(FuzzTestFuzzerImplInput);
            let next_init = next_init.p();
            (move |ret: Ptr<FuzzTestFuzzerImplInput>| {
                // Try a brand new random element every now and then.
                // Otherwise, go to next corpus element in queue.
                if self.this_.stats.runs > *next_init {
                    *next_init.m() = self.this_.stats.runs.wrapping_add(runs_per_init);
                    self.this_.params_domain.init(ret.args.p(), BitGenRef::new(prng));
                    ret.m().depth = 0;
                    ret.m().run_time = zero_duration();
                } else {
                    let idx = self.this_.corpus_distribution.call(prng) as usize;
                    if !(0 <= idx && idx < self.this_.corpus.size()) {
                        rt::temp!(t, LogMessageFatal);
                        construct_with_file_and_failure_msg(
                            t.p().raw(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                            1356,
                            c"0 <= idx && idx < corpus_.size()".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<36>(Ptr::new(rt::literal(b"Corpus input weights are outdated!\n\0"))),
                        );
                    }
                    *ret.m() = FuzzTestFuzzerImplInput::new_copy(self.this_.corpus.index_mut::<12>(idx));
                }
            })(input_to_mutate.p());
            let _input_to_mutate = rt::guard(input_to_mutate.p());
            let mutations_per_input: i32 = 32;
            for _ in 0..mutations_per_input {
                if self.this_.should_stop() {
                    break;
                }
                rt::scoped!(FuzzTestFuzzerImplInput, mutation = FuzzTestFuzzerImplInput::new_copy(input_to_mutate.p()));
                self.this_.mutate_value(mutation.p(), BitGenRef::new(prng), mutation_metadata.p());
                try_input_and_process_counterexample(Ptr::to(
                    &mut rt::scoped(FuzzTestFuzzerImplInput::new_move(mutation.p())).0,
                ));
            }
        }
        fprintf_io_file(get_stderr(), Ptr::to(&mut FormatSpecTemplate0::new(c"\n[.] Fuzzing was terminated.\n".p())));
        self.this_.runtime.print_final_stats_on_default_sink();
        fprintf_io_file(get_stderr(), Ptr::to(&mut FormatSpecTemplate0::new(c"\n".p())));
        *self.success.m() = true;
    }
}

/// Returns the name of a regression test that replays `test_name` on the
/// crashing input at `crashing_input_path`.
pub unsafe fn regression_test_name_for_crashing_input(
    ret: Ptr<StatusOr<string>>,
    test_name: string_view,
    crashing_input_path: string_view,
) {
    rt::object!(
        StatusOr<InputFileComponents>,
        components = parse_crashing_input_filename(string_view::with_value(
            crashing_input_path.data(),
            crashing_input_path.size()
        ))
    );
    if !components.ok() {
        {
            rt::object!(Status, t = components.status_move());
            ret.construct_from_status(t);
        }
        return;
    }
    let mut t = rt::room!(AlphaNum);
    let mut t_3 = rt::room!(AlphaNum);
    let mut t_4 = rt::room!(AlphaNum);
    rt::temp!(t_2, string);
    ret.construct_from_value({
        t = AlphaNum::from_string_view(test_name);
        t_3 = AlphaNum::new(c"/Regression/".p());
        t_4 = AlphaNum::from_string(components.cast::<OperatorBase<InputFileComponents>>().arrow_mut().bug_id.p());
        str_cat_with_alpha_num(t_2.p().raw(), t.p().raw(), t_3.p().raw(), t_4.p().raw());
        t_2.live()
    });
}
