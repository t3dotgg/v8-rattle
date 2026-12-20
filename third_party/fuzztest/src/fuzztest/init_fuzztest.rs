// From third_party/fuzztest/src/fuzztest/init_fuzztest.cc

use crate::imports::{
    construct_with_file_and_failure_msg, cout, exit, getenv, parse_abseil_flags_only, shl_string_view, stderr,
    str_cat_with_c,
};
use crate::lib::string_view;
use crate::lib::absl::flags::flag::{get_flag, get_flag_2, get_flag_3, get_flag_bool};
use crate::lib::absl::flags::internal::flag::{
    FixedCharArray, Flag, FlagDuration, FlagRegistrar, FlagRegistrarDuration, FlagRegistrarEmpty,
    FlagRegistrarStringBasicString, FlagRegistrarStringOptional, FlagRegistrarUsize, FlagStringBasicString,
    FlagStringOptional, FlagUsize, FlagValue, FlagValueOneWordAtomic,
    default_arg_absl_flag_default_gen_forcontinue_after_crash, default_arg_absl_flag_default_gen_forlist_fuzz_tests,
    default_arg_absl_flag_default_gen_forprint_subprocess_log,
    default_arg_absl_flag_default_gen_forreplay_crash_attempts,
    default_arg_absl_flag_default_gen_forreproduce_findings_as_separate_tests,
    default_arg_absl_flag_default_gen_forrss_limit_mb, default_arg_absl_flag_default_gen_forstack_limit_kb,
    default_arg_absl_flag_default_gen_forunguided, default_arg_i8_absl_flag_default_gen_forcorpus_database,
    default_arg_i8_absl_flag_default_gen_forexecution_id, default_arg_i8_absl_flag_default_gen_forfuzz,
    default_arg_i8_absl_flag_default_gen_forfuzz_for,
    default_arg_i8_absl_flag_default_gen_forinternal_centipede_command,
    default_arg_i8_absl_flag_default_gen_forinternal_crashing_input_to_reproduce,
    default_arg_i8_absl_flag_default_gen_forinternal_override_fuzz_test,
    default_arg_i8_absl_flag_default_gen_forinternal_override_total_time_limit,
    default_arg_i8_absl_flag_default_gen_forjobs, default_arg_i8_absl_flag_default_gen_forreplay_corpus,
    default_arg_i8_absl_flag_default_gen_forreplay_corpus_for,
    default_arg_i8_absl_flag_default_gen_forsubprocess_cleanup_timeout,
    default_arg_i8_absl_flag_default_gen_fortime_budget_type,
    default_arg_i8_absl_flag_default_gen_fortime_limit_per_input,
    default_arg_i8_absl_flag_default_gen_forupdate_corpus_database, help_arg, init_default_value, init_default_value_2,
};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::match_::{starts_with, str_contains, str_contains_i8};
use crate::lib::absl::strings::numbers::simple_atoi;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_format::f_print_f;
use crate::lib::absl::strings::str_join::str_join;
use crate::lib::absl::time::time::{Duration, eq_duration, infinite_duration, le, zero_duration};
use crate::lib::functional::function_6;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrFuzzTestFuzzer, allocator};
use crate::lib::optional::{NULLOPT, OptionalStorageBaseStringBasicString, OptionalStringBasicString, optional};
use crate::lib::ostream::{basic_ostream, flush, print_i8, print_str, print_string};
use crate::lib::string::{CharTraitsI8, basic_string, eq};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorI8PtrAllocator, VectorStringAllocator, VectorStringPtrAllocator, VectorTestInfoPtrAllocator,
    VectorUnrecognizedFlag,
};
use crate::src::compiler::js_operator::Call;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind;
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_io_file;
use crate::test_::unittests::copies::lib::absl::time::time::seconds_i32;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringAllocator;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetI8;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::{
    Configuration, ConfigurationClosure, TimeBudgetType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    get_registered_tests, register_fuzz_tests_as_google_tests, set_fuzz_test_listing_mode_validator_for_google_test,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::basename;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::for_each_test;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl, RunMode, Runtime};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_GTEST_FILTER;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForlistFuzzTests {
    pub value: bool,
}

pub static FLAGS_HELP_STORAGE_LIST_FUZZ_TESTS: rt::Const<FixedCharArray<162>> = rt::Const::new(FixedCharArray::<162> { value: rt::chars(b"Prints (to stdout) the list of all available FUZZ_TEST-s in the binary and exits. I.e., prints the test names that can be run with the flag `--fuzz=<test name>`.") });

pub static FLAGS_LIST_FUZZ_TESTS: rt::Global<Flag<bool>> = rt::Global::zeroed();

pub unsafe fn start_flags_list_fuzz_tests() {
    *FLAGS_LIST_FUZZ_TESTS.p() = <Flag<bool>>::new(
        c"list_fuzz_tests".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<162>(FLAGS_HELP_STORAGE_LIST_FUZZ_TESTS.p()),
        default_arg_absl_flag_default_gen_forlist_fuzz_tests(0),
    );
}

pub static FLAGS_NOLIST_FUZZ_TESTS: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nolist_fuzz_tests() {
    _ = {
        rt::local!(
            FlagRegistrar<bool>,
            t = <FlagRegistrar<bool>>::construct(
                FLAGS_LIST_FUZZ_TESTS.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        <FlagRegistrar<bool>>::on_update(t, Closure::to_fn(&Closure { _empty: 0 })).to_flag_registrar_empty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        set_fuzz_test_listing_mode_validator_for_google_test(get_flag_bool(FLAGS_LIST_FUZZ_TESTS.p()));
    }
}

pub static UNSPECIFIED: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"<unspecified>".as_ptr(),
        __size: 13,
        _of: std::marker::PhantomData,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForfuzz {
    pub value: basic_string<i8>,
}

impl AbslFlagDefaultGenForfuzz {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).value); }
}

pub static FLAGS_FUZZ: rt::Global<FlagStringBasicString> = rt::Global::zeroed();

pub unsafe fn start_flags_fuzz() {
    FlagStringBasicString::construct(
        FLAGS_FUZZ.p(),
        c"fuzz".as_ptr(),
        c"std::string".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<713>(FLAGS_HELP_STORAGE_FUZZ.p()),
        default_arg_i8_absl_flag_default_gen_forfuzz(0),
    );
}

pub static FLAGS_HELP_STORAGE_FUZZ: rt::Const<FixedCharArray<713>> = rt::Const::new(FixedCharArray::<713> { value: rt::chars(b"Runs a single FUZZ_TEST in continuous fuzzing mode. E.g., `--fuzz=MySuite.MyFuzzTest` runs the given FUZZ_TEST in fuzzing mode. You can also provide just a part of the name, e.g., `--fuzz=MyFuzz`, if it matches only a single FUZZ_TEST. If you have only one fuzz test in your binary, you can also use `--fuzz=` to run it in fuzzing mode (i.e., by setting the flag to empty string). In fuzzing mode the selected test runs until a bug is found or until manually stopped. Fuzzing mode uses coverage feedback to iteratively build up a corpus of inputs that maximize coverage and to reach deep bugs. Note that the binary must be compiled with `--config=fuzztest` for this to work, as it needs coverage instrumentation.") });

