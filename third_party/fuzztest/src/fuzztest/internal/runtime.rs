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

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy, New};
use crate::experimental::redline::commands::roundtrip_command;
use crate::imports::{
    __errno_location, _exit, abort, add_assign, atexit, cerr, construct_with_file, construct_with_file_and_failure_msg,
    destroy_47, exit, fflush, format_duration, getenv, getrusage, join, now, parse_duration, pthread_sigmask, raise,
    shl, shl_string_view, sigaddset, sigemptyset, str_cat, str_cat_with_c, str_cat_with_c_and_d, str_replace_all,
    strerror, to_double_seconds,
};
use crate::lib::string;
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::function_ref::{FunctionRef_13, FunctionRef_18, FunctionRef_2};
use crate::lib::absl::functional::internal::any_invocable::{CoreImplFuzzTest, CoreImplStringView, Impl, Impl_2};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::absl::random::distributions::{poisson, zipf};
use crate::lib::absl::strings::str_format;
use crate::lib::absl::strings::internal::str_format::bind;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate524292_524292_524292, FormatSpecTemplate524292_655355_524292, FormatSpecTemplate655355_524292,
    FormatSpecTemplate655355_655355_655355, FormatSpecTemplate_2,
};
use crate::lib::absl::strings::internal::str_split_internal::{ConvertibleToStringView, SplitIterator, Splitter, ne};
use crate::lib::absl::strings::match_::str_contains;
use crate::lib::absl::strings::numbers::simple_atoi;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_format::{
    FormatRawSink, f_print_f, f_print_f_format_spec_template, format, format_2, str_format_3,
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
use crate::lib::algorithm::{min, shuffle};
use crate::lib::atomic::{
    AtomicBaseBool, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, atomic, atomic_flag,
};
use crate::lib::deque::{DequeIteratorFuzzTestFuzzerImplInput, deque};
use crate::lib::filesystem::{div, path};
use crate::lib::functional::{__bind_front_t, bind_front, function_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{WrapIterFn, begin, end, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{UniquePtrFuzzTestFuzzer, UniquePtrUntypedFixtureDriver, allocator, default_delete, eq_unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseCopyableAny, OptionalMoveBaseFuzzTestFuzzerImplInput, OptionalMoveBaseIRObject,
    OptionalMoveBaseStringVector, OptionalStorageBaseCopyableAny, OptionalStorageBaseFuzzTestFuzzerImplInput,
    OptionalStorageBaseStringBasicString, OptionalStringBasicString, optional, optional_2,
};
use crate::lib::random::{MersenneTwisterEngine32, seed_seq};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::thread::{thread, yield_};
use crate::lib::utility::PairStringViewBasicStringViewStringView;
use crate::lib::vector::{
    VectorCopyableAnyAllocator, VectorF64Allocator, VectorFnAnyInvocableAllocator, VectorFuzzTestFuzzerImplInput,
    VectorStringAllocator,
};
use crate::lib::x86_64_linux_gnu::bits::resource::RUSAGE_SELF;
use crate::lib::x86_64_linux_gnu::bits::sigaction::{SigactionUnion, sigaction};
use crate::lib::x86_64_linux_gnu::bits::siginfo_consts::SI_TIMER;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::src::builtins::builtins_collections_gen;
use crate::src::compiler::turboshaft::wasm_wrappers;
use crate::src::copies::lib::algorithm::sort_string;
use crate::src::execution::isolate;
use crate::test_::unittests::copies::lib::absl::functional::function_ref::FunctionRef;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    f_print_f_io_file, f_print_f_str, f_print_f_usize, format_format_raw_sink, format_i32, format_usize,
};
use crate::test_::unittests::copies::lib::absl::time::time::{minutes, mul, seconds_i32};
use crate::test_::unittests::copies::lib::algorithm::find_if_old_signal_handler;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::bazel::verify_bazel_has_enough_time_to_run_test;
use crate::third_party::fuzztest::src::common::crashing_input_filename::{
    InputFileComponents, parse_crashing_input_filename,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::corpus_database::CorpusDatabase;
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::{
    CorpusCoverage, ExecutionCoverage, get_execution_coverage,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{GenericPrinter, UntypedDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    UntypedFixtureDriver, UntypedFixtureDriverVtable,
};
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
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;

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
    pub vptr: *const rt::Table,
}

impl FuzzTestFuzzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const FUZZ_TEST_FUZZER_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerVtable {
    pub destroy: unsafe fn(*mut FuzzTestFuzzer),
    pub delete: unsafe fn(*mut FuzzTestFuzzer),
    pub run_in_unit_test_mode: unsafe fn(*mut FuzzTestFuzzer, *const Configuration) -> bool,
    pub run_in_fuzzing_mode: unsafe fn(*mut FuzzTestFuzzer, *mut i32, *mut *mut *mut i8, *const Configuration) -> bool,
}

pub static FUZZ_TEST_FUZZER_VTABLE: rt::Const<(rt::VTable<FuzzTestFuzzerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuzzTestFuzzerVtable {
        destroy: FuzzTestFuzzer::destroy,
        delete: |p0| unsafe {
            FuzzTestFuzzer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_in_unit_test_mode: |p0, p1| rt::pure_virtual(),
        run_in_fuzzing_mode: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTest {
    pub test_info: BasicTestInfo,
    pub make: AnyInvocable<Impl_2<CoreImplFuzzTest>>,
}

impl FuzzTest {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        test_info: *mut BasicTestInfo,
        factory: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
    ) {
        BasicTestInfo::construct_move(&raw mut (*this).test_info, test_info);
        AnyInvocable::<Impl_2<CoreImplFuzzTest>>::construct_move(&raw mut (*this).make, factory);
    }

    #[inline]
    pub unsafe fn suite_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).test_info.suite_name }

    #[inline]
    pub unsafe fn test_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).test_info.test_name }

    #[inline]
    pub unsafe fn full_name(ret: *mut basic_string<i8>, this: *const Self) {
        str_cat_with_c(
            ret,
            &AlphaNum::from_string(&raw const (*this).test_info.suite_name),
            &AlphaNum::new(c".".as_ptr()),
            &AlphaNum::from_string(&raw const (*this).test_info.test_name),
        );
    }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *const basic_string<i8> { &raw const (*this).test_info.file }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).test_info.line }

    #[inline]
    pub unsafe fn uses_fixture(this: *const Self) -> bool { (*this).test_info.uses_fixture }

    #[inline]
    pub unsafe fn make(this: *const Self) -> UniquePtrFuzzTestFuzzer {
        Impl_2::<CoreImplFuzzTest>::call(&raw const (*this).make.base, this)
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
    pub external_failure_was_detected: atomic<bool, AtomicBaseBool>,
    /// To support in-process minimization for non-fatal failures we signal
    /// suppress termination until we believe minimization is complete.
    pub should_terminate_on_non_fatal_failure: bool,
    /// If set to true in fixture setup, skips calling property functions
    /// utill the matching teardown is called; If set to true in a property
    /// function, skip adding the current input to the corpus when fuzzing.
    pub skipping_requested: atomic<bool, AtomicBaseBool>,
    /// If true, fuzzing should terminate as soon as possible.
    /// Atomic because it is set from signal handlers.
    pub termination_requested: atomic<bool, AtomicBaseBool>,
    pub run_mode: RunMode,
    pub creation_time: Time,
    pub test_counter: usize,
    pub reporter_enabled: bool,
    pub current_args: *mut RuntimeArgs,
    pub current_test: *const FuzzTest,
    pub current_configuration: *const Configuration,
    pub stats: *const RuntimeStats,
    pub clock_fn: Option<unsafe fn() -> Time>,
    pub watchdog_spinlock: RuntimeSpinlock,
    pub current_iteration_start_time: Time,
    pub test_iteration_started: bool,
    pub watchdog_limit_exceeded: bool,
    /// A registry of crash metadata listeners.
    pub crash_metadata_listeners: VectorFnAnyInvocableAllocator,
    /// In case of a crash, contains the crash type.
    pub crash_type: OptionalStringBasicString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeArgs {
    pub corpus_value: *const CopyableAny,
    pub domain: *mut UntypedDomain,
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
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_RUNTIME_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p);
            *INSTANCE_RUNTIME.p() = p;
            INSTANCE_RUNTIME_GUARD.end();
        }
        *INSTANCE_RUNTIME.p()
    }
}

pub static INSTANCE_RUNTIME: rt::Global<*mut Runtime> = rt::Global::zeroed();

pub static INSTANCE_RUNTIME_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Runtime {
    #[inline]
    pub unsafe fn set_external_failure_detected(this: *mut Self, v: bool) {
        AtomicBaseBool::store(&raw mut (*this).external_failure_was_detected.base, v, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn external_failure_detected(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).external_failure_was_detected.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_skipping_requested(this: *mut Self, requested: bool) {
        AtomicBaseBool::store(&raw mut (*this).skipping_requested.base, requested, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn skipping_requested(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).skipping_requested.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_should_terminate_on_non_fatal_failure(this: *mut Self, v: bool) {
        (*this).should_terminate_on_non_fatal_failure = v;
    }

    #[inline]
    pub unsafe fn should_terminate_on_non_fatal_failure(this: *const Self) -> bool {
        (*this).should_terminate_on_non_fatal_failure
    }

    #[inline]
    pub unsafe fn set_termination_requested(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).termination_requested.base, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn termination_requested(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).termination_requested.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_run_mode(this: *mut Self, run_mode: RunMode) { (*this).run_mode = run_mode; }

    #[inline]
    pub unsafe fn run_mode(this: *const Self) -> RunMode { (*this).run_mode }

    /// Enables the crash reporter.
    /// REQUIRES: `set_current_test()` has been called with non-null arguments.
    #[inline]
    pub unsafe fn enable_reporter(this: *mut Self, stats: *const RuntimeStats, clock_fn: Option<unsafe fn() -> Time>) {
        (*this).reporter_enabled = true;
        (*this).stats = stats;
        (*this).clock_fn = clock_fn;
        // In case we have not installed them yet, do so now.
        install_signal_handlers(get_stderr());
        install_unexpected_exit_handler();
        Self::reset_crash_type(this);
    }

    #[inline]
    pub unsafe fn disable_reporter(this: *mut Self) { (*this).reporter_enabled = false; }

    #[inline]
    pub unsafe fn reporter_enabled(this: *const Self) -> bool { (*this).reporter_enabled }

    #[inline]
    pub unsafe fn set_current_args(this: *mut Self, args: *mut RuntimeArgs) { (*this).current_args = args; }

    #[inline]
    pub unsafe fn unset_current_args(this: *mut Self) { (*this).current_args = std::ptr::null_mut::<RuntimeArgs>(); }

    /// Registers a crash metadata listener that will be called when crash metadata
    /// is available.
    #[inline]
    pub unsafe fn register_crash_metadata_listener(
        this: *mut Self,
        listener: *mut AnyInvocable<Impl_2<CoreImplStringView>>,
    ) {
        VectorFnAnyInvocableAllocator::push_back_move_move_3(&raw mut (*this).crash_metadata_listeners, listener);
    }

    #[inline]
    pub unsafe fn set_crash_type_if_unset(this: *mut Self, crash_type: *mut basic_string<i8>) {
        if !OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).crash_type.base.base.base.base.base) {
            OptionalStringBasicString::assign_v_string::<*mut basic_string<i8>>(
                &raw mut (*this).crash_type,
                crash_type,
            );
        }
    }

    #[inline]
    pub unsafe fn reset_crash_type(this: *mut Self) {
        OptionalStringBasicString::assign(&raw mut (*this).crash_type, NULLOPT);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReproducerOutputLocation {
    pub dir_path: basic_string<i8>,
    pub type_: ReproducerOutputLocationType,
}

impl ReproducerOutputLocation {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).dir_path); }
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
    unsafe fn destroy(this: *mut ReproducerOutputLocation) { ReproducerOutputLocation::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImpl {
    pub base: FuzzTestFuzzer,
    pub test: *const FuzzTest,
    pub fixture_driver: UniquePtrUntypedFixtureDriver,
    pub params_domain: UntypedDomain,
    pub seed_sequence: seed_seq,
    pub execution_coverage: *mut ExecutionCoverage,
    pub corpus_coverage: CorpusCoverage,
    pub corpus: deque<FuzzTestFuzzerImplInput>,
    /// Corpus distribution is only used in Fuzzing mode.
    pub corpus_distribution: discrete_distribution,
    pub corpus_out_dir: basic_string_view<i8, CharTraitsI8>,
    pub stats: RuntimeStats,
    pub runs_limit: optional<usize>,
    pub time_limit: Time,
    pub minimal_non_fatal_counterexample: optional_2<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>,
    pub runtime: *mut Runtime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplInput {
    pub args: CopyableAny,
    pub depth: usize,
    pub run_time: Duration,
}

impl rt::Destroy for FuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuzzTestFuzzerImplInput) { FuzzTestFuzzerImplInput::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunResult {
    pub new_coverage: bool,
    pub run_time: Duration,
}

impl FuzzTestFuzzerImplInput {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { args: CopyableAny::new_copy(&raw const (*p1).args), depth: (*p1).depth, run_time: (*p1).run_time }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { args: CopyableAny::new_move(&raw mut (*p1).args), depth: (*p1).depth, run_time: (*p1).run_time }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        CopyableAny::assign(&raw mut (*this).args, &raw const (*p1).args);
        (*this).depth = (*p1).depth;
        (*this).run_time = (*p1).run_time;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        CopyableAny::assign_move(&raw mut (*this).args, &raw mut (*p1).args);
        (*this).depth = (*p1).depth;
        (*this).run_time = (*p1).run_time;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CopyableAny::destroy(&raw mut (*this).args); }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn replay_input_plain(
        p0: *mut Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: usize,
        p3: *const FuzzTestFuzzerImplInput,
    ) {
        Self::replay_input(p0, p1, rt::same_bytes(p2), p3)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplVtable {
    pub destroy: unsafe fn(*mut FuzzTestFuzzerImpl),
    pub delete: unsafe fn(*mut FuzzTestFuzzerImpl),
    pub run_in_unit_test_mode: unsafe fn(*mut FuzzTestFuzzerImpl, *const Configuration) -> bool,
    pub run_in_fuzzing_mode:
        unsafe fn(*mut FuzzTestFuzzerImpl, *mut i32, *mut *mut *mut i8, *const Configuration) -> bool,
}

pub static FUZZ_TEST_FUZZER_IMPL_VTABLE: rt::Const<(rt::VTable<FuzzTestFuzzerImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FuzzTestFuzzerImplVtable {
            destroy: FuzzTestFuzzerImpl::destroy,
            delete: |p0| unsafe {
                FuzzTestFuzzerImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_in_unit_test_mode: FuzzTestFuzzerImpl::run_in_unit_test_mode,
            run_in_fuzzing_mode: FuzzTestFuzzerImpl::run_in_fuzzing_mode,
        },
    },));

impl New<*const FuzzTestFuzzerImplInput, false, (), (), (), false> for FuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { FuzzTestFuzzerImplInput::new_copy(p1) }
}

impl New<*mut FuzzTestFuzzerImplInput, false, (), (), (), false> for FuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { FuzzTestFuzzerImplInput::new_move(p1) }
}

impl AssignMove<*const FuzzTestFuzzerImplInput, (), ()> for FuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { FuzzTestFuzzerImplInput::assign(this, p1) }
}

impl AssignMove<*mut FuzzTestFuzzerImplInput, (), ()> for FuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        FuzzTestFuzzerImplInput::assign_move(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for FuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FuzzTestFuzzerImplInput::destroy(this) }
}

