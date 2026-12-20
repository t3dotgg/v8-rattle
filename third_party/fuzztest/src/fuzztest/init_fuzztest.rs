// From third_party/fuzztest/src/fuzztest/init_fuzztest.cc

use crate::imports::{
    ParseAbseilFlagsOnly, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, cout, ctor_i8_ptr_i32_i8_ptr, exit, getenv,
    op_shl_string_view, stderr,
};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::{allocator_i8, allocator_string};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_string, optional_usize};
use crate::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr,
    op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::flags::flag::{
    GetFlag_Duration, GetFlag_TimeBudgetType, GetFlag_bool, GetFlag_optional_bool, GetFlag_optional_string,
    GetFlag_optional_usize, GetFlag_string, GetFlag_usize,
};
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::{
    DefaultArg_Duration_0b55, DefaultArg_Duration_75c0, DefaultArg_Duration_a03c, DefaultArg_Duration_a4c7,
    DefaultArg_Duration_c972, DefaultArg_TimeBudgetType_79d5, DefaultArg_bool_3511, DefaultArg_bool_4d2a,
    DefaultArg_bool_63fa, DefaultArg_bool_b9ee, DefaultArg_bool_dc5d, DefaultArg_optional_bool_a38a,
    DefaultArg_optional_string_6ea2, DefaultArg_optional_string_9047, DefaultArg_optional_string_9931,
    DefaultArg_optional_string_d29e, DefaultArg_optional_usize_b621, DefaultArg_string_86cd, DefaultArg_string_98a1,
    DefaultArg_string_AbslFlagDefaultGenForfuzz, DefaultArg_usize_14fb, DefaultArg_usize_7997, DefaultArg_usize_c629,
    FixedCharArray_100, FixedCharArray_103, FixedCharArray_105, FixedCharArray_115, FixedCharArray_121,
    FixedCharArray_125, FixedCharArray_137, FixedCharArray_153, FixedCharArray_161, FixedCharArray_162,
    FixedCharArray_177, FixedCharArray_185, FixedCharArray_224, FixedCharArray_237, FixedCharArray_507,
    FixedCharArray_530, FixedCharArray_59, FixedCharArray_598, FixedCharArray_63, FixedCharArray_713,
    FixedCharArray_752, FixedCharArray_846, FlagRegistrarEmpty, FlagRegistrar_Duration_1,
    FlagRegistrar_TimeBudgetType_1, FlagRegistrar_bool_1, FlagRegistrar_optional_bool_1,
    FlagRegistrar_optional_string_1, FlagRegistrar_optional_usize_1, FlagRegistrar_string_1, FlagRegistrar_usize_1,
    Flag_Duration, Flag_TimeBudgetType, Flag_bool, Flag_optional_bool, Flag_optional_string, Flag_optional_usize,
    Flag_string, Flag_usize, HelpArg_2530, HelpArg_4ce5, HelpArg_51ef, HelpArg_53c7, HelpArg_60cb, HelpArg_6347,
    HelpArg_73b2, HelpArg_7999, HelpArg_9298, HelpArg_9b71, HelpArg_9ecc, HelpArg_AbslFlagHelpGenForfuzz_713,
    HelpArg_AbslFlagHelpGenForfuzz_for_530, HelpArg_AbslFlagHelpGenForjobs_237, HelpArg_AbslFlagHelpGenForunguided_153,
    HelpArg_accc, HelpArg_afce, HelpArg_b30a, HelpArg_b761, HelpArg_b9f7, HelpArg_beaf, HelpArg_ceed, HelpArg_cfb9,
    InitDefaultValue_Duration, InitDefaultValue_TimeBudgetType, InitDefaultValue_optional_bool,
    InitDefaultValue_optional_string, InitDefaultValue_optional_usize, InitDefaultValue_string,
};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::match_::{StartsWith, StrContains, StrContains_string_view};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::str_join::StrJoin_vector_string;
use crate::lib::third_party::abseil_cpp::absl::time::time::{
    Duration, InfiniteDuration, ZeroDuration, op_eq_Duration, op_le,
};
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::copies::lib::__vector::vector::vector_i8_ptr;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_FuzzTestFuzzer;
use crate::test_::unittests::copies::lib::__optional::optional::optional_Duration;
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_UnrecognizedFlag, vector_const_TestInfo_ptr, vector_const_string_ptr,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_ff192;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate_524292,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::numbers::SimpleAtoi_usize;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{FPrintF, FPrintF_string};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::Seconds_i32_0;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_46e1;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashSetPolicy_string;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::{
    Configuration, Configuration_Lambda, TimeBudgetType, time_budget_type,
};
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GetRegisteredTests, RegisterFuzzTestsAsGoogleTests, SetFuzzTestListingModeValidatorForGoogleTest,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::Basename;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::ForEachTest;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl, Runtime, run_mode};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_gtest_filter;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForlist_fuzz_tests {
    pub value: bool,
}

pub static FLAGS_help_storage_list_fuzz_tests: rt::Const<FixedCharArray_162> = rt::Const::new(FixedCharArray_162 { value: rt::chars(b"Prints (to stdout) the list of all available FUZZ_TEST-s in the binary and exits. I.e., prints the test names that can be run with the flag `--fuzz=<test name>`.") });

pub static FLAGS_list_fuzz_tests: rt::Global<Flag_bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_list_fuzz_tests() {
    *FLAGS_list_fuzz_tests.p() = Flag_bool::new(
        c"list_fuzz_tests".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_73b2(FLAGS_help_storage_list_fuzz_tests.p()),
        DefaultArg_bool_3511(0),
    );
}

pub static FLAGS_nolist_fuzz_tests: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nolist_fuzz_tests() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_bool_1);
        FlagRegistrar_bool_1::ctor(
            &raw mut t_1,
            FLAGS_list_fuzz_tests.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        FlagRegistrar_bool_1::OnUpdate(&raw mut t_1, Lambda_48::to_fn(&Lambda_48 { _empty: 0 })).to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_48 {
    pub _empty: u8,
}

impl Lambda_48 {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        SetFuzzTestListingModeValidatorForGoogleTest(GetFlag_bool(FLAGS_list_fuzz_tests.p()));
    }
}

pub static kUnspecified: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"<unspecified>".as_ptr(), __size_: 13 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForfuzz {
    pub value: string,
}

impl rt::Destroy for AbslFlagDefaultGenForfuzz {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForfuzz) { AbslFlagDefaultGenForfuzz::dtor(this) }
}

impl AbslFlagDefaultGenForfuzz {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_2, Self);
            let p_1 = absl_flag_default_loc as *mut string;
            let v_3 = t_2.p();
            string::ctor_string_view_0(t_4.p(), *kUnspecified.p(), rt::zeroed!(allocator_i8));
            InitDefaultValue_string(&raw mut (*v_3).value, t_4.live());
            string::__Cr_ctor_string_ref_c350e(p_1, &raw mut (*t_2.live()).value);
            p_1
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value); }
}

pub static FLAGS_fuzz: rt::Global<Flag_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_fuzz() {
    Flag_string::ctor(
        FLAGS_fuzz.p(),
        c"fuzz".as_ptr(),
        c"std::string".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_AbslFlagHelpGenForfuzz_713(FLAGS_help_storage_fuzz.p()),
        DefaultArg_string_AbslFlagDefaultGenForfuzz(0),
    );
}

pub static FLAGS_help_storage_fuzz: rt::Const<FixedCharArray_713> = rt::Const::new(FixedCharArray_713 { value: rt::chars(b"Runs a single FUZZ_TEST in continuous fuzzing mode. E.g., `--fuzz=MySuite.MyFuzzTest` runs the given FUZZ_TEST in fuzzing mode. You can also provide just a part of the name, e.g., `--fuzz=MyFuzz`, if it matches only a single FUZZ_TEST. If you have only one fuzz test in your binary, you can also use `--fuzz=` to run it in fuzzing mode (i.e., by setting the flag to empty string). In fuzzing mode the selected test runs until a bug is found or until manually stopped. Fuzzing mode uses coverage feedback to iteratively build up a corpus of inputs that maximize coverage and to reach deep bugs. Note that the binary must be compiled with `--config=fuzztest` for this to work, as it needs coverage instrumentation.") });