pub static FLAGS_NOFUZZ: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nofuzz() {
    _ = {
        rt::local!(
            FlagRegistrarStringBasicString,
            t = FlagRegistrarStringBasicString::construct(
                FLAGS_FUZZ.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForfuzz {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, Self);
            let p = absl_flag_default_loc as *mut basic_string<i8>;
            let v = t_2.p();
            <basic_string<i8>>::construct_with_t(t.p(), *UNSPECIFIED.p(), rt::zeroed!(allocator<i8>));
            init_default_value_2::<basic_string<i8>>(&raw mut (*v).value, t.live());
            <basic_string<i8>>::construct_move(p, &raw mut (*t_2.live()).value);
        }
    }
}

impl rt::Destroy for AbslFlagDefaultGenForfuzz {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForfuzz) { AbslFlagDefaultGenForfuzz::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForfuzzFor {
    pub value: Duration,
}

pub static FLAGS_FUZZ_FOR: rt::Global<FlagDuration> = rt::Global::zeroed();

pub unsafe fn start_flags_fuzz_for() {
    *FLAGS_FUZZ_FOR.p() = FlagDuration::new(
        c"fuzz_for".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<530>(FLAGS_HELP_STORAGE_FUZZ_FOR.p()),
        default_arg_i8_absl_flag_default_gen_forfuzz_for(0),
    );
}

pub static FLAGS_HELP_STORAGE_FUZZ_FOR: rt::Const<FixedCharArray<530>> = rt::Const::new(FixedCharArray::<530> { value: rt::chars(b"Runs all fuzz tests in fuzzing mode up to the specified duration. Can be combined with --fuzz to select a single fuzz tests, or with --gtest_filter to select a subset of fuzz tests. It's recommended to run the tests in the binary in parallel (e.g., https://bazel.build/reference/test-encyclopedia#test-sharding). This flag can be useful for setting up periodic fuzzing in CI. The specified duration is the maximum time used for fuzzing a single FUZZ_TEST or all FUZZ_TESTs in the binary, based on the value of --time_budget_type.") });

pub static FLAGS_NOFUZZ_FOR: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nofuzz_for() {
    _ = {
        rt::local!(
            FlagRegistrarDuration,
            t = FlagRegistrarDuration::construct(
                FLAGS_FUZZ_FOR.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForfuzzFor {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: init_default_value::<Duration>(infinite_duration()) }.value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForcorpusDatabase {
    pub value: basic_string<i8>,
}

impl AbslFlagDefaultGenForcorpusDatabase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).value); }
}

pub static FLAGS_CORPUS_DATABASE: rt::Global<FlagStringBasicString> = rt::Global::zeroed();

pub unsafe fn start_flags_corpus_database() {
    FlagStringBasicString::construct(
        FLAGS_CORPUS_DATABASE.p(),
        c"corpus_database".as_ptr(),
        c"std::string".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<752>(FLAGS_HELP_STORAGE_CORPUS_DATABASE.p()),
        default_arg_i8_absl_flag_default_gen_forcorpus_database(0),
    );
}

pub static FLAGS_HELP_STORAGE_CORPUS_DATABASE: rt::Const<FixedCharArray<752>> = rt::Const::new(FixedCharArray::<752> { value: rt::chars(b"The directory containing all corpora for all fuzz tests in the project. For each test binary, there's a corresponding <binary_name> subdirectory in `corpus_database`, and  the <binary_name> directory has the following structure: (1) For each fuzz test `SuiteName.TestName` in the binary, there's a sub-directory with the name of that test ('<binary_name>/SuiteName.TestName'). (2) For each fuzz test, there are three directories containing `regression`, `crashing`, and `coverage` directories. Files in the `regression` directory will always be used. Files in `crashing` directory will be used when --reproduce_findings_as_separate_tests flag is true. And finally, all files in `coverage` directory will be used when --replay_corpus flag is specified.") });

pub static FLAGS_NOCORPUS_DATABASE: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nocorpus_database() {
    _ = {
        rt::local!(
            FlagRegistrarStringBasicString,
            t = FlagRegistrarStringBasicString::construct(
                FLAGS_CORPUS_DATABASE.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForcorpusDatabase {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, Self);
            let p = absl_flag_default_loc as *mut basic_string<i8>;
            let v = t_2.p();
            <basic_string<i8>>::construct_with_s(t.p(), c"~/.cache/fuzztest".as_ptr(), rt::zeroed!(allocator<i8>));
            init_default_value_2::<basic_string<i8>>(&raw mut (*v).value, t.live());
            <basic_string<i8>>::construct_move(p, &raw mut (*t_2.live()).value);
        }
    }
}

impl rt::Destroy for AbslFlagDefaultGenForcorpusDatabase {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForcorpusDatabase) {
        AbslFlagDefaultGenForcorpusDatabase::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreproduceFindingsAsSeparateTests {
    pub value: bool,
}

pub static FLAGS_HELP_STORAGE_REPRODUCE_FINDINGS_AS_SEPARATE_TESTS: rt::Const<FixedCharArray<100>> =
    rt::Const::new(FixedCharArray::<100> {
        value: rt::chars(
            b"When true, the selected tests replay all crashing inputs in the corpus database as separate TEST-s.",
        ),
    });

pub static FLAGS_NOREPRODUCE_FINDINGS_AS_SEPARATE_TESTS: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_noreproduce_findings_as_separate_tests() {
    _ = {
        rt::local!(
            FlagRegistrar<bool>,
            t = <FlagRegistrar<bool>>::construct(
                FLAGS_REPRODUCE_FINDINGS_AS_SEPARATE_TESTS.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_REPRODUCE_FINDINGS_AS_SEPARATE_TESTS: rt::Global<Flag<bool>> = rt::Global::zeroed();

pub unsafe fn start_flags_reproduce_findings_as_separate_tests() {
    *FLAGS_REPRODUCE_FINDINGS_AS_SEPARATE_TESTS.p() = <Flag<bool>>::new(
        c"reproduce_findings_as_separate_tests".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<100>(FLAGS_HELP_STORAGE_REPRODUCE_FINDINGS_AS_SEPARATE_TESTS.p()),
        default_arg_absl_flag_default_gen_forreproduce_findings_as_separate_tests(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreplayCorpus {
    pub value: basic_string<i8>,
}

impl AbslFlagDefaultGenForreplayCorpus {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).value); }
}

pub static FLAGS_HELP_STORAGE_REPLAY_CORPUS: rt::Const<FixedCharArray<846>> = rt::Const::new(FixedCharArray::<846> { value: rt::chars(b"Runs a single FUZZ_TEST in corpus replay mode. E.g., `--replay_corpus=MySuite.MyFuzzTest` replays the corpus from the corpus database for the given FUZZ_TEST. You can also provide just a part of the name, e.g., `--replay_corpus=MyFuzz`, if it matches only a single FUZZ_TEST. If you have only one fuzz test in your binary, you can also use `--replay_corpus=` to run it in the corpus replay mode (i.e., by setting the flag to empty string). In corpus replay mode the selected test replays the inputs that exercise unique coverage (corpus) from the corpus database. Note that this does not include crashing inputs (counterexample findings). Replaying coverage (non-crashing) inputs is useful for measuring the coverage of the corpus built up during previously ran fuzzing sessions, or to catch newly introduced regressions at presubmit time in CI.") });

pub static FLAGS_NOREPLAY_CORPUS: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_noreplay_corpus() {
    _ = {
        rt::local!(
            FlagRegistrarStringBasicString,
            t = FlagRegistrarStringBasicString::construct(
                FLAGS_REPLAY_CORPUS.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_REPLAY_CORPUS: rt::Global<FlagStringBasicString> = rt::Global::zeroed();

pub unsafe fn start_flags_replay_corpus() {
    FlagStringBasicString::construct(
        FLAGS_REPLAY_CORPUS.p(),
        c"replay_corpus".as_ptr(),
        c"std::string".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<846>(FLAGS_HELP_STORAGE_REPLAY_CORPUS.p()),
        default_arg_i8_absl_flag_default_gen_forreplay_corpus(0),
    );
}

impl AbslFlagDefaultGenForreplayCorpus {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, Self);
            let p = absl_flag_default_loc as *mut basic_string<i8>;
            let v = t_2.p();
            <basic_string<i8>>::construct_with_t(t.p(), *UNSPECIFIED.p(), rt::zeroed!(allocator<i8>));
            init_default_value_2::<basic_string<i8>>(&raw mut (*v).value, t.live());
            <basic_string<i8>>::construct_move(p, &raw mut (*t_2.live()).value);
        }
    }
}

impl rt::Destroy for AbslFlagDefaultGenForreplayCorpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForreplayCorpus) { AbslFlagDefaultGenForreplayCorpus::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreplayCorpusFor {
    pub value: Duration,
}

pub static FLAGS_HELP_STORAGE_REPLAY_CORPUS_FOR: rt::Const<FixedCharArray<598>> = rt::Const::new(FixedCharArray::<598> { value: rt::chars(b"Runs all fuzz tests in corpus replay mode up to the specified duration. Can be combined with --fuzz to select a single fuzz test, or with --gtest_filter to select a subset of fuzz tests. To replay the entire corpus for each FUZZ_TEST in the binary, set this flag to `inf` (infinite time budget). It's recommended to run the tests in the binary in parallel (e.g., https://bazel.build/reference/test-encyclopedia#test-sharding). The specified duration is the maximum time used for replaying the corpus for a single FUZZ_TEST or all FUZZ_TESTs in the binary, based on the value of --time_budget_type.") });

pub static FLAGS_NOREPLAY_CORPUS_FOR: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_noreplay_corpus_for() {
    _ = {
        rt::local!(
            FlagRegistrarDuration,
            t = FlagRegistrarDuration::construct(
                FLAGS_REPLAY_CORPUS_FOR.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_REPLAY_CORPUS_FOR: rt::Global<FlagDuration> = rt::Global::zeroed();

pub unsafe fn start_flags_replay_corpus_for() {
    *FLAGS_REPLAY_CORPUS_FOR.p() = FlagDuration::new(
        c"replay_corpus_for".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<598>(FLAGS_HELP_STORAGE_REPLAY_CORPUS_FOR.p()),
        default_arg_i8_absl_flag_default_gen_forreplay_corpus_for(0),
    );
}

impl AbslFlagDefaultGenForreplayCorpusFor {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: init_default_value::<Duration>(zero_duration()) }.value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenFortimeBudgetType {
    pub value: TimeBudgetType,
}

pub static FLAGS_HELP_STORAGE_TIME_BUDGET_TYPE: rt::Const<FixedCharArray<224>> = rt::Const::new(FixedCharArray::<224> { value: rt::chars(b"Determines whether the time budget specified by --fuzz_for or --replay_corpus_for is for each FUZZ_TEST or for all 'N' running FUZZ_TESTs . In the latter case, each FUZZ_TEST will run for at most (1/N)th of the time budget.") });

pub static FLAGS_NOTIME_BUDGET_TYPE: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_notime_budget_type() {
    _ = {
        rt::local!(
            FlagRegistrar<TimeBudgetType>,
            t = <FlagRegistrar<TimeBudgetType>>::construct(
                FLAGS_TIME_BUDGET_TYPE.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_TIME_BUDGET_TYPE: rt::Global<Flag<TimeBudgetType>> = rt::Global::zeroed();

pub unsafe fn start_flags_time_budget_type() {
    *FLAGS_TIME_BUDGET_TYPE.p() = <Flag<TimeBudgetType>>::new(
        c"time_budget_type".as_ptr(),
        c"fuzztest::internal::TimeBudgetType".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<224>(FLAGS_HELP_STORAGE_TIME_BUDGET_TYPE.p()),
        default_arg_i8_absl_flag_default_gen_fortime_budget_type(0),
    );
}

impl AbslFlagDefaultGenFortimeBudgetType {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(absl_flag_default_loc as *mut TimeBudgetType, Self { value: TimeBudgetType::PerTest }.value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForupdateCorpusDatabase {
    pub value: optional<bool>,
}

pub static FLAGS_HELP_STORAGE_UPDATE_CORPUS_DATABASE: rt::Const<FixedCharArray<237>> = rt::Const::new(FixedCharArray::<237> { value: rt::chars(b"If true, update the corpus database. If false, do not update it. If unspecified, it defaults to true in fuzzing mode and false in replay mode. Note that in replay mode the coverage inputs are not updated regardless of this flag's value.") });

pub static FLAGS_NOUPDATE_CORPUS_DATABASE: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_noupdate_corpus_database() {
    _ = {
        rt::local!(
            FlagRegistrar<optional<bool>>,
            t = <FlagRegistrar<optional<bool>>>::construct(
                FLAGS_UPDATE_CORPUS_DATABASE.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_UPDATE_CORPUS_DATABASE: rt::Global<Flag<optional<bool>>> = rt::Global::zeroed();

pub unsafe fn start_flags_update_corpus_database() {
    *FLAGS_UPDATE_CORPUS_DATABASE.p() = <Flag<optional<bool>>>::new(
        c"update_corpus_database".as_ptr(),
        c"std::optional<bool>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<237>(FLAGS_HELP_STORAGE_UPDATE_CORPUS_DATABASE.p()),
        default_arg_i8_absl_flag_default_gen_forupdate_corpus_database(0),
    );
}

impl AbslFlagDefaultGenForupdateCorpusDatabase {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut optional<bool>,
            Self { value: init_default_value::<optional<bool>>(optional::<bool>::from_nullopt_t_bool(NULLOPT)) }.value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForexecutionId {
    pub value: OptionalStringBasicString,
}

impl AbslFlagDefaultGenForexecutionId {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStringBasicString::destroy(&raw mut (*this).value); }
}

pub static FLAGS_EXECUTION_ID: rt::Global<FlagStringOptional> = rt::Global::zeroed();

pub unsafe fn start_flags_execution_id() {
    FlagStringOptional::construct(
        FLAGS_EXECUTION_ID.p(),
        c"execution_id".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<121>(FLAGS_HELP_STORAGE_EXECUTION_ID.p()),
        default_arg_i8_absl_flag_default_gen_forexecution_id(0),
    );
}

pub static FLAGS_HELP_STORAGE_EXECUTION_ID: rt::Const<FixedCharArray<121>> = rt::Const::new(FixedCharArray::<121> { value: rt::chars(b"If set, will resume or skip running on the corpus database for tests that are previously run with the same execution ID.") });

pub static FLAGS_NOEXECUTION_ID: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_noexecution_id() {
    _ = {
        rt::local!(
            FlagRegistrarStringOptional,
            t = FlagRegistrarStringOptional::construct(
                FLAGS_EXECUTION_ID.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForexecutionId {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, Self);
            let p = absl_flag_default_loc as *mut OptionalStringBasicString;
            let v = t_2.p();
            *t.p() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            init_default_value_2::<OptionalStringBasicString>(&raw mut (*v).value, t.live());
            OptionalStringBasicString::construct_move_string(p, &raw mut (*t_2.live()).value);
        }
    }
}

impl rt::Destroy for AbslFlagDefaultGenForexecutionId {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForexecutionId) { AbslFlagDefaultGenForexecutionId::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForstackLimitKb {
    pub value: usize,
}

pub static FLAGS_HELP_STORAGE_STACK_LIMIT_KB: rt::Const<FixedCharArray<105>> = rt::Const::new(FixedCharArray::<105> {
    value: rt::chars(
        b"The soft limit of the stack size in kibibytes to abort when the limit is exceeded. 0 indicates no limit.",
    ),
});

pub static FLAGS_NOSTACK_LIMIT_KB: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nostack_limit_kb() {
    _ = {
        rt::local!(FlagRegistrar<usize, FlagValueOneWordAtomic>, t = FlagRegistrar::<usize, FlagValueOneWordAtomic>::construct(FLAGS_STACK_LIMIT_KB.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()));
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_STACK_LIMIT_KB: rt::Global<Flag<usize, FlagValueOneWordAtomic>> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_limit_kb() {
    *FLAGS_STACK_LIMIT_KB.p() = Flag::<usize, FlagValueOneWordAtomic>::new(
        c"stack_limit_kb".as_ptr(),
        c"size_t".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<105>(FLAGS_HELP_STORAGE_STACK_LIMIT_KB.p()),
        default_arg_absl_flag_default_gen_forstack_limit_kb(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForrssLimitMb {
    pub value: usize,
}

pub static FLAGS_HELP_STORAGE_RSS_LIMIT_MB: rt::Const<FixedCharArray<103>> = rt::Const::new(FixedCharArray::<103> {
    value: rt::chars(
        b"The soft limit of the RSS size in mebibytes to abort when the limit is exceeded. 0 indicates no limit.",
    ),
});

pub static FLAGS_NORSS_LIMIT_MB: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_norss_limit_mb() {
    _ = {
        rt::local!(FlagRegistrar<usize, FlagValueOneWordAtomic>, t = FlagRegistrar::<usize, FlagValueOneWordAtomic>::construct(FLAGS_RSS_LIMIT_MB.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()));
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_RSS_LIMIT_MB: rt::Global<Flag<usize, FlagValueOneWordAtomic>> = rt::Global::zeroed();

pub unsafe fn start_flags_rss_limit_mb() {
    *FLAGS_RSS_LIMIT_MB.p() = Flag::<usize, FlagValueOneWordAtomic>::new(
        c"rss_limit_mb".as_ptr(),
        c"size_t".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<103>(FLAGS_HELP_STORAGE_RSS_LIMIT_MB.p()),
        default_arg_absl_flag_default_gen_forrss_limit_mb(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenFortimeLimitPerInput {
    pub value: Duration,
}

pub static FLAGS_HELP_STORAGE_TIME_LIMIT_PER_INPUT: rt::Const<FixedCharArray<177>> = rt::Const::new(FixedCharArray::<177> { value: rt::chars(b"The time limit of the property-function: A timeout bug will be reported for an input if the execution of the property-function with the input takes longer than this time limit.") });

pub static FLAGS_NOTIME_LIMIT_PER_INPUT: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_notime_limit_per_input() {
    _ = {
        rt::local!(
            FlagRegistrarDuration,
            t = FlagRegistrarDuration::construct(
                FLAGS_TIME_LIMIT_PER_INPUT.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_TIME_LIMIT_PER_INPUT: rt::Global<FlagDuration> = rt::Global::zeroed();

pub unsafe fn start_flags_time_limit_per_input() {
    *FLAGS_TIME_LIMIT_PER_INPUT.p() = FlagDuration::new(
        c"time_limit_per_input".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<177>(FLAGS_HELP_STORAGE_TIME_LIMIT_PER_INPUT.p()),
        default_arg_i8_absl_flag_default_gen_fortime_limit_per_input(0),
    );
}

impl AbslFlagDefaultGenFortimeLimitPerInput {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: init_default_value::<Duration>(infinite_duration()) }.value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForjobs {
    pub value: optional<usize>,
}

pub static FLAGS_HELP_STORAGE_JOBS: rt::Const<FixedCharArray<237>> = rt::Const::new(FixedCharArray::<237> { value: rt::chars(b"The number of fuzzing jobs to run in parallel. If unspecified, the number of jobs is 1. Temporarily, it is effective only when FuzzTest/Centipede configuration (--config=fuzztest-experimental) is used and --corpus_database is non-empty.") });

pub static FLAGS_JOBS: rt::Global<FlagUsize> = rt::Global::zeroed();

pub unsafe fn start_flags_jobs() {
    *FLAGS_JOBS.p() = FlagUsize::new(
        c"jobs".as_ptr(),
        c"std::optional<size_t>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<237>(FLAGS_HELP_STORAGE_JOBS.p()),
        default_arg_i8_absl_flag_default_gen_forjobs(0),
    );
}

pub static FLAGS_NOJOBS: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nojobs() {
    _ = {
        rt::local!(
            FlagRegistrarUsize,
            t = FlagRegistrarUsize::construct(
                FLAGS_JOBS.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForjobs {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        // TODO: b/385113025 - Simplify this once the configurations are unified.
        rt::new_at(
            absl_flag_default_loc as *mut optional<usize>,
            Self { value: init_default_value::<optional<usize>>(optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)) }
                .value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForprintSubprocessLog {
    pub value: bool,
}

pub static FLAGS_HELP_STORAGE_PRINT_SUBPROCESS_LOG: rt::Const<FixedCharArray<63>> =
    rt::Const::new(FixedCharArray::<63> {
        value: rt::chars(b"If set, print the log of the subprocesses spawned by FuzzTest."),
    });

pub static FLAGS_NOPRINT_SUBPROCESS_LOG: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_noprint_subprocess_log() {
    _ = {
        rt::local!(
            FlagRegistrar<bool>,
            t = <FlagRegistrar<bool>>::construct(
                FLAGS_PRINT_SUBPROCESS_LOG.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_PRINT_SUBPROCESS_LOG: rt::Global<Flag<bool>> = rt::Global::zeroed();

pub unsafe fn start_flags_print_subprocess_log() {
    *FLAGS_PRINT_SUBPROCESS_LOG.p() = <Flag<bool>>::new(
        c"print_subprocess_log".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<63>(FLAGS_HELP_STORAGE_PRINT_SUBPROCESS_LOG.p()),
        default_arg_absl_flag_default_gen_forprint_subprocess_log(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForsubprocessCleanupTimeout {
    pub value: Duration,
}

pub static FLAGS_HELP_STORAGE_SUBPROCESS_CLEANUP_TIMEOUT: rt::Const<FixedCharArray<137>> = rt::Const::new(FixedCharArray::<137> { value: rt::chars(b"The timeout for the subprocesses spanwed by FuzzTest to exit cleanly. After the timeout, the subprocesses will be forcefully terminated.") });

pub static FLAGS_NOSUBPROCESS_CLEANUP_TIMEOUT: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nosubprocess_cleanup_timeout() {
    _ = {
        rt::local!(
            FlagRegistrarDuration,
            t = FlagRegistrarDuration::construct(
                FLAGS_SUBPROCESS_CLEANUP_TIMEOUT.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_SUBPROCESS_CLEANUP_TIMEOUT: rt::Global<FlagDuration> = rt::Global::zeroed();

pub unsafe fn start_flags_subprocess_cleanup_timeout() {
    *FLAGS_SUBPROCESS_CLEANUP_TIMEOUT.p() = FlagDuration::new(
        c"subprocess_cleanup_timeout".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<137>(FLAGS_HELP_STORAGE_SUBPROCESS_CLEANUP_TIMEOUT.p()),
        default_arg_i8_absl_flag_default_gen_forsubprocess_cleanup_timeout(0),
    );
}

impl AbslFlagDefaultGenForsubprocessCleanupTimeout {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: init_default_value::<Duration>(seconds_i32(60)) }.value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForcontinueAfterCrash {
    pub value: bool,
}

pub static FLAGS_CONTINUE_AFTER_CRASH: rt::Global<Flag<bool>> = rt::Global::zeroed();

pub unsafe fn start_flags_continue_after_crash() {
    *FLAGS_CONTINUE_AFTER_CRASH.p() = <Flag<bool>>::new(
        c"continue_after_crash".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<507>(FLAGS_HELP_STORAGE_CONTINUE_AFTER_CRASH.p()),
        default_arg_absl_flag_default_gen_forcontinue_after_crash(0),
    );
}

pub static FLAGS_HELP_STORAGE_CONTINUE_AFTER_CRASH: rt::Const<FixedCharArray<507>> = rt::Const::new(FixedCharArray::<507> { value: rt::chars(b"Controls the fuzzing and corpus replaying behavior when a crashing input is found. If set to false (default), the test execution will stop upon finding the first crashing input, and the test fails. If set to true, the execution will log any crash inputs found and continue until reaching the time limit or manually stopped. The fuzz test will pass at the end, regardless of the crashing inputs found, unless there is a setup failure. Note that reproducer tests are not affected - they always fail on crash.") });

pub static FLAGS_NOCONTINUE_AFTER_CRASH: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nocontinue_after_crash() {
    _ = {
        rt::local!(
            FlagRegistrar<bool>,
            t = <FlagRegistrar<bool>>::construct(
                FLAGS_CONTINUE_AFTER_CRASH.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

/// NOLINTNEXTLINE(clang-diagnostic-pre-c++20-compat)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreplayCrashAttempts {
    pub value: usize,
}

pub static FLAGS_HELP_STORAGE_REPLAY_CRASH_ATTEMPTS: rt::Const<FixedCharArray<59>> =
    rt::Const::new(FixedCharArray::<59> {
        value: rt::chars(b"The number of attempts to replay a crash before giving up."),
    });

pub static FLAGS_NOREPLAY_CRASH_ATTEMPTS: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_noreplay_crash_attempts() {
    _ = {
        rt::local!(FlagRegistrar<usize, FlagValueOneWordAtomic>, t = FlagRegistrar::<usize, FlagValueOneWordAtomic>::construct(FLAGS_REPLAY_CRASH_ATTEMPTS.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()));
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_REPLAY_CRASH_ATTEMPTS: rt::Global<Flag<usize, FlagValueOneWordAtomic>> = rt::Global::zeroed();

pub unsafe fn start_flags_replay_crash_attempts() {
    *FLAGS_REPLAY_CRASH_ATTEMPTS.p() = Flag::<usize, FlagValueOneWordAtomic>::new(
        c"replay_crash_attempts".as_ptr(),
        c"size_t".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<59>(FLAGS_HELP_STORAGE_REPLAY_CRASH_ATTEMPTS.p()),
        default_arg_absl_flag_default_gen_forreplay_crash_attempts(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForunguided {
    pub value: bool,
}

pub static FLAGS_HELP_STORAGE_UNGUIDED: rt::Const<FixedCharArray<153>> = rt::Const::new(FixedCharArray::<153> { value: rt::chars(b"If used together with --fuzz or --fuzz_for, carries out fuzzing without coverage guidance. When used with --fuzz_for, regular tests also run by default.") });

pub static FLAGS_NOUNGUIDED: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nounguided() {
    _ = {
        rt::local!(
            FlagRegistrar<bool>,
            t = <FlagRegistrar<bool>>::construct(
                FLAGS_UNGUIDED.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

pub static FLAGS_UNGUIDED: rt::Global<Flag<bool>> = rt::Global::zeroed();

pub unsafe fn start_flags_unguided() {
    *FLAGS_UNGUIDED.p() = <Flag<bool>>::new(
        c"unguided".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<153>(FLAGS_HELP_STORAGE_UNGUIDED.p()),
        default_arg_absl_flag_default_gen_forunguided(0),
    );
}

// Internal flags - not part of the user interface.
//
// These flags are meant to be set only by the parent controller process for its
// child processes.
//
// TODO(b/406001082): Remove these flags once they are no longer needed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternalCentipedeCommand {
    pub value: OptionalStringBasicString,
}

impl AbslFlagDefaultGenForinternalCentipedeCommand {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStringBasicString::destroy(&raw mut (*this).value); }
}

pub static FLAGS_HELP_STORAGE_INTERNAL_CENTIPEDE_COMMAND: rt::Const<FixedCharArray<115>> = rt::Const::new(FixedCharArray::<115> { value: rt::chars(b"If set, run the Centipede command in separate processes as the fuzzing engine. This flag is for internal use only.") });

pub static FLAGS_INTERNAL_CENTIPEDE_COMMAND: rt::Global<FlagStringOptional> = rt::Global::zeroed();

pub unsafe fn start_flags_internal_centipede_command() {
    FlagStringOptional::construct(
        FLAGS_INTERNAL_CENTIPEDE_COMMAND.p(),
        c"internal_centipede_command".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<115>(FLAGS_HELP_STORAGE_INTERNAL_CENTIPEDE_COMMAND.p()),
        default_arg_i8_absl_flag_default_gen_forinternal_centipede_command(0),
    );
}

pub static FLAGS_NOINTERNAL_CENTIPEDE_COMMAND: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nointernal_centipede_command() {
    _ = {
        rt::local!(
            FlagRegistrarStringOptional,
            t = FlagRegistrarStringOptional::construct(
                FLAGS_INTERNAL_CENTIPEDE_COMMAND.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        (*t).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForinternalCentipedeCommand {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        // Internal flags - not part of the user interface.
        //
        // These flags are meant to be set only by the parent controller process for its
        // child processes.
        //
        // TODO(b/406001082): Remove these flags once they are no longer needed.

        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, Self);
            let p = absl_flag_default_loc as *mut OptionalStringBasicString;
            let v = t_2.p();
            *t.p() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            init_default_value_2::<OptionalStringBasicString>(&raw mut (*v).value, t.live());
            OptionalStringBasicString::construct_move_string(p, &raw mut (*t_2.live()).value);
        }
    }
}

impl rt::Destroy for AbslFlagDefaultGenForinternalCentipedeCommand {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForinternalCentipedeCommand) {
        AbslFlagDefaultGenForinternalCentipedeCommand::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternalOverrideFuzzTest {
    pub value: OptionalStringBasicString,
}

impl AbslFlagDefaultGenForinternalOverrideFuzzTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStringBasicString::destroy(&raw mut (*this).value); }
}

pub static FLAGS_HELP_STORAGE_INTERNAL_OVERRIDE_FUZZ_TEST: rt::Const<FixedCharArray<125>> = rt::Const::new(FixedCharArray::<125> { value: rt::chars(b"Internal-only flag - do not use directly. If set, only perform operations for the exact fuzz test regardless of other flags.") });

pub static FLAGS_INTERNAL_OVERRIDE_FUZZ_TEST: rt::Global<FlagStringOptional> = rt::Global::zeroed();

pub unsafe fn start_flags_internal_override_fuzz_test() {
    FlagStringOptional::construct(
        FLAGS_INTERNAL_OVERRIDE_FUZZ_TEST.p(),
        c"internal_override_fuzz_test".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<125>(FLAGS_HELP_STORAGE_INTERNAL_OVERRIDE_FUZZ_TEST.p()),
        default_arg_i8_absl_flag_default_gen_forinternal_override_fuzz_test(0),
    );
}

pub static FLAGS_NOINTERNAL_OVERRIDE_FUZZ_TEST: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nointernal_override_fuzz_test() {
    _ = {
        rt::local!(
            FlagRegistrarStringOptional,
            t = FlagRegistrarStringOptional::construct(
                FLAGS_INTERNAL_OVERRIDE_FUZZ_TEST.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        FlagRegistrarStringOptional::on_update(t, Closure_2::to_fn(&Closure_2 { _empty: 0 })).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForinternalOverrideFuzzTest {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, Self);
            let p = absl_flag_default_loc as *mut OptionalStringBasicString;
            let v = t_2.p();
            *t.p() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            init_default_value_2::<OptionalStringBasicString>(&raw mut (*v).value, t.live());
            OptionalStringBasicString::construct_move_string(p, &raw mut (*t_2.live()).value);
        }
    }
}

impl rt::Destroy for AbslFlagDefaultGenForinternalOverrideFuzzTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForinternalOverrideFuzzTest) {
        AbslFlagDefaultGenForinternalOverrideFuzzTest::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_2 {
    pub _empty: u8,
}

impl Closure_2 {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, LogMessageFatal);
            get_flag::<OptionalStringBasicString>(t.p(), FLAGS_INTERNAL_OVERRIDE_FUZZ_TEST.p());
            if !(!OptionalStorageBaseStringBasicString::has_value_2(
                t.live() as *const OptionalStorageBaseStringBasicString
            ) || !getenv(c"CENTIPEDE_RUNNER_FLAGS".as_ptr()).is_null())
            {
                construct_with_file_and_failure_msg(t_2.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(), 233, c"!absl::GetFlag(FLAGS_internal_override_fuzz_test) .has_value() || std::getenv(\"CENTIPEDE_RUNNER_FLAGS\") != nullptr".as_ptr());
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<52>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t_2.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"must not set --internal_override_fuzz_test directly\0"),
                ));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternalOverrideTotalTimeLimit {
    pub value: Duration,
}

pub static FLAGS_HELP_STORAGE_INTERNAL_OVERRIDE_TOTAL_TIME_LIMIT: rt::Const<FixedCharArray<185>> = rt::Const::new(FixedCharArray::<185> { value: rt::chars(b"Internal-only flag - do not use directly. If --internal_override_fuzz_test is set, override the time limit set by --fuzz_for / --replay_corpus_for with --time_budget_type set to total.") });

pub static FLAGS_INTERNAL_OVERRIDE_TOTAL_TIME_LIMIT: rt::Global<FlagDuration> = rt::Global::zeroed();

pub unsafe fn start_flags_internal_override_total_time_limit() {
    *FLAGS_INTERNAL_OVERRIDE_TOTAL_TIME_LIMIT.p() = FlagDuration::new(
        c"internal_override_total_time_limit".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<185>(FLAGS_HELP_STORAGE_INTERNAL_OVERRIDE_TOTAL_TIME_LIMIT.p()),
        default_arg_i8_absl_flag_default_gen_forinternal_override_total_time_limit(0),
    );
}

pub static FLAGS_NOINTERNAL_OVERRIDE_TOTAL_TIME_LIMIT: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nointernal_override_total_time_limit() {
    _ = {
        rt::local!(
            FlagRegistrarDuration,
            t = FlagRegistrarDuration::construct(
                FLAGS_INTERNAL_OVERRIDE_TOTAL_TIME_LIMIT.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        FlagRegistrarDuration::on_update(t, Closure_3::to_fn(&Closure_3 { _empty: 0 })).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForinternalOverrideTotalTimeLimit {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: init_default_value::<Duration>(infinite_duration()) }.value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_3 {
    pub _empty: u8,
}

impl Closure_3 {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, LogMessageFatal);
            if !(eq_duration(get_flag_2::<Duration>(FLAGS_INTERNAL_OVERRIDE_TOTAL_TIME_LIMIT.p()), infinite_duration())
                || !getenv(c"CENTIPEDE_RUNNER_FLAGS".as_ptr()).is_null())
            {
                construct_with_file_and_failure_msg(t.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(), 249, c"absl::GetFlag(FLAGS_internal_override_total_time_limit) == absl::InfiniteDuration() || std::getenv(\"CENTIPEDE_RUNNER_FLAGS\") != nullptr".as_ptr());
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<59>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"must not set --internal_override_total_time_limit directly\0"),
                ));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternalCrashingInputToReproduce {
    pub value: OptionalStringBasicString,
}

impl AbslFlagDefaultGenForinternalCrashingInputToReproduce {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStringBasicString::destroy(&raw mut (*this).value); }
}

pub static FLAGS_HELP_STORAGE_INTERNAL_CRASHING_INPUT_TO_REPRODUCE: rt::Const<FixedCharArray<161>> = rt::Const::new(FixedCharArray::<161> { value: rt::chars(b"Internal-only flag - do not use directly. If both this and --internal_override_fuzz_test are set, replay the input in the corpus database with the specified ID.") });

pub static FLAGS_INTERNAL_CRASHING_INPUT_TO_REPRODUCE: rt::Global<FlagStringOptional> = rt::Global::zeroed();

pub unsafe fn start_flags_internal_crashing_input_to_reproduce() {
    FlagStringOptional::construct(
        FLAGS_INTERNAL_CRASHING_INPUT_TO_REPRODUCE.p(),
        c"internal_crashing_input_to_reproduce".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        help_arg::<161>(FLAGS_HELP_STORAGE_INTERNAL_CRASHING_INPUT_TO_REPRODUCE.p()),
        default_arg_i8_absl_flag_default_gen_forinternal_crashing_input_to_reproduce(0),
    );
}

pub static FLAGS_NOINTERNAL_CRASHING_INPUT_TO_REPRODUCE: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_flags_nointernal_crashing_input_to_reproduce() {
    _ = {
        rt::local!(
            FlagRegistrarStringOptional,
            t = FlagRegistrarStringOptional::construct(
                FLAGS_INTERNAL_CRASHING_INPUT_TO_REPRODUCE.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr()
            )
        );
        FlagRegistrarStringOptional::on_update(t, Closure_4::to_fn(&Closure_4 { _empty: 0 })).to_flag_registrar_empty()
    };
}

impl AbslFlagDefaultGenForinternalCrashingInputToReproduce {
    #[inline]
    pub unsafe fn gen_(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, Self);
            let p = absl_flag_default_loc as *mut OptionalStringBasicString;
            let v = t_2.p();
            *t.p() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            init_default_value_2::<OptionalStringBasicString>(&raw mut (*v).value, t.live());
            OptionalStringBasicString::construct_move_string(p, &raw mut (*t_2.live()).value);
        }
    }
}

impl rt::Destroy for AbslFlagDefaultGenForinternalCrashingInputToReproduce {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForinternalCrashingInputToReproduce) {
        AbslFlagDefaultGenForinternalCrashingInputToReproduce::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_4 {
    pub _empty: u8,
}

impl Closure_4 {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, LogMessageFatal);
            get_flag::<OptionalStringBasicString>(t.p(), FLAGS_INTERNAL_CRASHING_INPUT_TO_REPRODUCE.p());
            if !(!OptionalStorageBaseStringBasicString::has_value_2(
                t.live() as *const OptionalStorageBaseStringBasicString
            ) || !getenv(c"CENTIPEDE_RUNNER_FLAGS".as_ptr()).is_null())
            {
                construct_with_file_and_failure_msg(t_2.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(), 264, c"!absl::GetFlag(FLAGS_internal_crashing_input_to_reproduce) .has_value() || std::getenv(\"CENTIPEDE_RUNNER_FLAGS\") != nullptr".as_ptr());
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<61>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t_2.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"must not set --internal_crashing_input_to_reproduce directly\0"),
                ));
            }
        }
    }
}

/// Returns a list of all registered fuzz test names in the form of
/// "<suite_name>.<property_function_name>", e.g., `MySuite.MyFuzzTest".
///
/// REQUIRES: `main()` has started before calling this function.
pub unsafe fn list_registered_tests(ret: *mut VectorStringAllocator) {
    *ret = VectorStringAllocator::new();
    let _result = rt::guard(ret);
    for_each_test(FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new::<
        *mut ListRegisteredTestsClosure,
        ListRegisteredTestsClosure,
    >(&mut ListRegisteredTestsClosure { result: ret }));
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListRegisteredTestsClosure {
    pub result: *mut VectorStringAllocator,
}

impl ListRegisteredTestsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string((*this).result, {
                FuzzTest::full_name(t.p(), test);
                t.live()
            });
        }
    }
}

/// Returns the full name of the fuzz test that "matches" the provided `name`
/// specification. If no match is found, it exists.
///
/// 1) The provided `name` specification can be a full name, e.g.,
/// "MySuite.MyFuzzTest". If such fuzz test exists, the full name is returned.
///
/// 2) The `name` specification can also be a strict sub-string of a full name,
/// e.g., "MyFuzz". If there's exactly one fuzz test that contains the (strict)
/// sub-string, its full name is returned.
///
/// 3) The `name` specification can also be an empty string. If there's only one
/// fuzz test in the binary, its full name is returned.
///
/// If no single match is found, it exits with an error message.
///
/// REQUIRES: `main()` has started before calling this function.
pub unsafe fn get_matching_fuzz_test_or_exit(ret: *mut basic_string<i8>, name: basic_string_view<i8, CharTraitsI8>) {
    rt::object!(
        basic_string<i8>,
        partial_name = <basic_string<i8>>::construct_with_t(name, rt::zeroed!(allocator<i8>))
    );
    rt::object!(VectorStringAllocator, full_names = list_registered_tests());
    rt::scoped!(VectorStringPtrAllocator, matches = VectorStringPtrAllocator::new());
    for full_name in
        rt::each(VectorStringAllocator::begin_const(full_names).__i, VectorStringAllocator::end_const(full_names).__i)
    {
        if str_contains(<basic_string<i8>>::to_string_view(full_name), <basic_string<i8>>::to_string_view(partial_name))
        {
            if eq(full_name, partial_name) {
                // In case of an exact match, we end the search and use it. This is to
                // handle the case when we want to select `MySuite.MyTest`, but the
                // binary has both `MySuite.MyTest` and `MySuite.MyTestX`.
                <basic_string<i8>>::construct_copy(ret, full_name);
                return;
            } else {
                VectorStringPtrAllocator::push_back_move_move(&raw mut matches, full_name);
            }
        }
    }
    if VectorStringPtrAllocator::empty(&raw const matches) {
        f_print_f::<524292, basic_string<i8>>(
            *stderr.p(),
            &FormatSpecTemplate::<524292>::new(c"\n\nNo FUZZ_TEST matches the name: %s\n\n".as_ptr()),
            partial_name,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"Valid tests:\n".as_ptr()));
        for full_name in rt::each(
            VectorStringAllocator::begin_const(full_names).__i,
            VectorStringAllocator::end_const(full_names).__i,
        ) {
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c" %s\n".as_ptr()),
                full_name,
            );
        }
        exit(1);
    } else if VectorStringPtrAllocator::size(&raw const matches) > 1 {
        f_print_f::<524292, basic_string<i8>>(
            *stderr.p(),
            &FormatSpecTemplate::<524292>::new(c"\n\nMultiple FUZZ_TESTs match the name: %s\n\n".as_ptr()),
            partial_name,
        );
        f_print_f_io_file(
            *stderr.p(),
            &bind::FormatSpecTemplate::new(c"Please select one. Matching tests:\n".as_ptr()),
        );
        for full_name in rt::values(
            VectorStringPtrAllocator::begin(&raw mut matches).__i,
            VectorStringPtrAllocator::end(&raw mut matches).__i,
        ) {
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c" %s\n".as_ptr()),
                full_name,
            );
        }
        exit(1);
    }
    <basic_string<i8>>::construct_copy(ret, *VectorStringPtrAllocator::index(&raw mut matches, 0));
}

pub unsafe fn get_fuzzing_time() -> optional<Duration> {
    let mut fuzz_time_limit = get_flag_2::<Duration>(FLAGS_FUZZ_FOR.p());
    if le(fuzz_time_limit, zero_duration()) {
        fuzz_time_limit = infinite_duration();
    }
    if {
        rt::temp!(t, basic_string<i8>);
        string_view::eq(
            *UNSPECIFIED.p(),
            <basic_string<i8>>::to_string_view({
                get_flag::<basic_string<i8>>(t.p(), FLAGS_FUZZ.p());
                t.live()
            }),
        ) && eq_duration(fuzz_time_limit, infinite_duration())
    } {
        return optional::from_nullopt_t(NULLOPT);
    }
    optional::from_v(fuzz_time_limit)
}

pub unsafe fn get_replay_corpus_time() -> optional<Duration> {
    let mut replay_corpus_time_limit = get_flag_2::<Duration>(FLAGS_REPLAY_CORPUS_FOR.p());
    if {
        rt::temp!(t, basic_string<i8>);
        string_view::eq(
            *UNSPECIFIED.p(),
            <basic_string<i8>>::to_string_view({
                get_flag::<basic_string<i8>>(t.p(), FLAGS_REPLAY_CORPUS.p());
                t.live()
            }),
        ) && le(replay_corpus_time_limit, zero_duration())
    } {
        return optional::from_nullopt_t(NULLOPT);
    }
    if {
        rt::temp!(t, basic_string<i8>);
        !string_view::eq(
            *UNSPECIFIED.p(),
            <basic_string<i8>>::to_string_view({
                get_flag::<basic_string<i8>>(t.p(), FLAGS_REPLAY_CORPUS.p());
                t.live()
            }),
        ) && le(replay_corpus_time_limit, zero_duration())
    } {
        replay_corpus_time_limit = infinite_duration();
    }
    optional::from_v(replay_corpus_time_limit)
}

pub unsafe fn get_default_update_corpus_database() -> bool {
    let mut test_to_fuzz = rt::room!(basic_string<i8>);
    get_flag::<basic_string<i8>>(&raw mut test_to_fuzz, FLAGS_FUZZ.p());
    let _test_to_fuzz = rt::guard(&raw mut test_to_fuzz);
    let is_fuzzing = !string_view::eq(*UNSPECIFIED.p(), <basic_string<i8>>::to_string_view(&raw const test_to_fuzz))
        || get_fuzzing_time().base.base.base.base.base.has_value();
    is_fuzzing && !get_replay_corpus_time().base.base.base.base.base.has_value()
}

pub unsafe fn create_configurations_from_flags(
    ret: *mut Configuration,
    binary_identifier: basic_string_view<i8, CharTraitsI8>,
) {
    let reproduce_findings_as_separate_tests = get_flag_bool(FLAGS_REPRODUCE_FINDINGS_AS_SEPARATE_TESTS.p());
    let fuzzing_time_limit = get_fuzzing_time();
    let replay_corpus_time_limit = get_replay_corpus_time();
    let mut override_fuzz_test = rt::room!(OptionalStringBasicString);
    get_flag::<OptionalStringBasicString>(&raw mut override_fuzz_test, FLAGS_INTERNAL_OVERRIDE_FUZZ_TEST.p());
    let _override_fuzz_test = rt::guard(&raw mut override_fuzz_test);
    let replay_coverage_inputs = fuzzing_time_limit.base.base.base.base.base.has_value()
        || replay_corpus_time_limit.base.base.base.base.base.has_value();
    let update_corpus_database = optional::<bool>::value_or_mut(
        &mut get_flag_3::<optional<bool>, FlagValue<optional<bool>>>(FLAGS_UPDATE_CORPUS_DATABASE.p()),
        &mut get_default_update_corpus_database(),
    );
    let time_limit: Duration =
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const override_fuzz_test.base.base.base.base.base) {
            get_flag_2::<Duration>(FLAGS_INTERNAL_OVERRIDE_TOTAL_TIME_LIMIT.p())
        } else if fuzzing_time_limit.base.base.base.base.base.has_value() {
            *optional::<Duration>::deref(&raw const fuzzing_time_limit)
        } else if replay_corpus_time_limit.base.base.base.base.base.has_value() {
            *optional::<Duration>::deref(&raw const replay_corpus_time_limit)
        } else {
            zero_duration()
        };
    let time_budget_type: TimeBudgetType =
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const override_fuzz_test.base.base.base.base.base) {
            TimeBudgetType::Total
        } else {
            get_flag_3::<TimeBudgetType, FlagValue<TimeBudgetType>>(FLAGS_TIME_BUDGET_TYPE.p())
        };
    let jobs = get_flag_2::<optional<usize>>(FLAGS_JOBS.p());
    {
        rt::temp!(t, LogMessageFatal);
        if !(!jobs.base.base.base.base.base.has_value() || *optional::<usize>::deref(&raw const jobs) > 0) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
                376,
                c"!jobs.has_value() || *jobs > 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<19>(
                shl_string_view(
                    LogMessage::shl_i8::<17>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"If specified, --\0"),
                    ),
                    FlagUsize::name(FLAGS_JOBS.p()),
                ),
                rt::literal(b" must be positive.\0"),
            ));
        }
    }
    let mut num_jobs = optional::<usize>::value_or_usize_i32(&raw const jobs, &mut 0);
    let max_jobs_env = getenv(c"FUZZTEST_MAX_JOBS".as_ptr()) as *const i8;
    if !max_jobs_env.is_null() {
        let mut max_jobs: usize = 0;
        if simple_atoi::<usize>(basic_string_view::<i8, CharTraitsI8>::from_s(max_jobs_env), &raw mut max_jobs)
            && max_jobs > 0
        {
            if num_jobs > max_jobs {
                num_jobs = max_jobs;
            }
        } else {
            f_print_f_io_file(
                *stderr.p(),
                &bind::FormatSpecTemplate::new(
                    c"[!] Failed to parse FUZZTEST_MAX_JOBS as a positive integer - will not limit jobs.\n".as_ptr(),
                ),
            );
        }
    }
    let mut corpus_database = rt::room!(basic_string<i8>);
    get_flag::<basic_string<i8>>(&raw mut corpus_database, FLAGS_CORPUS_DATABASE.p());
    let _corpus_database = rt::guard(&raw mut corpus_database);
    if starts_with(
        <basic_string<i8>>::to_string_view(&raw const corpus_database),
        basic_string_view::<i8, CharTraitsI8> { __data: c"~/".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) {
        let home = getenv(c"HOME".as_ptr()) as *const i8;
        if !home.is_null() && *home.add(0) != 0 {
            <basic_string<i8>>::replace_s(&raw mut corpus_database, 0, 1, home);
        }
    }
    if !<basic_string<i8>>::empty(&raw const corpus_database)
        && *<basic_string<i8>>::index_mut(&raw mut corpus_database, 0) as u8 != b'/'
        && !getenv(c"TEST_SRCDIR".as_ptr()).is_null()
    {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            str_cat_with_c(
                t_2.p(),
                {
                    t = AlphaNum::new(getenv(c"TEST_SRCDIR".as_ptr()));
                    &raw const t
                },
                {
                    t_3 = AlphaNum::new(c"/".as_ptr());
                    &raw const t_3
                },
                {
                    t_4 = AlphaNum::from_string(&raw const corpus_database);
                    &raw const t_4
                },
            );
            <basic_string<i8>>::assign_move(&raw mut corpus_database, t_2.live());
        }
    }
    // fuzz_tests=
    // fuzz_tests_in_current_shard=
    // continue_after_crash=
    // only_replay=
    // replay_in_single_process=
    // stack_limit=
    // rss_limit=
    <basic_string<i8>>::construct_copy(&raw mut (*ret).corpus_database, &raw const corpus_database);
    <basic_string<i8>>::construct_with_s(
        &raw mut (*ret).stats_root,
        /* stats_root= */ rt::EMPTY.as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        &raw mut (*ret).workdir_root,
        /* workdir_root= */ rt::EMPTY.as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_t(
        &raw mut (*ret).binary_identifier,
        binary_identifier,
        rt::zeroed!(allocator<i8>),
    );
    list_registered_tests(&raw mut (*ret).fuzz_tests);
    list_registered_tests(&raw mut (*ret).fuzz_tests_in_current_shard);
    (*ret).continue_after_crash = get_flag_bool(FLAGS_CONTINUE_AFTER_CRASH.p());
    (*ret).reproduce_findings_as_separate_tests = reproduce_findings_as_separate_tests;
    (*ret).replay_coverage_inputs = replay_coverage_inputs;
    (*ret).only_replay = replay_corpus_time_limit.base.base.base.base.base.has_value();
    (*ret).update_corpus_database = update_corpus_database;
    (*ret).replay_in_single_process = false;
    get_flag::<OptionalStringBasicString>(&raw mut (*ret).execution_id, FLAGS_EXECUTION_ID.p());
    (*ret).print_subprocess_log = get_flag_bool(FLAGS_PRINT_SUBPROCESS_LOG.p());
    (*ret).subprocess_cleanup_timeout = get_flag_2::<Duration>(FLAGS_SUBPROCESS_CLEANUP_TIMEOUT.p());
    (*ret).stack_limit = get_flag_3::<usize, FlagValueOneWordAtomic>(FLAGS_STACK_LIMIT_KB.p()).wrapping_mul(1024);
    (*ret).rss_limit =
        get_flag_3::<usize, FlagValueOneWordAtomic>(FLAGS_RSS_LIMIT_MB.p()).wrapping_mul(1024).wrapping_mul(1024);
    (*ret).time_limit_per_input = get_flag_2::<Duration>(FLAGS_TIME_LIMIT_PER_INPUT.p());
    (*ret).time_limit = time_limit;
    (*ret).time_budget_type = time_budget_type;
    (*ret).jobs = num_jobs;
    get_flag::<OptionalStringBasicString>(&raw mut (*ret).centipede_command, FLAGS_INTERNAL_CENTIPEDE_COMMAND.p());
    get_flag::<OptionalStringBasicString>(
        &raw mut (*ret).crashing_input_to_reproduce,
        FLAGS_INTERNAL_CRASHING_INPUT_TO_REPRODUCE.p(),
    );
    (*ret).replay_crash_attempts = get_flag_3::<usize, FlagValueOneWordAtomic>(FLAGS_REPLAY_CRASH_ATTEMPTS.p());
    (*ret).reproduction_command_template = OptionalStringBasicString::new();
    function_6::construct::<ConfigurationClosure>(
        &raw mut (*ret).preprocess_crash_reproducing,
        ConfigurationClosure { _empty: 0 },
    );
}

/// Runs the FUZZ_TEST specified by `name` in fuzzing mode.
///
/// Selects the fuzz test to run using get_matching_fuzz_test_or_exit(name).
///
/// If `name` matches exactly one FUZZ_TEST, it runs the selected test in fuzzing
/// mode, until a bug is found or until manually stopped. Otherwise, it exits.
///
/// `binary_id` used to find the saved corpus in the corpus database for the fuzz
/// test in the given binary.
///
/// REQUIRES: `main()` has started before calling this function.
/// REQUIRES: Binary must be built with SanCov instrumentation on.
/// TODO(b/346833936): Make `binary_id` optional.
pub unsafe fn run_specified_fuzz_test(
    name: basic_string_view<i8, CharTraitsI8>,
    binary_id: basic_string_view<i8, CharTraitsI8>,
) {
    rt::object!(basic_string<i8>, matching_fuzz_test = get_matching_fuzz_test_or_exit(name));
    rt::object!(
        Configuration,
        configuration = create_configurations_from_flags(basic_string_view::<i8, CharTraitsI8>::with_s(
            binary_id.data(),
            binary_id.size()
        ))
    );
    for_each_test(FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::new::<
        *mut RunSpecifiedFuzzTestClosure,
        RunSpecifiedFuzzTestClosure,
    >(&mut RunSpecifiedFuzzTestClosure { matching_fuzz_test: matching_fuzz_test, configuration }));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSpecifiedFuzzTestClosure {
    pub matching_fuzz_test: *const basic_string<i8>,
    pub configuration: *mut Configuration,
}

impl RunSpecifiedFuzzTestClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut FuzzTest) {
        // TODO(b/301965259): Properly initialize the configuration.
        if {
            rt::temp!(t, basic_string<i8>);
            FuzzTest::full_name(t.p(), test);
            eq(t.live(), (*this).matching_fuzz_test)
        } {
            {
                rt::temp!(t, UniquePtrFuzzTestFuzzer);
                *t.p() = FuzzTest::make(test);
                let object = (*t.live()).arrow();
                exit(FuzzTestFuzzerImpl::run_in_fuzzing_mode(
                    object as *mut FuzzTestFuzzerImpl,
                    /* argc= */ std::ptr::null_mut::<i32>(),
                    /* argv= */ std::ptr::null_mut::<*mut *mut i8>(),
                    (*this).configuration,
                ) as i32)
            }
        }
    }
}

impl Call<*mut FuzzTest, FuzzTest, 0, 0, ()> for RunSpecifiedFuzzTestClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, test: *mut FuzzTest) { RunSpecifiedFuzzTestClosure::call(this, test) }
}

/// Initializes FuzzTest. Handles the FuzzTest related flags and registers
/// FUZZ_TEST-s in the binary as GoogleTest TEST-s.
///
/// The command line arguments (argc, argv) are passed only to support the
/// "compatibility mode" with external engines via the LLVMFuzzerRunDriver
/// interface:
/// https://llvm.org/docs/LibFuzzer.html#using-libfuzzer-as-a-library
///
/// The optional `binary_id` can be used to override the default "binary
/// identifier", which is used to find the saved corpus in the corpus database
/// for the fuzz tests in the given binary. (By default, the filename of the
/// binary is used as an identifier).
///
/// REQUIRES: `main()` has started before calling this function.
/// REQUIRES: Abseil flags have been inited, either using
///           parse_absl_flags or some other means
///
pub unsafe fn init_fuzz_test(argc: *mut i32, argv: *mut *mut *mut i8, binary_id: basic_string_view<i8, CharTraitsI8>) {
    let runtime = Runtime::instance();
    let is_listing = get_flag_bool(FLAGS_LIST_FUZZ_TESTS.p());
    if is_listing {
        {
            rt::object!(VectorStringAllocator, range = list_registered_tests());
            for name in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                print_i8(print_string(print_str(cout.p(), c"[*] Fuzz test: ".as_ptr()), name), b'\n' as i8);
            }
        }
        basic_ostream::shl(cout.p(), Some(flush));
        exit(0);
    }
    let fuzzing_time_limit = get_fuzzing_time();
    let replay_corpus_time_limit = get_replay_corpus_time();
    {
        rt::temp!(t, LogMessageFatal);
        if !(!fuzzing_time_limit.to_bool() || !replay_corpus_time_limit.to_bool()) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
                461,
                c"!fuzzing_time_limit || !replay_corpus_time_limit".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<63>(
                LogMessage::internal_stream(t.live() as *mut LogMessage),
                rt::literal(b"Cannot run in fuzzing and corpus replay mode at the same time.\0"),
            ));
        }
    }
    let mut test_to_fuzz = rt::room!(basic_string<i8>);
    get_flag::<basic_string<i8>>(&raw mut test_to_fuzz, FLAGS_FUZZ.p());
    let _test_to_fuzz = rt::guard(&raw mut test_to_fuzz);
    let mut test_to_replay_corpus = rt::room!(basic_string<i8>);
    get_flag::<basic_string<i8>>(&raw mut test_to_replay_corpus, FLAGS_REPLAY_CORPUS.p());
    let _test_to_replay_corpus = rt::guard(&raw mut test_to_replay_corpus);
    let mut specified_test = rt::room!(OptionalStringBasicString);
    InitFuzzTestClosure::call(&raw mut specified_test, &InitFuzzTestClosure { _empty: 0 });
    let _specified_test = rt::guard(&raw mut specified_test);
    if OptionalStorageBaseStringBasicString::has_value_2(&raw const specified_test.base.base.base.base.base) {
        rt::object!(
            basic_string<i8>,
            matching_fuzz_test = get_matching_fuzz_test_or_exit(<basic_string<i8>>::to_string_view(
                OptionalStringBasicString::deref(&raw const specified_test)
            ))
        );
        // Delegate the test to GoogleTest.
        <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_FILTER.p(), matching_fuzz_test);
    }
    let mut derived_binary_id = rt::room!(basic_string<i8>);
    if binary_id.empty() {
        <basic_string<i8>>::construct_with_t(
            &raw mut derived_binary_id,
            basename(basic_string_view::<i8, CharTraitsI8>::from_s(**argv.add(0))),
            rt::zeroed!(allocator<i8>),
        );
    } else {
        <basic_string<i8>>::construct_with_t(&raw mut derived_binary_id, binary_id, rt::zeroed!(allocator<i8>));
    }
    let _derived_binary_id = rt::guard(&raw mut derived_binary_id);
    rt::scoped!(OptionalStringBasicString, reproduction_command_template = OptionalStringBasicString::new());
    rt::object!(
        Configuration,
        configuration =
            create_configurations_from_flags(<basic_string<i8>>::to_string_view(&raw const derived_binary_id))
    );
    OptionalStringBasicString::assign_optional(
        &raw mut (*configuration).reproduction_command_template,
        &raw const reproduction_command_template,
    );
    register_fuzz_tests_as_google_tests(argc, argv, configuration);
    let is_fuzzing_or_replaying = fuzzing_time_limit.to_bool() || replay_corpus_time_limit.to_bool();
    if is_fuzzing_or_replaying
        && !OptionalStorageBaseStringBasicString::has_value_2(&raw const specified_test.base.base.base.base.base)
    {
        rt::object!(
            FlatHashSetStringAllocator,
            fuzz_tests = FlatHashSetStringAllocator::construct_2::<
                __wrap_iter<*mut basic_string<i8>>,
                StringHash,
                StringEq,
                allocator<basic_string<i8>>,
                false,
            >(
                VectorStringAllocator::begin(&raw mut (*configuration).fuzz_tests),
                VectorStringAllocator::end(&raw mut (*configuration).fuzz_tests),
                0,
                rt::zeroed!(StringHash),
                rt::zeroed!(StringEq),
                rt::zeroed!(allocator<basic_string<i8>>)
            )
        );
        rt::scoped!(VectorStringAllocator, non_fuzz_tests = VectorStringAllocator::new());
        {
            rt::object!(VectorTestInfoPtrAllocator, range = get_registered_tests());
            for test in
                rt::values(VectorTestInfoPtrAllocator::begin(range).__i, VectorTestInfoPtrAllocator::end(range).__i)
            {
                rt::object!(
                    basic_string<i8>,
                    test_name = str_cat_with_c(
                        &AlphaNum::new(TestInfo::test_suite_name(test)),
                        &AlphaNum::new(c".".as_ptr()),
                        &AlphaNum::new(TestInfo::name(test))
                    )
                );
                if !RawHashSetI8::contains_string(fuzz_tests as *const RawHashSetI8, test_name) {
                    VectorStringAllocator::push_back_string_basic_string_2(&raw mut non_fuzz_tests, test_name);
                }
            }
        }
        if !VectorStringAllocator::empty(&raw const non_fuzz_tests) {
            // Run only the fuzz tests, and not the unit tests.
            // TODO: b/340232436 -- This is needed because we currently rely on a fuzz
            // test being the first test to run so that Centipede can get the
            // serialized configuration from the binary.
            // When the filter already includes the negative patterns, append to
            // the negative patterns.
            rt::local!(filter, basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                str_cat_with_c(
                    filter,
                    &AlphaNum::from_string(FLAGS_GTEST_FILTER.p()),
                    &AlphaNum::new(if str_contains_i8(
                        <basic_string<i8>>::to_string_view(FLAGS_GTEST_FILTER.p()),
                        b'-' as i8,
                    ) {
                        rt::literal(b":\0")
                    } else {
                        rt::literal(b"-\0")
                    } as *const i8),
                    &AlphaNum::from_string({
                        str_join(
                            t.p(),
                            &raw const non_fuzz_tests,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c":".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    }),
                );
            }
            let _filter = rt::guard(filter);
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_FILTER.p(), filter);
        }
    }
    // TODO(b/307513669): Use the Configuration class instead of Runtime.
    if !get_flag_bool(FLAGS_UNGUIDED.p()) && fuzzing_time_limit.base.base.base.base.base.has_value() {
        Runtime::set_run_mode(runtime, RunMode::Fuzz);
    } else {
        Runtime::set_run_mode(runtime, RunMode::UnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitFuzzTestClosure {
    pub _empty: u8,
}

impl InitFuzzTestClosure {
    #[inline]
    pub unsafe fn call(ret: *mut OptionalStringBasicString, this: *const Self) {
        {
            get_flag::<OptionalStringBasicString>(ret, FLAGS_INTERNAL_OVERRIDE_FUZZ_TEST.p());
            let _internal_selected_test = rt::guard(ret);
            if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*ret).base.base.base.base.base) {
                core::mem::forget(_internal_selected_test);
                return;
            }
        }
        {
            let mut test_to_fuzz = rt::room!(basic_string<i8>);
            get_flag::<basic_string<i8>>(&raw mut test_to_fuzz, FLAGS_FUZZ.p());
            let _test_to_fuzz = rt::guard(&raw mut test_to_fuzz);
            if !string_view::eq(*UNSPECIFIED.p(), <basic_string<i8>>::to_string_view(&raw const test_to_fuzz)) {
                OptionalStringBasicString::construct_from_v(ret, &raw mut test_to_fuzz);
                return;
            }
        }
        {
            let mut test_to_replay_corpus = rt::room!(basic_string<i8>);
            get_flag::<basic_string<i8>>(&raw mut test_to_replay_corpus, FLAGS_REPLAY_CORPUS.p());
            let _test_to_replay_corpus = rt::guard(&raw mut test_to_replay_corpus);
            if !string_view::eq(*UNSPECIFIED.p(), <basic_string<i8>>::to_string_view(&raw const test_to_replay_corpus))
            {
                OptionalStringBasicString::construct_from_v(ret, &raw mut test_to_replay_corpus);
                return;
            }
        }
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
    }
}

/// Initializes Abseil flags such that FuzzTest can rely upon them.
/// It initializes all Abseil flags (not just FuzzTest ones).
/// It does not do anything with non-Abseil flags and will not result
/// in an error or failure if there are other flags on the command line
/// (as there might be especially if you are using a non-centipede
/// fuzzing engine).
/// This should be called only if you have no other code initializing
/// Abseil flags from the command line elsewhere (such as
/// absl::parse_command_line()).
/// It does not change the command line (argv); only reads it.
pub unsafe fn parse_absl_flags(argc: i32, argv: *mut *mut i8) {
    rt::scoped!(VectorI8PtrAllocator, positional_args = VectorI8PtrAllocator::new());
    rt::scoped!(VectorUnrecognizedFlag, unrecognized_flags = VectorUnrecognizedFlag::new());
    parse_abseil_flags_only(argc, argv, &raw mut positional_args, &raw mut unrecognized_flags);
}