/// A reproduction command template will include these placeholders. These
/// placeholders then will be replaced by the proper test filter when creating
/// the final reproduction command from the template.
pub static TEST_FILTER_PLACEHOLDER: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"$TEST_FILTER".as_ptr(),
        __size: 12,
        _of: std::marker::PhantomData,
    });

pub static EXTRA_ARGS_PLACEHOLDER: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"$EXTRA_ARGS".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    });

pub const TRAP_PERF: i32 = 6;

pub const VALUE_MAX_PRINT_LENGTH: usize = 2048;

pub static TRIM_INDICATOR: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c" ...<value too long>".as_ptr(),
        __size: 20,
        _of: std::marker::PhantomData,
    });

pub static REPRODUCER_DIR_NAME: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"fuzztest_repro".as_ptr(),
        __size: 14,
        _of: std::marker::PhantomData,
    });

/// Returns a reproduction command for replaying
/// `configuration.crashing_input_to_reproduce` or `reproducer_path` from a
/// command line, using the `configuration.reproduction_command_template`.
pub unsafe fn get_reproduction_command(
    ret: *mut basic_string<i8>,
    configuration: *const Configuration,
    reproducer_path: basic_string_view<i8, CharTraitsI8>,
    test_name: basic_string_view<i8, CharTraitsI8>,
) {
    let is_reproducer_in_corpus_db = !configuration.is_null()
        && OptionalStringBasicString::to_bool(&raw const (*configuration).crashing_input_to_reproduce);
    {
        rt::temp!(t, LogMessageFatal);
        if !(!reproducer_path.empty() || is_reproducer_in_corpus_db) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                105,
                c"!reproducer_path.empty() || is_reproducer_in_corpus_db".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    if configuration.is_null()
        || !OptionalStringBasicString::to_bool(&raw const (*configuration).reproduction_command_template)
    {
        let reproducer: basic_string_view<i8, CharTraitsI8> = if is_reproducer_in_corpus_db {
            <basic_string<i8>>::to_string_view(OptionalStringBasicString::deref(
                &raw const (*configuration).crashing_input_to_reproduce,
            ))
        } else {
            reproducer_path
        };
        str_format_3::<524292, 524292, basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(ret, &FormatSpecTemplate_2::<524292, 524292>::new(c"Replay by adding:\n\n--test_filter=%s --test_env=FUZZTEST_REPLAY=%s\n\nafter `bazel test` in your original invocation.\n".as_ptr()), &raw const test_name, &raw const reproducer);
        return;
    }
    rt::object!(
        basic_string<i8>,
        command_template = <basic_string<i8>>::construct_copy(OptionalStringBasicString::deref(
            &raw const (*configuration).reproduction_command_template
        ))
    );
    {
        rt::temp!(t, LogMessageFatal);
        if !str_contains(<basic_string<i8>>::to_string_view(command_template), *TEST_FILTER_PLACEHOLDER.p()) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                119,
                c"absl::StrContains(command_template, kTestFilterPlaceholder)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !str_contains(<basic_string<i8>>::to_string_view(command_template), *EXTRA_ARGS_PLACEHOLDER.p()) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                120,
                c"absl::StrContains(command_template, kExtraArgsPlaceholder)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    if is_reproducer_in_corpus_db {
        let mut corpus_db = <basic_string<i8>>::to_string_view(&raw const (*configuration).corpus_database);
        let test_srcdir = null_safe_string_view(getenv(c"TEST_SRCDIR".as_ptr()));
        if !test_srcdir.empty() {
            rt::object!(
                basic_string<i8>,
                prefix = str_cat(&AlphaNum::from_string_view(test_srcdir), &AlphaNum::new(c"/".as_ptr()))
            );
            consume_prefix(&raw mut corpus_db, <basic_string<i8>>::to_string_view(prefix));
        }
        rt::local!(extra_args, VectorStringAllocator);
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            let a = t.p() as *mut basic_string<i8>;
            let mut t_2 = AlphaNum::new(c"--test_arg=--".as_ptr());
            let mut t_3 = AlphaNum::new(rt::EMPTY.as_ptr());
            let t_4 = AlphaNum::new(c"corpus_database=".as_ptr());
            let t_5 = AlphaNum::from_string_view(corpus_db);
            str_cat_with_c_and_d(a, &raw const t_2, &raw const t_3, &raw const t_4, &raw const t_5);
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                extra_args,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 1 },
            );
        }
        let _extra_args = rt::guard(extra_args);
        rt::object!(
            StatusOr<basic_string<i8>>,
            test_filter = regression_test_name_for_crashing_input(
                test_name,
                <basic_string<i8>>::to_string_view(OptionalStringBasicString::deref(
                    &raw const (*configuration).crashing_input_to_reproduce
                ))
            )
        );
        {
            rt::temp!(t, LogMessageFatal);
            if !<StatusOr<basic_string<i8>>>::ok(test_filter) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    133,
                    c"test_filter.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            str_replace_all(
                ret,
                <basic_string<i8>>::to_string_view(command_template),
                initializer_list::<PairStringViewBasicStringViewStringView> {
                    __begin: &[
                        PairStringViewBasicStringViewStringView::with_u1_string_view_string(
                            *TEST_FILTER_PLACEHOLDER.p(),
                            OperatorBase::<basic_string<i8>>::deref(
                                test_filter as *const OperatorBase<basic_string<i8>>,
                            ),
                        ),
                        PairStringViewBasicStringViewStringView::with_u1_string_view_string_basic_string(
                            *EXTRA_ARGS_PLACEHOLDER.p(),
                            {
                                str_join(
                                    t.p(),
                                    extra_args,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c" ".as_ptr(),
                                        __size: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                );
                                t.live()
                            },
                        ),
                    ] as *const [PairStringViewBasicStringViewStringView; 2]
                        as *const PairStringViewBasicStringViewStringView,
                    __size: 2,
                },
            );
        }
    } else {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_2 = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            str_replace_all(
                ret,
                <basic_string<i8>>::to_string_view(command_template),
                initializer_list::<PairStringViewBasicStringViewStringView> {
                    __begin: &[
                        PairStringViewBasicStringViewStringView::with_u1(*TEST_FILTER_PLACEHOLDER.p(), test_name),
                        PairStringViewBasicStringViewStringView::with_u1_string_view_string_basic_string(
                            *EXTRA_ARGS_PLACEHOLDER.p(),
                            {
                                str_cat_with_c(
                                    t_4.p(),
                                    {
                                        t = AlphaNum::new(c"--test_env=FUZZTEST_REPLAY=".as_ptr());
                                        &raw const t
                                    },
                                    {
                                        t_2 = AlphaNum::from_string_view(reproducer_path);
                                        &raw const t_2
                                    },
                                    {
                                        t_3 = AlphaNum::new(c" --test_strategy=local --test_output=streamed".as_ptr());
                                        &raw const t_3
                                    },
                                );
                                t_4.live()
                            },
                        ),
                    ] as *const [PairStringViewBasicStringViewStringView; 2]
                        as *const PairStringViewBasicStringViewStringView,
                    __size: 2,
                },
            );
        }
    }
}

pub unsafe fn print_reproduction_instructions_for_undeclared_outputs(
    out: FormatRawSink,
    test_name: basic_string_view<i8, CharTraitsI8>,
    reproducer_path: basic_string_view<i8, CharTraitsI8>,
) {
    let file_name = basename(reproducer_path);
    format_format_raw_sink(
        out,
        &FormatSpecTemplate::new(c"Reproducer file was dumped under TEST_UNDECLARED_OUTPUTS_DIR.\n".as_ptr()),
    );
    format_2::<524292, basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
        out,
        &FormatSpecTemplate524292_524292_524292::new(
            c"Make a copy of it with:\n\nmkdir -p /tmp/%s && \\\ncp -f %s /tmp/%s/%s\n\n".as_ptr(),
        ),
        REPRODUCER_DIR_NAME.p(),
        &raw const reproducer_path,
        REPRODUCER_DIR_NAME.p(),
        &raw const file_name,
    );
}

pub unsafe fn get_separator() -> basic_string_view<i8, CharTraitsI8> {
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"\n=================================================================\n".as_ptr(),
        __size: 67,
        _of: std::marker::PhantomData,
    }
}

pub unsafe fn get_reproducer_output_location(ret: *mut ReproducerOutputLocation) {
    let mut env = null_safe_string_view(getenv(c"FUZZTEST_REPRODUCERS_OUT_DIR".as_ptr()));
    if !env.empty() {
        <basic_string<i8>>::construct_with_t(&raw mut (*ret).dir_path, env, rt::zeroed!(allocator<i8>));
        (*ret).type_ = ReproducerOutputLocationType::UserSpecified;
        return;
    }
    env = null_safe_string_view(getenv(c"TEST_UNDECLARED_OUTPUTS_DIR".as_ptr()));
    if !env.empty() {
        let mut path = rt::room!(path);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, path);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, path);
            path::construct_from_string(t_2.p(), {
                <basic_string<i8>>::construct_with_t(t.p(), env, rt::zeroed!(allocator<i8>));
                t.live()
            });
            div(&raw mut path, t_2.live(), {
                path::construct_from_string(t_3.p(), {
                    <basic_string<i8>>::construct_with_t(t_4.p(), *REPRODUCER_DIR_NAME.p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
                t_3.live()
            });
        }
        let _path = rt::guard(&raw mut path);
        path::string(&raw mut (*ret).dir_path, &raw const path);
        (*ret).type_ = ReproducerOutputLocationType::TestUndeclaredOutputs;
        return;
    }
    <basic_string<i8>>::construct_with_s(&raw mut (*ret).dir_path, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    (*ret).type_ = ReproducerOutputLocationType::Unspecified;
}

pub unsafe fn print_reproducer_if_requested(
    out: FormatRawSink,
    test: *const FuzzTest,
    configuration: *const Configuration,
    reproducer_path: *mut basic_string<i8>,
) {
    let is_reproducer_in_corpus_db = !configuration.is_null()
        && OptionalStringBasicString::to_bool(&raw const (*configuration).crashing_input_to_reproduce);
    if !is_reproducer_in_corpus_db {
        if <basic_string<i8>>::empty(reproducer_path) {
            return;
        }
    }
    if !configuration.is_null()
        && OptionalStringBasicString::to_bool(&raw const (*configuration).reproduction_command_template)
    {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &bind::FormatSpecTemplate::<524292>::new(c"%s=== Reproduction command\n\n".as_ptr()),
            &get_separator(),
        );
    } else {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &bind::FormatSpecTemplate::<524292>::new(c"%s=== Reproducer\n\n".as_ptr()),
            &get_separator(),
        );
    }
    rt::object!(
        basic_string<i8>,
        test_name = str_cat_with_c(
            &AlphaNum::from_string(FuzzTest::suite_name(test)),
            &AlphaNum::new(c".".as_ptr()),
            &AlphaNum::from_string(FuzzTest::test_name(test))
        )
    );
    if !is_reproducer_in_corpus_db {
        rt::object!(ReproducerOutputLocation, out_location = get_reproducer_output_location());
        match (*out_location).type_ {
            ReproducerOutputLocationType::UserSpecified => {
                format::<524292, basic_string<i8>>(
                    out,
                    &bind::FormatSpecTemplate::<524292>::new(c"Reproducer file was dumped at:\n%s\n".as_ptr()),
                    reproducer_path,
                );
            }
            ReproducerOutputLocationType::TestUndeclaredOutputs => {
                print_reproduction_instructions_for_undeclared_outputs(
                    out,
                    <basic_string<i8>>::to_string_view(test_name),
                    <basic_string<i8>>::to_string_view(reproducer_path),
                );
                {
                    let mut t = rt::room!(AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    rt::temp!(t_5, basic_string<i8>);
                    str_cat_with_c_and_d(
                        t_5.p(),
                        {
                            t = AlphaNum::new(c"/tmp/".as_ptr());
                            &raw const t
                        },
                        {
                            t_2 = AlphaNum::from_string_view(*REPRODUCER_DIR_NAME.p());
                            &raw const t_2
                        },
                        {
                            t_3 = AlphaNum::new(c"/".as_ptr());
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::from_string_view(basename(<basic_string<i8>>::to_string_view(
                                reproducer_path,
                            )));
                            &raw const t_4
                        },
                    );
                    <basic_string<i8>>::assign_move(reproducer_path, t_5.live());
                }
            }
            _ => {
                rt::temp!(t, LogMessageFatal);
                construct_with_file(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    223,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<78>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"unsupported reproducer output location type to print reproduction command for\0"),
                ));
            }
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        format::<524292, basic_string<i8>>(out, &bind::FormatSpecTemplate::<524292>::new(c"%s\n\n".as_ptr()), {
            get_reproduction_command(
                t.p(),
                configuration,
                <basic_string<i8>>::to_string_view(reproducer_path),
                <basic_string<i8>>::to_string_view(test_name),
            );
            t.live()
        });
    }
}

pub static CRASH_HANDLER_HOOK: rt::Global<Option<unsafe fn()>> = rt::Global::zeroed();