pub static FLAGS_nofuzz: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nofuzz() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_string_1);
        FlagRegistrar_string_1::ctor(
            &raw mut t_1,
            FLAGS_fuzz.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForfuzz_for {
    pub value: Duration,
}

impl AbslFlagDefaultGenForfuzz_for {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: InitDefaultValue_Duration(InfiniteDuration()) }.value,
        );
    }
}

pub static FLAGS_fuzz_for: rt::Global<Flag_Duration> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_fuzz_for() {
    *FLAGS_fuzz_for.p() = Flag_Duration::new(
        c"fuzz_for".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_AbslFlagHelpGenForfuzz_for_530(FLAGS_help_storage_fuzz_for.p()),
        DefaultArg_Duration_a03c(0),
    );
}

pub static FLAGS_help_storage_fuzz_for: rt::Const<FixedCharArray_530> = rt::Const::new(FixedCharArray_530 { value: rt::chars(b"Runs all fuzz tests in fuzzing mode up to the specified duration. Can be combined with --fuzz to select a single fuzz tests, or with --gtest_filter to select a subset of fuzz tests. It's recommended to run the tests in the binary in parallel (e.g., https://bazel.build/reference/test-encyclopedia#test-sharding). This flag can be useful for setting up periodic fuzzing in CI. The specified duration is the maximum time used for fuzzing a single FUZZ_TEST or all FUZZ_TESTs in the binary, based on the value of --time_budget_type.") });

pub static FLAGS_nofuzz_for: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nofuzz_for() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_Duration_1);
        FlagRegistrar_Duration_1::ctor(
            &raw mut t_1,
            FLAGS_fuzz_for.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForcorpus_database {
    pub value: string,
}

impl rt::Destroy for AbslFlagDefaultGenForcorpus_database {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForcorpus_database) {
        AbslFlagDefaultGenForcorpus_database::dtor(this)
    }
}

impl AbslFlagDefaultGenForcorpus_database {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_2, Self);
            let p_1 = absl_flag_default_loc as *mut string;
            let v_3 = t_2.p();
            string::ctor_0(t_4.p(), c"~/.cache/fuzztest".as_ptr(), rt::zeroed!(allocator_i8));
            InitDefaultValue_string(&raw mut (*v_3).value, t_4.live());
            string::__Cr_ctor_string_ref_c350e(p_1, &raw mut (*t_2.live()).value);
            p_1
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value); }
}

pub static FLAGS_corpus_database: rt::Global<Flag_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_corpus_database() {
    Flag_string::ctor(
        FLAGS_corpus_database.p(),
        c"corpus_database".as_ptr(),
        c"std::string".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_afce(FLAGS_help_storage_corpus_database.p()),
        DefaultArg_string_86cd(0),
    );
}

pub static FLAGS_help_storage_corpus_database: rt::Const<FixedCharArray_752> = rt::Const::new(FixedCharArray_752 { value: rt::chars(b"The directory containing all corpora for all fuzz tests in the project. For each test binary, there's a corresponding <binary_name> subdirectory in `corpus_database`, and  the <binary_name> directory has the following structure: (1) For each fuzz test `SuiteName.TestName` in the binary, there's a sub-directory with the name of that test ('<binary_name>/SuiteName.TestName'). (2) For each fuzz test, there are three directories containing `regression`, `crashing`, and `coverage` directories. Files in the `regression` directory will always be used. Files in `crashing` directory will be used when --reproduce_findings_as_separate_tests flag is true. And finally, all files in `coverage` directory will be used when --replay_corpus flag is specified.") });

pub static FLAGS_nocorpus_database: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nocorpus_database() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_string_1);
        FlagRegistrar_string_1::ctor(
            &raw mut t_1,
            FLAGS_corpus_database.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreproduce_findings_as_separate_tests {
    pub value: bool,
}

pub static FLAGS_help_storage_reproduce_findings_as_separate_tests: rt::Const<FixedCharArray_100> =
    rt::Const::new(FixedCharArray_100 {
        value: rt::chars(
            b"When true, the selected tests replay all crashing inputs in the corpus database as separate TEST-s.",
        ),
    });

pub static FLAGS_noreproduce_findings_as_separate_tests: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_noreproduce_findings_as_separate_tests() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_bool_1);
        FlagRegistrar_bool_1::ctor(
            &raw mut t_1,
            FLAGS_reproduce_findings_as_separate_tests.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_reproduce_findings_as_separate_tests: rt::Global<Flag_bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_reproduce_findings_as_separate_tests() {
    *FLAGS_reproduce_findings_as_separate_tests.p() = Flag_bool::new(
        c"reproduce_findings_as_separate_tests".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_9298(FLAGS_help_storage_reproduce_findings_as_separate_tests.p()),
        DefaultArg_bool_4d2a(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreplay_corpus {
    pub value: string,
}

impl rt::Destroy for AbslFlagDefaultGenForreplay_corpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForreplay_corpus) { AbslFlagDefaultGenForreplay_corpus::dtor(this) }
}

impl AbslFlagDefaultGenForreplay_corpus {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_2, Self);
            let p_1 = absl_flag_default_loc as *mut string;
            let v_3 = t_2.p();
            string::ctor_string_view_0(t_4.p(), *kUnspecified.p(), rt::zeroed!(allocator_i8));
            InitDefaultValue_string(&raw mut (*v_3).value, t_4.live());
            string::__Cr_ctor_string_ref_c350e(p_1, &raw mut (*t_2.live()).value);
            p_1
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value); }
}

pub static FLAGS_help_storage_replay_corpus: rt::Const<FixedCharArray_846> = rt::Const::new(FixedCharArray_846 { value: rt::chars(b"Runs a single FUZZ_TEST in corpus replay mode. E.g., `--replay_corpus=MySuite.MyFuzzTest` replays the corpus from the corpus database for the given FUZZ_TEST. You can also provide just a part of the name, e.g., `--replay_corpus=MyFuzz`, if it matches only a single FUZZ_TEST. If you have only one fuzz test in your binary, you can also use `--replay_corpus=` to run it in the corpus replay mode (i.e., by setting the flag to empty string). In corpus replay mode the selected test replays the inputs that exercise unique coverage (corpus) from the corpus database. Note that this does not include crashing inputs (counterexample findings). Replaying coverage (non-crashing) inputs is useful for measuring the coverage of the corpus built up during previously ran fuzzing sessions, or to catch newly introduced regressions at presubmit time in CI.") });