impl Runtime {
    pub unsafe fn construct(this: *mut Self) {
        (*this).external_failure_was_detected = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).should_terminate_on_non_fatal_failure = true;
        (*this).skipping_requested = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).termination_requested = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).run_mode = RunMode::UnitTest;
        (*this).creation_time = now();
        (*this).test_counter = 0;
        (*this).reporter_enabled = false;
        (*this).current_args = std::ptr::null_mut::<RuntimeArgs>();
        (*this).current_test = std::ptr::null::<FuzzTest>();
        (*this).stats = std::ptr::null::<RuntimeStats>();
        (*this).clock_fn = None;
        (*this).watchdog_spinlock = RuntimeSpinlock::new();
        Time::construct(&raw mut (*this).current_iteration_start_time);
        (*this).test_iteration_started = false;
        (*this).watchdog_limit_exceeded = false;
        (*this).crash_metadata_listeners = VectorFnAnyInvocableAllocator::new();
        (*this).crash_type = OptionalStringBasicString::new();
        fuzz_test_set_sanitizer_error_summary_callback(RuntimeClosure_2::to_fn(&RuntimeClosure_2 { _empty: 0 }));
        let crash_metadata_path = getenv(c"FUZZTEST_CRASH_METADATA_PATH".as_ptr()) as *const i8;
        if !crash_metadata_path.is_null() {
            // stack_frames
            {
                let mut t = rt::room!(RuntimeClosure);
                rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplStringView>>);
                AnyInvocable::<Impl_2<CoreImplStringView>>::construct::<RuntimeClosure>(t_2.p(), {
                    t = RuntimeClosure { crash_metadata_path };
                    &raw mut t
                });
                Self::register_crash_metadata_listener(this, t_2.live());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeClosure_2 {
    pub _empty: u8,
}

impl RuntimeClosure_2 {
    #[inline]
    pub unsafe fn __invoke(crash_type_data: *const i8, crash_type_size: usize) {
        Self::call(std::ptr::null::<Self>(), crash_type_data, crash_type_size);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8, usize)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, crash_type_data: *const i8, crash_type_size: usize) {
        {
            rt::temp!(t, basic_string<i8>);
            Runtime::set_crash_type_if_unset(Runtime::instance(), {
                <basic_string<i8>>::construct_with_s_and_n(
                    t.p(),
                    crash_type_data,
                    crash_type_size,
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeClosure {
    pub crash_metadata_path: *const i8,
}

impl RuntimeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, crash_type: basic_string_view<i8, CharTraitsI8>, p2: Span<basic_string<i8>>) {
        write_file(basic_string_view::<i8, CharTraitsI8>::from_s((*this).crash_metadata_path), crash_type);
    }
}

impl wasm_wrappers::Call<basic_string_view<i8, CharTraitsI8>, Span<basic_string<i8>>> for RuntimeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, crash_type: basic_string_view<i8, CharTraitsI8>, p2: Span<basic_string<i8>>) {
        RuntimeClosure::call(this, crash_type, p2)
    }
}

impl Runtime {
    /// Returns the file path of the reproducer.
    /// Returns empty string if no reproducer file is dumped.
    /// TODO(lszekeres): Return absl::StatusOr when write_data_to_dir returns StatusOr.
    pub unsafe fn dump_reproducer(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(ReproducerOutputLocation, out_location = get_reproducer_output_location());
        if matches!((*out_location).type_, ReproducerOutputLocationType::Unspecified) {
            f_print_f_io_file(
                get_stderr(),
                &FormatSpecTemplate::new(
                    c"[.] No reproducer output location specified - not writing the reproducer file.\n".as_ptr(),
                ),
            );
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if matches!((*out_location).type_, ReproducerOutputLocationType::ReportToController) {
            f_print_f_io_file(
                get_stderr(),
                &FormatSpecTemplate::new(
                    c"[.] Reproducer will be reported to the FuzzTest controller - not writing the reproducer file.\n"
                        .as_ptr(),
                ),
            );
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !!<basic_string<i8>>::empty(&raw const (*out_location).dir_path) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    267,
                    c"!out_location.dir_path.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<78>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Reproducer output directory must not be empty if not reporting to controller.\0"),
                ));
            }
        }
        rt::local!(content, basic_string<i8>);
        {
            rt::temp!(t, IRObject);
            UntypedDomain::serialize_corpus(
                t.p(),
                (*(*this).current_args).domain,
                (*(*this).current_args).corpus_value,
            );
            serialize_ir_object(content, t.live(), true);
        }
        let _content = rt::guard(content);
        write_data_to_dir(
            ret,
            <basic_string<i8>>::to_string_view(content),
            <basic_string<i8>>::to_string_view(&raw const (*out_location).dir_path),
        );
        let _path = rt::guard(ret);
        if <basic_string<i8>>::empty(ret) {
            f_print_f_io_file(
                get_stderr(),
                &FormatSpecTemplate::new(c"[!] Failed to write reproducer file!\n".as_ptr()),
            );
        }
        core::mem::forget(_path);
    }

    pub unsafe fn print_final_stats(this: *const Self, out: FormatRawSink) {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &bind::FormatSpecTemplate::<524292>::new(c"%s=== Fuzzing stats\n\n".as_ptr()),
            &get_separator(),
        );
        let fuzzing_time = sub_time(rt::known((*this).clock_fn)(), (*(*this).stats).start_time);
        {
            rt::temp!(t, basic_string<i8>);
            format::<524292, basic_string<i8>>(
                out,
                &bind::FormatSpecTemplate::<524292>::new(c"Elapsed time: %s\n".as_ptr()),
                {
                    format_duration(t.p(), fuzzing_time);
                    t.live()
                },
            );
        }
        format::<655355, usize>(
            out,
            &bind::FormatSpecTemplate::<655355>::new(c"Total runs: %d\n".as_ptr()),
            &raw const (*(*this).stats).runs,
        );
        format::<655355, usize>(
            out,
            &bind::FormatSpecTemplate::<655355>::new(c"Edges covered: %d\n".as_ptr()),
            &raw const (*(*this).stats).edges_covered,
        );
        format::<655355, usize>(
            out,
            &bind::FormatSpecTemplate::<655355>::new(c"Total edges: %d\n".as_ptr()),
            &raw const (*(*this).stats).total_edges,
        );
        format::<655355, usize>(
            out,
            &bind::FormatSpecTemplate::<655355>::new(c"Corpus size: %d\n".as_ptr()),
            &raw const (*(*this).stats).useful_inputs,
        );
        format::<655355, usize>(
            out,
            &bind::FormatSpecTemplate::<655355>::new(c"Max stack used: %d\n".as_ptr()),
            &raw const (*(*this).stats).max_stack_used,
        );
    }

    pub unsafe fn print_report(this: *const Self, out: FormatRawSink) {
        // We don't want to try and print a fuzz report when we are not running a fuzz
        // test, even if we got a crash.
        if !(*this).reporter_enabled {
            return;
        }
        let coverage = get_execution_coverage();
        if !coverage.is_null() {
            // Turn off tracing to avoid having the report trigger more problems during
            // tracing, potentially leading to stack overflow.
            ExecutionCoverage::set_is_tracing(coverage, false);
        }
        if (*CRASH_HANDLER_HOOK.p()).is_some() {
            rt::known(*CRASH_HANDLER_HOOK.p())();
        }
        let mut begin = VectorFnAnyInvocableAllocator::begin_const(&raw const (*this).crash_metadata_listeners);
        let end = VectorFnAnyInvocableAllocator::end_const(&raw const (*this).crash_metadata_listeners);
        while !eq_wrap_iter_wrap_iter::<AnyInvocable<Impl_2<CoreImplStringView>>>(begin, end) {
            {
                let listener = FunctionRef::new(begin.deref());
                rt::local!(final_crash_type, basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    str_cat(
                        final_crash_type,
                        &AlphaNum::new(if (*this).current_args.is_null() {
                            c"SETUP FAILURE: ".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }),
                        &AlphaNum::from_string({
                            OptionalStringBasicString::value_or_i8(
                                t.p(),
                                &raw const (*this).crash_type,
                                rt::literal(b"Generic crash\0"),
                            );
                            t.live()
                        }),
                    );
                }
                let _final_crash_type = rt::guard(final_crash_type);
                listener
                    .base
                    .call(<basic_string<i8>>::to_string_view(final_crash_type), <Span<basic_string<i8>>>::new());
            }
            WrapIterFn::inc(&raw mut begin);
        }
        if !matches!(Self::run_mode(this), RunMode::UnitTest) {
            Self::print_final_stats(this, out);
        }
        if !(*this).current_args.is_null() {
            format::<524292, basic_string_view<i8, CharTraitsI8>>(
                out,
                &bind::FormatSpecTemplate::<524292>::new(c"%s=== BUG FOUND!\n\n".as_ptr()),
                &get_separator(),
            );
            format_2::<655355, basic_string<i8>, i32>(
                out,
                &FormatSpecTemplate524292_655355_524292::new(c"%s:%d: Counterexample found for %s.%s.\n".as_ptr()),
                FuzzTest::file((*this).current_test),
                &FuzzTest::line((*this).current_test),
                FuzzTest::suite_name((*this).current_test),
                FuzzTest::test_name((*this).current_test),
            );
            let printer = UntypedDomain::get_printer((*(*this).current_args).domain);
            // element_formatter=
            GenericPrinter::print_formatted_aggregate_value(
                &raw const printer,
                (*(*this).current_args).corpus_value,
                out,
                PrintMode::HumanReadable,
                /* prefix= */
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"The test fails with input:".as_ptr(),
                    __size: 26,
                    _of: std::marker::PhantomData,
                },
                /* suffix= */
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"\n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                FunctionRef_13::new::<*mut RuntimePrintReportClosure, RuntimePrintReportClosure>(
                    &mut RuntimePrintReportClosure { _empty: 0 },
                ),
            );
            // There doesn't seem to be a good way to generate a reproducer test when
            // the test uses a fixture (see b/241271658).
            if !FuzzTest::uses_fixture((*this).current_test) {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &bind::FormatSpecTemplate::<524292>::new(c"%s=== Regression test draft\n\n".as_ptr()),
                    &get_separator(),
                );
                str_format::format_format_raw_sink::<524292, 524292, basic_string<i8>, basic_string<i8>>(
                    out,
                    &FormatSpecTemplate_2::<524292, 524292>::new(c"TEST(%1$s, %2$sRegression) {\n  %2$s(\n".as_ptr()),
                    FuzzTest::suite_name((*this).current_test),
                    FuzzTest::test_name((*this).current_test),
                );
                // element_formatter=
                GenericPrinter::print_formatted_aggregate_value(
                    &raw const printer,
                    (*(*this).current_args).corpus_value,
                    out,
                    PrintMode::SourceCode,
                    /* prefix= */
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    /* suffix= */
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    FunctionRef_13::new::<*mut RuntimePrintReportClosure_2, RuntimePrintReportClosure_2>(
                        &mut RuntimePrintReportClosure_2 { _empty: 0 },
                    ),
                );
                format_format_raw_sink(out, &FormatSpecTemplate::new(c"\n  );\n".as_ptr()));
                format_format_raw_sink(out, &FormatSpecTemplate::new(c"}\n".as_ptr()));
                format_format_raw_sink(out, &FormatSpecTemplate::new(c"\nPlease note that the code generated above is best effort and is intended\nto be used as a draft regression test.\nFor reproducing findings please rely on file based reproduction.\n".as_ptr()));
            }
            rt::object!(basic_string<i8>, reproducer_path = Self::dump_reproducer(this));
            {
                rt::temp!(t, basic_string<i8>);
                print_reproducer_if_requested(out, (*this).current_test, (*this).current_configuration, {
                    <basic_string<i8>>::construct_copy(t.p(), reproducer_path);
                    t.live()
                });
            }
        } else {
            format::<524292, basic_string_view<i8, CharTraitsI8>>(
                out,
                &bind::FormatSpecTemplate::<524292>::new(c"%s=== SETUP FAILURE!\n\n".as_ptr()),
                &get_separator(),
            );
            format_2::<655355, basic_string<i8>, i32>(
                out,
                &FormatSpecTemplate524292_655355_524292::new(c"%s:%d: There was a problem with %s.%s.".as_ptr()),
                FuzzTest::file((*this).current_test),
                &FuzzTest::line((*this).current_test),
                FuzzTest::suite_name((*this).current_test),
                FuzzTest::test_name((*this).current_test),
            );
            if !rt::load_volatile::<*const basic_string<i8>>(TEST_ABORT_MESSAGE.p()).is_null() {
                format::<524292, basic_string<i8>>(
                    out,
                    &bind::FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
                    rt::load_volatile::<*const basic_string<i8>>(TEST_ABORT_MESSAGE.p()),
                );
            }
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &bind::FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &get_separator(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimePrintReportClosure {
    pub _empty: u8,
}

impl RuntimePrintReportClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        let trim = element.size() > VALUE_MAX_PRINT_LENGTH;
        format_usize(
            out,
            &FormatSpecTemplate655355_524292::new(c"\nargument %d: %s%s".as_ptr()),
            &raw const idx,
            &if trim { element.substr_i8(0, VALUE_MAX_PRINT_LENGTH) } else { element },
            &if trim {
                *TRIM_INDICATOR.p()
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                }
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimePrintReportClosure_2 {
    pub _empty: u8,
}

impl RuntimePrintReportClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx != 0 {
            format_format_raw_sink(out, &FormatSpecTemplate::new(c",\n".as_ptr()));
        }
        let trim = element.size() > VALUE_MAX_PRINT_LENGTH;
        str_format::format_format_raw_sink::<
            524292,
            524292,
            basic_string_view<i8, CharTraitsI8>,
            basic_string_view<i8, CharTraitsI8>,
        >(
            out,
            &FormatSpecTemplate_2::<524292, 524292>::new(c"    %s%s".as_ptr()),
            &if trim { element.substr_i8(0, VALUE_MAX_PRINT_LENGTH) } else { element },
            &if trim {
                *TRIM_INDICATOR.p()
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                }
            },
        );
    }
}

impl builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for RuntimePrintReportClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        RuntimePrintReportClosure::call(this, out, idx, element)
    }
}

impl builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for RuntimePrintReportClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        RuntimePrintReportClosure_2::call(this, out, idx, element)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWatchdog {
    pub watchdog_thread_started: atomic<bool, AtomicBaseBool>,
    pub stop_requested: atomic<bool, AtomicBaseBool>,
    pub watchdog_thread: thread,
    pub runtime: *mut Runtime,
}

impl RuntimeWatchdog {
    #[inline]
    pub unsafe fn construct(this: *mut Self, runtime: *mut Runtime) {
        (*this).watchdog_thread_started = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).stop_requested = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).watchdog_thread = thread::new();
        (*this).runtime = runtime;
        {
            let mut t = rt::room!(rt::MemberFn);
            let mut t_2 = rt::room!(__bind_front_t<*mut Self>);
            rt::temp!(t_3, thread);
            thread::construct_from_member___bind_front_t(t_3.p(), {
                t = rt::MemberFn::new(Self::watchdog_loop as unsafe fn(*mut Self));
                t_2 = bind_front::<*mut Self>(&raw mut t, this);
                &raw mut t_2
            });
            thread::assign_move(&raw mut (*this).watchdog_thread, t_3.live());
        }
        while !AtomicBaseBool::to_bool(&raw const (*this).watchdog_thread_started.base) {
            yield_();
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*this).stop_requested, true);
        join(&raw mut (*this).watchdog_thread);
        destroy_47(&raw mut (*this).watchdog_thread);
    }

    #[inline]
    pub unsafe fn watchdog_loop(this: *mut Self) {
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*this).watchdog_thread_started, true);
        while !AtomicBaseBool::to_bool(&raw const (*this).stop_requested.base) {
            Runtime::check_watchdog_limits((*this).runtime);
            RuntimeSpinlock::lock(&raw mut (*(*this).runtime).watchdog_spinlock);
            if (*(*this).runtime).watchdog_limit_exceeded {
                RuntimeSpinlock::unlock(&raw mut (*(*this).runtime).watchdog_spinlock);
                break;
            }
            RuntimeSpinlock::unlock(&raw mut (*(*this).runtime).watchdog_spinlock);
            sleep_for(seconds_i32(1));
        }
    }
}

impl rt::Destroy for RuntimeWatchdog {
    #[inline(always)]
    unsafe fn destroy(this: *mut RuntimeWatchdog) { RuntimeWatchdog::destroy(this) }
}

impl Runtime {
    /// Returns a watchdog that periodically checks the time and memory limits in a
    /// separate thread. The watchdog handles the logic of starting and joining the
    /// thread. The runtime must outlive the watchdog.
    pub unsafe fn create_watchdog(ret: *mut RuntimeWatchdog, this: *mut Self) { RuntimeWatchdog::construct(ret, this); }
}

impl RuntimeSpinlock {
    pub unsafe fn lock(this: *mut Self) {
        while atomic_flag::test_and_set(&raw mut (*this).locked, MEMORY_ORDER_ACQ_REL) {
            yield_();
        }
    }

    pub unsafe fn unlock(this: *mut Self) { atomic_flag::clear(&raw mut (*this).locked, MEMORY_ORDER_RELEASE); }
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
    if getrusage(RUSAGE_SELF, &raw mut usage) != 0 {
        return 0;
    }
    // On Linux, ru_maxrss is in KiB.
    usage.ru_maxrss.wrapping_mul(1024) as usize
}

impl Runtime {
    /// Checks time and memory limits. Aborts the process if any limit is exceeded.
    pub unsafe fn check_watchdog_limits(this: *mut Self) {
        // Centipede runner has its own watchdog.

        RuntimeSpinlock::lock(&raw mut (*this).watchdog_spinlock);
        if (*this).current_configuration.is_null() || !(*this).test_iteration_started || (*this).watchdog_limit_exceeded
        {
            RuntimeSpinlock::unlock(&raw mut (*this).watchdog_spinlock);
            return;
        }
        let run_duration = sub_time(rt::known((*this).clock_fn)(), (*this).current_iteration_start_time);
        if gt((*(*this).current_configuration).time_limit_per_input, zero_duration())
            && gt(run_duration, (*(*this).current_configuration).time_limit_per_input)
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                f_print_f_format_spec_template::<
                    524292,
                    524292,
                    *const basic_string<i8>,
                    basic_string<i8>,
                    basic_string<i8>,
                >(
                    get_stderr(),
                    &FormatSpecTemplate_2::<524292, 524292>::new(
                        c"[!] Per-input timeout exceeded: %s > %s - aborting\n".as_ptr(),
                    ),
                    {
                        format_duration(t.p(), run_duration);
                        t.live()
                    },
                    {
                        format_duration(t_2.p(), (*(*this).current_configuration).time_limit_per_input);
                        t_2.live()
                    },
                );
            }
            (*this).watchdog_limit_exceeded = true;
            RuntimeSpinlock::unlock(&raw mut (*this).watchdog_spinlock);
            abort();
        }
        let rss_usage = get_peak_rss_bytes();
        if (*(*this).current_configuration).rss_limit > 0 && rss_usage > (*(*this).current_configuration).rss_limit {
            f_print_f_format_spec_template::<655355, 655355, *const usize, usize, usize>(
                get_stderr(),
                &FormatSpecTemplate_2::<655355, 655355>::new(
                    c"[!] RSS limit exceeded: %zu > %zu (bytes) - aborting\n".as_ptr(),
                ),
                &raw const rss_usage,
                &raw const (*(*this).current_configuration).rss_limit,
            );
            (*this).watchdog_limit_exceeded = true;
            RuntimeSpinlock::unlock(&raw mut (*this).watchdog_spinlock);
            abort();
        }
        RuntimeSpinlock::unlock(&raw mut (*this).watchdog_spinlock);
    }

    /// Sets the current test and configuration.
    /// REQUIRES: Before passing null arguments, the reporter must be disabled by
    /// calling `disable_reporter()`.
    pub unsafe fn set_current_test(this: *mut Self, test: *const FuzzTest, configuration: *const Configuration) {
        {
            rt::temp!(t, LogMessageFatal);
            if !(!test.is_null() == !configuration.is_null()) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    487,
                    c"(test != nullptr) == (configuration != nullptr)".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
            }
        }
        (*this).current_test = test;
        (*this).current_configuration = configuration;
        if configuration.is_null() {
            return;
        }
        let test_time_limit = Configuration::get_time_limit_per_test(configuration);
        if lt_duration(test_time_limit, infinite_duration()) {
            rt::object!(
                Status,
                has_enough_time = verify_bazel_has_enough_time_to_run_test(
                    (*this).creation_time,
                    test_time_limit,
                    (*this).test_counter as i32,
                    VectorStringAllocator::size(&raw const (*configuration).fuzz_tests) as i32
                )
            );
            {
                rt::temp!(t, LogMessageFatal);
                rt::temp!(t_2, basic_string<i8>);
                if !Status::ok(has_enough_time) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        497,
                        c"has_enough_time.ok()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_v_2::<*const Status>(
                        LogMessage::shl_i8::<3>(
                            LogMessage::shl_v_2::<Duration>(
                                LogMessage::shl_i8::<6>(
                                    shl(
                                        LogMessage::shl_i8::<43>(
                                            LogMessage::shl_i8::<40>(
                                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                                rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                                            ),
                                            rt::literal(b"Not enough time for running the fuzz test \0"),
                                        ),
                                        {
                                            FuzzTest::full_name(t_2.p(), test);
                                            t_2.live()
                                        },
                                    ),
                                    rt::literal(b" for \0"),
                                ),
                                test_time_limit,
                            ),
                            rt::literal(b": \0"),
                        ),
                        has_enough_time,
                    ));
                }
            }
        }
        (*this).test_counter = (*this).test_counter.wrapping_add(1);
    }

    pub unsafe fn on_test_iteration_start(this: *mut Self, start_time: *const Time) {
        RuntimeSpinlock::lock(&raw mut (*this).watchdog_spinlock);
        (*this).current_iteration_start_time = *start_time;
        (*this).test_iteration_started = true;
        RuntimeSpinlock::unlock(&raw mut (*this).watchdog_spinlock);
    }

    pub unsafe fn on_test_iteration_end(this: *mut Self) {
        Self::check_watchdog_limits(this);
        RuntimeSpinlock::lock(&raw mut (*this).watchdog_spinlock);
        (*this).test_iteration_started = false;
        RuntimeSpinlock::unlock(&raw mut (*this).watchdog_spinlock);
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
pub unsafe fn is_signal_handler_disabled(signame: basic_string_view<i8, CharTraitsI8>) -> bool {
    let disabled = getenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr()) as *const i8;
    if disabled.is_null() {
        return false;
    }
    let range = str_split(ConvertibleToStringView::new(disabled), b',' as i8);
    let mut begin = Splitter::begin(&raw const range);
    let end = Splitter::end(&raw const range);
    while ne(&raw const begin, &raw const end) {
        let name = *SplitIterator::deref(&raw const begin);
        if eq(name, signame) {
            return true;
        }
        SplitIterator::inc(&raw mut begin);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldSignalHandler {
    pub signum: i32,
    pub signame: basic_string_view<i8, CharTraitsI8>,
    pub action: sigaction,
}

pub static SIGNAL_OUT: rt::Global<*mut IOFILE> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILESink {
    pub _empty: u8,
}

#[inline]
pub unsafe fn absl_format_flush(p1: *mut FILESink, v: basic_string_view<i8, CharTraitsI8>) {
    rt::fprintf(*SIGNAL_OUT.p(), c"%.*s".as_ptr(), rt::va!(v.size() as i32, v.data()));
    fflush(*SIGNAL_OUT.p());
}

pub trait AbslFormatFlush: Sized {
    unsafe fn absl_format_flush(p1: Self, v: basic_string_view<i8, CharTraitsI8>);
}

impl AbslFormatFlush for *mut FILESink {
    #[inline(always)]
    unsafe fn absl_format_flush(p1: Self, v: basic_string_view<i8, CharTraitsI8>) { absl_format_flush(p1, v) }
}

pub static SIGNAL_OUT_SINK: rt::Global<FILESink> = rt::Global::zeroed();

pub static CRASH_HANDLERS: rt::Global<[OldSignalHandler; 6]> = rt::Global::new([
    OldSignalHandler {
        signum: 4,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGILL".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 8,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGFPE".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 11,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGSEGV".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 7,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGBUS".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 5,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGTRAP".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 6,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGABRT".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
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
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGHUP".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 2,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGINT".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
    OldSignalHandler {
        signum: 15,
        signame: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SIGTERM".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        action: sigaction {
            __sigaction_handler: SigactionUnion { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        },
    },
]);

pub unsafe fn has_custom_handler(sigaction: *const sigaction) -> bool {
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

pub unsafe fn handle_crash(signum: i32, info: *mut siginfo_t, ucontext: *mut rt::c_void) {
    // Find the old signal handler.
    let it = find_if_old_signal_handler(
        begin::<OldSignalHandler, 6>(CRASH_HANDLERS.p()),
        end::<OldSignalHandler, 6>(CRASH_HANDLERS.p()),
        HandleCrashClosure { signum },
    );
    if it == end::<OldSignalHandler, 6>(CRASH_HANDLERS.p()) {
        // signum should never be SIGABRT at this point, but branching on it for
        // sanity.
        format_i32(
            FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()),
            &FormatSpecTemplate_2::<655355, 262148>::new(
                c"[!] HandleCrash called for non-crashing signal %d. This indicates an internal bug! %s".as_ptr(),
            ),
            &raw const signum,
            if signum == 6 { c"Exiting".as_ptr() } else { c"Aborting".as_ptr() },
        );
        if signum == 6 {
            _exit(1);
        } else {
            abort();
        }
    }
    let runtime = Runtime::instance();
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), (*it).signame, rt::zeroed!(allocator<i8>));
        Runtime::set_crash_type_if_unset(runtime, t.live());
    }
    let has_old_handler = has_custom_handler(&raw const (*it).action);
    // SIGTRAP generated by perf_event_open(sigtrap=1) may be used by
    // debugging/analysis tools, so don't consider these as a crash.
    if !has_old_handler || signum != 5 || ((*info).si_code != TRAP_PERF && (*info).si_code != SI_TIMER) {
        // Dump our info first.
        Runtime::print_report(runtime, FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()));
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
        rt::local!(__sigset_t, set = sigemptyset());
        sigaddset(set, signum);
        rt::signal(signum, None);
        pthread_sigmask(1, set, std::ptr::null_mut::<__sigset_t>());
        raise(signum);
        format::<655355, i32>(
            FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()),
            &bind::FormatSpecTemplate::<655355>::new(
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
pub struct HandleCrashClosure {
    pub signum: i32,
}

impl HandleCrashClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, h: *const OldSignalHandler) -> bool { (*h).signum == (*this).signum }
}

impl isolate::Call<OldSignalHandler, bool, 0> for HandleCrashClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, h: *const OldSignalHandler) -> bool { HandleCrashClosure::call(this, h) }
}

pub unsafe fn handle_termination(p1: i32, p2: *mut siginfo_t, p3: *mut rt::c_void) {
    Runtime::set_termination_requested(Runtime::instance());
}

pub unsafe fn set_new_sig_action(
    signum: i32,
    handler: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
    old_sigact: *mut sigaction,
) {
    let mut new_sigact = sigaction {
        __sigaction_handler: SigactionUnion { sa_handler: None },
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
            get_stderr(),
            c"Error installing signal handler: %s\n".as_ptr(),
            rt::va!(strerror(*__errno_location())),
        );
        exit(1);
    }
}

pub unsafe fn install_signal_handlers(out: *mut IOFILE) {
    if !(*SIGNAL_OUT.p()).is_null() {
        // Already installed. Noop.
        return;
    }
    *SIGNAL_OUT.p() = out;
    let disabled = getenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr()) as *const i8;
    if !disabled.is_null() {
        f_print_f_str(
            get_stderr(),
            &bind::FormatSpecTemplate::<262148>::new(c"[*] FUZZTEST_DISABLE_SIGNAL_HANDLERS=%s\n".as_ptr()),
            disabled,
        );
    }
    for h in rt::each_in(CRASH_HANDLERS.p()) {
        if is_signal_handler_disabled((*h).signame) {
            f_print_f::<524292, basic_string_view<i8, CharTraitsI8>>(
                get_stderr(),
                &bind::FormatSpecTemplate::<524292>::new(c"[*] Not installing handlers for: %s\n".as_ptr()),
                &raw const (*h).signame,
            );
            continue;
        }
        set_new_sig_action((*h).signum, Some(handle_crash), &raw mut (*h).action);
    }
    for h in rt::each_in(TERMINATION_HANDLERS.p()) {
        if is_signal_handler_disabled((*h).signame) {
            f_print_f::<524292, basic_string_view<i8, CharTraitsI8>>(
                get_stderr(),
                &bind::FormatSpecTemplate::<524292>::new(c"[*] Not installing handlers for: %s\n".as_ptr()),
                &raw const (*h).signame,
            );
            continue;
        }
        set_new_sig_action((*h).signum, Some(handle_termination), std::ptr::null_mut::<sigaction>());
    }
}

impl Runtime {
    pub unsafe fn print_final_stats_on_default_sink(this: *const Self) {
        Self::print_final_stats(this, FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()));
    }

    pub unsafe fn print_report_on_default_sink(this: *const Self) {
        Self::print_report(this, FormatRawSink::new::<FILESink>(SIGNAL_OUT_SINK.p()));
    }
}