pub static FLAGS_noreplay_corpus: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_noreplay_corpus() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_string_1);
        FlagRegistrar_string_1::ctor(
            &raw mut t_1,
            FLAGS_replay_corpus.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_replay_corpus: rt::Global<Flag_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_replay_corpus() {
    Flag_string::ctor(
        FLAGS_replay_corpus.p(),
        c"replay_corpus".as_ptr(),
        c"std::string".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_2530(FLAGS_help_storage_replay_corpus.p()),
        DefaultArg_string_98a1(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreplay_corpus_for {
    pub value: Duration,
}

impl AbslFlagDefaultGenForreplay_corpus_for {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: InitDefaultValue_Duration(ZeroDuration()) }.value,
        );
    }
}

pub static FLAGS_help_storage_replay_corpus_for: rt::Const<FixedCharArray_598> = rt::Const::new(FixedCharArray_598 { value: rt::chars(b"Runs all fuzz tests in corpus replay mode up to the specified duration. Can be combined with --fuzz to select a single fuzz test, or with --gtest_filter to select a subset of fuzz tests. To replay the entire corpus for each FUZZ_TEST in the binary, set this flag to `inf` (infinite time budget). It's recommended to run the tests in the binary in parallel (e.g., https://bazel.build/reference/test-encyclopedia#test-sharding). The specified duration is the maximum time used for replaying the corpus for a single FUZZ_TEST or all FUZZ_TESTs in the binary, based on the value of --time_budget_type.") });

pub static FLAGS_noreplay_corpus_for: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_noreplay_corpus_for() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_Duration_1);
        FlagRegistrar_Duration_1::ctor(
            &raw mut t_1,
            FLAGS_replay_corpus_for.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_replay_corpus_for: rt::Global<Flag_Duration> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_replay_corpus_for() {
    *FLAGS_replay_corpus_for.p() = Flag_Duration::new(
        c"replay_corpus_for".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_6347(FLAGS_help_storage_replay_corpus_for.p()),
        DefaultArg_Duration_75c0(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenFortime_budget_type {
    pub value: TimeBudgetType,
}

impl AbslFlagDefaultGenFortime_budget_type {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut TimeBudgetType,
            Self { value: InitDefaultValue_TimeBudgetType(time_budget_type::kPerTest) }.value,
        );
    }
}

pub static FLAGS_help_storage_time_budget_type: rt::Const<FixedCharArray_224> = rt::Const::new(FixedCharArray_224 { value: rt::chars(b"Determines whether the time budget specified by --fuzz_for or --replay_corpus_for is for each FUZZ_TEST or for all 'N' running FUZZ_TESTs . In the latter case, each FUZZ_TEST will run for at most (1/N)th of the time budget.") });

pub static FLAGS_notime_budget_type: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_notime_budget_type() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_TimeBudgetType_1);
        FlagRegistrar_TimeBudgetType_1::ctor(
            &raw mut t_1,
            FLAGS_time_budget_type.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_time_budget_type: rt::Global<Flag_TimeBudgetType> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_time_budget_type() {
    *FLAGS_time_budget_type.p() = Flag_TimeBudgetType::new(
        c"time_budget_type".as_ptr(),
        c"fuzztest::internal::TimeBudgetType".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_accc(FLAGS_help_storage_time_budget_type.p()),
        DefaultArg_TimeBudgetType_79d5(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForupdate_corpus_database {
    pub value: optional_bool,
}

impl AbslFlagDefaultGenForupdate_corpus_database {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut optional_bool,
            Self { value: InitDefaultValue_optional_bool(optional_bool::new_nullopt_t(nullopt)) }.value,
        );
    }
}

pub static FLAGS_help_storage_update_corpus_database: rt::Const<FixedCharArray_237> = rt::Const::new(FixedCharArray_237 { value: rt::chars(b"If true, update the corpus database. If false, do not update it. If unspecified, it defaults to true in fuzzing mode and false in replay mode. Note that in replay mode the coverage inputs are not updated regardless of this flag's value.") });

pub static FLAGS_noupdate_corpus_database: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_noupdate_corpus_database() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_optional_bool_1);
        FlagRegistrar_optional_bool_1::ctor(
            &raw mut t_1,
            FLAGS_update_corpus_database.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_update_corpus_database: rt::Global<Flag_optional_bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_update_corpus_database() {
    *FLAGS_update_corpus_database.p() = Flag_optional_bool::new(
        c"update_corpus_database".as_ptr(),
        c"std::optional<bool>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_53c7(FLAGS_help_storage_update_corpus_database.p()),
        DefaultArg_optional_bool_a38a(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForexecution_id {
    pub value: optional_string,
}

impl rt::Destroy for AbslFlagDefaultGenForexecution_id {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForexecution_id) { AbslFlagDefaultGenForexecution_id::dtor(this) }
}

impl AbslFlagDefaultGenForexecution_id {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t_4, optional_string);
            rt::temp!(t_2, Self);
            let p_1 = absl_flag_default_loc as *mut optional_string;
            let v_3 = t_2.p();
            *t_4.p() = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            InitDefaultValue_optional_string(&raw mut (*v_3).value, t_4.live());
            optional_string::__Cr_ctor_optional_string_ref_861b4(p_1, &raw mut (*t_2.live()).value);
            p_1
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_string::dtor(&raw mut (*this).value); }
}

pub static FLAGS_execution_id: rt::Global<Flag_optional_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_execution_id() {
    Flag_optional_string::ctor(
        FLAGS_execution_id.p(),
        c"execution_id".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_4ce5(FLAGS_help_storage_execution_id.p()),
        DefaultArg_optional_string_9931(0),
    );
}

pub static FLAGS_help_storage_execution_id: rt::Const<FixedCharArray_121> = rt::Const::new(FixedCharArray_121 { value: rt::chars(b"If set, will resume or skip running on the corpus database for tests that are previously run with the same execution ID.") });

pub static FLAGS_noexecution_id: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_noexecution_id() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_optional_string_1);
        FlagRegistrar_optional_string_1::ctor(
            &raw mut t_1,
            FLAGS_execution_id.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForstack_limit_kb {
    pub value: usize,
}

pub static FLAGS_help_storage_stack_limit_kb: rt::Const<FixedCharArray_105> = rt::Const::new(FixedCharArray_105 {
    value: rt::chars(
        b"The soft limit of the stack size in kibibytes to abort when the limit is exceeded. 0 indicates no limit.",
    ),
});

pub static FLAGS_nostack_limit_kb: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nostack_limit_kb() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_usize_1);
        FlagRegistrar_usize_1::ctor(
            &raw mut t_1,
            FLAGS_stack_limit_kb.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_stack_limit_kb: rt::Global<Flag_usize> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_stack_limit_kb() {
    *FLAGS_stack_limit_kb.p() = Flag_usize::new(
        c"stack_limit_kb".as_ptr(),
        c"size_t".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_b761(FLAGS_help_storage_stack_limit_kb.p()),
        DefaultArg_usize_c629(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForrss_limit_mb {
    pub value: usize,
}

pub static FLAGS_help_storage_rss_limit_mb: rt::Const<FixedCharArray_103> = rt::Const::new(FixedCharArray_103 {
    value: rt::chars(
        b"The soft limit of the RSS size in mebibytes to abort when the limit is exceeded. 0 indicates no limit.",
    ),
});

pub static FLAGS_norss_limit_mb: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_norss_limit_mb() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_usize_1);
        FlagRegistrar_usize_1::ctor(
            &raw mut t_1,
            FLAGS_rss_limit_mb.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_rss_limit_mb: rt::Global<Flag_usize> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_rss_limit_mb() {
    *FLAGS_rss_limit_mb.p() = Flag_usize::new(
        c"rss_limit_mb".as_ptr(),
        c"size_t".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_beaf(FLAGS_help_storage_rss_limit_mb.p()),
        DefaultArg_usize_7997(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenFortime_limit_per_input {
    pub value: Duration,
}

impl AbslFlagDefaultGenFortime_limit_per_input {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: InitDefaultValue_Duration(InfiniteDuration()) }.value,
        );
    }
}

pub static FLAGS_help_storage_time_limit_per_input: rt::Const<FixedCharArray_177> = rt::Const::new(FixedCharArray_177 { value: rt::chars(b"The time limit of the property-function: A timeout bug will be reported for an input if the execution of the property-function with the input takes longer than this time limit.") });

pub static FLAGS_notime_limit_per_input: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_notime_limit_per_input() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_Duration_1);
        FlagRegistrar_Duration_1::ctor(
            &raw mut t_1,
            FLAGS_time_limit_per_input.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_time_limit_per_input: rt::Global<Flag_Duration> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_time_limit_per_input() {
    *FLAGS_time_limit_per_input.p() = Flag_Duration::new(
        c"time_limit_per_input".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_cfb9(FLAGS_help_storage_time_limit_per_input.p()),
        DefaultArg_Duration_0b55(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForjobs {
    pub value: optional_usize,
}

impl AbslFlagDefaultGenForjobs {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut optional_usize,
            Self { value: InitDefaultValue_optional_usize(optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt)) }.value,
        );
    }
}

pub static FLAGS_help_storage_jobs: rt::Const<FixedCharArray_237> = rt::Const::new(FixedCharArray_237 { value: rt::chars(b"The number of fuzzing jobs to run in parallel. If unspecified, the number of jobs is 1. Temporarily, it is effective only when FuzzTest/Centipede configuration (--config=fuzztest-experimental) is used and --corpus_database is non-empty.") });

pub static FLAGS_jobs: rt::Global<Flag_optional_usize> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_jobs() {
    *FLAGS_jobs.p() = Flag_optional_usize::new(
        c"jobs".as_ptr(),
        c"std::optional<size_t>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_AbslFlagHelpGenForjobs_237(FLAGS_help_storage_jobs.p()),
        DefaultArg_optional_usize_b621(0),
    );
}

pub static FLAGS_nojobs: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nojobs() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_optional_usize_1);
        FlagRegistrar_optional_usize_1::ctor(
            &raw mut t_1,
            FLAGS_jobs.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForprint_subprocess_log {
    pub value: bool,
}

pub static FLAGS_help_storage_print_subprocess_log: rt::Const<FixedCharArray_63> = rt::Const::new(FixedCharArray_63 {
    value: rt::chars(b"If set, print the log of the subprocesses spawned by FuzzTest."),
});

pub static FLAGS_noprint_subprocess_log: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_noprint_subprocess_log() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_bool_1);
        FlagRegistrar_bool_1::ctor(
            &raw mut t_1,
            FLAGS_print_subprocess_log.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_print_subprocess_log: rt::Global<Flag_bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_print_subprocess_log() {
    *FLAGS_print_subprocess_log.p() = Flag_bool::new(
        c"print_subprocess_log".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_ceed(FLAGS_help_storage_print_subprocess_log.p()),
        DefaultArg_bool_63fa(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForsubprocess_cleanup_timeout {
    pub value: Duration,
}

impl AbslFlagDefaultGenForsubprocess_cleanup_timeout {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: InitDefaultValue_Duration(Seconds_i32_0(60)) }.value,
        );
    }
}

pub static FLAGS_help_storage_subprocess_cleanup_timeout: rt::Const<FixedCharArray_137> = rt::Const::new(FixedCharArray_137 { value: rt::chars(b"The timeout for the subprocesses spanwed by FuzzTest to exit cleanly. After the timeout, the subprocesses will be forcefully terminated.") });

pub static FLAGS_nosubprocess_cleanup_timeout: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nosubprocess_cleanup_timeout() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_Duration_1);
        FlagRegistrar_Duration_1::ctor(
            &raw mut t_1,
            FLAGS_subprocess_cleanup_timeout.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_subprocess_cleanup_timeout: rt::Global<Flag_Duration> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_subprocess_cleanup_timeout() {
    *FLAGS_subprocess_cleanup_timeout.p() = Flag_Duration::new(
        c"subprocess_cleanup_timeout".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_9ecc(FLAGS_help_storage_subprocess_cleanup_timeout.p()),
        DefaultArg_Duration_c972(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForcontinue_after_crash {
    pub value: bool,
}

pub static FLAGS_continue_after_crash: rt::Global<Flag_bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_continue_after_crash() {
    *FLAGS_continue_after_crash.p() = Flag_bool::new(
        c"continue_after_crash".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_b30a(FLAGS_help_storage_continue_after_crash.p()),
        DefaultArg_bool_b9ee(0),
    );
}

pub static FLAGS_help_storage_continue_after_crash: rt::Const<FixedCharArray_507> = rt::Const::new(FixedCharArray_507 { value: rt::chars(b"Controls the fuzzing and corpus replaying behavior when a crashing input is found. If set to false (default), the test execution will stop upon finding the first crashing input, and the test fails. If set to true, the execution will log any crash inputs found and continue until reaching the time limit or manually stopped. The fuzz test will pass at the end, regardless of the crashing inputs found, unless there is a setup failure. Note that reproducer tests are not affected - they always fail on crash.") });

pub static FLAGS_nocontinue_after_crash: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nocontinue_after_crash() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_bool_1);
        FlagRegistrar_bool_1::ctor(
            &raw mut t_1,
            FLAGS_continue_after_crash.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForreplay_crash_attempts {
    pub value: usize,
}

pub static FLAGS_help_storage_replay_crash_attempts: rt::Const<FixedCharArray_59> = rt::Const::new(FixedCharArray_59 {
    value: rt::chars(b"The number of attempts to replay a crash before giving up."),
});

pub static FLAGS_noreplay_crash_attempts: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_noreplay_crash_attempts() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_usize_1);
        FlagRegistrar_usize_1::ctor(
            &raw mut t_1,
            FLAGS_replay_crash_attempts.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_replay_crash_attempts: rt::Global<Flag_usize> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_replay_crash_attempts() {
    *FLAGS_replay_crash_attempts.p() = Flag_usize::new(
        c"replay_crash_attempts".as_ptr(),
        c"size_t".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_60cb(FLAGS_help_storage_replay_crash_attempts.p()),
        DefaultArg_usize_14fb(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForunguided {
    pub value: bool,
}

pub static FLAGS_help_storage_unguided: rt::Const<FixedCharArray_153> = rt::Const::new(FixedCharArray_153 { value: rt::chars(b"If used together with --fuzz or --fuzz_for, carries out fuzzing without coverage guidance. When used with --fuzz_for, regular tests also run by default.") });

pub static FLAGS_nounguided: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nounguided() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_bool_1);
        FlagRegistrar_bool_1::ctor(
            &raw mut t_1,
            FLAGS_unguided.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

pub static FLAGS_unguided: rt::Global<Flag_bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_unguided() {
    *FLAGS_unguided.p() = Flag_bool::new(
        c"unguided".as_ptr(),
        c"bool".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_AbslFlagHelpGenForunguided_153(FLAGS_help_storage_unguided.p()),
        DefaultArg_bool_dc5d(0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternal_centipede_command {
    pub value: optional_string,
}

impl rt::Destroy for AbslFlagDefaultGenForinternal_centipede_command {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForinternal_centipede_command) {
        AbslFlagDefaultGenForinternal_centipede_command::dtor(this)
    }
}

impl AbslFlagDefaultGenForinternal_centipede_command {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t_4, optional_string);
            rt::temp!(t_2, Self);
            let p_1 = absl_flag_default_loc as *mut optional_string;
            let v_3 = t_2.p();
            *t_4.p() = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            InitDefaultValue_optional_string(&raw mut (*v_3).value, t_4.live());
            optional_string::__Cr_ctor_optional_string_ref_861b4(p_1, &raw mut (*t_2.live()).value);
            p_1
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_string::dtor(&raw mut (*this).value); }
}

pub static FLAGS_help_storage_internal_centipede_command: rt::Const<FixedCharArray_115> = rt::Const::new(FixedCharArray_115 { value: rt::chars(b"If set, run the Centipede command in separate processes as the fuzzing engine. This flag is for internal use only.") });

pub static FLAGS_internal_centipede_command: rt::Global<Flag_optional_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_internal_centipede_command() {
    Flag_optional_string::ctor(
        FLAGS_internal_centipede_command.p(),
        c"internal_centipede_command".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_9b71(FLAGS_help_storage_internal_centipede_command.p()),
        DefaultArg_optional_string_6ea2(0),
    );
}

pub static FLAGS_nointernal_centipede_command: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nointernal_centipede_command() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_optional_string_1);
        FlagRegistrar_optional_string_1::ctor(
            &raw mut t_1,
            FLAGS_internal_centipede_command.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        t_1.to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternal_override_fuzz_test {
    pub value: optional_string,
}

impl rt::Destroy for AbslFlagDefaultGenForinternal_override_fuzz_test {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForinternal_override_fuzz_test) {
        AbslFlagDefaultGenForinternal_override_fuzz_test::dtor(this)
    }
}

impl AbslFlagDefaultGenForinternal_override_fuzz_test {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t_4, optional_string);
            rt::temp!(t_2, Self);
            let p_1 = absl_flag_default_loc as *mut optional_string;
            let v_3 = t_2.p();
            *t_4.p() = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            InitDefaultValue_optional_string(&raw mut (*v_3).value, t_4.live());
            optional_string::__Cr_ctor_optional_string_ref_861b4(p_1, &raw mut (*t_2.live()).value);
            p_1
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_string::dtor(&raw mut (*this).value); }
}

pub static FLAGS_help_storage_internal_override_fuzz_test: rt::Const<FixedCharArray_125> = rt::Const::new(FixedCharArray_125 { value: rt::chars(b"Internal-only flag - do not use directly. If set, only perform operations for the exact fuzz test regardless of other flags.") });

pub static FLAGS_internal_override_fuzz_test: rt::Global<Flag_optional_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_internal_override_fuzz_test() {
    Flag_optional_string::ctor(
        FLAGS_internal_override_fuzz_test.p(),
        c"internal_override_fuzz_test".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_7999(FLAGS_help_storage_internal_override_fuzz_test.p()),
        DefaultArg_optional_string_9047(0),
    );
}

pub static FLAGS_nointernal_override_fuzz_test: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nointernal_override_fuzz_test() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_optional_string_1);
        FlagRegistrar_optional_string_1::ctor(
            &raw mut t_1,
            FLAGS_internal_override_fuzz_test.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        FlagRegistrar_optional_string_1::OnUpdate(&raw mut t_1, Lambda_229::to_fn(&Lambda_229 { _empty: 0 }))
            .to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_229 {
    pub _empty: u8,
}

impl Lambda_229 {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_1, optional_string);
            rt::temp!(t_2, LogMessageFatal);
            GetFlag_optional_string(t_1.p(), FLAGS_internal_override_fuzz_test.p());
            if !(!__optional_storage_base_string::__Cr_has_value_const_df46b(
                &raw const (*t_1.live()).base.base.base.base.base,
            ) || !getenv(c"CENTIPEDE_RUNNER_FLAGS".as_ptr()).is_null())
            {
                ctor_i8_ptr_i32_i8_ptr(t_2.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(), 233, c"!absl::GetFlag(FLAGS_internal_override_fuzz_test) .has_value() || std::getenv(\"CENTIPEDE_RUNNER_FLAGS\") != nullptr".as_ptr());
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_52(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"must not set --internal_override_fuzz_test directly".as_ptr() as *const [i8; 52],
                ));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternal_override_total_time_limit {
    pub value: Duration,
}

impl AbslFlagDefaultGenForinternal_override_total_time_limit {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        rt::new_at(
            absl_flag_default_loc as *mut Duration,
            Self { value: InitDefaultValue_Duration(InfiniteDuration()) }.value,
        );
    }
}

pub static FLAGS_help_storage_internal_override_total_time_limit: rt::Const<FixedCharArray_185> = rt::Const::new(FixedCharArray_185 { value: rt::chars(b"Internal-only flag - do not use directly. If --internal_override_fuzz_test is set, override the time limit set by --fuzz_for / --replay_corpus_for with --time_budget_type set to total.") });

pub static FLAGS_internal_override_total_time_limit: rt::Global<Flag_Duration> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_internal_override_total_time_limit() {
    *FLAGS_internal_override_total_time_limit.p() = Flag_Duration::new(
        c"internal_override_total_time_limit".as_ptr(),
        c"absl::Duration".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_51ef(FLAGS_help_storage_internal_override_total_time_limit.p()),
        DefaultArg_Duration_a4c7(0),
    );
}

pub static FLAGS_nointernal_override_total_time_limit: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nointernal_override_total_time_limit() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_Duration_1);
        FlagRegistrar_Duration_1::ctor(
            &raw mut t_1,
            FLAGS_internal_override_total_time_limit.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        FlagRegistrar_Duration_1::OnUpdate(&raw mut t_1, Lambda_245::to_fn(&Lambda_245 { _empty: 0 }))
            .to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_245 {
    pub _empty: u8,
}

impl Lambda_245 {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(op_eq_Duration(GetFlag_Duration(FLAGS_internal_override_total_time_limit.p()), InfiniteDuration())
                || !getenv(c"CENTIPEDE_RUNNER_FLAGS".as_ptr()).is_null())
            {
                ctor_i8_ptr_i32_i8_ptr(t_1.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(), 249, c"absl::GetFlag(FLAGS_internal_override_total_time_limit) == absl::InfiniteDuration() || std::getenv(\"CENTIPEDE_RUNNER_FLAGS\") != nullptr".as_ptr());
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_59(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"must not set --internal_override_total_time_limit directly".as_ptr() as *const [i8; 59],
                ));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbslFlagDefaultGenForinternal_crashing_input_to_reproduce {
    pub value: optional_string,
}

impl rt::Destroy for AbslFlagDefaultGenForinternal_crashing_input_to_reproduce {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbslFlagDefaultGenForinternal_crashing_input_to_reproduce) {
        AbslFlagDefaultGenForinternal_crashing_input_to_reproduce::dtor(this)
    }
}

impl AbslFlagDefaultGenForinternal_crashing_input_to_reproduce {
    #[inline]
    pub unsafe fn Gen(absl_flag_default_loc: *mut rt::c_void) {
        {
            rt::temp!(t_4, optional_string);
            rt::temp!(t_2, Self);
            let p_1 = absl_flag_default_loc as *mut optional_string;
            let v_3 = t_2.p();
            *t_4.p() = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            InitDefaultValue_optional_string(&raw mut (*v_3).value, t_4.live());
            optional_string::__Cr_ctor_optional_string_ref_861b4(p_1, &raw mut (*t_2.live()).value);
            p_1
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_string::dtor(&raw mut (*this).value); }
}

pub static FLAGS_help_storage_internal_crashing_input_to_reproduce: rt::Const<FixedCharArray_161> = rt::Const::new(FixedCharArray_161 { value: rt::chars(b"Internal-only flag - do not use directly. If both this and --internal_override_fuzz_test are set, replay the input in the corpus database with the specified ID.") });

pub static FLAGS_internal_crashing_input_to_reproduce: rt::Global<Flag_optional_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_internal_crashing_input_to_reproduce() {
    Flag_optional_string::ctor(
        FLAGS_internal_crashing_input_to_reproduce.p(),
        c"internal_crashing_input_to_reproduce".as_ptr(),
        c"std::optional<std::string>".as_ptr(),
        c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        HelpArg_b9f7(FLAGS_help_storage_internal_crashing_input_to_reproduce.p()),
        DefaultArg_optional_string_d29e(0),
    );
}

pub static FLAGS_nointernal_crashing_input_to_reproduce: rt::Global<FlagRegistrarEmpty> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_nointernal_crashing_input_to_reproduce() {
    _ = {
        let mut t_1 = rt::room!(FlagRegistrar_optional_string_1);
        FlagRegistrar_optional_string_1::ctor(
            &raw mut t_1,
            FLAGS_internal_crashing_input_to_reproduce.p(),
            c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
        );
        FlagRegistrar_optional_string_1::OnUpdate(&raw mut t_1, Lambda_260::to_fn(&Lambda_260 { _empty: 0 }))
            .to_FlagRegistrarEmpty()
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_260 {
    pub _empty: u8,
}

impl Lambda_260 {
    #[inline]
    pub unsafe fn __invoke() { Self::call(std::ptr::null::<Self>()); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn()> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_1, optional_string);
            rt::temp!(t_2, LogMessageFatal);
            GetFlag_optional_string(t_1.p(), FLAGS_internal_crashing_input_to_reproduce.p());
            if !(!__optional_storage_base_string::__Cr_has_value_const_df46b(
                &raw const (*t_1.live()).base.base.base.base.base,
            ) || !getenv(c"CENTIPEDE_RUNNER_FLAGS".as_ptr()).is_null())
            {
                ctor_i8_ptr_i32_i8_ptr(t_2.p(), c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(), 264, c"!absl::GetFlag(FLAGS_internal_crashing_input_to_reproduce) .has_value() || std::getenv(\"CENTIPEDE_RUNNER_FLAGS\") != nullptr".as_ptr());
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_61(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"must not set --internal_crashing_input_to_reproduce directly".as_ptr() as *const [i8; 61],
                ));
            }
        }
    }
}

pub unsafe fn ListRegisteredTests(ret: *mut vector_string) {
    *ret = vector_string::__Cr_new_5aa64();
    let _result = rt::guard(ret);
    ForEachTest(absl_FunctionRef_fn_ff192::absl_new_Lambda_void_Lambda_ref_111_5a65b(
        &mut ListRegisteredTests_Lambda { result: ret },
    ));
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListRegisteredTests_Lambda {
    pub result: *mut vector_string,
}

impl ListRegisteredTests_Lambda {
    #[inline]
    pub unsafe fn call_FuzzTest(this: *const Self, test: *const FuzzTest) {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1((*this).result, {
                FuzzTest::full_name(t_1.p(), test);
                t_1.live()
            });
        }
    }
}

pub unsafe fn GetMatchingFuzzTestOrExit(ret: *mut string, name: string_view) {
    let mut partial_name = rt::room!(string);
    string::ctor_string_view_0(&raw mut partial_name, name, rt::zeroed!(allocator_i8));
    let _partial_name = rt::guard(&raw mut partial_name);
    let mut full_names = rt::room!(vector_string);
    ListRegisteredTests(&raw mut full_names);
    let _full_names = rt::guard(&raw mut full_names);
    let mut matches = vector_const_string_ptr::new();
    let _matches = rt::guard(&raw mut matches);
    for full_name in rt::each(
        vector_string::__Cr_begin_const_912fb(&raw const full_names).__i_,
        vector_string::__Cr_end_const_a4519(&raw const full_names).__i_,
    ) {
        if StrContains_string_view(string::to_string_view(full_name), string::to_string_view(&raw const partial_name)) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(full_name, &raw const partial_name) {
                // In case of an exact match, we end the search and use it. This is to
                // handle the case when we want to select `MySuite.MyTest`, but the
                // binary has both `MySuite.MyTest` and `MySuite.MyTestX`.
                string::__Cr_ctor_string_ref_366d5(ret, full_name);
                return;
            } else {
                vector_const_string_ptr::push_back(&raw mut matches, &mut { full_name });
            }
        }
    }
    if vector_const_string_ptr::empty(&raw const matches) {
        FPrintF_string(
            *stderr.p(),
            &FormatSpecTemplate_524292::new(c"\n\nNo FUZZ_TEST matches the name: %s\n\n".as_ptr()),
            &raw const partial_name,
        );
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"Valid tests:\n".as_ptr()));
        for full_name in rt::each(
            vector_string::__Cr_begin_const_912fb(&raw const full_names).__i_,
            vector_string::__Cr_end_const_a4519(&raw const full_names).__i_,
        ) {
            FPrintF_string(*stderr.p(), &FormatSpecTemplate_524292::new(c" %s\n".as_ptr()), full_name);
        }
        exit(1);
    } else if vector_const_string_ptr::size(&raw const matches) > 1 {
        FPrintF_string(
            *stderr.p(),
            &FormatSpecTemplate_524292::new(c"\n\nMultiple FUZZ_TESTs match the name: %s\n\n".as_ptr()),
            &raw const partial_name,
        );
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"Please select one. Matching tests:\n".as_ptr()));
        for full_name in rt::values(
            vector_const_string_ptr::begin(&raw mut matches).__i_,
            vector_const_string_ptr::end(&raw mut matches).__i_,
        ) {
            FPrintF_string(*stderr.p(), &FormatSpecTemplate_524292::new(c" %s\n".as_ptr()), full_name);
        }
        exit(1);
    }
    string::__Cr_ctor_string_ref_366d5(ret, *vector_const_string_ptr::op_index(&raw mut matches, 0));
}

pub unsafe fn GetFuzzingTime() -> optional_Duration {
    let mut fuzz_time_limit = GetFlag_Duration(FLAGS_fuzz_for.p());
    if op_le(fuzz_time_limit, ZeroDuration()) {
        fuzz_time_limit = InfiniteDuration();
    }
    if {
        rt::temp!(t_1, string);
        op_eq_i8_char_traits_i8_1(
            *kUnspecified.p(),
            string::to_string_view({
                GetFlag_string(t_1.p(), FLAGS_fuzz.p());
                t_1.live()
            }),
        ) && op_eq_Duration(fuzz_time_limit, InfiniteDuration())
    } {
        return optional_Duration::new(nullopt);
    }
    optional_Duration::new_Duration_0(fuzz_time_limit)
}

pub unsafe fn GetReplayCorpusTime() -> optional_Duration {
    let mut replay_corpus_time_limit = GetFlag_Duration(FLAGS_replay_corpus_for.p());
    if {
        rt::temp!(t_1, string);
        op_eq_i8_char_traits_i8_1(
            *kUnspecified.p(),
            string::to_string_view({
                GetFlag_string(t_1.p(), FLAGS_replay_corpus.p());
                t_1.live()
            }),
        ) && op_le(replay_corpus_time_limit, ZeroDuration())
    } {
        return optional_Duration::new(nullopt);
    }
    if {
        rt::temp!(t_2, string);
        !op_eq_i8_char_traits_i8_1(
            *kUnspecified.p(),
            string::to_string_view({
                GetFlag_string(t_2.p(), FLAGS_replay_corpus.p());
                t_2.live()
            }),
        ) && op_le(replay_corpus_time_limit, ZeroDuration())
    } {
        replay_corpus_time_limit = InfiniteDuration();
    }
    optional_Duration::new_Duration_0(replay_corpus_time_limit)
}

pub unsafe fn GetDefaultUpdateCorpusDatabase() -> bool {
    let mut test_to_fuzz = rt::room!(string);
    GetFlag_string(&raw mut test_to_fuzz, FLAGS_fuzz.p());
    let _test_to_fuzz = rt::guard(&raw mut test_to_fuzz);
    let is_fuzzing: bool =
        !op_eq_i8_char_traits_i8_1(*kUnspecified.p(), string::to_string_view(&raw const test_to_fuzz))
            || GetFuzzingTime().base.base.base.base.base.has_value();
    is_fuzzing && !GetReplayCorpusTime().base.base.base.base.base.has_value()
}

pub unsafe fn CreateConfigurationsFromFlags(ret: *mut Configuration, binary_identifier: string_view) {
    let reproduce_findings_as_separate_tests = GetFlag_bool(FLAGS_reproduce_findings_as_separate_tests.p());
    let fuzzing_time_limit = GetFuzzingTime();
    let replay_corpus_time_limit = GetReplayCorpusTime();
    let mut override_fuzz_test = rt::room!(optional_string);
    GetFlag_optional_string(&raw mut override_fuzz_test, FLAGS_internal_override_fuzz_test.p());
    let _override_fuzz_test = rt::guard(&raw mut override_fuzz_test);
    let replay_coverage_inputs: bool = fuzzing_time_limit.base.base.base.base.base.has_value()
        || replay_corpus_time_limit.base.base.base.base.base.has_value();
    let update_corpus_database = optional_bool::value_or_bool(
        &mut GetFlag_optional_bool(FLAGS_update_corpus_database.p()),
        &mut GetDefaultUpdateCorpusDatabase(),
    );
    let time_limit: Duration = if __optional_storage_base_string::__Cr_has_value_const_df46b(
        &raw const override_fuzz_test.base.base.base.base.base,
    ) {
        GetFlag_Duration(FLAGS_internal_override_total_time_limit.p())
    } else if fuzzing_time_limit.base.base.base.base.base.has_value() {
        *optional_Duration::op_deref(&raw const fuzzing_time_limit)
    } else if replay_corpus_time_limit.base.base.base.base.base.has_value() {
        *optional_Duration::op_deref(&raw const replay_corpus_time_limit)
    } else {
        ZeroDuration()
    };
    let time_budget_type: TimeBudgetType = if __optional_storage_base_string::__Cr_has_value_const_df46b(
        &raw const override_fuzz_test.base.base.base.base.base,
    ) {
        time_budget_type::kTotal
    } else {
        GetFlag_TimeBudgetType(FLAGS_time_budget_type.p())
    };
    let jobs = GetFlag_optional_usize(FLAGS_jobs.p());
    {
        rt::temp!(t_1, LogMessageFatal);
        if !(!jobs.base.base.base.base.base.__Cr_has_value_const_914d6()
            || *optional_usize::__Cr_op_deref_const_fee27(&raw const jobs) > 0)
        {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
                376,
                c"!jobs.has_value() || *jobs > 0".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_19(
                op_shl_string_view(
                    LogMessage::op_shl_17(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"If specified, --".as_ptr() as *const [i8; 17],
                    ),
                    Flag_optional_usize::Name(FLAGS_jobs.p()),
                ),
                c" must be positive.".as_ptr() as *const [i8; 19],
            ));
        }
    }
    let mut num_jobs = optional_usize::value_or_i32(&raw const jobs, &mut 0);
    let max_jobs_env = getenv(c"FUZZTEST_MAX_JOBS".as_ptr()) as *const i8;
    if !max_jobs_env.is_null() {
        let mut max_jobs: usize = 0;
        if SimpleAtoi_usize(string_view::__Cr_new_i8_ptr_1bb49(max_jobs_env), &raw mut max_jobs) && max_jobs > 0 {
            if num_jobs > max_jobs {
                num_jobs = max_jobs;
            }
        } else {
            FPrintF(
                *stderr.p(),
                &FormatSpecTemplate::new(
                    c"[!] Failed to parse FUZZTEST_MAX_JOBS as a positive integer - will not limit jobs.\n".as_ptr(),
                ),
            );
        }
    }
    let mut corpus_database = rt::room!(string);
    GetFlag_string(&raw mut corpus_database, FLAGS_corpus_database.p());
    let _corpus_database = rt::guard(&raw mut corpus_database);
    if StartsWith(
        string::to_string_view(&raw const corpus_database),
        string_view { __data_: c"~/".as_ptr(), __size_: 2 },
    ) {
        let home = getenv(c"HOME".as_ptr()) as *const i8;
        if !home.is_null() && *home.add(0) != 0 {
            string::replace(&raw mut corpus_database, 0, 1, home);
        }
    }
    if !string::empty(&raw const corpus_database)
        && *string::op_index(&raw mut corpus_database, 0) as u8 != b'/'
        && !getenv(c"TEST_SRCDIR".as_ptr()).is_null()
    {
        {
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                t_2.p(),
                {
                    t_3 = AlphaNum::new(getenv(c"TEST_SRCDIR".as_ptr()));
                    &raw const t_3
                },
                {
                    t_4 = AlphaNum::new(c"/".as_ptr());
                    &raw const t_4
                },
                {
                    t_5 = AlphaNum::new_allocator_i8(&raw const corpus_database);
                    &raw const t_5
                },
            );
            string::__Cr_op_assign_string_ref_7549b(&raw mut corpus_database, t_2.live())
        };
    }
    string::__Cr_ctor_string_ref_366d5(&raw mut (*ret).corpus_database, &raw const corpus_database);
    string::ctor_0(&raw mut (*ret).stats_root, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    string::ctor_0(&raw mut (*ret).workdir_root, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    string::ctor_string_view_0(&raw mut (*ret).binary_identifier, binary_identifier, rt::zeroed!(allocator_i8));
    ListRegisteredTests(&raw mut (*ret).fuzz_tests);
    ListRegisteredTests(&raw mut (*ret).fuzz_tests_in_current_shard);
    (*ret).continue_after_crash = GetFlag_bool(FLAGS_continue_after_crash.p());
    (*ret).reproduce_findings_as_separate_tests = reproduce_findings_as_separate_tests;
    (*ret).replay_coverage_inputs = replay_coverage_inputs;
    (*ret).only_replay = replay_corpus_time_limit.base.base.base.base.base.has_value();
    (*ret).update_corpus_database = update_corpus_database;
    (*ret).replay_in_single_process = false;
    GetFlag_optional_string(&raw mut (*ret).execution_id, FLAGS_execution_id.p());
    (*ret).print_subprocess_log = GetFlag_bool(FLAGS_print_subprocess_log.p());
    (*ret).subprocess_cleanup_timeout = GetFlag_Duration(FLAGS_subprocess_cleanup_timeout.p());
    (*ret).stack_limit = GetFlag_usize(FLAGS_stack_limit_kb.p()).wrapping_mul(1024);
    (*ret).rss_limit = GetFlag_usize(FLAGS_rss_limit_mb.p()).wrapping_mul(1024).wrapping_mul(1024);
    (*ret).time_limit_per_input = GetFlag_Duration(FLAGS_time_limit_per_input.p());
    (*ret).time_limit = time_limit;
    (*ret).time_budget_type = time_budget_type;
    (*ret).jobs = num_jobs;
    GetFlag_optional_string(&raw mut (*ret).centipede_command, FLAGS_internal_centipede_command.p());
    GetFlag_optional_string(
        &raw mut (*ret).crashing_input_to_reproduce,
        FLAGS_internal_crashing_input_to_reproduce.p(),
    );
    (*ret).replay_crash_attempts = GetFlag_usize(FLAGS_replay_crash_attempts.p());
    (*ret).reproduction_command_template = optional_string::__Cr_new_8fc27();
    __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_5058e(
        &raw mut (*ret).preprocess_crash_reproducing,
        Configuration_Lambda { _empty: 0 },
    );
}

pub unsafe fn RunSpecifiedFuzzTest(name: string_view, binary_id: string_view) {
    let mut matching_fuzz_test = rt::room!(string);
    GetMatchingFuzzTestOrExit(&raw mut matching_fuzz_test, name);
    let _matching_fuzz_test = rt::guard(&raw mut matching_fuzz_test);
    rt::large!(configuration, Configuration);
    CreateConfigurationsFromFlags(
        configuration,
        string_view::new_i8_ptr_usize(binary_id.__Cr_data_const_6cc5d(), binary_id.__Cr_size_const_ed89c()),
    );
    let _configuration = rt::guard(configuration);
    ForEachTest(absl_FunctionRef_fn_ff192::absl_new_Lambda_void_Lambda_ref_111_fd621(
        &mut RunSpecifiedFuzzTest_Lambda { matching_fuzz_test: &raw const matching_fuzz_test, configuration },
    ));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSpecifiedFuzzTest_Lambda {
    pub matching_fuzz_test: *const string,
    pub configuration: *mut Configuration,
}

impl RunSpecifiedFuzzTest_Lambda {
    #[inline]
    pub unsafe fn call_FuzzTest(this: *const Self, test: *mut FuzzTest) {
        // TODO(b/301965259): Properly initialize the configuration.
        if {
            rt::temp!(t_1, string);
            FuzzTest::full_name(t_1.p(), test);
            op_eq_i8_char_traits_i8_allocator_i8_string_ref(t_1.live(), (*this).matching_fuzz_test)
        } {
            {
                rt::temp!(t_3, unique_ptr_FuzzTestFuzzer);
                *t_3.p() = FuzzTest::make(test);
                let this_2 = (*t_3.live()).op_arrow();
                exit(FuzzTestFuzzerImpl::RunInFuzzingMode(
                    this_2 as *mut FuzzTestFuzzerImpl,
                    std::ptr::null_mut::<i32>(),
                    std::ptr::null_mut::<*mut *mut i8>(),
                    (*this).configuration,
                ) as i32)
            }
        }
    }
}

pub unsafe fn InitFuzzTest(argc: *mut i32, argv: *mut *mut *mut i8, binary_id: string_view) {
    let runtime: *mut Runtime = Runtime::instance();
    let is_listing = GetFlag_bool(FLAGS_list_fuzz_tests.p());
    if is_listing {
        {
            let mut range_1 = rt::room!(vector_string);
            ListRegisteredTests(&raw mut range_1);
            let ___range2 = rt::guard(&raw mut range_1);
            for name in rt::each(
                vector_string::__Cr_begin_03773(&raw mut range_1).__i_,
                vector_string::__Cr_end_a9b74(&raw mut range_1).__i_,
            ) {
                op_shl_char_traits_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"[*] Fuzz test: ".as_ptr()),
                        name,
                    ),
                    b'\n' as i8,
                );
            }
        }
        ostream::__Cr_op_shl_fn_54236(cout.p(), Some(flush_i8_char_traits_i8));
        exit(0);
    }
    let fuzzing_time_limit = GetFuzzingTime();
    let replay_corpus_time_limit = GetReplayCorpusTime();
    {
        rt::temp!(t_1, LogMessageFatal);
        if !(!fuzzing_time_limit.to_bool() || !replay_corpus_time_limit.to_bool()) {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/init_fuzztest.cc".as_ptr(),
                461,
                c"!fuzzing_time_limit || !replay_corpus_time_limit".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_63(
                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                c"Cannot run in fuzzing and corpus replay mode at the same time.".as_ptr() as *const [i8; 63],
            ));
        }
    }
    let mut test_to_fuzz = rt::room!(string);
    GetFlag_string(&raw mut test_to_fuzz, FLAGS_fuzz.p());
    let _test_to_fuzz = rt::guard(&raw mut test_to_fuzz);
    let mut test_to_replay_corpus = rt::room!(string);
    GetFlag_string(&raw mut test_to_replay_corpus, FLAGS_replay_corpus.p());
    let _test_to_replay_corpus = rt::guard(&raw mut test_to_replay_corpus);
    let mut specified_test = rt::room!(optional_string);
    InitFuzzTest_Lambda::call(&raw mut specified_test, &InitFuzzTest_Lambda { _empty: 0 });
    let _specified_test = rt::guard(&raw mut specified_test);
    if __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const specified_test.base.base.base.base.base) {
        let mut matching_fuzz_test = rt::room!(string);
        GetMatchingFuzzTestOrExit(
            &raw mut matching_fuzz_test,
            string::to_string_view(optional_string::__Cr_op_deref_const_87e88(&raw const specified_test)),
        );
        let _matching_fuzz_test = rt::guard(&raw mut matching_fuzz_test);
        string::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_filter.p(), &raw const matching_fuzz_test);
    }
    let mut derived_binary_id = rt::room!(string);
    if binary_id.__Cr_empty_const_13357() {
        string::ctor_string_view_0(
            &raw mut derived_binary_id,
            Basename(string_view::__Cr_new_i8_ptr_1bb49(**argv.add(0))),
            rt::zeroed!(allocator_i8),
        );
    } else {
        string::ctor_string_view_0(&raw mut derived_binary_id, binary_id, rt::zeroed!(allocator_i8));
    }
    let _derived_binary_id = rt::guard(&raw mut derived_binary_id);
    let mut reproduction_command_template = optional_string::__Cr_new_8fc27();
    let _reproduction_command_template = rt::guard(&raw mut reproduction_command_template);
    rt::large!(configuration, Configuration);
    CreateConfigurationsFromFlags(configuration, string::to_string_view(&raw const derived_binary_id));
    let _configuration = rt::guard(configuration);
    optional_string::__Cr_op_assign_optional_string_ref_d1428(
        &raw mut (*configuration).reproduction_command_template,
        &raw const reproduction_command_template,
    );
    RegisterFuzzTestsAsGoogleTests(argc, argv, configuration);
    let is_fuzzing_or_replaying: bool = fuzzing_time_limit.to_bool() || replay_corpus_time_limit.to_bool();
    if is_fuzzing_or_replaying
        && !__optional_storage_base_string::__Cr_has_value_const_df46b(
            &raw const specified_test.base.base.base.base.base,
        )
    {
        let mut fuzz_tests = rt::room!(flat_hash_set_string_46e1);
        flat_hash_set_string_46e1::ctor(
            &raw mut fuzz_tests,
            vector_string::__Cr_begin_03773(&raw mut (*configuration).fuzz_tests),
            vector_string::__Cr_end_a9b74(&raw mut (*configuration).fuzz_tests),
            0,
            rt::zeroed!(StringHash),
            rt::zeroed!(StringEq),
            rt::zeroed!(allocator_string),
        );
        let _fuzz_tests = rt::guard(&raw mut fuzz_tests);
        let mut non_fuzz_tests = vector_string::__Cr_new_5aa64();
        let _non_fuzz_tests = rt::guard(&raw mut non_fuzz_tests);
        {
            let mut range_2 = rt::room!(vector_const_TestInfo_ptr);
            GetRegisteredTests(&raw mut range_2);
            let ___range2_2 = rt::guard(&raw mut range_2);
            for test in rt::values(
                vector_const_TestInfo_ptr::begin(&raw mut range_2).__i_,
                vector_const_TestInfo_ptr::end(&raw mut range_2).__i_,
            ) {
                let mut test_name = rt::room!(string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                    &raw mut test_name,
                    &AlphaNum::new(TestInfo::test_suite_name(test)),
                    &AlphaNum::new(c".".as_ptr()),
                    &AlphaNum::new(TestInfo::name(test)),
                );
                let _test_name = rt::guard(&raw mut test_name);
                if !raw_hash_set_FlatHashSetPolicy_string::contains_string(
                    &raw const fuzz_tests.base,
                    &raw const test_name,
                ) {
                    vector_string::__Cr_push_back_string_ref_ccded(&raw mut non_fuzz_tests, &raw const test_name);
                }
            }
        }
        if !vector_string::__Cr_empty_const_18faa(&raw const non_fuzz_tests) {
            // Run only the fuzz tests, and not the unit tests.
            // TODO: b/340232436 -- This is needed because we currently rely on a fuzz
            // test being the first test to run so that Centipede can get the
            // serialized configuration from the binary.
            let mut filter = rt::room!(string);
            {
                rt::temp!(t_2, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                    &raw mut filter,
                    &AlphaNum::new_allocator_i8(FLAGS_gtest_filter.p()),
                    &AlphaNum::new(if StrContains(string::to_string_view(FLAGS_gtest_filter.p()), b'-' as i8) {
                        c":".as_ptr() as *const [i8; 2]
                    } else {
                        c"-".as_ptr() as *const [i8; 2]
                    } as *const i8),
                    &AlphaNum::new_allocator_i8({
                        StrJoin_vector_string(
                            t_2.p(),
                            &raw const non_fuzz_tests,
                            string_view { __data_: c":".as_ptr(), __size_: 1 },
                        );
                        t_2.live()
                    }),
                );
            }
            let _filter = rt::guard(&raw mut filter);
            string::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_filter.p(), &raw const filter);
        }
    }
    // TODO(b/307513669): Use the Configuration class instead of Runtime.
    if !GetFlag_bool(FLAGS_unguided.p()) && fuzzing_time_limit.base.base.base.base.base.has_value() {
        Runtime::SetRunMode(runtime, run_mode::kFuzz);
    } else {
        Runtime::SetRunMode(runtime, run_mode::kUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitFuzzTest_Lambda {
    pub _empty: u8,
}

impl InitFuzzTest_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut optional_string, this: *const Self) {
        {
            GetFlag_optional_string(ret, FLAGS_internal_override_fuzz_test.p());
            let _internal_selected_test = rt::guard(ret);
            if __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*ret).base.base.base.base.base) {
                _internal_selected_test.forget();
                return;
            }
        }
        {
            let mut test_to_fuzz = rt::room!(string);
            GetFlag_string(&raw mut test_to_fuzz, FLAGS_fuzz.p());
            let _test_to_fuzz = rt::guard(&raw mut test_to_fuzz);
            if !op_eq_i8_char_traits_i8_1(*kUnspecified.p(), string::to_string_view(&raw const test_to_fuzz)) {
                optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, &raw mut test_to_fuzz);
                return;
            }
        }
        {
            let mut test_to_replay_corpus = rt::room!(string);
            GetFlag_string(&raw mut test_to_replay_corpus, FLAGS_replay_corpus.p());
            let _test_to_replay_corpus = rt::guard(&raw mut test_to_replay_corpus);
            if !op_eq_i8_char_traits_i8_1(*kUnspecified.p(), string::to_string_view(&raw const test_to_replay_corpus)) {
                optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, &raw mut test_to_replay_corpus);
                return;
            }
        }
        *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
    }
}

pub unsafe fn ParseAbslFlags(argc: i32, argv: *mut *mut i8) {
    let mut positional_args = vector_i8_ptr::new();
    let _positional_args = rt::guard(&raw mut positional_args);
    let mut unrecognized_flags = vector_UnrecognizedFlag::new();
    let _unrecognized_flags = rt::guard(&raw mut unrecognized_flags);
    ParseAbseilFlagsOnly(argc, argv, &raw mut positional_args, &raw mut unrecognized_flags);
}