pub unsafe fn install_unexpected_exit_handler() {
    // In compatibility mode we don't install the handler because libFuzzer
    // always explicitly exits, so every run would finish with an unexpected
    // exit.
    // https://github.com/llvm/llvm-project/blob/fa511cde48ea218dadfa8b35658ac06368f34607/compiler-rt/lib/fuzzer/FuzzerDriver.cpp#L930
    InstallUnexpectedExitHandlerClosure_2::call(&InstallUnexpectedExitHandlerClosure_2 { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallUnexpectedExitHandlerClosure_2 {
    pub _empty: u8,
}

impl InstallUnexpectedExitHandlerClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        atexit(rt::c_callback(InstallUnexpectedExitHandlerClosure::to_fn(&InstallUnexpectedExitHandlerClosure {
            _empty: 0,
        })));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallUnexpectedExitHandlerClosure {
    pub _empty: u8,
}

impl InstallUnexpectedExitHandlerClosure {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) { Runtime::handle_unexpected_exit(Runtime::instance()); }
}

impl Runtime {
    /// If the crash reporter is enabled, sets the crash type to unexpected-exit
    /// and aborts the process. Otherwise, does nothing.
    pub unsafe fn handle_unexpected_exit(this: *mut Self) {
        if !(*this).reporter_enabled {
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"unexpected-exit".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::set_crash_type_if_unset(this, t.live());
        }
        abort()
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn construct(this: *mut Self, test: *const FuzzTest, mut fixture_driver: UniquePtrUntypedFixtureDriver) {
        let _fixture_driver = rt::guard(&raw mut fixture_driver);
        *(this as *mut FuzzTestFuzzer) = FuzzTestFuzzer::new();
        (*this).base.vptr = &raw const FUZZ_TEST_FUZZER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
        (*this).fixture_driver = UniquePtrUntypedFixtureDriver::new_move(&raw mut fixture_driver);
        let object = (*this).fixture_driver.arrow() as *const UntypedFixtureDriver;
        ((**(object as *const *const UntypedFixtureDriverVtable)).get_domains)(&raw mut (*this).params_domain, object);
        get_from_env_or_make_seed_seq(
            &raw mut (*this).seed_sequence,
            cerr.p(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"FUZZTEST_PRNG_SEED".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
        );
        (*this).execution_coverage = get_execution_coverage();
        CorpusCoverage::construct(
            &raw mut (*this).corpus_coverage,
            if !(*this).execution_coverage.is_null() {
                ExecutionCoverage::get_counter_map((*this).execution_coverage).size()
            } else {
                0
            },
        );
        (*this).corpus = deque::<FuzzTestFuzzerImplInput>::new();
        discrete_distribution::construct(&raw mut (*this).corpus_distribution);
        (*this).corpus_out_dir = basic_string_view::<i8, CharTraitsI8>::new();
        Time::construct(&raw mut (*this).stats.start_time);
        (*this).stats.runs = 0;
        (*this).stats.edges_covered = 0;
        (*this).stats.total_edges = 0;
        (*this).stats.useful_inputs = 0;
        (*this).stats.max_stack_used = 0;
        (*this).runs_limit = optional::<usize>::new_2();
        (*this).time_limit = infinite_future();
        (*this).minimal_non_fatal_counterexample =
            optional_2::<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>::new();
        (*this).runtime = Runtime::instance();
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<UntypedFixtureDriver, default_delete<UntypedFixtureDriver>>(
                (*this).fixture_driver,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    730,
                    c"fixture_driver_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Invalid fixture driver!\0"),
                ));
            }
        }
        (*this).stats.start_time = now();
        let corpus_out_dir_chars = getenv(c"FUZZTEST_TESTSUITE_OUT_DIR".as_ptr()) as *const i8;
        if !corpus_out_dir_chars.is_null() {
            (*this).corpus_out_dir = basic_string_view::<i8, CharTraitsI8>::from_s(corpus_out_dir_chars);
        }
        rt::object!(
            weights = VectorF64Allocator::construct_from_initializer_list(initializer_list::<f64> {
                __begin: &[100.0f64] as *const [f64; 1] as *const f64,
                __size: 1
            })
        );
        {
            rt::temp!(t, discrete_distribution);
            discrete_distribution::construct_with_begin(
                t.p(),
                VectorF64Allocator::begin(weights),
                VectorF64Allocator::end(weights),
            );
            discrete_distribution::assign_move(&raw mut (*this).corpus_distribution, t.live());
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const FUZZ_TEST_FUZZER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        Runtime::disable_reporter(Runtime::instance());
        optional_2::<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>::destroy(
            &raw mut (*this).minimal_non_fatal_counterexample,
        );
        discrete_distribution::destroy(&raw mut (*this).corpus_distribution);
        deque::<FuzzTestFuzzerImplInput>::destroy_2::<12, 12>(&raw mut (*this).corpus);
        CorpusCoverage::destroy(&raw mut (*this).corpus_coverage);
        seed_seq::destroy(&raw mut (*this).seed_sequence);
        UntypedDomain::destroy(&raw mut (*this).params_domain);
        UniquePtrUntypedFixtureDriver::destroy::<(), (), ()>(&raw mut (*this).fixture_driver);
        FuzzTestFuzzer::destroy(this as *mut FuzzTestFuzzer);
    }

    pub unsafe fn try_parse(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        data: basic_string_view<i8, CharTraitsI8>,
    ) {
        rt::object!(optional_2<IRObject, OptionalMoveBaseIRObject>, ir_value = parse_ir_object(data));
        if !optional_2::<IRObject, OptionalMoveBaseIRObject>::to_bool(ir_value) {
            {
                rt::temp!(t, Status);
                invalid_argument_error(
                    t.p(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Unexpected file format".as_ptr(),
                        __size: 22,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        749,
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    ),
                );
                <StatusOr<CopyableAny>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut corpus_value = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        UntypedDomain::parse_corpus(
            &raw mut corpus_value,
            &raw const (*this).params_domain,
            optional_2::<IRObject, OptionalMoveBaseIRObject>::deref_mut(ir_value),
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const corpus_value) {
            {
                rt::temp!(t, Status);
                invalid_argument_error(
                    t.p(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Unexpected intermediate representation".as_ptr(),
                        __size: 38,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        753,
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    ),
                );
                <StatusOr<CopyableAny>>::construct_from_status(ret, t.live());
            }
            return;
        }
        let mut is_valid = rt::room!(Status);
        UntypedDomain::validate_corpus_value(
            &raw mut is_valid,
            &raw const (*this).params_domain,
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
        );
        let _is_valid = rt::guard(&raw mut is_valid);
        if !Status::ok(&raw const is_valid) {
            {
                rt::temp!(t, Status);
                prefix(
                    t.p(),
                    &raw const is_valid,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid corpus value".as_ptr(),
                        __size: 20,
                        _of: std::marker::PhantomData,
                    },
                );
                <StatusOr<CopyableAny>>::construct_from_status(ret, t.live());
            }
            return;
        }
        <StatusOr<CopyableAny>>::construct_from_u_copyable_any(
            ret,
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
        );
    }

    /// Prints a message indicating that we're replaying an input from `file_path`
    /// at `blob_idx` (if applicable) and then runs `input`.
    pub unsafe fn replay_input(
        this: *mut Self,
        file_path: basic_string_view<i8, CharTraitsI8>,
        mut blob_idx: optional<i32>,
        input: *const FuzzTestFuzzerImplInput,
    ) {
        if blob_idx.base.base.base.base.base.has_value() {
            f_print_f_format_spec_template::<655355, 524292, *const i32, basic_string_view<i8, CharTraitsI8>, i32>(
                get_stderr(),
                &FormatSpecTemplate_2::<655355, 524292>::new(c"[.] Replaying input at index %d in %s\n".as_ptr()),
                optional::<i32>::deref_mut(&raw mut blob_idx),
                &raw const file_path,
            );
        } else {
            f_print_f::<524292, basic_string_view<i8, CharTraitsI8>>(
                get_stderr(),
                &bind::FormatSpecTemplate::<524292>::new(c"[.] Replaying %s\n".as_ptr()),
                &raw const file_path,
            );
        }
        Self::run_one_input(this, input);
    }

    pub unsafe fn replay_inputs_if_available(this: *mut Self, configuration: *const Configuration) -> bool {
        // Crashing inputs are discovered in fuzzing mode. To increase the chance of
        // reproducing the crash, fuzzing mode should be used.
        Runtime::set_run_mode((*this).runtime, RunMode::Fuzz);
        let mut replay_input = bind_front::<*mut Self>(
            &mut rt::MemberFn::new(
                Self::replay_input_plain
                    as unsafe fn(*mut Self, basic_string_view<i8, CharTraitsI8>, usize, *const FuzzTestFuzzerImplInput),
            ),
            this,
        );
        {
            rt::object!(optional_2<VectorStringAllocator, OptionalMoveBaseStringVector>, file_paths = Self::get_files_to_replay(this));
            if optional_2::<VectorStringAllocator, OptionalMoveBaseStringVector>::to_bool(file_paths) {
                Self::for_each_input(
                    this,
                    <Span<basic_string<i8>>>::from_vector(optional_2::<
                        VectorStringAllocator,
                        OptionalMoveBaseStringVector,
                    >::deref(file_paths)),
                    FunctionRef_18::new::<*mut __bind_front_t<*mut Self>, *mut __bind_front_t<*mut Self>>(
                        &raw mut replay_input,
                    ),
                    infinite_duration(),
                );
                return true;
            }
        }
        if OptionalStorageBaseStringBasicString::has_value_2(
            &raw const (*configuration).crashing_input_to_reproduce.base.base.base.base.base,
        ) {
            function_6::call(&raw const (*configuration).preprocess_crash_reproducing);
            {
                rt::temp!(t, [basic_string<i8>; 1]);
                <basic_string<i8>>::construct_copy(
                    t.p() as *mut basic_string<i8>,
                    OptionalStringBasicString::deref(&raw const (*configuration).crashing_input_to_reproduce),
                );
                Self::for_each_input(
                    this,
                    <Span<basic_string<i8>>>::from_initializer_list(initializer_list::<basic_string<i8>> {
                        __begin: t.live() as *const basic_string<i8>,
                        __size: 1,
                    }),
                    FunctionRef_18::new::<*mut __bind_front_t<*mut Self>, *mut __bind_front_t<*mut Self>>(
                        &raw mut replay_input,
                    ),
                    infinite_duration(),
                );
            }
            return true;
        }
        {
            rt::object!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>, to_minimize = Self::read_reproducer_to_minimize(this));
            if optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(to_minimize) {
                f_print_f_io_file(get_stderr(), &FormatSpecTemplate::new(c"[!] Looking for smaller mutations indefinitely: please terminate the process manually (Ctrl-C) after some time.\n".as_ptr()));
                rt::local!(prng = MersenneTwisterEngine32::construct_from_seed_seq(&raw mut (*this).seed_sequence));
                rt::local!(original_serialized, basic_string<i8>);
                {
                    rt::temp!(t, IRObject);
                    UntypedDomain::serialize_corpus(
                        t.p(),
                        &raw const (*this).params_domain,
                        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref(to_minimize),
                    );
                    serialize_ir_object(original_serialized, t.live(), true);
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
                while !Self::should_stop(this) {
                    rt::scoped!(
                        CopyableAny,
                        copy = CopyableAny::new_copy(optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref(
                            to_minimize
                        ))
                    );
                    for _ in 0..num_mutations {
                        UntypedDomain::mutate(
                            &raw mut (*this).params_domain,
                            &raw mut copy,
                            BitGenRef::new(prng),
                            &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                            true,
                        );
                    }
                    num_mutations = num_mutations.wrapping_sub(1).max(1);
                    // We compare the serialized version. Not very efficient but works for
                    // now.
                    if {
                        rt::temp!(t, IRObject);
                        rt::temp!(t_2, basic_string<i8>);
                        serialize_ir_object(
                            t_2.p(),
                            {
                                UntypedDomain::serialize_corpus(
                                    t.p(),
                                    &raw const (*this).params_domain,
                                    &raw const copy,
                                );
                                t.live()
                            },
                            true,
                        );
                        string::eq(t_2.live(), original_serialized)
                    } {
                        continue;
                    }
                    Self::run_one_input(
                        this,
                        &rt::scoped(FuzzTestFuzzerImplInput {
                            args: CopyableAny::new_move(&raw mut copy),
                            depth: 0,
                            run_time: zero_duration(),
                        })
                        .0,
                    );
                    counter = counter.wrapping_add(1);
                    if counter == 100000 {
                        f_print_f_io_file(get_stderr(), &FormatSpecTemplate::new(c".".as_ptr()));
                        counter = 0;
                    }
                }
                Runtime::disable_reporter((*this).runtime);
                // Exit code termination.
                exit(130);
            }
        }
        false
    }

    pub unsafe fn get_files_to_replay(
        ret: *mut optional_2<VectorStringAllocator, OptionalMoveBaseStringVector>,
        this: *mut Self,
    ) {
        let file_or_dir = null_safe_string_view(getenv(c"FUZZTEST_REPLAY".as_ptr()));
        if file_or_dir.empty() {
            *ret = optional_2::<VectorStringAllocator, OptionalMoveBaseStringVector>::from_nullopt_t(NULLOPT);
            return;
        }
        // Try as a directory path first.
        rt::local!(files, VectorStringAllocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), file_or_dir, rt::zeroed!(allocator<i8>));
            list_directory(files, <basic_string<i8>>::to_string_view(t.live()));
        }
        let _files = rt::guard(files);
        // If not, consider it a file path.
        if VectorStringAllocator::empty(files) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_t(t.p(), file_or_dir, rt::zeroed!(allocator<i8>));
                VectorStringAllocator::push_back_move_string_basic_string(files, t.live());
            }
        }
        sort_string(VectorStringAllocator::begin(files), VectorStringAllocator::end(files));
        *ret = optional_2::<VectorStringAllocator, OptionalMoveBaseStringVector>::from_v(files);
    }

    pub unsafe fn read_reproducer_to_minimize(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *mut Self,
    ) {
        let mut file = null_safe_string_view(getenv(c"FUZZTEST_MINIMIZE_REPRODUCER".as_ptr()));
        if file.empty() {
            *ret = optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::from_nullopt_t(NULLOPT);
            return;
        }
        f_print_f::<524292, basic_string_view<i8, CharTraitsI8>>(
            get_stderr(),
            &bind::FormatSpecTemplate::<524292>::new(c"[*] Minimizing reproducer: %s\n".as_ptr()),
            &raw const file,
        );
        rt::scoped!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>, reproducer = optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::new());
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            <basic_string<i8>>::construct_with_t(t.p() as *mut basic_string<i8>, file, rt::zeroed!(allocator<i8>));
            Self::for_each_input(
                this,
                <Span<basic_string<i8>>>::from_initializer_list(initializer_list::<basic_string<i8>> {
                    __begin: t.live() as *const basic_string<i8>,
                    __size: 1,
                }),
                FunctionRef_18::new::<*mut ReadReproducerToMinimizeClosure, ReadReproducerToMinimizeClosure>(
                    &mut ReadReproducerToMinimizeClosure { reproducer: &raw mut reproducer, file: &raw mut file },
                ),
                infinite_duration(),
            );
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !OptionalStorageBaseCopyableAny::has_value_2(&raw const reproducer.base.base.base.base.base) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    864,
                    c"reproducer.has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<31>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Failed to read minimizer file!\0"),
                ));
            }
        }
        *ret = optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::from_v_ref(optional_2::<
            CopyableAny,
            OptionalMoveBaseCopyableAny,
        >::deref_mut(
            &raw mut reproducer
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadReproducerToMinimizeClosure {
    pub reproducer: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
    pub file: *mut basic_string_view<i8, CharTraitsI8>,
}

impl ReadReproducerToMinimizeClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!OptionalStorageBaseCopyableAny::has_value_2(&raw const (*(*this).reproducer).base.base.base.base.base)
            {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    860,
                    c"!reproducer.has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(shl_string_view(
                    LogMessage::shl_i8::<26>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Multiple inputs found in \0"),
                    ),
                    *(*this).file,
                ));
            }
        }
        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::assign_v_2::<*mut CopyableAny>(
            (*this).reproducer,
            &raw mut (*input).args,
        );
    }
}

pub trait Call: Sized {
    unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    );
}

impl Call for ReadReproducerToMinimizeClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        ReadReproducerToMinimizeClosure::call(this, p1, p2, input)
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn mutate_value(
        this: *mut Self,
        input: *mut FuzzTestFuzzerImplInput,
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
        let mut mutations_at_once = poisson(&raw mut prng, 1.0).wrapping_add(1);
        while mutations_at_once > 0 {
            UntypedDomain::mutate(
                &raw mut (*this).params_domain,
                &raw mut (*input).args,
                prng,
                metadata,
                /* only_shrink= */ false,
            );
            mutations_at_once -= 1;
        }
    }

    pub unsafe fn update_corpus_distribution(this: *mut Self) {
        rt::object!(
            weights = VectorF64Allocator::construct(deque::<FuzzTestFuzzerImplInput>::size(&raw const (*this).corpus))
        );
        let mut average_time = zero_duration();
        let mut begin = deque::<FuzzTestFuzzerImplInput>::begin::<12>(&raw mut (*this).corpus);
        let end = deque::<FuzzTestFuzzerImplInput>::end::<12>(&raw mut (*this).corpus);
        while !crate::lib::deque::eq::<FuzzTestFuzzerImplInput>(begin, end) {
            let mut i = begin.deref() as *const FuzzTestFuzzerImplInput;
            add_assign(&raw mut average_time, (*i).run_time);
            DequeIteratorFuzzTestFuzzerImplInput::inc::<12>(&raw mut begin);
        }
        Duration::div_assign(&raw mut average_time, deque::<FuzzTestFuzzerImplInput>::size(&raw const (*this).corpus));
        // Prefer faster inputs than slower inputs, the maximum bias
        // is 30x. These weights are dynamic and won't make slow-but-interesting
        // inputs neglected: As more and more "slow but touched new coverage"
        // inputs come in, the average execution time will be larger and slow input
        // will get higher weights.
        let mut i: usize = 0;
        while i < deque::<FuzzTestFuzzerImplInput>::size(&raw const (*this).corpus) {
            *VectorF64Allocator::index(weights, i) = 1e02;
            if gt(
                (*deque::<FuzzTestFuzzerImplInput>::index::<12>(&raw mut (*this).corpus, i)).run_time,
                mul(average_time, 10),
            ) {
                *VectorF64Allocator::index(weights, i) = 1e01;
            } else if gt(
                (*deque::<FuzzTestFuzzerImplInput>::index::<12>(&raw mut (*this).corpus, i)).run_time,
                mul(average_time, 4),
            ) {
                *VectorF64Allocator::index(weights, i) = 25.0;
            } else if gt(
                (*deque::<FuzzTestFuzzerImplInput>::index::<12>(&raw mut (*this).corpus, i)).run_time,
                mul(average_time, 2),
            ) {
                *VectorF64Allocator::index(weights, i) = 5e01;
            } else if gt(
                mul((*deque::<FuzzTestFuzzerImplInput>::index::<12>(&raw mut (*this).corpus, i)).run_time, 3),
                mul(average_time, 4),
            ) {
                *VectorF64Allocator::index(weights, i) = 75.0;
            } else if lt_duration(
                mul((*deque::<FuzzTestFuzzerImplInput>::index::<12>(&raw mut (*this).corpus, i)).run_time, 4),
                average_time,
            ) {
                *VectorF64Allocator::index(weights, i) = 3e02;
            } else if lt_duration(
                mul((*deque::<FuzzTestFuzzerImplInput>::index::<12>(&raw mut (*this).corpus, i)).run_time, 3),
                average_time,
            ) {
                *VectorF64Allocator::index(weights, i) = 2e02;
            } else if lt_duration(
                mul((*deque::<FuzzTestFuzzerImplInput>::index::<12>(&raw mut (*this).corpus, i)).run_time, 2),
                average_time,
            ) {
                *VectorF64Allocator::index(weights, i) = 1.5e02;
            }
            i += 1;
        }
        {
            rt::temp!(t, discrete_distribution);
            discrete_distribution::construct_with_begin(
                t.p(),
                VectorF64Allocator::begin(weights),
                VectorF64Allocator::end(weights),
            );
            discrete_distribution::assign_move(&raw mut (*this).corpus_distribution, t.live());
        }
    }

    /// Runs on `sample` and returns new coverage and run time. If there's new
    /// coverage, outputs updated runtime stats. Additionally, if `write_to_file`
    /// is true, tries to write the sample to a file.
    pub unsafe fn try_sample(
        this: *mut Self,
        sample: *const FuzzTestFuzzerImplInput,
        write_to_file: bool,
    ) -> RunResult {
        let run_result = Self::run_one_input(this, sample);
        if Runtime::external_failure_detected((*this).runtime) {
            // We detected a non fatal failure. Record it separately to minimize it
            // locally.
            optional_2::<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>::assign_v_2::<
                *const FuzzTestFuzzerImplInput,
            >(&raw mut (*this).minimal_non_fatal_counterexample, sample);
        }
        if !run_result.new_coverage {
            return run_result;
        }
        if write_to_file {
            Self::try_write_corpus_file(this, sample);
        }
        (*this).stats.useful_inputs = (*this).stats.useful_inputs.wrapping_add(1);
        (*this).stats.edges_covered = CorpusCoverage::get_number_of_covered_edges(&raw const (*this).corpus_coverage);
        let fuzzing_time = sub_time(now(), (*this).stats.start_time);
        let runs_per_sec: i32 = rt::f64_to_i32((*this).stats.runs as f64 / to_double_seconds(fuzzing_time));
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f_usize(get_stderr(), &FormatSpecTemplate655355_655355_655355::new(c"[*] Corpus size: %5d | Edges covered: %6d | Fuzzing time: %16s | Total runs:  %1.2e | Runs/secs: %5d | Max stack usage: %8d\n".as_ptr()), &raw const (*this).stats.useful_inputs, &raw const (*this).stats.edges_covered, {
                format_duration(t.p(), fuzzing_time);
                t.live()
            }, &raw const (*this).stats.runs, &raw const runs_per_sec, &raw const (*this).stats.max_stack_used);
        }
        run_result
    }

    /// Runs on `sample` and records it into the in-memory corpus if it finds new
    /// coverage. If `write_to_file` is set, tries to write the corpus data to a
    /// file when recording it. Updates the memory dictionary on new coverage, and
    /// occasionally even if there is no new coverage.
    pub unsafe fn try_sample_and_update_in_memory_corpus(
        this: *mut Self,
        sample: *mut FuzzTestFuzzerImplInput,
        write_to_file: bool,
    ) {
        let RunResult { new_coverage, run_time } = Self::try_sample(this, sample, write_to_file);
        if !(*this).execution_coverage.is_null() && ((*this).stats.runs % 4096 == 0 || new_coverage) {
            let coverage = get_execution_coverage();
            UntypedDomain::update_memory_dictionary(
                &raw mut (*this).params_domain,
                &raw const (*sample).args,
                if coverage.is_null() {
                    std::ptr::null_mut::<TablesOfRecentCompares>()
                } else {
                    ExecutionCoverage::get_tables_of_recent_compares(coverage)
                },
            );
        }
        if !new_coverage {
            return;
        }
        // New coverage, update corpus and weights.
        (*sample).run_time = run_time;
        deque::<FuzzTestFuzzerImplInput>::push_back_move_move::<12>(&raw mut (*this).corpus, sample);
        Self::update_corpus_distribution(this);
    }

    /// Iterates over inputs in `files` and calls `consume` on each input.
    /// `consume` is a function that takes a file path, an optional blob index in
    /// the file (for blob files with multiple blobs), and an input in the given
    /// file at the given blob index (if applicable). When `timeout` is reached
    /// before calling the `consume` on an input, the iteration stops and the rest
    /// of the inputs won't be consumed.
    pub unsafe fn for_each_input(
        this: *mut Self,
        files: Span<basic_string<i8>>,
        consume: FunctionRef_18,
        timeout: Duration,
    ) {
        for_each_serialized_input(
            files,
            FunctionRef_2::new::<*mut ForEachInputClosure, ForEachInputClosure>(&mut ForEachInputClosure {
                this_: this,
                consume,
            }),
            timeout,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachInputClosure {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub consume: FunctionRef_18,
}

impl ForEachInputClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut Status,
        this: *const Self,
        file_path: basic_string_view<i8, CharTraitsI8>,
        blob_idx: optional<i32>,
        data: *mut basic_string<i8>,
    ) {
        rt::object!(
            StatusOr<CopyableAny>,
            corpus_value = FuzzTestFuzzerImpl::try_parse((*this).this_, <basic_string<i8>>::to_string_view(data))
        );
        if !<StatusOr<CopyableAny>>::ok(corpus_value) {
            *ret = Status::new_copy(<StatusOr<CopyableAny>>::status(corpus_value));
            return;
        }
        {
            rt::temp!(t, FuzzTestFuzzerImplInput);
            *t.p() = FuzzTestFuzzerImplInput {
                args: CopyableAny::new_move(OperatorBase::<CopyableAny>::deref_mut_2(
                    corpus_value as *mut OperatorBase<CopyableAny>,
                )),
                depth: 0,
                run_time: zero_duration(),
            };
            let a = t.live();
            (*this).consume.call_string_view(file_path, blob_idx, a);
        }
        ok_status(ret);
    }
}

impl FuzzTestFuzzerImpl {
    /// Returns true if we're in minimization mode.
    pub unsafe fn minimize_corpus_if_in_minimization_mode(this: *mut Self, mut prng: BitGenRef) -> bool {
        let inputdir = null_safe_string_view(getenv(c"FUZZTEST_MINIMIZE_TESTSUITE_DIR".as_ptr()));
        if inputdir.empty() {
            return false;
        }
        rt::local!(files, VectorStringAllocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), inputdir, rt::zeroed!(allocator<i8>));
            list_directory(files, <basic_string<i8>>::to_string_view(t.live()));
        }
        let _files = rt::guard(files);
        // Shuffle to potentially improve previously minimized corpus.
        shuffle::<basic_string<i8>, BitGenRef, usize>(
            VectorStringAllocator::begin(files),
            VectorStringAllocator::end(files),
            &raw mut prng,
        );
        // file_path
        // blob_idx
        Self::for_each_input(
            this,
            <Span<basic_string<i8>>>::from_vector(files),
            FunctionRef_18::new::<
                *mut MinimizeCorpusIfInMinimizationModeClosure,
                MinimizeCorpusIfInMinimizationModeClosure,
            >(&mut MinimizeCorpusIfInMinimizationModeClosure { this_: this }),
            infinite_duration(),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizeCorpusIfInMinimizationModeClosure {
    pub this_: *mut FuzzTestFuzzerImpl,
}

impl MinimizeCorpusIfInMinimizationModeClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        FuzzTestFuzzerImpl::try_sample((*this).this_, input, /* write_to_file= */ true);
    }
}

impl Call for MinimizeCorpusIfInMinimizationModeClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        MinimizeCorpusIfInMinimizationModeClosure::call(this, p1, p2, input)
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn try_read_corpus_from_files(ret: *mut VectorFuzzTestFuzzerImplInput, this: *mut Self) {
        *ret = VectorFuzzTestFuzzerImplInput::new();
        let _inputs = rt::guard(ret);
        let inputdir = null_safe_string_view(getenv(c"FUZZTEST_TESTSUITE_IN_DIR".as_ptr()));
        if inputdir.empty() {
            core::mem::forget(_inputs);
            return;
        }
        rt::local!(files, VectorStringAllocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), inputdir, rt::zeroed!(allocator<i8>));
            list_directory(files, <basic_string<i8>>::to_string_view(t.live()));
        }
        let _files = rt::guard(files);
        // file_path
        // blob_idx
        Self::for_each_input(
            this,
            <Span<basic_string<i8>>>::from_vector(files),
            FunctionRef_18::new::<*mut TryReadCorpusFromFilesClosure, TryReadCorpusFromFilesClosure>(
                &mut TryReadCorpusFromFilesClosure { inputs: ret },
            ),
            infinite_duration(),
        );
        core::mem::forget(_inputs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryReadCorpusFromFilesClosure {
    pub inputs: *mut VectorFuzzTestFuzzerImplInput,
}

impl TryReadCorpusFromFilesClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        VectorFuzzTestFuzzerImplInput::push_back_move_move_6((*this).inputs, input);
    }
}

impl Call for TryReadCorpusFromFilesClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        TryReadCorpusFromFilesClosure::call(this, p1, p2, input)
    }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn try_write_corpus_file(this: *mut Self, input: *const FuzzTestFuzzerImplInput) {
        if (*this).corpus_out_dir.empty() {
            return;
        }
        if {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            write_data_to_dir(
                t_3.p(),
                <basic_string<i8>>::to_string_view({
                    serialize_ir_object(
                        t_2.p(),
                        {
                            UntypedDomain::serialize_corpus(
                                t.p(),
                                &raw const (*this).params_domain,
                                &raw const (*input).args,
                            );
                            t.live()
                        },
                        true,
                    );
                    t_2.live()
                }),
                (*this).corpus_out_dir,
            );
            <basic_string<i8>>::empty(t_3.live())
        } {
            f_print_f_io_file(get_stderr(), &FormatSpecTemplate::new(c"[!] Failed to write corpus file.\n".as_ptr()));
        }
    }

    pub unsafe fn initialize_corpus(this: *mut Self, mut prng: BitGenRef) {
        rt::object!(VectorFuzzTestFuzzerImplInput, inputs = Self::try_read_corpus_from_files(this));
        // Since inputs processed earlier have the adventage of increasing coverage
        // and being kept in corpus, shuffle the input order to make it fair.
        shuffle::<FuzzTestFuzzerImplInput, BitGenRef, usize>(
            VectorFuzzTestFuzzerImplInput::begin(inputs),
            VectorFuzzTestFuzzerImplInput::end(inputs),
            &raw mut prng,
        );
        for input in
            rt::each(VectorFuzzTestFuzzerImplInput::begin(inputs).__i, VectorFuzzTestFuzzerImplInput::end(inputs).__i)
        {
            Self::try_sample_and_update_in_memory_corpus(
                this,
                &mut rt::scoped(FuzzTestFuzzerImplInput::new_move(input)).0,
                /* write_to_file= */ false,
            );
        }
        if deque::<FuzzTestFuzzerImplInput>::empty(&raw const (*this).corpus) {
            {
                rt::temp!(t, FuzzTestFuzzerImplInput);
                let v = t.p();
                UntypedDomain::init(&raw mut (*v).args, &raw mut (*this).params_domain, prng);
                (*v).depth = 0;
                (*v).run_time = zero_duration();
                Self::try_sample_and_update_in_memory_corpus(this, t.live(), true);
            }
        }
    }

    pub unsafe fn should_stop(this: *mut Self) -> bool {
        if (*this).runs_limit.base.base.base.base.base.has_value()
            && (*this).stats.runs >= *optional::<usize>::deref_mut(&raw mut (*this).runs_limit)
        {
            return true;
        }
        if ne_time((*this).time_limit, infinite_future()) && gt_time(now(), (*this).time_limit) {
            return true;
        }
        Runtime::termination_requested((*this).runtime)
    }

    pub unsafe fn populate_from_seeds(this: *mut Self, corpus_files: *const VectorStringAllocator) {
        {
            rt::local!(range, VectorCopyableAnyAllocator);
            let object = (*this).fixture_driver.arrow() as *const UntypedFixtureDriver;
            ((**(object as *const *const UntypedFixtureDriverVtable)).get_seeds)(range, object);
            let _range = rt::guard(range);
            for seed in
                rt::each(VectorCopyableAnyAllocator::begin(range).__i, VectorCopyableAnyAllocator::end(range).__i)
            {
                // Dump the seed to the corpus so that it is present when the corpus is
                // used in minimization or coverage replay.
                // write_to_file=
                Self::try_sample_and_update_in_memory_corpus(
                    this,
                    &mut rt::scoped(FuzzTestFuzzerImplInput {
                        args: CopyableAny::new_copy(seed),
                        depth: 0,
                        run_time: zero_duration(),
                    })
                    .0,
                    true,
                );
            }
        }
        // file_path
        // blob_idx
        Self::for_each_input(
            this,
            <Span<basic_string<i8>>>::from_vector(corpus_files),
            FunctionRef_18::new::<*mut PopulateFromSeedsClosure, PopulateFromSeedsClosure>(
                &mut PopulateFromSeedsClosure { this_: this },
            ),
            infinite_duration(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopulateFromSeedsClosure {
    pub this_: *mut FuzzTestFuzzerImpl,
}

impl PopulateFromSeedsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        // Dump the seed to the corpus so that it is present when
        // the corpus is used in minimization or coverage replay.
        // write_to_file=
        FuzzTestFuzzerImpl::try_sample_and_update_in_memory_corpus(
            (*this).this_,
            &mut rt::scoped(FuzzTestFuzzerImplInput::new_move(input)).0,
            true,
        );
    }
}

impl Call for PopulateFromSeedsClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: optional<i32>,
        input: *mut FuzzTestFuzzerImplInput,
    ) {
        PopulateFromSeedsClosure::call(this, p1, p2, input)
    }
}

pub unsafe fn populate_limits(configuration: *const Configuration, execution_coverage: *mut ExecutionCoverage) {
    // centipede_adaptor would populate the limits to Centipede.

    if !execution_coverage.is_null() {
        ExecutionCoverage::set_stack_limit(execution_coverage, (*configuration).stack_limit);
    }
}

impl FuzzTestFuzzerImpl {
    /// TODO(fniksic): Refactor to reduce code complexity and improve readability.
    pub unsafe fn run_in_unit_test_mode(this: *mut Self, configuration: *const Configuration) -> bool {
        Runtime::set_current_test((*this).runtime, (*this).test, configuration);
        Runtime::enable_reporter(
            (*this).runtime,
            &raw const (*this).stats,
            FuzzTestFuzzerImplRunInUnitTestModeClosure_2::to_fn(&FuzzTestFuzzerImplRunInUnitTestModeClosure_2 {
                _empty: 0,
            }),
        );
        Runtime::set_skipping_requested((*this).runtime, false);
        {
            let mut t = rt::room!(FuzzTestFuzzerImplRunInUnitTestModeClosure);
            rt::temp!(t_2, AnyInvocable<Impl>);
            let object = (*this).fixture_driver.arrow();
            ((**(object as *const *const UntypedFixtureDriverVtable)).run_fuzz_test)(object, {
                AnyInvocable::<Impl>::construct::<FuzzTestFuzzerImplRunInUnitTestModeClosure>(t_2.p(), {
                    t = FuzzTestFuzzerImplRunInUnitTestModeClosure { this_: this, configuration };
                    &raw mut t
                });
                t_2.live()
            });
        }
        Runtime::disable_reporter((*this).runtime);
        Runtime::set_current_test((*this).runtime, std::ptr::null::<FuzzTest>(), std::ptr::null::<Configuration>());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplRunInUnitTestModeClosure_2 {
    pub _empty: u8,
}

impl FuzzTestFuzzerImplRunInUnitTestModeClosure_2 {
    #[inline]
    pub unsafe fn __invoke() -> Time { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> Time> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> Time { now() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplRunInUnitTestModeClosure {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub configuration: *const Configuration,
}

impl FuzzTestFuzzerImplRunInUnitTestModeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if Runtime::skipping_requested((*(*this).this_).runtime) {
            {
                rt::temp!(t, basic_string<i8>);
                f_print_f::<524292, basic_string<i8>>(
                    get_stderr(),
                    &bind::FormatSpecTemplate::<524292>::new(
                        c"[.] Skipping %s per request from the test setup.\n".as_ptr(),
                    ),
                    {
                        FuzzTest::full_name(t.p(), (*(*this).this_).test);
                        t.live()
                    },
                );
            }
            return;
        }
        rt::object!(RuntimeWatchdog, watchdog = Runtime::create_watchdog((*(*this).this_).runtime));
        populate_limits((*this).configuration, (*(*this).this_).execution_coverage);
        // TODO(sbenzaquen): Currently, some infrastructure code assumes that replay
        // works in unit test mode, so we support it. However, we would like to
        // limit replaying to fuzzing mode only, where we can guarantee that only
        // a single FUZZ_TEST is selected to run. Once we make sure that no
        // existing infra tries to replay in unit test mode, we can remove this.
        if FuzzTestFuzzerImpl::replay_inputs_if_available((*this).this_, (*this).configuration) {
            // If ReplayInputs returns, it means the replay didn't crash.
            // In replay mode, we only replay.
            return;
        }
        rt::object!(corpus_database = CorpusDatabase::construct((*this).configuration));
        let mut replay_input = bind_front::<*mut FuzzTestFuzzerImpl>(
            &mut rt::MemberFn::new(
                FuzzTestFuzzerImpl::replay_input_plain
                    as unsafe fn(
                        *mut FuzzTestFuzzerImpl,
                        basic_string_view<i8, CharTraitsI8>,
                        usize,
                        *const FuzzTestFuzzerImplInput,
                    ),
            ),
            (*this).this_,
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorStringAllocator);
            FuzzTestFuzzerImpl::for_each_input(
                (*this).this_,
                <Span<basic_string<i8>>>::from_vector({
                    CorpusDatabase::get_regression_inputs(
                        t_2.p(),
                        corpus_database,
                        <basic_string<i8>>::to_string_view({
                            FuzzTest::full_name(t.p(), (*(*this).this_).test);
                            t.live()
                        }),
                    );
                    t_2.live()
                }),
                FunctionRef_18::new::<
                    *mut __bind_front_t<*mut FuzzTestFuzzerImpl>,
                    *mut __bind_front_t<*mut FuzzTestFuzzerImpl>,
                >(&raw mut replay_input),
                infinite_duration(),
            );
        }
        rt::local!(coverage_inputs, VectorStringAllocator);
        {
            rt::temp!(t, basic_string<i8>);
            FuzzTest::full_name(t.p(), (*(*this).this_).test);
            CorpusDatabase::get_coverage_inputs_if_any(
                coverage_inputs,
                corpus_database,
                <basic_string<i8>>::to_string_view(t.live()),
            );
        }
        let _coverage_inputs = rt::guard(coverage_inputs);
        // Replay a random subset of the coverage input until reach the timeout.
        rt::local!(prng = MersenneTwisterEngine32::construct_from_seed_seq(&raw mut (*(*this).this_).seed_sequence));
        shuffle::<basic_string<i8>, MersenneTwisterEngine32, usize>(
            VectorStringAllocator::begin(coverage_inputs),
            VectorStringAllocator::end(coverage_inputs),
            prng,
        );
        FuzzTestFuzzerImpl::for_each_input(
            (*this).this_,
            <Span<basic_string<i8>>>::from_vector(coverage_inputs),
            FunctionRef_18::new::<
                *mut __bind_front_t<*mut FuzzTestFuzzerImpl>,
                *mut __bind_front_t<*mut FuzzTestFuzzerImpl>,
            >(&raw mut replay_input),
            Configuration::get_time_limit_per_test((*this).configuration),
        );
        Runtime::set_run_mode((*(*this).this_).runtime, RunMode::UnitTest);
        // If crashing inputs are reported, there's no need for a smoke test.
        if CorpusDatabase::use_crashing_inputs(corpus_database) {
            return;
        }
        FuzzTestFuzzerImpl::populate_from_seeds(
            (*this).this_,
            /* corpus_files= */ &rt::scoped(VectorStringAllocator::new()).0,
        );
        let mut duration = seconds_i32(1);
        let fuzz_for = null_safe_string_view(getenv(c"FUZZTEST_FUZZ_FOR".as_ptr()));
        if !fuzz_for.empty() {
            {
                rt::temp!(t, LogMessageFatal);
                if !parse_duration(fuzz_for, &raw mut duration) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1119,
                        c"absl::ParseDuration(fuzz_for, &duration)".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(shl_string_view(
                        LogMessage::shl_i8::<47>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"Could not parse duration in FUZZTEST_FUZZ_FOR=\0"),
                        ),
                        fuzz_for,
                    ));
                }
            }
        }
        let time_limit = add((*(*this).this_).stats.start_time, duration);
        let mut mutation = rt::room!(FuzzTestFuzzerImplInput);
        UntypedDomain::init(&raw mut mutation.args, &raw mut (*(*this).this_).params_domain, BitGenRef::new(prng));
        mutation.depth = 0;
        mutation.run_time = zero_duration();
        let _mutation = rt::guard(&raw mut mutation);
        let max_iterations = if eq_duration(duration, zero_duration()) { 0i32 } else { 10000i32 } as usize;
        let mut i: i32 = 0;
        while (i as usize) < max_iterations {
            Runtime::set_external_failure_detected((*(*this).this_).runtime, false);
            FuzzTestFuzzerImpl::run_one_input((*this).this_, &raw const mutation);
            if Runtime::external_failure_detected((*(*this).this_).runtime) {
                break;
            }
            // We mutate the value, except that every num_mutations_per_value we
            // generate a new one through Init.
            let num_mutations_per_value: usize = 100;
            if i as usize % num_mutations_per_value < 100 - 1 {
                FuzzTestFuzzerImpl::mutate_value(
                    (*this).this_,
                    &raw mut mutation,
                    BitGenRef::new(prng),
                    &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                );
            } else {
                {
                    rt::temp!(t, CopyableAny);
                    UntypedDomain::init(t.p(), &raw mut (*(*this).this_).params_domain, BitGenRef::new(prng));
                    CopyableAny::assign_move(&raw mut mutation.args, t.live());
                }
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

impl roundtrip_command::Call for FuzzTestFuzzerImplRunInUnitTestModeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { FuzzTestFuzzerImplRunInUnitTestModeClosure::call(this) }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn run_one_input(this: *mut Self, input: *const FuzzTestFuzzerImplInput) -> RunResult {
        (*this).stats.runs = (*this).stats.runs.wrapping_add(1);
        let mut untyped_args = rt::room!(MoveOnlyAny);
        UntypedDomain::get_value(&raw mut untyped_args, &raw const (*this).params_domain, &raw const (*input).args);
        let _untyped_args = rt::guard(&raw mut untyped_args);
        let mut debug_args =
            RuntimeArgs { corpus_value: &raw const (*input).args, domain: &raw mut (*this).params_domain };
        Runtime::set_current_args((*this).runtime, &raw mut debug_args);
        // Reset and observe the coverage map and start tracing in
        // the tightest scope possible. In particular, we can't include the call
        // to GetValue in the scope as it will run user code.
        if !(*this).execution_coverage.is_null() {
            ExecutionCoverage::reset_state((*this).execution_coverage);
        }
        let start = now();
        Runtime::on_test_iteration_start((*this).runtime, &raw const start);
        // Set tracing after absl::now(), otherwise it will make
        // FuzzingModeTest.MinimizesDuplicatedCorpustest flaky because
        // randomness in absl::now() being traced by cmp coverage.
        if !(*this).execution_coverage.is_null() {
            ExecutionCoverage::set_is_tracing((*this).execution_coverage, true);
        }
        Runtime::set_skipping_requested((*this).runtime, false);
        {
            let mut t = rt::room!(RunOneInputClosure);
            rt::temp!(t_2, AnyInvocable<Impl>);
            let object = (*this).fixture_driver.arrow();
            ((**(object as *const *const UntypedFixtureDriverVtable)).run_fuzz_test_iteration)(object, {
                AnyInvocable::<Impl>::construct::<RunOneInputClosure>(t_2.p(), {
                    t = RunOneInputClosure { this_: this, untyped_args: &raw mut untyped_args };
                    &raw mut t
                });
                t_2.live()
            });
        }
        if !(*this).execution_coverage.is_null() {
            ExecutionCoverage::set_is_tracing((*this).execution_coverage, false);
        }
        let run_time = sub_time(now(), start);
        let mut new_coverage = false;
        if !(*this).execution_coverage.is_null() && !Runtime::skipping_requested((*this).runtime) {
            new_coverage = CorpusCoverage::update(&raw mut (*this).corpus_coverage, (*this).execution_coverage);
            (*this).stats.max_stack_used =
                (*this).stats.max_stack_used.max(ExecutionCoverage::max_stack_used((*this).execution_coverage));
        }
        Runtime::on_test_iteration_end((*this).runtime);
        Runtime::unset_current_args((*this).runtime);
        RunResult { new_coverage, run_time }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunOneInputClosure {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub untyped_args: *mut MoveOnlyAny,
}

impl RunOneInputClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Runtime::skipping_requested((*(*this).this_).runtime) {
            let object = (*(*this).this_).fixture_driver.arrow() as *const UntypedFixtureDriver;
            ((**(object as *const *const UntypedFixtureDriverVtable)).test)(object, (*this).untyped_args);
        }
    }
}

impl roundtrip_command::Call for RunOneInputClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RunOneInputClosure::call(this) }
}

impl FuzzTestFuzzerImpl {
    pub unsafe fn minimize_non_fatal_failure_locally(this: *mut Self, mut prng: BitGenRef) {
        // We try to minimize the counterexample until we reach a point where no new
        // failures are found.
        // We stop when run kMaxTriedWithoutFailure consecutive runs without finding a
        // smaller failure, but also add a time limit in case each iteration takes too
        // long.
        let deadline = *min::<Time>(&add(now(), minutes(1)), &raw const (*this).time_limit);
        let mut tries_without_failure: i32 = 0;
        let max_tried_without_failure: i32 = 10000;
        while tries_without_failure < max_tried_without_failure && lt(now(), deadline) {
            {
                rt::temp!(t, LogMessageFatal);
                if !OptionalStorageBaseFuzzTestFuzzerImplInput::has_value_2(
                    &raw const (*this).minimal_non_fatal_counterexample.base.base.base.base.base,
                ) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1210,
                        c"minimal_non_fatal_counterexample_.has_value()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<57>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Caller didn't populate minimal_non_fatal_counterexample_\0"),
                    ));
                }
            }
            rt::scoped!(
                FuzzTestFuzzerImplInput,
                copy = FuzzTestFuzzerImplInput::new_copy(optional_2::<
                    FuzzTestFuzzerImplInput,
                    OptionalMoveBaseFuzzTestFuzzerImplInput,
                >::deref_mut(
                    &raw mut (*this).minimal_non_fatal_counterexample
                ))
            );
            // Mutate a random number of times, in case one is not enough to
            // reach another failure, but prefer a low number of mutations (thus Zipf).
            let mut num_mutations = zipf::<i32>(&raw mut prng, 10, 2.0, 1.0);
            while num_mutations >= 0 {
                UntypedDomain::mutate(
                    &raw mut (*this).params_domain,
                    &raw mut copy.args,
                    prng,
                    &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                    true,
                );
                num_mutations -= 1;
            }
            // Only run it if it actually is different. Random mutations might
            // not actually change the value, or we have reached a minimum that can't be
            // minimized anymore.
            if {
                rt::temp!(t, IRObject);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, IRObject);
                rt::temp!(t_4, basic_string<i8>);
                serialize_ir_object(
                    t_2.p(),
                    {
                        UntypedDomain::serialize_corpus(t.p(), &raw const (*this).params_domain, &raw const (*optional_2::<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>::arrow_mut_2(&raw mut (*this).minimal_non_fatal_counterexample)).args);
                        t.live()
                    },
                    true,
                );
                !string::eq(t_2.live(), {
                    serialize_ir_object(
                        t_4.p(),
                        {
                            UntypedDomain::serialize_corpus(
                                t_3.p(),
                                &raw const (*this).params_domain,
                                &raw const copy.args,
                            );
                            t_3.live()
                        },
                        true,
                    );
                    t_4.live()
                })
            } {
                Runtime::set_external_failure_detected((*this).runtime, false);
                Self::run_one_input(this, &raw const copy);
                if Runtime::external_failure_detected((*this).runtime) {
                    // Found a smaller one, record it and reset the counter.
                    optional_2::<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>::assign_v_2::<
                        *mut FuzzTestFuzzerImplInput,
                    >(&raw mut (*this).minimal_non_fatal_counterexample, &raw mut copy);
                    tries_without_failure = 0;
                    continue;
                }
            }
            tries_without_failure = tries_without_failure.wrapping_add(1);
        }
    }

    /// TODO(fniksic): Refactor to reduce code complexity and improve readability.
    pub unsafe fn run_in_fuzzing_mode(
        this: *mut Self,
        p1: *mut i32,
        p2: *mut *mut *mut i8,
        configuration: *const Configuration,
    ) -> bool {
        if is_silence_target_enabled() {
            silence_target_stdout_and_stderr();
        }
        Runtime::set_current_test((*this).runtime, (*this).test, configuration);
        Runtime::enable_reporter(
            (*this).runtime,
            &raw const (*this).stats,
            FuzzTestFuzzerImplRunInFuzzingModeClosure_2::to_fn(&FuzzTestFuzzerImplRunInFuzzingModeClosure_2 {
                _empty: 0,
            }),
        );
        Runtime::set_skipping_requested((*this).runtime, false);
        let mut success = false;
        let object = (*this).fixture_driver.arrow();
        ((**(object as *const *const UntypedFixtureDriverVtable)).run_fuzz_test)(
            object,
            &mut rt::scoped(AnyInvocable::<Impl>::new::<FuzzTestFuzzerImplRunInFuzzingModeClosure>(
                &mut FuzzTestFuzzerImplRunInFuzzingModeClosure {
                    this_: this,
                    success: &raw mut success,
                    configuration,
                },
            ))
            .0,
        );
        Runtime::disable_reporter((*this).runtime);
        Runtime::set_current_test((*this).runtime, std::ptr::null::<FuzzTest>(), std::ptr::null::<Configuration>());
        success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplRunInFuzzingModeClosure_2 {
    pub _empty: u8,
}

impl FuzzTestFuzzerImplRunInFuzzingModeClosure_2 {
    #[inline]
    pub unsafe fn __invoke() -> Time { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> Time> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> Time { now() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplRunInFuzzingModeClosure {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub success: *mut bool,
    pub configuration: *const Configuration,
}

impl FuzzTestFuzzerImplRunInFuzzingModeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if Runtime::skipping_requested((*(*this).this_).runtime) {
            {
                rt::temp!(t, basic_string<i8>);
                f_print_f::<524292, basic_string<i8>>(
                    get_stderr(),
                    &bind::FormatSpecTemplate::<524292>::new(
                        c"[.] Skipping %s per request from the test setup.\n".as_ptr(),
                    ),
                    {
                        FuzzTest::full_name(t.p(), (*(*this).this_).test);
                        t.live()
                    },
                );
            }
            *(*this).success = true;
            return;
        }
        rt::object!(RuntimeWatchdog, watchdog = Runtime::create_watchdog((*(*this).this_).runtime));
        populate_limits((*this).configuration, (*(*this).this_).execution_coverage);
        Runtime::set_run_mode((*(*this).this_).runtime, RunMode::Fuzz);
        if FuzzTestFuzzerImpl::replay_inputs_if_available((*this).this_, (*this).configuration) {
            // If ReplayInputs returns, it means the replay didn't crash.
            // We don't want to actually run the fuzzer so exit now.
            *(*this).success = true;
            return;
        }
        if (*(*this).this_).execution_coverage.is_null() {
            f_print_f_io_file(
                get_stderr(),
                &FormatSpecTemplate::new(c"\n\n[!] To fuzz, please build with --config=fuzztest.\n\n\n".as_ptr()),
            );
            return;
        }
        (*(*this).this_).stats.total_edges =
            ExecutionCoverage::get_counter_map((*(*this).this_).execution_coverage).size();
        rt::local!(prng = MersenneTwisterEngine32::construct_from_seed_seq(&raw mut (*(*this).this_).seed_sequence));
        if FuzzTestFuzzerImpl::minimize_corpus_if_in_minimization_mode((*this).this_, BitGenRef::new(prng)) {
            f_print_f::<655355, usize>(
                get_stderr(),
                &bind::FormatSpecTemplate::<655355>::new(
                    c"[*] Selected %d corpus inputs in minimization mode - exiting.\n".as_ptr(),
                ),
                &raw const (*(*this).this_).stats.useful_inputs,
            );
            *(*this).success = true;
            return;
        }
        rt::object!(corpus_database = CorpusDatabase::construct((*this).configuration));
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorStringAllocator);
            FuzzTestFuzzerImpl::populate_from_seeds((*this).this_, {
                CorpusDatabase::get_coverage_inputs_if_any(
                    t_2.p(),
                    corpus_database,
                    <basic_string<i8>>::to_string_view({
                        FuzzTest::full_name(t.p(), (*(*this).this_).test);
                        t.live()
                    }),
                );
                t_2.live()
            });
        }
        FuzzTestFuzzerImpl::initialize_corpus((*this).this_, BitGenRef::new(prng));
        {
            rt::temp!(t, LogMessageFatal);
            if !!deque::<FuzzTestFuzzerImplInput>::empty(&raw const (*(*this).this_).corpus) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                    1289,
                    c"!corpus_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<74>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"No seed input coverage registered. Test function might be uninstrumented?\0"),
                ));
            }
        }
        let runs_per_init: usize = 32000;
        let mut next_init = runs_per_init;
        let max_fuzzing_runs_env = getenv(c"FUZZTEST_MAX_FUZZING_RUNS".as_ptr()) as *const i8;
        if !max_fuzzing_runs_env.is_null() {
            let mut max_fuzzing_runs: usize = 0;
            if simple_atoi::<usize>(
                basic_string_view::<i8, CharTraitsI8>::from_s(max_fuzzing_runs_env),
                &raw mut max_fuzzing_runs,
            ) {
                f_print_f::<655355, usize>(
                    get_stderr(),
                    &bind::FormatSpecTemplate::<655355>::new(c"[.] Limiting to %d fuzzing runs.\n".as_ptr()),
                    &raw const max_fuzzing_runs,
                );
                (*(*this).this_).runs_limit =
                    optional::<usize>::from_v((*(*this).this_).stats.runs.wrapping_add(max_fuzzing_runs));
            } else {
                f_print_f_io_file(get_stderr(), &FormatSpecTemplate::new(c"[!] Failed to parse FUZZTEST_MAX_FUZZING_RUNS as non-negative integer - will not limit fuzzing runs.\n".as_ptr()));
            }
        }
        let time_limit_per_test = Configuration::get_time_limit_per_test((*this).configuration);
        if time::ne(time_limit_per_test, infinite_duration()) {
            {
                rt::temp!(t, basic_string<i8>);
                f_print_f::<524292, basic_string<i8>>(
                    get_stderr(),
                    &bind::FormatSpecTemplate::<524292>::new(c"[.] Fuzzing timeout set to: %s\n".as_ptr()),
                    {
                        format_duration(t.p(), time_limit_per_test);
                        t.live()
                    },
                );
            }
            (*(*this).this_).time_limit = add((*(*this).this_).stats.start_time, time_limit_per_test);
        }
        Runtime::set_should_terminate_on_non_fatal_failure((*(*this).this_).runtime, false);
        let try_input_and_process_counterexample =
            FuzzTestFuzzerImplRunInFuzzingModeClosure_3 { this_: (*this).this_, prng };
        // First briefly try the initial values to account for seeded domains and
        // possible special values.
        let initial_values_to_try: i32 = 32;
        let mut i: i32 = 0;
        while i < initial_values_to_try && !FuzzTestFuzzerImpl::should_stop((*this).this_) {
            {
                rt::temp!(t, FuzzTestFuzzerImplInput);
                let v = t.p();
                UntypedDomain::init(&raw mut (*v).args, &raw mut (*(*this).this_).params_domain, BitGenRef::new(prng));
                (*v).depth = 0;
                (*v).run_time = zero_duration();
                FuzzTestFuzzerImplRunInFuzzingModeClosure_3::call(
                    &raw const try_input_and_process_counterexample,
                    t.live(),
                );
            }
            i += 1;
        }
        let mut mutation_metadata = MutationMetadata::new();
        let coverage = get_execution_coverage();
        if !coverage.is_null() {
            mutation_metadata.cmp_tables = ExecutionCoverage::get_tables_of_recent_compares(coverage);
        }
        // Fuzz corpus elements in round robin fashion.
        while !FuzzTestFuzzerImpl::should_stop((*this).this_) {
            let mut input_to_mutate = rt::room!(FuzzTestFuzzerImplInput);
            FuzzTestFuzzerImplRunInFuzzingModeClosure_4::call(
                &raw mut input_to_mutate,
                &FuzzTestFuzzerImplRunInFuzzingModeClosure_4 {
                    this_: (*this).this_,
                    next_init: &raw mut next_init,
                    prng,
                },
            );
            let _input_to_mutate = rt::guard(&raw mut input_to_mutate);
            let mutations_per_input: i32 = 32;
            for _ in 0..mutations_per_input {
                if FuzzTestFuzzerImpl::should_stop((*this).this_) {
                    break;
                }
                rt::scoped!(
                    FuzzTestFuzzerImplInput,
                    mutation = FuzzTestFuzzerImplInput::new_copy(&raw const input_to_mutate)
                );
                FuzzTestFuzzerImpl::mutate_value(
                    (*this).this_,
                    &raw mut mutation,
                    BitGenRef::new(prng),
                    &raw const mutation_metadata,
                );
                FuzzTestFuzzerImplRunInFuzzingModeClosure_3::call(
                    &raw const try_input_and_process_counterexample,
                    &mut rt::scoped(FuzzTestFuzzerImplInput::new_move(&raw mut mutation)).0,
                );
            }
        }
        f_print_f_io_file(get_stderr(), &FormatSpecTemplate::new(c"\n[.] Fuzzing was terminated.\n".as_ptr()));
        Runtime::print_final_stats_on_default_sink((*(*this).this_).runtime);
        f_print_f_io_file(get_stderr(), &FormatSpecTemplate::new(c"\n".as_ptr()));
        *(*this).success = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplRunInFuzzingModeClosure_3 {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub prng: *mut MersenneTwisterEngine32,
}

impl FuzzTestFuzzerImplRunInFuzzingModeClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, input: *mut FuzzTestFuzzerImplInput) {
        FuzzTestFuzzerImpl::try_sample_and_update_in_memory_corpus(
            (*this).this_,
            &mut rt::scoped(FuzzTestFuzzerImplInput::new_move(input)).0,
            true,
        );
        if OptionalStorageBaseFuzzTestFuzzerImplInput::has_value_2(
            &raw const (*(*this).this_).minimal_non_fatal_counterexample.base.base.base.base.base,
        ) {
            // We found a failure, let's minimize it here.
            FuzzTestFuzzerImpl::minimize_non_fatal_failure_locally((*this).this_, BitGenRef::new((*this).prng));
            // Once we have minimized enough, let it crash with the best sample we
            // got.
            // TODO(sbenzaquen): Consider a different approach where we don't retry
            // the failing sample to force a crash. Instead, we could store the
            // information from the first failure and generate a report manually.
            Runtime::set_should_terminate_on_non_fatal_failure((*(*this).this_).runtime, true);
            Runtime::set_external_failure_detected((*(*this).this_).runtime, false);
            FuzzTestFuzzerImpl::run_one_input(
                (*this).this_,
                optional_2::<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>::deref_mut(
                    &raw mut (*(*this).this_).minimal_non_fatal_counterexample,
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestFuzzerImplRunInFuzzingModeClosure_4 {
    pub this_: *mut FuzzTestFuzzerImpl,
    pub next_init: *mut usize,
    pub prng: *mut MersenneTwisterEngine32,
}

impl FuzzTestFuzzerImplRunInFuzzingModeClosure_4 {
    #[inline]
    pub unsafe fn call(ret: *mut FuzzTestFuzzerImplInput, this: *const Self) {
        // Try a brand new random element every now and then.
        // Otherwise, go to next corpus element in queue.
        if (*(*this).this_).stats.runs > *(*this).next_init {
            *(*this).next_init = (*(*this).this_).stats.runs.wrapping_add(32000);
            UntypedDomain::init(
                &raw mut (*ret).args,
                &raw mut (*(*this).this_).params_domain,
                BitGenRef::new((*this).prng),
            );
            (*ret).depth = 0;
            (*ret).run_time = zero_duration();
        } else {
            let idx = discrete_distribution::call::<MersenneTwisterEngine32>(
                &raw mut (*(*this).this_).corpus_distribution,
                (*this).prng,
            ) as usize;
            {
                rt::temp!(t, LogMessageFatal);
                if !(0 <= idx && idx < deque::<FuzzTestFuzzerImplInput>::size(&raw const (*(*this).this_).corpus)) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/runtime.cc".as_ptr(),
                        1356,
                        c"0 <= idx && idx < corpus_.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<36>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Corpus input weights are outdated!\n\0"),
                    ));
                }
            }
            *ret = FuzzTestFuzzerImplInput::new_copy(deque::<FuzzTestFuzzerImplInput>::index::<12>(
                &raw mut (*(*this).this_).corpus,
                idx,
            ));
        }
    }
}

impl roundtrip_command::Call for FuzzTestFuzzerImplRunInFuzzingModeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { FuzzTestFuzzerImplRunInFuzzingModeClosure::call(this) }
}

/// Returns the name of a regression test that replays `test_name` on the
/// crashing input at `crashing_input_path`.
pub unsafe fn regression_test_name_for_crashing_input(
    ret: *mut StatusOr<basic_string<i8>>,
    test_name: basic_string_view<i8, CharTraitsI8>,
    crashing_input_path: basic_string_view<i8, CharTraitsI8>,
) {
    rt::object!(
        StatusOr<InputFileComponents>,
        components = parse_crashing_input_filename(basic_string_view::<i8, CharTraitsI8>::with_s(
            crashing_input_path.data(),
            crashing_input_path.size()
        ))
    );
    if !<StatusOr<InputFileComponents>>::ok(components) {
        {
            rt::temp!(t, Status);
            <StatusOr<InputFileComponents>>::status_mut(t.p(), components);
            <StatusOr<basic_string<i8>>>::construct_from_status(ret, t.live());
        }
        return;
    }
    {
        let mut t = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        rt::temp!(t_2, basic_string<i8>);
        str_cat_with_c(
            t_2.p(),
            {
                t = AlphaNum::from_string_view(test_name);
                &raw const t
            },
            {
                t_3 = AlphaNum::new(c"/Regression/".as_ptr());
                &raw const t_3
            },
            {
                t_4 = AlphaNum::from_string(
                    &raw const (*OperatorBase::<InputFileComponents>::arrow_mut(
                        components as *mut OperatorBase<InputFileComponents>,
                    ))
                    .bug_id,
                );
                &raw const t_4
            },
        );
        <StatusOr<basic_string<i8>>>::construct_from_u_3::<*mut basic_string<i8>, basic_string<i8>>(ret, t_2.live());
    }
}
