// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_command.cc

use crate::experimental::redline::base::file_util::RedlineDataDir;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::commands::selftest_checker::Checker;
use crate::experimental::redline::commands::selftest_selection::{RunNodeKindChecks, RunPresetChecks, RunSelectionChecks};
use crate::experimental::redline::copies::lib::__algorithm::any_of::any_of_const_i8_ptr_ptr_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::count::count___wrap_iter_string_ptr_i8_array;
use crate::experimental::redline::copies::lib::__algorithm::find::{find___wrap_iter_u32_ptr_u32, find_d0eb};
use crate::experimental::redline::copies::lib::__algorithm::set_intersection::set_intersection_8470;
use crate::experimental::redline::copies::lib::__memory::shared_ptr::op_eq_const_Program_const_Program;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{SelectionConfig, SelectorRegistry};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::corpus::feature_weights::{FeatureWeights, FeatureWeights_Params};
use crate::experimental::redline::d8::cov::{
    Header, MaxEdges, Region, kHeaderSize, kMagic, kMaxBuildIdSize, kMaxRegions, kVersion, mode, region_kind,
};
use crate::experimental::redline::engine::config::FuzzConfig;
use crate::experimental::redline::engine::crash::{CrashSignature, MakeReprlBundle};
use crate::experimental::redline::engine::d8_flags::{
    CombineD8Flags, D8FlagProfile, EffectiveTargetGuidedChance, ParseD8FlagProfile, RandomD8Flags, SanitizeD8Flags,
    d8_flag_profile,
};
use crate::experimental::redline::engine::fuzzer::Fuzzer;
use crate::experimental::redline::engine::shared_coverage::SharedCoverage;
use crate::experimental::redline::exec::coverage::{CoverageMap, CoverageMap_Watch, coverage_map_feature_kind};
use crate::experimental::redline::exec::execution::{Execution, OutcomeName, outcome};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunner_Result_};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::minimizer::minimizer::{MinimizationResult, Minimizer, MinimizerOptions};
use crate::imports::{__errno_location, close, mmap, munmap, pwrite, shm_open, strcmp, strerror, strtoll};
use crate::lib::__algorithm::find::find___wrap_iter_string_ptr;
use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_8eaa9};
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b};
use crate::lib::__math::abs::abs_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_CoverageMap, unique_ptr_FeatureWeights, unique_ptr_ScriptRunner,
    unique_ptr_Selector_const_Program,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair};
use crate::lib::__vector::comparison::op_eq_string_allocator_string;
use crate::lib::__vector::vector::{vector_BigO, vector_pair_u32_f64, vector_pair_u32_u32, vector_string};
use crate::lib::initializer_list::{
    initializer_list, initializer_list_pair_u32_f64, initializer_list_pair_u32_u32, initializer_list_pair_u32_u8,
};
use crate::lib::set::{set_string, set_u32};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;

// "redline selftest": end-to-end checks of the execution layer against a
// real target. Modeled on Fuzzilli's startup tests, extended with the
// behaviours the fuzzer relies on (timeouts, respawning, output capture,
// coverage evaluation and edge determinism). Prints one PASS/FAIL line per
// check and exits non-zero if any check failed.

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"selftest".as_ptr());

pub unsafe fn Describe(ret: *mut basic_string<i8>, e: *const Execution) {
    StringPrintf(
        ret,
        c"%s (exit code %d, signal %d, %.1f ms)".as_ptr(),
        rt::va!(OutcomeName((*e).outcome), (*e).exit_code, (*e).signal, (*e).exec_time_us as f64 / 1000.0),
    );
}

/// Runs `script` and returns false on infrastructure failure (reported as
/// a failed check).
pub unsafe fn RunOrFail(
    checker: *mut Checker,
    runner: *mut ScriptRunner,
    name: *const i8,
    script: *const basic_string<i8>,
    result: *mut ScriptRunner_Result_,
) -> bool {
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if !ScriptRunner::Run(runner, <basic_string<i8>>::to_string_view(script), result, error) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"execution failed: ".as_ptr(), error);
            Checker::Check(checker, name, false, t_1.live());
        }
        return false;
    }
    true
}

/// experimental/redline/testdata, found from the location of the binary, or
/// empty. Look for testdata/selection so we do not pick up unrelated
/// out/<dir>/testdata directories created by other build targets.
pub unsafe fn DefaultTestdataDir(ret: *mut basic_string<i8>) {
    rt::local!(selection, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"testdata/selection".as_ptr(), rt::zeroed!(allocator<i8>));
        RedlineDataDir(selection, t_1.live());
    }
    let _selection = rt::guard(selection);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(selection) {
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
            ret,
            selection,
            0,
            <basic_string<i8>>::rfind(selection, b'/' as i8, usize::MAX),
        );
        return;
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c"testdata".as_ptr(), rt::zeroed!(allocator<i8>));
        RedlineDataDir(ret, t_2.live());
    }
}

/// Offline: the profiles of the random d8 flags. The Turbolev profile must not
/// draw the flags that only Maglev reads, and the Maglev profile must not draw
/// the Turbolev and Turboshaft flags.
pub unsafe fn RunD8FlagProfileChecks(checker: *mut Checker) {
    // Returns the first flag of 500 draws that starts with one of `prefixes`
    // and is not in `allowed`.
    let draws_any = RunD8FlagProfileChecks_Lambda_87 { _empty: 0 };
    let mut parsed = d8_flag_profile::kMaglev;
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        Checker::Check(
            checker,
            c"random flags: the profile names parse".as_ptr(),
            ParseD8FlagProfile(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"turbolev".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw mut parsed,
            ) && parsed == d8_flag_profile::kTurbolev
                && ParseD8FlagProfile(
                    {
                        <basic_string<i8>>::ctor_0(t_2.p(), c"maglev".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw mut parsed,
                )
                && parsed == d8_flag_profile::kMaglev
                && !ParseD8FlagProfile(
                    {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"turbofan".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw mut parsed,
                ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
        );
    }
    // Turbolev builds its graph with the Maglev graph builder, so it also reads
    // the Maglev assertions and the allowed --no-maglev- flags. Only Turbolev
    // reads --maglev-range-analysis.
    let mut maglev_only = rt::room!(basic_string<i8>);
    RunD8FlagProfileChecks_Lambda_87::call(
        &raw mut maglev_only,
        &raw const draws_any,
        d8_flag_profile::kTurbolev,
        initializer_list::<*const i8> {
            __begin_: &[
                c"--maglev-future".as_ptr(),
                c"--maglev-non-eager".as_ptr(),
                c"--max-maglev".as_ptr(),
                c"--optimize-on-next-call-optimizes-to-maglev".as_ptr(),
                c"--no-maglev-".as_ptr(),
                c"--maglev-as-top-tier".as_ptr(),
                c"--maglev-inline-api-calls".as_ptr(),
            ] as *const [*const i8; 7] as *const *const i8,
            __size_: 7,
        },
        initializer_list::<*const i8> {
            __begin_: &[
                c"--no-maglev-inlining".as_ptr(),
                c"--no-maglev-poly-calls".as_ptr(),
                c"--no-maglev-escape-analysis".as_ptr(),
                c"--no-maglev-optimistic-peeled-loops".as_ptr(),
                c"--no-maglev-truncation".as_ptr(),
                c"--no-maglev-cse".as_ptr(),
                c"--no-maglev-range-analysis".as_ptr(),
            ] as *const [*const i8; 7] as *const *const i8,
            __size_: 7,
        },
    );
    let _maglev_only = rt::guard(&raw mut maglev_only);
    Checker::Check(
        checker,
        c"random flags: the turbolev profile draws no Maglev-only flag".as_ptr(),
        <basic_string<i8>>::__Cr_empty_const_672c8(&raw const maglev_only),
        &raw const maglev_only,
    );
    let turbolev_has_maglev_assert: bool = {
        let mut t_7 = rt::room!([*const i8; 1]);
        let mut t_8 = rt::room!([*const i8; 1]);
        rt::temp!(t_5, basic_string<i8>);
        let mut t_9 = rt::room!([*const i8; 1]);
        rt::temp!(t_6, basic_string<i8>);
        RunD8FlagProfileChecks_Lambda_87::call(
            t_5.p(),
            &raw const draws_any,
            d8_flag_profile::kTurbolev,
            initializer_list::<*const i8> {
                __begin_: {
                    t_7 = [c"--maglev-assert".as_ptr()];
                    &raw const t_7
                } as *const *const i8,
                __size_: 1,
            },
            initializer_list::<*const i8> {
                __begin_: {
                    t_8 = [c"--maglev-assert-types".as_ptr()];
                    &raw const t_8
                } as *const *const i8,
                __size_: 1,
            },
        );
        !<basic_string<i8>>::__Cr_empty_const_672c8(t_5.live())
            && !<basic_string<i8>>::__Cr_empty_const_672c8({
                RunD8FlagProfileChecks_Lambda_87::call(
                    t_6.p(),
                    &raw const draws_any,
                    d8_flag_profile::kTurbolev,
                    initializer_list::<*const i8> {
                        __begin_: {
                            t_9 = [c"--maglev-assert-types".as_ptr()];
                            &raw const t_9
                        } as *const *const i8,
                        __size_: 1,
                    },
                    initializer_list::<*const i8>::new(),
                );
                t_6.live()
            })
    };
    {
        rt::temp!(t_10, basic_string<i8>);
        Checker::Check(
            checker,
            c"random flags: the turbolev profile draws Maglev assertions".as_ptr(),
            turbolev_has_maglev_assert,
            {
                <basic_string<i8>>::ctor_0(t_10.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            },
        );
    }
    let mut turbolev_only = rt::room!(basic_string<i8>);
    RunD8FlagProfileChecks_Lambda_87::call(
        &raw mut turbolev_only,
        &raw const draws_any,
        d8_flag_profile::kMaglev,
        initializer_list::<*const i8> {
            __begin_: &[
                c"--no-turbolev".as_ptr(),
                c"--no-turboshaft".as_ptr(),
                c"--turboshaft-".as_ptr(),
                c"--verify-turboshaft".as_ptr(),
                c"--maglev-range-verification".as_ptr(),
                c"--always-osr-from-maglev".as_ptr(),
                c"--no-additive-safe-int-feedback".as_ptr(),
                c"--max-inlined-bytecode-size".as_ptr(),
                c"--no-maglev-range-analysis".as_ptr(),
                c"--no-turbo-".as_ptr(),
                c"--turbo-".as_ptr(),
                c"--optimize-maglev-optimizes-to-turbofan".as_ptr(),
                c"--stress-concurrent-inlining".as_ptr(),
                c"--concurrent-recompilation-".as_ptr(),
            ] as *const [*const i8; 14] as *const *const i8,
            __size_: 14,
        },
        initializer_list::<*const i8>::new(),
    );
    let _turbolev_only = rt::guard(&raw mut turbolev_only);
    Checker::Check(
        checker,
        c"random flags: the maglev profile draws no Turbolev flag".as_ptr(),
        <basic_string<i8>>::__Cr_empty_const_672c8(&raw const turbolev_only),
        &raw const turbolev_only,
    );
    // The rules of the draw. A draw names each flag at most once. A flag that
    // needs another flag comes only with that flag. The cumulative inlining
    // limit is not smaller than the limit for one function.
    let name_of = RunD8FlagProfileChecks_Lambda_150 { _empty: 0 };
    let value_of = RunD8FlagProfileChecks_Lambda_153 { _empty: 0 };
    rt::local!(bad_draw, basic_string<i8>);
    <basic_string<i8>>::ctor(bad_draw);
    let _bad_draw = rt::guard(bad_draw);
    {
        let mut t_11 = rt::room!([D8FlagProfile; 2]);
        *(&raw mut t_11 as *mut D8FlagProfile) = d8_flag_profile::kMaglev;
        *(&raw mut t_11 as *mut D8FlagProfile).add(1) = d8_flag_profile::kTurbolev;
        let range_1 = initializer_list::<i32> { __begin_: &raw mut t_11 as *const D8FlagProfile, __size_: 2 };
        for profile in rt::values(range_1.begin(), range_1.end()) {
            let mut rng = Random::new(11);
            let mut i: i32 = 0;
            while i < 500 && <basic_string<i8>>::__Cr_empty_const_672c8(bad_draw) {
                {
                    rt::local!(flags, vector_string);
                    RandomD8Flags(flags, &raw mut rng, profile, &rt::scoped(vector_string::new()).0);
                    let _flags = rt::guard(flags);
                    rt::local!(names, set_string);
                    set_string::ctor(names);
                    let _names = rt::guard(names);
                    let mut size: isize = -1;
                    let mut chaos = false;
                    for flag in rt::each(vector_string::begin(flags).__i_, vector_string::end(flags).__i_) {
                        let mut name = rt::room!(basic_string<i8>);
                        RunD8FlagProfileChecks_Lambda_150::call(&raw mut name, &raw const name_of, flag);
                        let _name = rt::guard(&raw mut name);
                        if !set_string::__Cr_insert_string_ref_b454c(names, &raw const name).second {
                            {
                                rt::temp!(t_12, basic_string<i8>);
                                op_add_i8_char_traits_i8_allocator_i8(t_12.p(), c"two ".as_ptr(), &raw const name);
                                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(bad_draw, t_12.live());
                            }
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            &raw const name,
                            c"--max-inlined-bytecode-size".as_ptr(),
                        ) {
                            size = RunD8FlagProfileChecks_Lambda_153::call(&raw const value_of, flag);
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            &raw const name,
                            c"--max-inlined-bytecode-size-cumulative".as_ptr(),
                        ) && (size < 0
                            || RunD8FlagProfileChecks_Lambda_153::call(&raw const value_of, flag) < size)
                        {
                            {
                                rt::temp!(t_13, basic_string<i8>);
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_13.p(),
                                    flag,
                                    c" without a smaller --max-inlined-bytecode-size".as_ptr(),
                                );
                                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(bad_draw, t_13.live());
                            }
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            &raw const name,
                            c"--scavenger-chaos-mode".as_ptr(),
                        ) {
                            chaos = true;
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            &raw const name,
                            c"--scavenger-chaos-mode-threshold".as_ptr(),
                        ) && !chaos
                        {
                            {
                                rt::temp!(t_14, basic_string<i8>);
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_14.p(),
                                    flag,
                                    c" without --scavenger-chaos-mode".as_ptr(),
                                );
                                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(bad_draw, t_14.live());
                            }
                        }
                    }
                    if <basic_string<i8>>::__Cr_empty_const_672c8(bad_draw) {
                        if {
                            rt::temp!(t_15, basic_string<i8>);
                            rt::temp!(t_16, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_15.p(),
                                c"--verify-bytecode-full".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            set_string::count_string_ref(names, t_15.live()) > 0
                                && set_string::count_string_ref(names, {
                                    <basic_string<i8>>::ctor_0(
                                        t_16.p(),
                                        c"--verify-bytecode-light".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_16.live()
                                }) > 0
                        } {
                            <basic_string<i8>>::op_assign_i8_ptr(
                                bad_draw,
                                c"both --verify-bytecode-full and --verify-bytecode-light".as_ptr(),
                            );
                        } else if {
                            rt::temp!(t_17, basic_string<i8>);
                            rt::temp!(t_18, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_17.p(),
                                c"--no-sparkplug".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            set_string::count_string_ref(names, t_17.live()) > 0
                                && set_string::count_string_ref(names, {
                                    <basic_string<i8>>::ctor_0(
                                        t_18.p(),
                                        c"--always-sparkplug".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_18.live()
                                }) > 0
                        } {
                            <basic_string<i8>>::op_assign_i8_ptr(
                                bad_draw,
                                c"both --no-sparkplug and --always-sparkplug".as_ptr(),
                            );
                        } else if {
                            rt::temp!(t_19, basic_string<i8>);
                            rt::temp!(t_20, basic_string<i8>);
                            rt::temp!(t_21, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_19.p(),
                                c"--assert-types".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            set_string::count_string_ref(names, t_19.live()) > 0
                                && (set_string::count_string_ref(names, {
                                    <basic_string<i8>>::ctor_0(
                                        t_20.p(),
                                        c"--stress-concurrent-inlining".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_20.live()
                                }) > 0
                                    || set_string::count_string_ref(names, {
                                        <basic_string<i8>>::ctor_0(
                                            t_21.p(),
                                            c"--stress-concurrent-inlining-attach-code".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_21.live()
                                    }) > 0)
                        } {
                            <basic_string<i8>>::op_assign_i8_ptr(
                                bad_draw,
                                c"--assert-types with --stress-concurrent-inlining".as_ptr(),
                            );
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
    Checker::Check(
        checker,
        c"random flags: a draw names each flag once, with the flags it needs".as_ptr(),
        <basic_string<i8>>::__Cr_empty_const_672c8(bad_draw),
        bad_draw,
    );
    // --single-threaded and --assert-types stop the extra jobs of
    // --stress-concurrent-inlining.
    let registry = TunableRegistry::Instance();
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let set = TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.single_threaded".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    ) && TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.stress_concurrent_inlining".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    ) && TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.stress_concurrent_inlining_attach_code".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    );
    let mut concurrent = rt::room!(basic_string<i8>);
    if set {
        RunD8FlagProfileChecks_Lambda_87::call(
            &raw mut concurrent,
            &raw const draws_any,
            d8_flag_profile::kTurbolev,
            initializer_list::<*const i8> {
                __begin_: &[c"--stress-concurrent-inlining".as_ptr()] as *const [*const i8; 1] as *const *const i8,
                __size_: 1,
            },
            initializer_list::<*const i8>::new(),
        );
    } else {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut concurrent, error);
    }
    let _concurrent = rt::guard(&raw mut concurrent);
    TunableRegistry::Reset(registry);
    Checker::Check(
        checker,
        c"random flags: --single-threaded comes without --stress-concurrent-inlining".as_ptr(),
        set && <basic_string<i8>>::__Cr_empty_const_672c8(&raw const concurrent),
        &raw const concurrent,
    );
    let set_assert = TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.assert_types".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    ) && TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.stress_concurrent_inlining".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    ) && TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.stress_concurrent_inlining_attach_code".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    );
    let mut assert_concurrent = rt::room!(basic_string<i8>);
    if set_assert {
        RunD8FlagProfileChecks_Lambda_87::call(
            &raw mut assert_concurrent,
            &raw const draws_any,
            d8_flag_profile::kTurbolev,
            initializer_list::<*const i8> {
                __begin_: &[c"--stress-concurrent-inlining".as_ptr()] as *const [*const i8; 1] as *const *const i8,
                __size_: 1,
            },
            initializer_list::<*const i8>::new(),
        );
    } else {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut assert_concurrent, error);
    }
    let _assert_concurrent = rt::guard(&raw mut assert_concurrent);
    TunableRegistry::Reset(registry);
    Checker::Check(
        checker,
        c"random flags: --assert-types comes without --stress-concurrent-inlining".as_ptr(),
        set_assert && <basic_string<i8>>::__Cr_empty_const_672c8(&raw const assert_concurrent),
        &raw const assert_concurrent,
    );
    // A fixed --single-threaded or --assert-types also removes the
    // --stress-concurrent-inlining flags. Without a fixed flag, the same
    // tunables give these flags in each draw.
    let fixed_draws = RunD8FlagProfileChecks_Lambda_235 { _empty: 0 };
    let set_concurrent = TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.stress_concurrent_inlining".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    ) && TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.stress_concurrent_inlining_attach_code".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    );
    let no_fixed = RunD8FlagProfileChecks_Lambda_235::call(&raw const fixed_draws, &rt::scoped(vector_string::new()).0);
    let fixed_st: i32 = {
        rt::temp!(t_23, [basic_string<i8>; 1]);
        rt::temp!(t_22, vector_string);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_22.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    <basic_string<i8>>::ctor_0(
                        t_23.p() as *mut basic_string<i8>,
                        c"--single-threaded".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_23.live()
                } as *const basic_string<i8>,
                __size_: 1,
            },
        );
        RunD8FlagProfileChecks_Lambda_235::call(&raw const fixed_draws, t_22.live())
    };
    let fixed_assert: i32 = {
        rt::temp!(t_26, [basic_string<i8>; 1]);
        rt::temp!(t_25, vector_string);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_25.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    <basic_string<i8>>::ctor_0(
                        t_26.p() as *mut basic_string<i8>,
                        c"--assert-types".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_26.live()
                } as *const basic_string<i8>,
                __size_: 1,
            },
        );
        RunD8FlagProfileChecks_Lambda_235::call(&raw const fixed_draws, t_25.live())
    };
    TunableRegistry::Reset(registry);
    {
        rt::temp!(t_28, basic_string<i8>);
        Checker::Check(
            checker,
            c"random flags: a fixed --single-threaded or --assert-types removes --stress-concurrent-inlining".as_ptr(),
            set_concurrent && no_fixed == 100 && fixed_st == 0 && fixed_assert == 0,
            {
                StringPrintf(
                    t_28.p(),
                    c"no fixed flag %d, --single-threaded %d, --assert-types %d".as_ptr(),
                    rt::va!(no_fixed, fixed_st, fixed_assert),
                );
                t_28.live()
            },
        );
    }
    // --maglev-as-top-tier turns off Turbofan and Turbolev, and turns on Maglev.
    // Like Fuzzilli, the Maglev profile draws it only with a fixed
    // --no-turbofan. A fixed or drawn --turbofan, --turbolev or --no-maglev
    // removes it.
    let top_tier_draws = RunD8FlagProfileChecks_Lambda_267 { _empty: 0 };
    let sanitized_has_top_tier = RunD8FlagProfileChecks_Lambda_280 { _empty: 0 };
    let set_top_tier = TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags.maglev_as_top_tier".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        1.0,
        error,
    );
    let top_no_fixed =
        RunD8FlagProfileChecks_Lambda_267::call(&raw const top_tier_draws, &rt::scoped(vector_string::new()).0);
    let top_no_turbofan: i32 = {
        rt::temp!(t_30, [basic_string<i8>; 1]);
        rt::temp!(t_29, vector_string);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_29.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    <basic_string<i8>>::ctor_0(
                        t_30.p() as *mut basic_string<i8>,
                        c"--no-turbofan".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_30.live()
                } as *const basic_string<i8>,
                __size_: 1,
            },
        );
        RunD8FlagProfileChecks_Lambda_267::call(&raw const top_tier_draws, t_29.live())
    };
    let top_turbolev: i32 = {
        rt::temp!(t_33, [basic_string<i8>; 2]);
        rt::temp!(t_32, vector_string);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_32.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_34 = t_33.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_34, c"--no-turbofan".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_34.add(1), c"--turbolev".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_33.live()
                } as *const basic_string<i8>,
                __size_: 2,
            },
        );
        RunD8FlagProfileChecks_Lambda_267::call(&raw const top_tier_draws, t_32.live())
    };
    let top_no_maglev: i32 = {
        rt::temp!(t_36, [basic_string<i8>; 2]);
        rt::temp!(t_35, vector_string);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_35.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_37 = t_36.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_37, c"--no-turbofan".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_37.add(1), c"--no-maglev".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_36.live()
                } as *const basic_string<i8>,
                __size_: 2,
            },
        );
        RunD8FlagProfileChecks_Lambda_267::call(&raw const top_tier_draws, t_35.live())
    };
    let top_disabled: i32 = {
        rt::temp!(t_39, [basic_string<i8>; 2]);
        rt::temp!(t_38, vector_string);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_38.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_40 = t_39.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_40, c"--no-turbofan".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(
                        a_40.add(1),
                        c"--disable-optimizing-compilers".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_39.live()
                } as *const basic_string<i8>,
                __size_: 2,
            },
        );
        RunD8FlagProfileChecks_Lambda_267::call(&raw const top_tier_draws, t_38.live())
    };
    TunableRegistry::Reset(registry);
    let drawn_removed =
        !RunD8FlagProfileChecks_Lambda_280::call(&raw const sanitized_has_top_tier, c"--turbofan".as_ptr())
            && !RunD8FlagProfileChecks_Lambda_280::call(&raw const sanitized_has_top_tier, c"--turbolev".as_ptr())
            && !RunD8FlagProfileChecks_Lambda_280::call(&raw const sanitized_has_top_tier, c"--no-maglev".as_ptr())
            && RunD8FlagProfileChecks_Lambda_280::call(&raw const sanitized_has_top_tier, c"--no-turbofan".as_ptr());
    {
        rt::temp!(t_41, basic_string<i8>);
        Checker::Check(
            checker,
            c"random flags: --maglev-as-top-tier needs --no-turbofan and no clash".as_ptr(),
            set_top_tier
                && top_no_fixed == 0
                && top_no_turbofan == 100
                && top_turbolev == 0
                && top_no_maglev == 0
                && top_disabled == 0
                && drawn_removed,
            {
                StringPrintf(t_41.p(), c"no fixed flag %d, --no-turbofan %d, --turbolev %d, --no-maglev %d, --disable-optimizing-compilers %d, drawn %d".as_ptr(), rt::va!(top_no_fixed, top_no_turbofan, top_turbolev, top_no_maglev, top_disabled, if drawn_removed { 1i32 } else { 0i32 }));
                t_41.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunD8FlagProfileChecks_Lambda_87 {
    pub _empty: u8,
}

impl RunD8FlagProfileChecks_Lambda_87 {
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        profile: D8FlagProfile,
        prefixes: initializer_list<*const i8>,
        allowed: initializer_list<*const i8>,
    ) {
        let mut rng = Random::new(7);
        <basic_string<i8>>::ctor(ret);
        let _found = rt::guard(ret);
        let mut i: i32 = 0;
        while i < 500 && <basic_string<i8>>::__Cr_empty_const_672c8(ret) {
            {
                rt::local!(range_1, vector_string);
                RandomD8Flags(range_1, &raw mut rng, profile, &rt::scoped(vector_string::new()).0);
                let _range_1 = rt::guard(range_1);
                for flag in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
                    if any_of_const_i8_ptr_ptr_Lambda(
                        allowed.begin(),
                        allowed.end(),
                        RunD8FlagProfileChecks_Lambda_call_Lambda { flag: flag },
                    ) {
                        continue;
                    }
                    for prefix in rt::values(prefixes.begin(), prefixes.end()) {
                        if <basic_string<i8>>::rfind_i8_ptr_usize_const(flag, prefix, 0) == 0 {
                            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(ret, flag);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        core::mem::forget(_found);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunD8FlagProfileChecks_Lambda_call_Lambda {
    pub flag: *const basic_string<i8>,
}

impl RunD8FlagProfileChecks_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8((*this).flag, name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunD8FlagProfileChecks_Lambda_150 {
    pub _empty: u8,
}

impl RunD8FlagProfileChecks_Lambda_150 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, flag: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
            ret,
            flag,
            0,
            <basic_string<i8>>::find(flag, b'=' as i8, 0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunD8FlagProfileChecks_Lambda_153 {
    pub _empty: u8,
}

impl RunD8FlagProfileChecks_Lambda_153 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> isize {
        let eq = <basic_string<i8>>::find(flag, b'=' as i8, 0);
        (if eq == usize::MAX {
            -1i64
        } else {
            strtoll(
                <basic_string<i8>>::__Cr_c_str_const_e0295(flag).add(eq).add(1),
                std::ptr::null_mut::<*mut i8>(),
                10,
            )
        }) as isize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunD8FlagProfileChecks_Lambda_235 {
    pub _empty: u8,
}

impl RunD8FlagProfileChecks_Lambda_235 {
    #[inline]
    pub unsafe fn call(this: *const Self, fixed: *const vector_string) -> i32 {
        let mut rng = Random::new(19);
        let mut with_concurrent: i32 = 0;
        for _ in 0..100i32 {
            {
                rt::local!(range_1, vector_string);
                RandomD8Flags(range_1, &raw mut rng, d8_flag_profile::kTurbolev, fixed);
                let _range_1 = rt::guard(range_1);
                for flag in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
                    if <basic_string<i8>>::rfind_i8_ptr_usize_const(flag, c"--stress-concurrent-inlining".as_ptr(), 0)
                        == 0
                    {
                        with_concurrent = with_concurrent.wrapping_add(1);
                        break;
                    }
                }
            }
        }
        with_concurrent
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunD8FlagProfileChecks_Lambda_267 {
    pub _empty: u8,
}

impl RunD8FlagProfileChecks_Lambda_267 {
    #[inline]
    pub unsafe fn call(this: *const Self, fixed: *const vector_string) -> i32 {
        let mut rng = Random::new(23);
        let mut with_top_tier: i32 = 0;
        for _ in 0..100i32 {
            rt::local!(flags, vector_string);
            RandomD8Flags(flags, &raw mut rng, d8_flag_profile::kMaglev, fixed);
            let _flags = rt::guard(flags);
            if !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(
                find_d0eb(
                    vector_string::begin_const(flags),
                    vector_string::end_const(flags),
                    c"--maglev-as-top-tier".as_ptr() as *const [i8; 21],
                ),
                vector_string::end_const(flags),
            ) {
                with_top_tier = with_top_tier.wrapping_add(1);
            }
        }
        with_top_tier
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunD8FlagProfileChecks_Lambda_280 {
    pub _empty: u8,
}

impl RunD8FlagProfileChecks_Lambda_280 {
    #[inline]
    pub unsafe fn call(this: *const Self, other: *const i8) -> bool {
        rt::local!(flags, vector_string);
        {
            rt::temp!(t_1, [basic_string<i8>; 2]);
            let a_2 = t_1.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_2, c"--maglev-as-top-tier".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(1), other, rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                flags,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 2 },
            );
        }
        let _flags = rt::guard(flags);
        SanitizeD8Flags(flags, &rt::scoped(vector_string::new()).0);
        !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<21>(
                vector_string::begin(flags),
                vector_string::end(flags),
                c"--maglev-as-top-tier".as_ptr() as *const [i8; 21],
            ),
            vector_string::end(flags),
        )
    }
}

/// Offline: crash signatures. A recursion that overflows the stack must get
/// the same signature wherever the stack ran out; other crashes keep their
/// first frames.
pub unsafe fn RunCrashSignatureChecks(checker: *mut Checker) {
    let mut frame = RunCrashSignatureChecks_Lambda_314 { _empty: 0 };
    let trace = RunCrashSignatureChecks_Lambda_317 { frame: &raw mut frame };
    rt::local!(a, CrashSignature);
    {
        rt::temp!(t_1, basic_string<i8>);
        RunCrashSignatureChecks_Lambda_317::call(t_1.p(), &raw const trace, c"_ZN2v88internal4Top1Ev".as_ptr(), 57);
        CrashSignature::FromOutput(a, 11, 0, t_1.live());
    }
    let _a = rt::guard(a);
    rt::local!(b, CrashSignature);
    {
        rt::temp!(t_2, basic_string<i8>);
        RunCrashSignatureChecks_Lambda_317::call(t_2.p(), &raw const trace, c"_ZN2v88internal4Top2Ev".as_ptr(), 55);
        CrashSignature::FromOutput(b, 11, 0, t_2.live());
    }
    let _b = rt::guard(b);
    {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        Checker::Check(
            checker,
            c"crash signature: a stack overflow does not depend on the faulting frame".as_ptr(),
            CrashSignature::op_eq(a, b),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_3.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_4.p(),
                            &raw const (*a).text,
                            c" vs ".as_ptr(),
                        );
                        t_4.live()
                    },
                    &raw const (*b).text,
                );
                t_3.live()
            },
        );
    }
    Checker::Check(
        checker,
        c"crash signature: a stack overflow names its recursion".as_ptr(),
        op_eq_i8_char_traits_i8_allocator_i8(
            &raw const (*a).text,
            c"sig11 SEGV_MAPERR stack-overflow v8::internal::Bar | v8::internal::Baz | v8::internal::Foo".as_ptr(),
        ),
        &raw const (*a).text,
    );
    rt::local!(c, CrashSignature);
    {
        rt::temp!(t_5, basic_string<i8>);
        RunCrashSignatureChecks_Lambda_317::call(t_5.p(), &raw const trace, c"_ZN2v88internal4Top1Ev".as_ptr(), 2);
        CrashSignature::FromOutput(c, 11, 0, t_5.live());
    }
    let _c = rt::guard(c);
    Checker::Check(
        checker,
        c"crash signature: other crashes keep their first three frames".as_ptr(),
        op_eq_i8_char_traits_i8_allocator_i8(
            &raw const (*c).text,
            c"sig11 SEGV_MAPERR v8::internal::Top1 < v8::internal::Foo < v8::internal::Bar".as_ptr(),
        ),
        &raw const (*c).text,
    );
    rt::local!(d, CrashSignature);
    {
        rt::temp!(t_6, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_6.p(), c"abort: CSA_DCHECK failed: Torque assert 'Is<A>(o)' failed [src/builtins/cast.tq:1025] [gen/torque-generated/src/builtins/regexp-test-tq-csa.cc:174]\n\nStacktrace:\n".as_ptr(), rt::zeroed!(allocator<i8>));
        CrashSignature::FromOutput(d, 5, 0, t_6.live());
    }
    let _d = rt::guard(d);
    Checker::Check(
        checker,
        c"crash signature: a failed CSA_DCHECK names its builtin and message".as_ptr(),
        op_eq_i8_char_traits_i8_allocator_i8(
            &raw const (*d).text,
            c"csa regexp-test-tq-csa.cc:174 Torque assert 'Is<A>(o)' failed".as_ptr(),
        ),
        &raw const (*d).text,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCrashSignatureChecks_Lambda_314 {
    pub _empty: u8,
}

impl RunCrashSignatureChecks_Lambda_314 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, mangled: *const i8) {
        StringPrintf(ret, c"./d8(%s+0x10)[0x5555]\n".as_ptr(), rt::va!(mangled));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCrashSignatureChecks_Lambda_317 {
    pub frame: *mut RunCrashSignatureChecks_Lambda_314,
}

impl RunCrashSignatureChecks_Lambda_317 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, top: *const i8, depth: i32) {
        rt::local!(text, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            text,
            c"Received signal 11 SEGV_MAPERR 7ffd00000ff8\n\n".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _text = rt::guard(text);
        <basic_string<i8>>::op_add_assign_i8_ptr(
            text,
            c"==== C stack trace ===============================\n\n".as_ptr(),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            RunCrashSignatureChecks_Lambda_314::call(t_1.p(), (*this).frame, top);
            <basic_string<i8>>::op_add_assign_string_ref(text, t_1.live());
        }
        let mut cycle: [*const i8; 3] =
            [c"_ZN2v88internal3FooEv".as_ptr(), c"_ZN2v88internal3BarEv".as_ptr(), c"_ZN2v88internal3BazEv".as_ptr()];
        for i in 0..depth {
            {
                rt::temp!(t_2, basic_string<i8>);
                RunCrashSignatureChecks_Lambda_314::call(
                    t_2.p(),
                    (*this).frame,
                    *(&raw mut cycle as *mut *const i8).offset((i % 3) as isize),
                );
                <basic_string<i8>>::op_add_assign_string_ref(text, t_2.live());
            }
        }
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, text, c"[end of stack trace]\n".as_ptr());
    }
}

/// Offline: the d8 bundle of a state-dependent crash (MakeReprlBundle).
pub unsafe fn RunReprlBundleChecks(checker: *mut Checker) {
    rt::local!(bundle, basic_string<i8>);
    <basic_string<i8>>::ctor(bundle);
    let _bundle = rt::guard(bundle);
    let ok: bool = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_2, vector_string);
        <basic_string<i8>>::ctor_0(t_1.p(), c"// header\n//\n".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeReprlBundle(
            t_1.live(),
            {
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_4 = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(a_4, c"let x = 1;".as_ptr(), rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::ctor_0(
                                a_4.add(1),
                                c"let x = 2;\n".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                t_2.live()
            },
            bundle,
        )
    };
    Checker::Check(
        checker,
        c"bundle: one script part for each script, in order".as_ptr(),
        ok && op_eq_i8_char_traits_i8_allocator_i8(
            bundle,
            c"// header\n//\n// JS_BUNDLE_SCRIPT\nlet x = 1;\n// JS_BUNDLE_SCRIPT\nlet x = 2;\n".as_ptr(),
        ),
        bundle,
    );
    {
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_7, [basic_string<i8>; 1]);
        rt::temp!(t_6, vector_string);
        rt::temp!(t_9, basic_string<i8>);
        Checker::Check(
            checker,
            c"bundle: a script with the marker prefix is refused".as_ptr(),
            !MakeReprlBundle(
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_6.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                <basic_string<i8>>::ctor_0(
                                    t_7.p() as *mut basic_string<i8>,
                                    c"s = '// JS_BUNDLE_MODULE:a.mjs';".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_7.live()
                            } as *const basic_string<i8>,
                            __size_: 1,
                        },
                    );
                    t_6.live()
                },
                bundle,
            ),
            {
                <basic_string<i8>>::ctor_0(t_9.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_9.live()
            },
        );
    }
    {
        rt::temp!(t_10, basic_string<i8>);
        rt::temp!(t_12, [basic_string<i8>; 1]);
        rt::temp!(t_11, vector_string);
        rt::temp!(t_14, basic_string<i8>);
        Checker::Check(
            checker,
            c"bundle: a header line that is not a comment is refused".as_ptr(),
            !MakeReprlBundle(
                {
                    <basic_string<i8>>::ctor_0(t_10.p(), c"// a\nvar b;\n".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_10.live()
                },
                {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_11.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                <basic_string<i8>>::ctor_0(
                                    t_12.p() as *mut basic_string<i8>,
                                    c"1;".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_12.live()
                            } as *const basic_string<i8>,
                            __size_: 1,
                        },
                    );
                    t_11.live()
                },
                bundle,
            ),
            {
                <basic_string<i8>>::ctor_0(t_14.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_14.live()
            },
        );
    }
}

/// Offline: the coverage header (experimental/redline/d8/cov.h) on synthetic
/// shared memory.
pub unsafe fn RunCoverageHeaderChecks(checker: *mut Checker) {
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let mut map = CoverageMap::Create(9998, error);
    let _map = rt::guard(&raw mut map);
    if !Checker::Check(
        checker,
        c"coverage header: create a coverage map".as_ptr(),
        !op_eq::<CoverageMap, __Cr_default_delete_b7b17<CoverageMap>>(map, std::ptr::null_mut::<rt::c_void>()),
        error,
    ) {
        return;
    }
    let fd = shm_open(<basic_string<i8>>::__Cr_c_str_const_e0295(CoverageMap::shm_name(map.op_arrow())), 2, 0);
    let mapping: *mut rt::c_void = if fd < 0 {
        usize::MAX as *mut rt::c_void
    } else {
        mmap(std::ptr::null_mut::<rt::c_void>(), CoverageMap::kShmSize, 1 | 2, 1, fd, 0)
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != usize::MAX as *mut rt::c_void;
    if {
        rt::temp!(t_1, basic_string<i8>);
        !Checker::Check(checker, c"coverage header: map the shared memory".as_ptr(), mapped, {
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                if mapped { rt::EMPTY.as_ptr() } else { strerror(*__errno_location()) },
                rt::zeroed!(allocator<i8>),
            );
            t_1.live()
        })
    } {
        return;
    }
    let shm = mapping as *mut u8;
    // A target with inline-bool-flag, 80 code edges and 10 builtins blocks
    // writes this header.
    let mut header = Header {
        magic: 0,
        version: 0,
        header_size: 0,
        shm_size: 0,
        mode: 0,
        bits_per_edge: 0,
        num_edges: 0,
        max_edges: 0,
        flags: 0,
        num_regions: 0,
        build_id_size: 0,
        reserved: 0,
        build_id: [0; kMaxBuildIdSize as usize],
        regions: [Region { kind: 0, first: 0, count: 0 }; kMaxRegions as usize],
    };
    header.magic = kMagic;
    header.version = kVersion;
    header.header_size = kHeaderSize;
    header.shm_size = CoverageMap::kShmSize as u32;
    header.mode = mode::kInlineBoolFlag;
    header.bits_per_edge = 1;
    header.num_edges = 90;
    header.max_edges = MaxEdges(header.shm_size as usize, 1);
    header.num_regions = 2;
    header.regions[0] = Region { kind: region_kind::kCode, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::kBuiltins, first: 81, count: 10 };
    header.build_id_size = 2;
    header.build_id[0] = 0xab;
    header.build_id[1] = 1;
    memcpy(shm as *mut rt::c_void, &raw mut header as *const rt::c_void, size_of::<Header>());
    let ok = CoverageMap::FinishInitialization(map.op_arrow(), error);
    Checker::Check(checker, c"coverage header: read a valid header".as_ptr(), ok, error);
    if ok {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage header: geometry".as_ptr(),
                CoverageMap::num_edges(map.op_arrow()) == 90
                    && strcmp(CoverageMap::mode_name(map.op_arrow()), c"inline-bool-flag".as_ptr()) == 0
                    && op_eq_i8_char_traits_i8_allocator_i8(
                        {
                            CoverageMap::build_id(t_2.p(), map.op_arrow());
                            t_2.live()
                        },
                        c"ab01".as_ptr(),
                    ),
                {
                    StringPrintf(
                        t_3.p(),
                        c"%u edges, mode %s, build id %s".as_ptr(),
                        rt::va!(
                            CoverageMap::num_edges(map.op_arrow()),
                            CoverageMap::mode_name(map.op_arrow()),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                CoverageMap::build_id(t_4.p(), map.op_arrow());
                                t_4.live()
                            })
                        ),
                    );
                    t_3.live()
                },
            );
        }
        // The bitmap starts after the header.
        let bits = shm.offset(kHeaderSize as isize);
        *bits.offset((5i32 / 8) as isize) |= (1u32 << (5i32 % 8)) as u8;
        *bits.offset((85i32 / 8) as isize) |= (1u32 << (85i32 % 8)) as u8;
        rt::local!(expected, vector_BigO);
        vector_BigO::__Cr_ctor_T_494ed(
            expected,
            initializer_list::<u32> { __begin_: &[5u32, 85] as *const [u32; 2] as *const u32, __size_: 2 },
        );
        let _expected = rt::guard(expected);
        {
            rt::temp!(t_5, vector_BigO);
            rt::temp!(t_7, vector_BigO);
            rt::temp!(t_6, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage header: bits after the header".as_ptr(),
                crate::lib::__vector::comparison::op_eq::<u32>(
                    {
                        CoverageMap::CurrentEdges(t_5.p(), map.op_arrow());
                        t_5.live()
                    },
                    expected,
                ),
                {
                    StringPrintf(
                        t_6.p(),
                        c"%zu edges".as_ptr(),
                        rt::va!(vector_BigO::size({
                            CoverageMap::CurrentEdges(t_7.p(), map.op_arrow());
                            t_7.live()
                        })),
                    );
                    t_6.live()
                },
            );
        }
        // A new target process with other edges is another binary.
        let mut other = header;
        other.num_edges = 91;
        other.regions[1].count = 11;
        memcpy(shm as *mut rt::c_void, &raw mut other as *const rt::c_void, size_of::<Header>());
        rt::local!(changed, basic_string<i8>);
        <basic_string<i8>>::ctor(changed);
        let _changed = rt::guard(changed);
        Checker::Check(
            checker,
            c"coverage header: a changed header is an error".as_ptr(),
            !CoverageMap::FinishInitialization(map.op_arrow(), changed)
                && <basic_string<i8>>::find_i8_ptr_usize_const(changed, c"mixing binaries".as_ptr(), 0) != usize::MAX,
            changed,
        );
    }
    // Headers that this Redline rejects.
    let mut bad: [RunCoverageHeaderChecks_BadHeader; 4] = [
        RunCoverageHeaderChecks_BadHeader { name: c"no magic".as_ptr(), header },
        RunCoverageHeaderChecks_BadHeader { name: c"a region beyond the edges".as_ptr(), header },
        RunCoverageHeaderChecks_BadHeader { name: c"no instrumentation".as_ptr(), header },
        RunCoverageHeaderChecks_BadHeader { name: c"a wrong edge size".as_ptr(), header },
    ];
    bad[0].header.magic = 0;
    bad[1].header.regions[1].count = 11;
    bad[2].header.mode = mode::kNone;
    bad[3].header.mode = mode::kInline8bitCounters;
    for b in rt::each_in(&raw mut bad) {
        let mut fresh = CoverageMap::Create(9997, error);
        let _fresh = rt::guard(&raw mut fresh);
        if op_eq::<CoverageMap, __Cr_default_delete_b7b17<CoverageMap>>(fresh, std::ptr::null_mut::<rt::c_void>()) {
            Checker::Check(checker, c"coverage header: create a coverage map".as_ptr(), false, error);
            break;
        }
        let mut bad_fd =
            shm_open(<basic_string<i8>>::__Cr_c_str_const_e0295(CoverageMap::shm_name(fresh.op_arrow())), 2, 0);
        if bad_fd >= 0 {
            if pwrite(bad_fd, &raw const (*b).header as *const rt::c_void, size_of::<Header>(), 0)
                != size_of::<Header>() as isize
            {
                bad_fd = -1;
            }
            close(bad_fd);
        }
        rt::local!(reason, basic_string<i8>);
        <basic_string<i8>>::ctor(reason);
        let _reason = rt::guard(reason);
        {
            rt::temp!(t_8, basic_string<i8>);
            StringPrintf(t_8.p(), c"coverage header: reject %s".as_ptr(), rt::va!((*b).name));
            Checker::Check(
                checker,
                <basic_string<i8>>::__Cr_c_str_const_e0295(t_8.live()),
                bad_fd >= 0 && !CoverageMap::FinishInitialization(fresh.op_arrow(), reason),
                reason,
            );
        }
    }
    munmap(mapping, CoverageMap::kShmSize);
}

/// Headers that this Redline rejects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCoverageHeaderChecks_BadHeader {
    pub name: *const i8,
    pub header: Header,
}

/// Offline: the counters layout of the coverage (exec/coverage.h) on a
/// synthetic header, and the feature weights (corpus/feature_weights.h).
pub unsafe fn RunCoverageCounterChecks(checker: *mut Checker) {
    let mut buckets_ok = true;
    for at_1 in rt::each_in(RunCoverageCounterChecks_buckets.p()) {
        let parts = at_1;
        buckets_ok = buckets_ok && CoverageMap::Bucket((*parts)[0] as u8) == (*parts)[1];
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        Checker::Check(checker, c"coverage counters: AFL bucket table".as_ptr(), buckets_ok, {
            <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        });
    }
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let mut map = CoverageMap::Create(9999, error);
    let _map = rt::guard(&raw mut map);
    if !Checker::Check(
        checker,
        c"coverage counters: create a coverage map".as_ptr(),
        !op_eq::<CoverageMap, __Cr_default_delete_b7b17<CoverageMap>>(map, std::ptr::null_mut::<rt::c_void>()),
        error,
    ) {
        return;
    }
    // A target with 80 code edges, 10 builtins blocks and 10 optimized code
    // features writes this header.
    let fd = shm_open(<basic_string<i8>>::__Cr_c_str_const_e0295(CoverageMap::shm_name(map.op_arrow())), 2, 0);
    let mapping: *mut rt::c_void = if fd < 0 {
        usize::MAX as *mut rt::c_void
    } else {
        mmap(std::ptr::null_mut::<rt::c_void>(), CoverageMap::kShmSize, 1 | 2, 1, fd, 0)
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != usize::MAX as *mut rt::c_void;
    if {
        rt::temp!(t_2, basic_string<i8>);
        !Checker::Check(checker, c"coverage counters: map the shared memory".as_ptr(), mapped, {
            <basic_string<i8>>::ctor_0(
                t_2.p(),
                if mapped { rt::EMPTY.as_ptr() } else { strerror(*__errno_location()) },
                rt::zeroed!(allocator<i8>),
            );
            t_2.live()
        })
    } {
        return;
    }
    let shm = mapping as *mut u8;
    let mut header = Header {
        magic: 0,
        version: 0,
        header_size: 0,
        shm_size: 0,
        mode: 0,
        bits_per_edge: 0,
        num_edges: 0,
        max_edges: 0,
        flags: 0,
        num_regions: 0,
        build_id_size: 0,
        reserved: 0,
        build_id: [0; kMaxBuildIdSize as usize],
        regions: [Region { kind: 0, first: 0, count: 0 }; kMaxRegions as usize],
    };
    header.magic = kMagic;
    header.version = kVersion;
    header.header_size = kHeaderSize;
    header.shm_size = CoverageMap::kShmSize as u32;
    header.mode = mode::kInline8bitCounters;
    header.bits_per_edge = 8;
    header.num_edges = 100;
    header.max_edges = MaxEdges(header.shm_size as usize, 8);
    header.num_regions = 3;
    header.regions[0] = Region { kind: region_kind::kCode, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::kBuiltins, first: 81, count: 10 };
    header.regions[2] = Region { kind: region_kind::kOptimized, first: 91, count: 10 };
    memcpy(shm as *mut rt::c_void, &raw mut header as *const rt::c_void, size_of::<Header>());
    let mut watch = CoverageMap_Watch::new();
    let _watch = rt::guard(&raw mut watch);
    vector_BigO::__Cr_op_assign_T_fb119(
        &raw mut watch.edges,
        initializer_list::<u32> { __begin_: &[7u32, 5] as *const [u32; 2] as *const u32, __size_: 2 },
    );
    {
        rt::temp!(t_3, CoverageMap_Watch);
        CoverageMap::SetWatch(map.op_arrow(), {
            CoverageMap_Watch::ctor(t_3.p(), &raw const watch);
            t_3.live()
        });
    }
    let ok = CoverageMap::FinishInitialization(map.op_arrow(), error);
    Checker::Check(checker, c"coverage counters: read the header".as_ptr(), ok, error);
    if ok {
        {
            rt::temp!(t_4, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage counters: geometry".as_ptr(),
                CoverageMap::counters_mode(map.op_arrow())
                    && CoverageMap::real_edges(map.op_arrow()) == 100
                    && CoverageMap::counted_edges(map.op_arrow()) == 90
                    && vector_BigO::size(CoverageMap::watched(map.op_arrow())) == 12
                    && CoverageMap::num_edges(map.op_arrow()) == 100 + 12 * CoverageMap::kBuckets,
                {
                    StringPrintf(
                        t_4.p(),
                        c"features %u, counted %u, watched %zu".as_ptr(),
                        rt::va!(
                            CoverageMap::num_edges(map.op_arrow()),
                            CoverageMap::counted_edges(map.op_arrow()),
                            vector_BigO::size(CoverageMap::watched(map.op_arrow()))
                        ),
                    );
                    t_4.live()
                },
            );
        }
        let mut counters = shm.offset(kHeaderSize as isize);
        *counters.add(5) = 3;
        *counters.add(50) = 1;
        *counters.add(91) = 200;
        CoverageMap::Refresh(map.op_arrow());
        // Edge 5 is watched edge 0 (bucket 2), edge 91 is watched edge 2
        // (bucket 7). Bucket features start at 101.
        rt::local!(expected, vector_BigO);
        vector_BigO::__Cr_ctor_T_494ed(
            expected,
            initializer_list::<u32> {
                __begin_: &[5u32, 50, 91, 103, 124] as *const [u32; 5] as *const u32,
                __size_: 5,
            },
        );
        let _expected = rt::guard(expected);
        {
            rt::temp!(t_5, vector_BigO);
            rt::temp!(t_7, vector_BigO);
            rt::temp!(t_6, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage counters: hit bits and bucket features".as_ptr(),
                crate::lib::__vector::comparison::op_eq::<u32>(
                    {
                        CoverageMap::CurrentEdges(t_5.p(), map.op_arrow());
                        t_5.live()
                    },
                    expected,
                ) && CoverageMap::CountCurrentEdges(map.op_arrow()) == 2,
                {
                    StringPrintf(
                        t_6.p(),
                        c"%zu features, %u counted edges".as_ptr(),
                        rt::va!(
                            vector_BigO::size({
                                CoverageMap::CurrentEdges(t_7.p(), map.op_arrow());
                                t_7.live()
                            }),
                            CoverageMap::CountCurrentEdges(map.op_arrow())
                        ),
                    );
                    t_6.live()
                },
            );
        }
        // Several counters in one 8-byte word. Also a watched edge in the middle
        // of the optimized region: watched edge 10, bucket 4 for a count of 9.
        CoverageMap::ClearBitmap(map.op_arrow());
        *counters.add(8) = 1;
        *counters.add(12) = 255;
        *counters.add(15) = 128;
        *counters.add(99) = 9;
        CoverageMap::Refresh(map.op_arrow());
        rt::local!(packed, vector_BigO);
        vector_BigO::__Cr_ctor_T_494ed(
            packed,
            initializer_list::<u32> { __begin_: &[8u32, 12, 15, 99, 185] as *const [u32; 5] as *const u32, __size_: 5 },
        );
        let _packed = rt::guard(packed);
        {
            rt::temp!(t_8, vector_BigO);
            rt::temp!(t_10, vector_BigO);
            rt::temp!(t_9, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage counters: packed hit bits".as_ptr(),
                crate::lib::__vector::comparison::op_eq::<u32>(
                    {
                        CoverageMap::CurrentEdges(t_8.p(), map.op_arrow());
                        t_8.live()
                    },
                    packed,
                ),
                {
                    StringPrintf(
                        t_9.p(),
                        c"%zu features".as_ptr(),
                        rt::va!(vector_BigO::size({
                            CoverageMap::CurrentEdges(t_10.p(), map.op_arrow());
                            t_10.live()
                        })),
                    );
                    t_9.live()
                },
            );
        }
        // Crash deduplication counts only the edges. Edge 100 and the bucket
        // features of edge 5 (101 to 108) are in the same 8-byte word.
        let mut shared = SharedCoverage::new();
        let _shared = rt::guard(&raw mut shared);
        let shared_ok = SharedCoverage::Initialize(
            &raw mut shared,
            CoverageMap::num_edges(map.op_arrow()),
            CoverageMap::bitmap_size(map.op_arrow()),
            error,
            CoverageMap::counted_edges(map.op_arrow()),
            CoverageMap::real_edges(map.op_arrow()),
        );
        CoverageMap::ResetState(map.op_arrow());
        rt::local!(crash_results, basic_string<i8>);
        <basic_string<i8>>::ctor(crash_results);
        let _crash_results = rt::guard(crash_results);
        let crash = RunCoverageCounterChecks_Lambda_577 {
            map: &raw mut map,
            counters: &raw mut counters,
            shared: &raw mut shared,
            crash_results,
        };
        // A new edge, the same edge with a different hit count, a new edge.
        RunCoverageCounterChecks_Lambda_577::call(
            &raw const crash,
            initializer_list_pair_u32_u8 {
                __begin_: &[pair::<u32, u8>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_b6240(5, 1)]
                    as *const [pair<u32, u8>; 1] as *const pair<u32, u8>,
                __size_: 1,
            },
        );
        RunCoverageCounterChecks_Lambda_577::call(
            &raw const crash,
            initializer_list_pair_u32_u8 {
                __begin_: &[pair::<u32, u8>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_b6240(5, 2)]
                    as *const [pair<u32, u8>; 1] as *const pair<u32, u8>,
                __size_: 1,
            },
        );
        RunCoverageCounterChecks_Lambda_577::call(
            &raw const crash,
            initializer_list_pair_u32_u8 {
                __begin_: &[
                    pair::<u32, u8>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_b6240(5, 2),
                    pair::<u32, u8>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_b6240(100, 1),
                ] as *const [pair<u32, u8>; 2] as *const pair<u32, u8>,
                __size_: 2,
            },
        );
        Checker::Check(
            checker,
            c"coverage counters: crash edges ignore bucket features".as_ptr(),
            shared_ok && op_eq_i8_char_traits_i8_allocator_i8(crash_results, c"11 00 11".as_ptr()),
            crash_results,
        );
        // A flaky feature that is not a counted edge (an optimized code feature
        // or a bucket feature) does not change coverage_fraction(). The packed
        // bitmap has 3 counted edges: 8, 12 and 15.
        let mut flaky = SharedCoverage::new();
        let _flaky = rt::guard(&raw mut flaky);
        let flaky_ok = SharedCoverage::Initialize(
            &raw mut flaky,
            CoverageMap::num_edges(map.op_arrow()),
            CoverageMap::bitmap_size(map.op_arrow()),
            error,
            CoverageMap::counted_edges(map.op_arrow()),
            CoverageMap::real_edges(map.op_arrow()),
        );
        CoverageMap::ClearBitmap(map.op_arrow());
        *counters.add(8) = 1;
        *counters.add(12) = 255;
        *counters.add(15) = 128;
        *counters.add(99) = 9;
        CoverageMap::Refresh(map.op_arrow());
        let claimed_packed: bool = {
            rt::temp!(t_11, vector_BigO);
            SharedCoverage::ClaimNewEdges(t_11.p(), &raw mut flaky, CoverageMap::bitmap(map.op_arrow()));
            crate::lib::__vector::comparison::op_eq::<u32>(t_11.live(), packed)
        };
        let denominator = CoverageMap::counted_edges(map.op_arrow()).wrapping_add(1) as f64;
        SharedCoverage::RecordFlaky(&raw mut flaky, 99, 1);
        SharedCoverage::RecordFlaky(&raw mut flaky, 185, 1);
        let three_edges = SharedCoverage::coverage_fraction(&raw const flaky);
        SharedCoverage::RecordFlaky(&raw mut flaky, 12, 1);
        let two_edges = SharedCoverage::coverage_fraction(&raw const flaky);
        {
            rt::temp!(t_12, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage counters: only flaky counted edges reduce the coverage".as_ptr(),
                flaky_ok
                    && claimed_packed
                    && SharedCoverage::found_edges(&raw const flaky) == 3
                    && SharedCoverage::suppressed_flaky_edges(&raw const flaky) == 1
                    && three_edges == 3.0 / denominator
                    && two_edges == 2.0 / denominator,
                {
                    StringPrintf(
                        t_12.p(),
                        c"found %u, suppressed %llu, coverage %g then %g edges".as_ptr(),
                        rt::va!(
                            SharedCoverage::found_edges(&raw const flaky),
                            SharedCoverage::suppressed_flaky_edges(&raw const flaky) as u64,
                            three_edges * denominator,
                            two_edges * denominator
                        ),
                    );
                    t_12.live()
                },
            );
        }
        CoverageMap::ClearBitmap(map.op_arrow());
        *counters.add(5) = 3;
        *counters.add(50) = 1;
        *counters.add(91) = 200;
        CoverageMap::Refresh(map.op_arrow());
        let params = FeatureWeights_Params::new();
        let mut weights: unique_ptr_FeatureWeights = {
            let mut t_14 = rt::room!([pair<u32, f64>; 2]);
            rt::temp!(t_13, vector_pair_u32_f64);
            rt::temp!(t_15, vector_pair_u32_u32);
            FeatureWeights::Build(
                map.op_deref(),
                &raw const params,
                {
                    vector_pair_u32_f64::__Cr_ctor_T_9a63f(
                        t_13.p(),
                        initializer_list_pair_u32_f64 {
                            __begin_: {
                                t_14 = [
                                    pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(5, 1.0),
                                    pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(50, 0.3),
                                ];
                                &raw const t_14
                            } as *const pair<u32, f64>,
                            __size_: 2,
                        },
                    );
                    t_13.live()
                },
                {
                    *t_15.p() = vector_pair_u32_u32::new();
                    t_15.live()
                },
            )
        };
        let _weights = rt::guard(&raw mut weights);
        let near = RunCoverageCounterChecks_Lambda_632 { _empty: 0 };
        {
            let mut t_18 = rt::room!([u32; 2]);
            rt::temp!(t_16, vector_BigO);
            rt::temp!(t_17, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage counters: feature weights".as_ptr(),
                RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 5),
                    21.0,
                ) && RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 50),
                    7.0,
                ) && RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 85),
                    0.5,
                ) && RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 91),
                    5.0,
                ) && RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 101),
                    0.0,
                ) && RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 103),
                    10.5,
                ) && RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 124),
                    2.5,
                ) && RunCoverageCounterChecks_Lambda_632::call(
                    &raw const near,
                    FeatureWeights::Of(weights.op_arrow(), 10),
                    1.0,
                ) && crate::lib::__vector::comparison::op_eq::<u32>(
                    FeatureWeights::target_edges(weights.op_arrow()),
                    {
                        vector_BigO::__Cr_ctor_T_494ed(
                            t_16.p(),
                            initializer_list::<u32> {
                                __begin_: {
                                    t_18 = [5, 50];
                                    &raw const t_18
                                } as *const u32,
                                __size_: 2,
                            },
                        );
                        t_16.live()
                    },
                ),
                {
                    StringPrintf(
                        t_17.p(),
                        c"%g %g %g %g %g %g %g".as_ptr(),
                        rt::va!(
                            FeatureWeights::Of(weights.op_arrow(), 5),
                            FeatureWeights::Of(weights.op_arrow(), 50),
                            FeatureWeights::Of(weights.op_arrow(), 85),
                            FeatureWeights::Of(weights.op_arrow(), 91),
                            FeatureWeights::Of(weights.op_arrow(), 101),
                            FeatureWeights::Of(weights.op_arrow(), 103),
                            FeatureWeights::Of(weights.op_arrow(), 124)
                        ),
                    );
                    t_17.live()
                },
            );
        }
        // A focus on code edges 40 to 60. The focus edges, the target edges and
        // the buckets of the targets are in the focus. Optimized code features are
        // excluded by default and included when optimized_in_focus is true.
        let mut focused: unique_ptr_FeatureWeights = {
            let mut t_21 = rt::room!([pair<u32, f64>; 1]);
            rt::temp!(t_19, vector_pair_u32_f64);
            let mut t_22 = rt::room!([pair<u32, u32>; 1]);
            rt::temp!(t_20, vector_pair_u32_u32);
            FeatureWeights::Build(
                map.op_deref(),
                &raw const params,
                {
                    vector_pair_u32_f64::__Cr_ctor_T_9a63f(
                        t_19.p(),
                        initializer_list_pair_u32_f64 {
                            __begin_: {
                                t_21 = [pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(5, 1.0)];
                                &raw const t_21
                            } as *const pair<u32, f64>,
                            __size_: 1,
                        },
                    );
                    t_19.live()
                },
                {
                    vector_pair_u32_u32::__Cr_ctor_T_9a63f(
                        t_20.p(),
                        initializer_list_pair_u32_u32 {
                            __begin_: {
                                t_22 = [pair::<u32, u32>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_2ce67(40, 60)];
                                &raw const t_22
                            } as *const pair<u32, u32>,
                            __size_: 1,
                        },
                    );
                    t_20.live()
                },
            )
        };
        let _focused = rt::guard(&raw mut focused);
        let mut opt_params = params;
        opt_params.optimized_in_focus = true;
        let mut focused_opt: unique_ptr_FeatureWeights = {
            let mut t_25 = rt::room!([pair<u32, f64>; 1]);
            rt::temp!(t_23, vector_pair_u32_f64);
            let mut t_26 = rt::room!([pair<u32, u32>; 1]);
            rt::temp!(t_24, vector_pair_u32_u32);
            FeatureWeights::Build(
                map.op_deref(),
                &raw const opt_params,
                {
                    vector_pair_u32_f64::__Cr_ctor_T_9a63f(
                        t_23.p(),
                        initializer_list_pair_u32_f64 {
                            __begin_: {
                                t_25 = [pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(5, 1.0)];
                                &raw const t_25
                            } as *const pair<u32, f64>,
                            __size_: 1,
                        },
                    );
                    t_23.live()
                },
                {
                    vector_pair_u32_u32::__Cr_ctor_T_9a63f(
                        t_24.p(),
                        initializer_list_pair_u32_u32 {
                            __begin_: {
                                t_26 = [pair::<u32, u32>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_2ce67(40, 60)];
                                &raw const t_26
                            } as *const pair<u32, u32>,
                            __size_: 1,
                        },
                    );
                    t_24.live()
                },
            )
        };
        let _focused_opt = rt::guard(&raw mut focused_opt);
        let mut weights_opt: unique_ptr_FeatureWeights = {
            let mut t_28 = rt::room!([pair<u32, f64>; 2]);
            rt::temp!(t_27, vector_pair_u32_f64);
            rt::temp!(t_29, vector_pair_u32_u32);
            FeatureWeights::Build(
                map.op_deref(),
                &raw const opt_params,
                {
                    vector_pair_u32_f64::__Cr_ctor_T_9a63f(
                        t_27.p(),
                        initializer_list_pair_u32_f64 {
                            __begin_: {
                                t_28 = [
                                    pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(5, 1.0),
                                    pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(50, 0.3),
                                ];
                                &raw const t_28
                            } as *const pair<u32, f64>,
                            __size_: 2,
                        },
                    );
                    t_27.live()
                },
                {
                    *t_29.p() = vector_pair_u32_u32::new();
                    t_29.live()
                },
            )
        };
        let _weights_opt = rt::guard(&raw mut weights_opt);
        {
            rt::temp!(t_30, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage counters: focus".as_ptr(),
                FeatureWeights::has_focus(focused.op_arrow())
                    && FeatureWeights::filters_admission(focused.op_arrow())
                    && FeatureWeights::focus_edges(focused.op_arrow()) == 21
                    && FeatureWeights::InFocus(focused.op_arrow(), 40)
                    && FeatureWeights::InFocus(focused.op_arrow(), 60)
                    && !FeatureWeights::InFocus(focused.op_arrow(), 61)
                    && FeatureWeights::InFocus(focused.op_arrow(), 5)
                    && !FeatureWeights::InFocus(focused.op_arrow(), 95)
                    && FeatureWeights::InFocus(focused_opt.op_arrow(), 95)
                    && FeatureWeights::InFocus(focused.op_arrow(), 103)
                    && !FeatureWeights::InFocus(focused.op_arrow(), 10)
                    && !FeatureWeights::InFocus(focused.op_arrow(), 85)
                    && RunCoverageCounterChecks_Lambda_632::call(
                        &raw const near,
                        FeatureWeights::Of(focused.op_arrow(), 10),
                        0.1,
                    )
                    && RunCoverageCounterChecks_Lambda_632::call(
                        &raw const near,
                        FeatureWeights::Of(focused.op_arrow(), 50),
                        1.0,
                    )
                    && RunCoverageCounterChecks_Lambda_632::call(
                        &raw const near,
                        FeatureWeights::Of(focused.op_arrow(), 85),
                        0.05,
                    )
                    && RunCoverageCounterChecks_Lambda_632::call(
                        &raw const near,
                        FeatureWeights::Of(focused.op_arrow(), 5),
                        21.0,
                    )
                    && !FeatureWeights::has_focus(weights.op_arrow())
                    && FeatureWeights::filters_admission(weights.op_arrow())
                    && FeatureWeights::InFocus(weights.op_arrow(), 10)
                    && !FeatureWeights::InFocus(weights.op_arrow(), 95)
                    && !FeatureWeights::filters_admission(weights_opt.op_arrow())
                    && FeatureWeights::InFocus(weights_opt.op_arrow(), 95),
                {
                    StringPrintf(
                        t_30.p(),
                        c"focus edges %u, w(10) %g, w(85) %g".as_ptr(),
                        rt::va!(
                            FeatureWeights::focus_edges(focused.op_arrow()),
                            FeatureWeights::Of(focused.op_arrow(), 10),
                            FeatureWeights::Of(focused.op_arrow(), 85)
                        ),
                    );
                    t_30.live()
                },
            );
        }
        // Target features stay active in the rarity scheduler past rare_edge_limit.
        // Slow programs get less energy than fast ones, and partner picks favour
        // target programs in change-based fuzzing.
        FeatureWeights::SetActive(weights.get());
        let sel_reg = SelectorRegistry::<Program>::redline_Instance_c61e6();
        rt::local!(sel_err, basic_string<i8>);
        <basic_string<i8>>::ctor(sel_err);
        let _sel_err = rt::guard(sel_err);
        let mut seeds: unique_ptr_Selector_const_Program = {
            rt::temp!(t_31, SelectionConfig);
            let v_32 = t_31.p();
            <basic_string<i8>>::ctor_0(&raw mut (*v_32).strategy, c"rarity".as_ptr(), rt::zeroed!(allocator<i8>));
            JsonValue::ctor(&raw mut (*v_32).params);
            SelectorRegistry::<Program>::Create(sel_reg, t_31.live(), sel_err)
        };
        let _seeds = rt::guard(&raw mut seeds);
        let mut partners: unique_ptr_Selector_const_Program = {
            rt::temp!(t_33, SelectionConfig);
            let v_34 = t_33.p();
            <basic_string<i8>>::ctor_0(
                &raw mut (*v_34).strategy,
                c"rarity-partner".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            JsonValue::ctor(&raw mut (*v_34).params);
            SelectorRegistry::<Program>::Create(sel_reg, t_33.live(), sel_err)
        };
        let _partners = rt::guard(&raw mut partners);
        rt::local!(rarity_corpus, Corpus);
        Corpus::ctor(
            rarity_corpus,
            unique_ptr_Selector_const_Program::new(&raw mut seeds),
            unique_ptr_Selector_const_Program::new(&raw mut partners),
        );
        let _rarity_corpus = rt::guard(rarity_corpus);
        let mut last_target = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
        let _last_target = rt::guard(&raw mut last_target);
        let mut last_non_target = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
        let _last_non_target = rt::guard(&raw mut last_non_target);
        for i in 0..10i32 {
            rt::local!(l, Lineage);
            Lineage::ctor(l);
            let _l = rt::guard(l);
            let mut pt: shared_ptr<Program> = {
                rt::temp!(t_35, Lineage);
                Program::Parse(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"let a = 1;".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        Lineage::redline_ctor_Lineage_ref_fa2f5(t_35.p(), l);
                        t_35.live()
                    },
                    sel_err,
                )
            };
            let _pt = rt::guard(&raw mut pt);
            vector_BigO::__Cr_op_assign_T_fb119(
                &raw mut (*pt.op_arrow()).edges,
                initializer_list::<u32> { __begin_: &[5u32] as *const [u32; 1] as *const u32, __size_: 1 },
            );
            if i == 9 {
                let mut e: u32 = 15;
                while e < 155 {
                    if e != 50 {
                        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*pt.op_arrow()).edges, e);
                    }
                    e = e.wrapping_add(1);
                }
            }
            (*pt.op_arrow()).exec_time_us = if i == 9 { 1000i32 } else { 100000i32 } as usize;
            shared_ptr::<Program, *const Program>::__Cr_op_assign_T_31d8b(
                &raw mut last_target,
                &mut rt::scoped(Corpus::Add(rarity_corpus, <shared_ptr<Program>>::__Cr_new_T_d58d3(pt))).0,
            );
            let mut pn: shared_ptr<Program> = {
                rt::temp!(t_36, Lineage);
                Program::Parse(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"let b = 2;".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        Lineage::redline_ctor_Lineage_ref_fa2f5(t_36.p(), l);
                        t_36.live()
                    },
                    sel_err,
                )
            };
            let _pn = rt::guard(&raw mut pn);
            vector_BigO::__Cr_op_assign_T_fb119(
                &raw mut (*pn.op_arrow()).edges,
                initializer_list::<u32> { __begin_: &[10u32] as *const [u32; 1] as *const u32, __size_: 1 },
            );
            (*pn.op_arrow()).exec_time_us = 1000;
            shared_ptr::<Program, *const Program>::__Cr_op_assign_T_31d8b(
                &raw mut last_non_target,
                &mut rt::scoped(Corpus::Add(rarity_corpus, <shared_ptr<Program>>::__Cr_new_T_d58d3(pn))).0,
            );
        }
        let mut rng = Random::new(42);
        let mut partner_picked_target = false;
        for _ in 0..8i32 {
            let mut p = Corpus::PickPartner(rarity_corpus, last_non_target.op_deref(), &raw mut rng);
            let _p = rt::guard(&raw mut p);
            if {
                let mut t_38 = rt::room!([u32; 1]);
                rt::temp!(t_37, vector_BigO);
                !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(p, std::ptr::null_mut::<rt::c_void>())
                    && crate::lib::__vector::comparison::op_eq::<u32>(&raw const (*p.op_arrow()).edges, {
                        vector_BigO::__Cr_ctor_T_494ed(
                            t_37.p(),
                            initializer_list::<u32> {
                                __begin_: {
                                    t_38 = [5];
                                    &raw const t_38
                                } as *const u32,
                                __size_: 1,
                            },
                        );
                        t_37.live()
                    })
            } {
                partner_picked_target = true;
            }
        }
        FeatureWeights::SetActive(std::ptr::null::<FeatureWeights>());
        // Without active targets, Pick() pops the max-energy seed first: the fast
        // program (1 ms) beats the slow one (100 ms) with equal edge rarity.
        let mut time_seeds: unique_ptr_Selector_const_Program = {
            rt::temp!(t_39, SelectionConfig);
            let v_40 = t_39.p();
            <basic_string<i8>>::ctor_0(&raw mut (*v_40).strategy, c"rarity".as_ptr(), rt::zeroed!(allocator<i8>));
            JsonValue::ctor(&raw mut (*v_40).params);
            SelectorRegistry::<Program>::Create(sel_reg, t_39.live(), sel_err)
        };
        let _time_seeds = rt::guard(&raw mut time_seeds);
        let mut time_partners: unique_ptr_Selector_const_Program = {
            rt::temp!(t_41, SelectionConfig);
            let v_42 = t_41.p();
            <basic_string<i8>>::ctor_0(
                &raw mut (*v_42).strategy,
                c"uniform-partner".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            JsonValue::ctor(&raw mut (*v_42).params);
            SelectorRegistry::<Program>::Create(sel_reg, t_41.live(), sel_err)
        };
        let _time_partners = rt::guard(&raw mut time_partners);
        rt::local!(time_corpus, Corpus);
        Corpus::ctor(
            time_corpus,
            unique_ptr_Selector_const_Program::new(&raw mut time_seeds),
            unique_ptr_Selector_const_Program::new(&raw mut time_partners),
        );
        let _time_corpus = rt::guard(time_corpus);
        rt::local!(l, Lineage);
        Lineage::ctor(l);
        let _l_2 = rt::guard(l);
        let mut slow_p: shared_ptr<Program> = {
            rt::temp!(t_43, Lineage);
            Program::Parse(
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"let x = 1;".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                {
                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_43.p(), l);
                    t_43.live()
                },
                sel_err,
            )
        };
        let _slow_p = rt::guard(&raw mut slow_p);
        vector_BigO::__Cr_op_assign_T_fb119(
            &raw mut (*slow_p.op_arrow()).edges,
            initializer_list::<u32> { __begin_: &[20u32] as *const [u32; 1] as *const u32, __size_: 1 },
        );
        (*slow_p.op_arrow()).exec_time_us = 100000;
        &mut rt::scoped(Corpus::Add(time_corpus, <shared_ptr<Program>>::__Cr_new_T_d58d3(slow_p))).0
            as *mut shared_ptr<Program, *const Program>;
        let mut fast_p: shared_ptr<Program> = {
            rt::temp!(t_44, Lineage);
            Program::Parse(
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"let y = 1;".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                {
                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_44.p(), l);
                    t_44.live()
                },
                sel_err,
            )
        };
        let _fast_p = rt::guard(&raw mut fast_p);
        vector_BigO::__Cr_op_assign_T_fb119(
            &raw mut (*fast_p.op_arrow()).edges,
            initializer_list::<u32> { __begin_: &[21u32] as *const [u32; 1] as *const u32, __size_: 1 },
        );
        (*fast_p.op_arrow()).exec_time_us = 1000;
        let mut fast_added = Corpus::Add(time_corpus, <shared_ptr<Program>>::__Cr_new_T_d58d3(fast_p));
        let _fast_added = rt::guard(&raw mut fast_added);
        let mut first_pick = Corpus::Pick(time_corpus, &raw mut rng);
        let _first_pick = rt::guard(&raw mut first_pick);
        let kept_target_5 = !__Cr_op_eq_T_T_bc68b::<u32>(
            find___wrap_iter_u32_ptr_u32(
                vector_BigO::begin(&raw mut (*(last_target.op_arrow() as *mut Program)).rare_edges),
                vector_BigO::end(&raw mut (*(last_target.op_arrow() as *mut Program)).rare_edges),
                5,
            ),
            vector_BigO::end(&raw mut (*(last_target.op_arrow() as *mut Program)).rare_edges),
        );
        {
            rt::temp!(t_45, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage counters: rarity target retention and time weighting".as_ptr(),
                kept_target_5
                    && vector_BigO::size(&raw const (*(last_target.op_arrow() as *mut Program)).rare_edges) == 128
                    && vector_BigO::empty(&raw const (*(last_non_target.op_arrow() as *mut Program)).rare_edges)
                    && partner_picked_target
                    && op_eq_const_Program_const_Program(first_pick, fast_added),
                {
                    StringPrintf(
                        t_45.p(),
                        c"target rare_edges %zu, non-target %zu".as_ptr(),
                        rt::va!(
                            vector_BigO::size(&raw const (*(last_target.op_arrow() as *mut Program)).rare_edges),
                            vector_BigO::size(&raw const (*(last_non_target.op_arrow() as *mut Program)).rare_edges)
                        ),
                    );
                    t_45.live()
                },
            );
        }
        rt::local!(base_flags, vector_string);
        {
            rt::temp!(t_46, [basic_string<i8>; 6]);
            let a_47 = t_46.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_47, c"--single-threaded".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(
                a_47.add(1),
                c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::ctor_0(
                a_47.add(2),
                c"--max-maglev-inlined-bytecode-size-small=0".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::ctor_0(a_47.add(3), c"--always-sparkplug".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_47.add(4), c"--verify-bytecode-light".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(
                a_47.add(5),
                c"--stress-concurrent-inlining".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                base_flags,
                initializer_list::<basic_string<i8>> { __begin_: t_46.live() as *const basic_string<i8>, __size_: 6 },
            );
        }
        let _base_flags = rt::guard(base_flags);
        rt::local!(extra_flags, vector_string);
        {
            rt::temp!(t_48, [basic_string<i8>; 5]);
            let a_49 = t_48.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_49, c"--single-threaded".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_49.add(1), c"--maglev-assert".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_49.add(2), c"--no-sparkplug".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_49.add(3), c"--verify-bytecode-full".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_49.add(4), c"--assert-types".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                extra_flags,
                initializer_list::<basic_string<i8>> { __begin_: t_48.live() as *const basic_string<i8>, __size_: 5 },
            );
        }
        let _extra_flags = rt::guard(extra_flags);
        // Keep all base flags, so that only SanitizeD8Flags removes flags.
        rt::local!(keep_error, basic_string<i8>);
        <basic_string<i8>>::ctor(keep_error);
        let _keep_error = rt::guard(keep_error);
        let set_keep = TunableRegistry::Set(
            TunableRegistry::Instance(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flags.target_keep_chance".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            1.0,
            keep_error,
        );
        rt::local!(combined, vector_string);
        CombineD8Flags(combined, base_flags, extra_flags, &raw mut rng, &rt::scoped(vector_string::new()).0);
        let _combined = rt::guard(combined);
        TunableRegistry::Reset(TunableRegistry::Instance());
        let stripped_orphan = __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<43>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr() as *const [i8; 43],
            ),
            vector_string::end(combined),
        ) && __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<43>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--max-maglev-inlined-bytecode-size-small=0".as_ptr() as *const [i8; 43],
            ),
            vector_string::end(combined),
        ) && __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<19>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--always-sparkplug".as_ptr() as *const [i8; 19],
            ),
            vector_string::end(combined),
        ) && __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<24>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--verify-bytecode-light".as_ptr() as *const [i8; 24],
            ),
            vector_string::end(combined),
        ) && __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<29>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--stress-concurrent-inlining".as_ptr() as *const [i8; 29],
            ),
            vector_string::end(combined),
        );
        let has_assert = !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<16>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--maglev-assert".as_ptr() as *const [i8; 16],
            ),
            vector_string::end(combined),
        ) && !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<15>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--no-sparkplug".as_ptr() as *const [i8; 15],
            ),
            vector_string::end(combined),
        ) && !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            find___wrap_iter_string_ptr::<23>(
                vector_string::begin(combined),
                vector_string::end(combined),
                c"--verify-bytecode-full".as_ptr() as *const [i8; 23],
            ),
            vector_string::end(combined),
        );
        let st_count = count___wrap_iter_string_ptr_i8_array(
            vector_string::begin(combined),
            vector_string::end(combined),
            c"--single-threaded".as_ptr() as *const [i8; 18],
        );
        {
            rt::temp!(t_50, basic_string<i8>);
            Checker::Check(
                checker,
                c"d8 flags: CombineD8Flags deduplication and orphan stripping".as_ptr(),
                set_keep && stripped_orphan && has_assert && st_count == 1,
                {
                    StringPrintf(
                        t_50.p(),
                        c"size %zu, st_count %td".as_ptr(),
                        rt::va!(vector_string::size(combined), st_count),
                    );
                    t_50.live()
                },
            );
        }
        let formula_ok = abs_f64(EffectiveTargetGuidedChance(0, 0) - 0.75) < 1e-9
            && abs_f64(EffectiveTargetGuidedChance(3, 3) - 0.75) < 1e-9
            && abs_f64(EffectiveTargetGuidedChance(4, 0) - 0.75) < 1e-9
            && abs_f64(EffectiveTargetGuidedChance(10, 2) - 0.60) < 1e-9
            && abs_f64(EffectiveTargetGuidedChance(8, 4) - 0.375) < 1e-9
            && abs_f64(EffectiveTargetGuidedChance(10, 8) - 0.15) < 1e-9
            && abs_f64(EffectiveTargetGuidedChance(4, 4) - 0.0) < 1e-9
            && abs_f64(EffectiveTargetGuidedChance(20, 20) - 0.0) < 1e-9;
        {
            rt::temp!(t_51, basic_string<i8>);
            Checker::Check(
                checker,
                c"d8 flags: EffectiveTargetGuidedChance warmup and scaling".as_ptr(),
                formula_ok,
                {
                    <basic_string<i8>>::ctor_0(t_51.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_51.live()
                },
            );
        }
        let count_sentinel_draws = RunCoverageCounterChecks_Lambda_793 { _empty: 0 };
        let tunable_reg = TunableRegistry::Instance();
        rt::local!(tunable_err, basic_string<i8>);
        <basic_string<i8>>::ctor(tunable_err);
        let _tunable_err = rt::guard(tunable_err);
        let set_no_mutate = TunableRegistry::Set(
            tunable_reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flags.target_mutate_chance".as_ptr(),
                __size_: 26,
                _of: std::marker::PhantomData,
            },
            0.0,
            tunable_err,
        );
        let empty_pool_draws = RunCoverageCounterChecks_Lambda_793::call(&raw const count_sentinel_draws, 10, 0, false);
        let warmup_draws = RunCoverageCounterChecks_Lambda_793::call(&raw const count_sentinel_draws, 3, 3, true);
        let zero_hit_draws = RunCoverageCounterChecks_Lambda_793::call(&raw const count_sentinel_draws, 20, 0, true);
        let low_hit_draws = RunCoverageCounterChecks_Lambda_793::call(&raw const count_sentinel_draws, 20, 2, true);
        let high_hit_draws = RunCoverageCounterChecks_Lambda_793::call(&raw const count_sentinel_draws, 20, 18, true);
        let all_hit_draws = RunCoverageCounterChecks_Lambda_793::call(&raw const count_sentinel_draws, 20, 20, true);
        TunableRegistry::Reset(tunable_reg);
        {
            rt::temp!(t_52, basic_string<i8>);
            Checker::Check(
                checker,
                c"d8 flags: Fuzzer scales target-guided draws by child hit rate".as_ptr(),
                set_no_mutate
                    && empty_pool_draws == 0
                    && warmup_draws > 240
                    && zero_hit_draws > 240
                    && low_hit_draws > 200
                    && high_hit_draws > 0
                    && high_hit_draws < 80
                    && low_hit_draws > high_hit_draws.wrapping_add(120)
                    && all_hit_draws == 0,
                {
                    StringPrintf(
                        t_52.p(),
                        c"empty %d, warmup %d, zero %d, low %d, high %d, all %d".as_ptr(),
                        rt::va!(
                            empty_pool_draws,
                            warmup_draws,
                            zero_hit_draws,
                            low_hit_draws,
                            high_hit_draws,
                            all_hit_draws
                        ),
                    );
                    t_52.live()
                },
            );
        }
        // DrawD8Flags gives the d8 flags of the configuration to the new draws
        // and to the combined draws. A fixed --single-threaded thus removes
        // --stress-concurrent-inlining from all draws. A fixed
        // --maglev-non-eager-inlining keeps the inlining size 0 of the pool
        // flags in the combined draws. The Turbolev profile does not draw
        // --maglev-non-eager-inlining.
        let set_combined_st = TunableRegistry::Set(
            tunable_reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flags.stress_concurrent_inlining".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
            1.0,
            tunable_err,
        ) && TunableRegistry::Set(
            tunable_reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flags.stress_concurrent_inlining_attach_code".as_ptr(),
                __size_: 44,
                _of: std::marker::PhantomData,
            },
            1.0,
            tunable_err,
        ) && TunableRegistry::Set(
            tunable_reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flags.target_mutate_chance".as_ptr(),
                __size_: 26,
                _of: std::marker::PhantomData,
            },
            1.0,
            tunable_err,
        ) && TunableRegistry::Set(
            tunable_reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flags.target_keep_chance".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            1.0,
            tunable_err,
        );
        rt::local!(st_cfg, FuzzConfig);
        FuzzConfig::ctor(st_cfg);
        let _st_cfg = rt::guard(st_cfg);
        (*st_cfg).randomize_d8_flags = true;
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*st_cfg).d8_flag_profile, c"turbolev".as_ptr());
        {
            rt::temp!(t_53, [basic_string<i8>; 2]);
            let a_54 = t_53.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_54, c"--single-threaded".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(
                a_54.add(1),
                c"--maglev-non-eager-inlining".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            vector_string::op_assign_initializer_list_string(
                &raw mut (*st_cfg).target.args,
                initializer_list::<basic_string<i8>> { __begin_: t_53.live() as *const basic_string<i8>, __size_: 2 },
            );
        }
        rt::local!(st_fuzzer, Fuzzer);
        {
            rt::temp!(t_55, FuzzConfig);
            FuzzConfig::redline_ctor_FuzzConfig_ref_3972c(t_55.p(), st_cfg);
            Fuzzer::ctor(st_fuzzer, t_55.live());
        }
        let _st_fuzzer = rt::guard(st_fuzzer);
        {
            let mut t_57 = rt::room!([pair<u32, f64>; 1]);
            rt::temp!(t_56, vector_pair_u32_f64);
            vector_pair_u32_f64::__Cr_ctor_T_9a63f(
                t_56.p(),
                initializer_list_pair_u32_f64 {
                    __begin_: {
                        t_57 = [pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(5, 100.0)];
                        &raw const t_57
                    } as *const pair<u32, f64>,
                    __size_: 1,
                },
            );
            Fuzzer::SetTargetsForTest(st_fuzzer, t_56.live());
        }
        {
            rt::temp!(t_59, [basic_string<i8>; 2]);
            rt::temp!(t_58, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_58.p(),
                initializer_list::<basic_string<i8>> {
                    __begin_: {
                        let a_60 = t_59.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::ctor_0(a_60, c"--sentinel-pool-flag".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(
                            a_60.add(1),
                            c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_59.live()
                    } as *const basic_string<i8>,
                    __size_: 2,
                },
            );
            Fuzzer::RecordTargetFlags(st_fuzzer, t_58.live(), 100.0);
        }
        Fuzzer::RecordTargetChild(st_fuzzer, false);
        let mut st_rng = Random::new(4242);
        let mut st_sentinel: i32 = 0;
        let mut st_size_zero: i32 = 0;
        let mut st_had_concurrent = false;
        for _ in 0..100i32 {
            rt::local!(drawn, vector_string);
            Fuzzer::DrawD8Flags(drawn, st_fuzzer, &raw mut st_rng);
            let _drawn = rt::guard(drawn);
            if !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                find___wrap_iter_string_ptr::<21>(
                    vector_string::begin(drawn),
                    vector_string::end(drawn),
                    c"--sentinel-pool-flag".as_ptr() as *const [i8; 21],
                ),
                vector_string::end(drawn),
            ) {
                st_sentinel = st_sentinel.wrapping_add(1);
                if !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                    find___wrap_iter_string_ptr::<43>(
                        vector_string::begin(drawn),
                        vector_string::end(drawn),
                        c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr() as *const [i8; 43],
                    ),
                    vector_string::end(drawn),
                ) {
                    st_size_zero = st_size_zero.wrapping_add(1);
                }
            }
            for flag in rt::each(vector_string::begin(drawn).__i_, vector_string::end(drawn).__i_) {
                if <basic_string<i8>>::rfind_i8_ptr_usize_const(flag, c"--stress-concurrent-inlining".as_ptr(), 0) == 0
                {
                    st_had_concurrent = true;
                }
            }
        }
        TunableRegistry::Reset(tunable_reg);
        {
            rt::temp!(t_61, basic_string<i8>);
            Checker::Check(
                checker,
                c"d8 flags: Fuzzer draws keep the fixed d8 flags".as_ptr(),
                set_combined_st
                    && st_sentinel > 40
                    && st_sentinel < 100
                    && st_size_zero == st_sentinel
                    && !st_had_concurrent,
                {
                    StringPrintf(
                        t_61.p(),
                        c"sentinel %d, size 0 %d, concurrent %d".as_ptr(),
                        rt::va!(st_sentinel, st_size_zero, if st_had_concurrent { 1i32 } else { 0i32 }),
                    );
                    t_61.live()
                },
            );
        }
        rt::local!(min_check, Minimizer);
        Minimizer::ctor(min_check, MinimizerOptions::new());
        let _min_check = rt::guard(min_check);
        let mut min_prog: shared_ptr<Program> = {
            rt::temp!(t_62, Lineage);
            Program::Parse(
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"let u0 = 1;\nlet u1 = 2;\nlet keep = 1;\nlet u2 = 3;\nlet u3 = 4;\nkeep.m(1);\n"
                        .as_ptr(),
                    __size_: 73,
                    _of: std::marker::PhantomData,
                },
                {
                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_62.p(), l);
                    t_62.live()
                },
                sel_err,
            )
        };
        let _min_prog = rt::guard(&raw mut min_prog);
        let mut min_tree = Program::CopyTree(min_prog.op_arrow());
        let _min_tree = rt::guard(&raw mut min_tree);
        let min_res: MinimizationResult = {
            rt::temp!(t_63, __Cr_function_8eaa9<*const basic_string<i8>>);
            Minimizer::Minimize(
                min_check,
                min_tree.get(),
                {
                    <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_ctor_Lambda_void_Lambda_647_f7a7c(
                        t_63.p(),
                        RunCoverageCounterChecks_Lambda_897 { _empty: 0 },
                    );
                    t_63.live()
                },
                std::ptr::null_mut::<SyntaxChecker>(),
            )
        };
        let stmt_invocations = <__Cr___atomic_base_65f19<usize>>::to_usize(
            &raw const (*Component::stats(Minimizer::Find(
                min_check,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"statements".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Component))
            .invocations
            .base
            .base,
        );
        {
            rt::temp!(t_64, basic_string<i8>);
            Checker::Check(
                checker,
                c"minimizer: unreferenced declarations and fixed-point stopping".as_ptr(),
                min_res.accepted == 1 && min_res.tests <= 8 && stmt_invocations == 1,
                {
                    StringPrintf(
                        t_64.p(),
                        c"tests %d, accepted %d, stmt_invocations %llu".as_ptr(),
                        rt::va!(min_res.tests, min_res.accepted, stmt_invocations as u64),
                    );
                    t_64.live()
                },
            );
        }
    }
    munmap(mapping, CoverageMap::kShmSize);
}

pub static RunCoverageCounterChecks_buckets: rt::Const<[[u32; 2]; 13]> = rt::Const::new([
    [1, 0],
    [2, 1],
    [3, 2],
    [4, 3],
    [7, 3],
    [8, 4],
    [15, 4],
    [16, 5],
    [31, 5],
    [32, 6],
    [127, 6],
    [128, 7],
    [255, 7],
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCoverageCounterChecks_Lambda_577 {
    pub map: *mut unique_ptr_CoverageMap,
    pub counters: *mut *mut u8,
    pub shared: *mut SharedCoverage,
    pub crash_results: *mut basic_string<i8>,
}

impl RunCoverageCounterChecks_Lambda_577 {
    #[inline]
    pub unsafe fn call(this: *const Self, hits: initializer_list_pair_u32_u8) {
        CoverageMap::ClearBitmap((*(*this).map).op_arrow());
        for at_1 in rt::each(hits.begin(), hits.end()) {
            let parts = at_1;
            let edge = __Cr_get_T_604_b0417::<u32, u8>(parts);
            let count = __Cr_get_T_604_94f2d::<u32, u8>(parts);
            *(*(*this).counters).offset(*edge as isize) = *count;
        }
        CoverageMap::Refresh((*(*this).map).op_arrow());
        let local = CoverageMap::EvaluateCrash((*(*this).map).op_arrow());
        let session =
            SharedCoverage::ClaimNewCrashEdges((*this).shared, CoverageMap::bitmap((*(*this).map).op_arrow()));
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::op_add_assign_string_ref((*this).crash_results, {
                StringPrintf(
                    t_1.p(),
                    c"%s%d%d".as_ptr(),
                    rt::va!(
                        if <basic_string<i8>>::__Cr_empty_const_672c8((*this).crash_results) {
                            rt::EMPTY.as_ptr()
                        } else {
                            c" ".as_ptr()
                        },
                        local as i32,
                        session as i32
                    ),
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCoverageCounterChecks_Lambda_632 {
    pub _empty: u8,
}

impl RunCoverageCounterChecks_Lambda_632 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> bool { rt::math::fabs(a - b) < 1e-6 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCoverageCounterChecks_Lambda_793 {
    pub _empty: u8,
}

impl RunCoverageCounterChecks_Lambda_793 {
    #[inline]
    pub unsafe fn call(this: *const Self, completed: usize, hit: usize, populate_pool: bool) -> i32 {
        rt::local!(cfg, FuzzConfig);
        FuzzConfig::ctor(cfg);
        let _cfg = rt::guard(cfg);
        (*cfg).randomize_d8_flags = true;
        rt::local!(fuzzer, Fuzzer);
        {
            rt::temp!(t_1, FuzzConfig);
            FuzzConfig::redline_ctor_FuzzConfig_ref_3972c(t_1.p(), cfg);
            Fuzzer::ctor(fuzzer, t_1.live());
        }
        let _fuzzer = rt::guard(fuzzer);
        {
            let mut t_3 = rt::room!([pair<u32, f64>; 1]);
            rt::temp!(t_2, vector_pair_u32_f64);
            vector_pair_u32_f64::__Cr_ctor_T_9a63f(
                t_2.p(),
                initializer_list_pair_u32_f64 {
                    __begin_: {
                        t_3 = [pair::<u32, f64>::__Cr_new_i32_ref_T_155_236b9(5, 100.0)];
                        &raw const t_3
                    } as *const pair<u32, f64>,
                    __size_: 1,
                },
            );
            Fuzzer::SetTargetsForTest(fuzzer, t_2.live());
        }
        if populate_pool {
            {
                rt::temp!(t_5, [basic_string<i8>; 1]);
                rt::temp!(t_4, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_5.p() as *mut basic_string<i8>,
                                c"--sentinel-pool-flag".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                Fuzzer::RecordTargetFlags(fuzzer, t_4.live(), 100.0);
            }
        }
        for i in 0..completed {
            Fuzzer::RecordTargetChild(fuzzer, i < hit);
        }
        let mut draw_rng = Random::new(12345);
        let mut sentinel_count: i32 = 0;
        for _ in 0..400i32 {
            rt::local!(drawn, vector_string);
            Fuzzer::DrawD8Flags(drawn, fuzzer, &raw mut draw_rng);
            let _drawn = rt::guard(drawn);
            if !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                find___wrap_iter_string_ptr::<21>(
                    vector_string::begin(drawn),
                    vector_string::end(drawn),
                    c"--sentinel-pool-flag".as_ptr() as *const [i8; 21],
                ),
                vector_string::end(drawn),
            ) {
                sentinel_count = sentinel_count.wrapping_add(1);
            }
        }
        sentinel_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCoverageCounterChecks_Lambda_897 {
    pub _empty: u8,
}

impl RunCoverageCounterChecks_Lambda_897 {
    #[inline]
    pub unsafe fn call(this: *const Self, src: *const basic_string<i8>) -> bool {
        <basic_string<i8>>::find_i8_ptr_usize_const(src, c"let keep = 1".as_ptr(), 0) != usize::MAX
            && <basic_string<i8>>::find_i8_ptr_usize_const(src, c"keep.m(1)".as_ptr(), 0) != usize::MAX
    }
}

/// Offline: optimized code features with one bit per edge. As with counters,
/// they do not count for the coverage, they weigh in the rarity strategy and
/// they do not admit a program.
pub unsafe fn RunCoverageBitsChecks(checker: *mut Checker) {
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let mut map = CoverageMap::Create(9996, error);
    let _map = rt::guard(&raw mut map);
    if !Checker::Check(
        checker,
        c"coverage bits: create a coverage map".as_ptr(),
        !op_eq::<CoverageMap, __Cr_default_delete_b7b17<CoverageMap>>(map, std::ptr::null_mut::<rt::c_void>()),
        error,
    ) {
        return;
    }
    let fd = shm_open(<basic_string<i8>>::__Cr_c_str_const_e0295(CoverageMap::shm_name(map.op_arrow())), 2, 0);
    let mapping: *mut rt::c_void = if fd < 0 {
        usize::MAX as *mut rt::c_void
    } else {
        mmap(std::ptr::null_mut::<rt::c_void>(), CoverageMap::kShmSize, 1 | 2, 1, fd, 0)
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != usize::MAX as *mut rt::c_void;
    if {
        rt::temp!(t_1, basic_string<i8>);
        !Checker::Check(checker, c"coverage bits: map the shared memory".as_ptr(), mapped, {
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                if mapped { rt::EMPTY.as_ptr() } else { strerror(*__errno_location()) },
                rt::zeroed!(allocator<i8>),
            );
            t_1.live()
        })
    } {
        return;
    }
    // A target with 80 code edges, 10 builtins blocks and 10 optimized code
    // features (inline-bool-flag) writes this header.
    let mut header = Header {
        magic: 0,
        version: 0,
        header_size: 0,
        shm_size: 0,
        mode: 0,
        bits_per_edge: 0,
        num_edges: 0,
        max_edges: 0,
        flags: 0,
        num_regions: 0,
        build_id_size: 0,
        reserved: 0,
        build_id: [0; kMaxBuildIdSize as usize],
        regions: [Region { kind: 0, first: 0, count: 0 }; kMaxRegions as usize],
    };
    header.magic = kMagic;
    header.version = kVersion;
    header.header_size = kHeaderSize;
    header.shm_size = CoverageMap::kShmSize as u32;
    header.mode = mode::kInlineBoolFlag;
    header.bits_per_edge = 1;
    header.num_edges = 100;
    header.max_edges = MaxEdges(header.shm_size as usize, 1);
    header.num_regions = 3;
    header.regions[0] = Region { kind: region_kind::kCode, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::kBuiltins, first: 81, count: 10 };
    header.regions[2] = Region { kind: region_kind::kOptimized, first: 91, count: 10 };
    memcpy(mapping, &raw mut header as *const rt::c_void, size_of::<Header>());
    let ok = CoverageMap::FinishInitialization(map.op_arrow(), error);
    Checker::Check(checker, c"coverage bits: read the header".as_ptr(), ok, error);
    if ok {
        let params = FeatureWeights_Params::new();
        let mut weights = FeatureWeights::Build(
            map.op_deref(),
            &raw const params,
            &rt::scoped(vector_pair_u32_f64::new()).0,
            &rt::scoped(vector_pair_u32_u32::new()).0,
        );
        let _weights = rt::guard(&raw mut weights);
        {
            rt::temp!(t_2, basic_string<i8>);
            Checker::Check(
                checker,
                c"coverage bits: optimized code features".as_ptr(),
                !CoverageMap::counters_mode(map.op_arrow())
                    && CoverageMap::num_edges(map.op_arrow()) == 100
                    && CoverageMap::counted_edges(map.op_arrow()) == 90
                    && CoverageMap::KindOf(map.op_arrow(), 95) == coverage_map_feature_kind::kOptimized
                    && FeatureWeights::Of(weights.op_arrow(), 95) == params.optimized
                    && FeatureWeights::Of(weights.op_arrow(), 85) == params.builtins
                    && FeatureWeights::Of(weights.op_arrow(), 10) == 1.0
                    && FeatureWeights::InFocus(weights.op_arrow(), 10)
                    && !FeatureWeights::InFocus(weights.op_arrow(), 95),
                {
                    StringPrintf(
                        t_2.p(),
                        c"counted %u, w(95) %g, w(85) %g, admits 95: %d".as_ptr(),
                        rt::va!(
                            CoverageMap::counted_edges(map.op_arrow()),
                            FeatureWeights::Of(weights.op_arrow(), 95),
                            FeatureWeights::Of(weights.op_arrow(), 85),
                            FeatureWeights::InFocus(weights.op_arrow(), 95) as i32
                        ),
                    );
                    t_2.live()
                },
            );
        }
    }
    munmap(mapping, CoverageMap::kShmSize);
}

pub unsafe fn RunSelftest(flags: *const Flags) -> i32 {
    let mut checker = Checker::new();
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    // Offline checks first: they need no target.
    RunCrashSignatureChecks(&raw mut checker);
    RunReprlBundleChecks(&raw mut checker);
    RunCoverageHeaderChecks(&raw mut checker);
    RunD8FlagProfileChecks(&raw mut checker);
    RunCoverageCounterChecks(&raw mut checker);
    RunCoverageBitsChecks(&raw mut checker);
    RunNodeKindChecks(&raw mut checker);
    RunPresetChecks(&raw mut checker);
    rt::local!(testdata, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        Flags::GetString(
            testdata,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testdata".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            {
                DefaultTestdataDir(t_1.p());
                t_1.live()
            },
        );
    }
    let _testdata = rt::guard(testdata);
    if <basic_string<i8>>::__Cr_empty_const_672c8(testdata) {
        {
            rt::temp!(t_2, basic_string<i8>);
            Checker::Check(&raw mut checker, c"selection: locate experimental/redline/testdata".as_ptr(), false, {
                <basic_string<i8>>::ctor_0(
                    t_2.p(),
                    c"not found next to the binary; pass --testdata=DIR".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            });
        }
    } else {
        RunSelectionChecks(
            &raw mut checker,
            testdata,
            Flags::GetBool(
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"write-golden".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                false,
            ),
        );
    }
    if Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"offline".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        rt::printf(c"selftest: %d passed, %d failed\n".as_ptr(), rt::va!(checker.passed(), checker.failed()));
        return if checker.failed() == 0 { kExitOk } else { kExitFailure };
    }
    rt::local!(target, TargetOptions);
    TargetOptions::ctor(target);
    let _target = rt::guard(target);
    if !TargetOptions::FromFlags(flags, target, error) {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitUsage;
    }
    // The respawn behaviour is part of what is tested; use a small value.
    (*target).max_execs_before_respawn = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max-execs-before-respawn".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        50,
    ) as i32;
    let speed_runs = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"speed-runs".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        200,
    ) as i32;
    {
        rt::temp!(t_3, basic_string<i8>);
        rt::printf(
            c"target: %s\n".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                TargetOptions::CommandLine(t_3.p(), target);
                t_3.live()
            })),
        );
    }
    let mut runner = ScriptRunner::Create(target, 0, error);
    let _runner = rt::guard(&raw mut runner);
    if !Checker::Check(
        &raw mut checker,
        c"create runner".as_ptr(),
        !op_eq::<ScriptRunner, __Cr_default_delete_b7b17<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>()),
        error,
    ) {
        return kExitFailure;
    }
    if !Checker::Check(
        &raw mut checker,
        c"REPRL handshake and coverage initialization".as_ptr(),
        ScriptRunner::Initialize(runner.op_arrow(), error),
        error,
    ) {
        return kExitFailure;
    }
    {
        rt::temp!(t_4, basic_string<i8>);
        Checker::Info(&raw mut checker, c"instrumented edges".as_ptr(), {
            StringPrintf(
                t_4.p(),
                c"%u".as_ptr(),
                rt::va!(CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow()))),
            );
            t_4.live()
        });
    }
    {
        let coverage = ScriptRunner::coverage(runner.op_arrow()) as *const CoverageMap;
        let header = CoverageMap::header(coverage);
        rt::local!(regions, basic_string<i8>);
        <basic_string<i8>>::ctor(regions);
        let _regions = rt::guard(regions);
        let mut i: u32 = 0;
        while i < (*header).num_regions {
            let region = (&raw const (*header).regions as *const Region).offset(i as isize);
            {
                rt::temp!(t_5, basic_string<i8>);
                StringPrintf(
                    t_5.p(),
                    c" %s %u..%u".as_ptr(),
                    rt::va!(
                        *(RunSelftest_kKinds.p() as *const *const i8).offset(if (*region).kind <= 3 {
                            (*region).kind
                        } else {
                            0u32
                        } as isize),
                        (*region).first,
                        (*region).first.wrapping_add((*region).count).wrapping_sub(1)
                    ),
                );
                <basic_string<i8>>::op_add_assign_string_ref(regions, t_5.live());
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            Checker::Info(&raw mut checker, c"coverage header".as_ptr(), {
                StringPrintf(
                    t_6.p(),
                    c"%s, %u bit(s) per edge,%s, build id %s".as_ptr(),
                    rt::va!(
                        CoverageMap::mode_name(coverage),
                        (*header).bits_per_edge,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(regions),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            CoverageMap::build_id(t_7.p(), coverage);
                            t_7.live()
                        })
                    ),
                );
                t_6.live()
            });
        }
    }
    rt::local!(result, ScriptRunner_Result_);
    ScriptRunner_Result_::ctor(result);
    let _result = rt::guard(result);
    // Basic outcomes.
    if {
        rt::temp!(t_8, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"empty script".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(t_8.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_8.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_9, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"empty script succeeds".as_ptr(),
                Execution::succeeded(&raw const (*result).execution),
                {
                    Describe(t_9.p(), &raw const (*result).execution);
                    t_9.live()
                },
            );
        }
    }
    if {
        rt::temp!(t_10, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"uncaught exception".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(
                    t_10.p(),
                    c"throw new Error('expected');".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_10.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_11, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"uncaught exception is reported as failed".as_ptr(),
                (*result).execution.outcome == outcome::kFailed,
                {
                    Describe(t_11.p(), &raw const (*result).execution);
                    t_11.live()
                },
            );
        }
    }
    if {
        rt::temp!(t_12, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"syntax error".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(t_12.p(), c"let let = ;".as_ptr(), rt::zeroed!(allocator<i8>));
                t_12.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_13, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"syntax error is reported as failed".as_ptr(),
                (*result).execution.outcome == outcome::kFailed,
                {
                    Describe(t_13.p(), &raw const (*result).execution);
                    t_13.live()
                },
            );
        }
    }
    // Output channels.
    if {
        rt::temp!(t_14, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"fuzzout".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(
                    t_14.p(),
                    c"redline('REDLINE_PRINT', 'hello fuzzout');".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_14.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"redline('REDLINE_PRINT') is captured".as_ptr(),
                Execution::succeeded(&raw const (*result).execution)
                    && <basic_string<i8>>::find_i8_ptr_usize_const(
                        &raw const (*result).execution.fuzzout,
                        c"hello fuzzout".as_ptr(),
                        0,
                    ) != usize::MAX,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_15.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_16.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_17.p(),
                                        {
                                            Describe(t_18.p(), &raw const (*result).execution);
                                            t_18.live()
                                        },
                                        c", fuzzout=\"".as_ptr(),
                                    );
                                    t_17.live()
                                },
                                &raw const (*result).execution.fuzzout,
                            );
                            t_16.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_15.live()
                },
            );
        }
    }
    if {
        rt::temp!(t_19, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"stdout".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(
                    t_19.p(),
                    c"print('hello stdout'); console.log('hello console');".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_19.live()
            },
            result,
        )
    } {
        let mut ok = Execution::succeeded(&raw const (*result).execution)
            && <basic_string<i8>>::find_i8_ptr_usize_const(
                &raw const (*result).execution.stdout_output,
                c"hello stdout".as_ptr(),
                0,
            ) != usize::MAX
            && <basic_string<i8>>::find_i8_ptr_usize_const(
                &raw const (*result).execution.stdout_output,
                c"hello console".as_ptr(),
                0,
            ) != usize::MAX;
        {
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            Checker::Check(&raw mut checker, c"stdout is captured".as_ptr(), ok, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_20.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_21.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_22.p(),
                                    {
                                        Describe(t_23.p(), &raw const (*result).execution);
                                        t_23.live()
                                    },
                                    c", stdout=\"".as_ptr(),
                                );
                                t_22.live()
                            },
                            &raw const (*result).execution.stdout_output,
                        );
                        t_21.live()
                    },
                    c"\"".as_ptr(),
                );
                t_20.live()
            });
        }
    }
    if {
        rt::temp!(t_24, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"stderr".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(
                    t_24.p(),
                    c"console.error('to stderr')".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_24.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_26, basic_string<i8>);
            rt::temp!(t_25, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"stderr is captured".as_ptr(),
                <basic_string<i8>>::find_i8_ptr_usize_const(
                    &raw const (*result).execution.stderr_output,
                    c"to stderr".as_ptr(),
                    0,
                ) != usize::MAX,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_25.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_26.p(),
                                c"stderr=\"".as_ptr(),
                                &raw const (*result).execution.stderr_output,
                            );
                            t_26.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_25.live()
                },
            );
        }
    }
    if {
        rt::temp!(t_27, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"output isolation".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(t_27.p(), c"print('second')".as_ptr(), rt::zeroed!(allocator<i8>));
                t_27.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_29, basic_string<i8>);
            rt::temp!(t_28, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"output of earlier executions is not leaked".as_ptr(),
                <basic_string<i8>>::find_i8_ptr_usize_const(
                    &raw const (*result).execution.stdout_output,
                    c"hello".as_ptr(),
                    0,
                ) == usize::MAX
                    && <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*result).execution.fuzzout),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_28.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_29.p(),
                                c"stdout=\"".as_ptr(),
                                &raw const (*result).execution.stdout_output,
                            );
                            t_29.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_28.live()
                },
            );
        }
    }
    // Timeouts.
    let timeout_us: usize = 300 * 1000;
    let stopwatch = Stopwatch::new();
    if ScriptRunner::Run_usize(
        runner.op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"while (true) {}".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        timeout_us,
        result,
        error,
    ) {
        let elapsed = Stopwatch::ElapsedUs(&raw const stopwatch);
        {
            rt::temp!(t_31, basic_string<i8>);
            rt::temp!(t_32, basic_string<i8>);
            rt::temp!(t_30, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"infinite loop times out".as_ptr(),
                (*result).execution.outcome == outcome::kTimedOut
                    && elapsed >= timeout_us
                    && elapsed < timeout_us.wrapping_mul(20),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_30.p(),
                        {
                            Describe(t_31.p(), &raw const (*result).execution);
                            t_31.live()
                        },
                        {
                            StringPrintf(t_32.p(), c", wall %.1f ms".as_ptr(), rt::va!(elapsed as f64 / 1000.0));
                            t_32.live()
                        },
                    );
                    t_30.live()
                },
            );
        }
    } else {
        Checker::Check(&raw mut checker, c"infinite loop times out".as_ptr(), false, error);
    }
    if {
        rt::temp!(t_33, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"after timeout".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(t_33.p(), c"1 + 1".as_ptr(), rt::zeroed!(allocator<i8>));
                t_33.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_34, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"target is respawned after a timeout".as_ptr(),
                Execution::succeeded(&raw const (*result).execution),
                {
                    Describe(t_34.p(), &raw const (*result).execution);
                    t_34.live()
                },
            );
        }
    }
    // Crashes.
    for c in rt::each_in(RunSelftest_crash_cases.p()) {
        rt::local!(script, basic_string<i8>);
        StringPrintf(script, c"redline('REDLINE_CRASH', %d)".as_ptr(), rt::va!((*c).kind));
        let _script = rt::guard(script);
        rt::local!(name, basic_string<i8>);
        StringPrintf(name, c"redline('REDLINE_CRASH', %d) [%s]".as_ptr(), rt::va!((*c).kind, (*c).description));
        let _name = rt::guard(name);
        if !RunOrFail(&raw mut checker, runner.get(), <basic_string<i8>>::__Cr_c_str_const_e0295(name), script, result)
        {
            continue;
        }
        let crashed = Execution::crashed(&raw const (*result).execution);
        if (*c).required {
            {
                rt::temp!(t_35, basic_string<i8>);
                Checker::Check(&raw mut checker, <basic_string<i8>>::__Cr_c_str_const_e0295(name), crashed, {
                    Describe(t_35.p(), &raw const (*result).execution);
                    t_35.live()
                });
            }
        } else {
            {
                rt::temp!(t_38, basic_string<i8>);
                rt::temp!(t_37, basic_string<i8>);
                rt::temp!(t_39, basic_string<i8>);
                rt::temp!(t_36, basic_string<i8>);
                Checker::Info(&raw mut checker, <basic_string<i8>>::__Cr_c_str_const_e0295(name), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_36.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                t_37.p(),
                                if crashed { c"crashes".as_ptr() } else { c"does not crash".as_ptr() },
                                {
                                    <basic_string<i8>>::ctor_0(t_38.p(), c" -- ".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_38.live()
                                },
                            );
                            t_37.live()
                        },
                        {
                            Describe(t_39.p(), &raw const (*result).execution);
                            t_39.live()
                        },
                    );
                    t_36.live()
                });
            }
        }
        if {
            rt::temp!(t_40, basic_string<i8>);
            RunOrFail(
                &raw mut checker,
                runner.get(),
                c"after crash".as_ptr(),
                {
                    <basic_string<i8>>::ctor_0(t_40.p(), c"1 + 1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_40.live()
                },
                result,
            )
        } {
            {
                rt::temp!(t_41, basic_string<i8>);
                Checker::Check(
                    &raw mut checker,
                    c"target is respawned after a crash".as_ptr(),
                    Execution::succeeded(&raw const (*result).execution),
                    {
                        Describe(t_41.p(), &raw const (*result).execution);
                        t_41.live()
                    },
                );
            }
        }
    }
    // Coverage.
    let kProgramA: *const i8 = c"function f(a) { let s = 0; for (let i = 0; i < a.length; i++) s += a[i]; return s; }\nlet arr = [1, 2.5, 'x', {}, null];\nfor (let j = 0; j < 100; j++) f(arr);\nclass C { #p = 1; get p() { return this.#p; } }\nnew C().p;\n".as_ptr();
    let kProgramB: *const i8 = c"let m = new Map(); for (let i = 0; i < 50; i++) m.set(i, 'v' + i);\nlet s = new Set([1, 2, 3]); [...m.keys()].filter(x => s.has(x));\nJSON.parse(JSON.stringify({a: [1, {b: 2}], c: 'd'}));\n/a(b+)c/.exec('xxabbbcxx'); new Date(0).toISOString();\n".as_ptr();
    let mut edges_a = vector_BigO::new();
    let _edges_a = rt::guard(&raw mut edges_a);
    if {
        rt::temp!(t_42, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"coverage A".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(t_42.p(), kProgramA, rt::zeroed!(allocator<i8>));
                t_42.live()
            },
            result,
        )
    } {
        vector_BigO::__Cr_op_assign_T_d372b(&raw mut edges_a, &raw const (*result).new_edges);
        {
            rt::temp!(t_43, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"first execution of a program finds new edges".as_ptr(),
                Execution::succeeded(&raw const (*result).execution)
                    && !vector_BigO::empty(&raw const (*result).new_edges),
                {
                    StringPrintf(
                        t_43.p(),
                        c"%zu new edges, %u hit".as_ptr(),
                        rt::va!(vector_BigO::size(&raw const (*result).new_edges), (*result).edges_hit),
                    );
                    t_43.live()
                },
            );
        }
    }
    if {
        rt::temp!(t_44, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"coverage A again".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(t_44.p(), kProgramA, rt::zeroed!(allocator<i8>));
                t_44.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_45, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"re-running the same program finds (almost) no new edges".as_ptr(),
                vector_BigO::size(&raw const (*result).new_edges).wrapping_mul(100)
                    < vector_BigO::size(&raw const edges_a).max(1),
                {
                    StringPrintf(
                        t_45.p(),
                        c"%zu new edges on second run vs %zu on first".as_ptr(),
                        rt::va!(
                            vector_BigO::size(&raw const (*result).new_edges),
                            vector_BigO::size(&raw const edges_a)
                        ),
                    );
                    t_45.live()
                },
            );
        }
    }
    if {
        rt::temp!(t_46, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"coverage B".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(t_46.p(), kProgramB, rt::zeroed!(allocator<i8>));
                t_46.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_47, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"a different program finds new edges".as_ptr(),
                Execution::succeeded(&raw const (*result).execution)
                    && !vector_BigO::empty(&raw const (*result).new_edges),
                {
                    StringPrintf(
                        t_47.p(),
                        c"%zu new edges".as_ptr(),
                        rt::va!(vector_BigO::size(&raw const (*result).new_edges)),
                    );
                    t_47.live()
                },
            );
        }
    }
    if {
        rt::temp!(t_48, basic_string<i8>);
        RunOrFail(
            &raw mut checker,
            runner.get(),
            c"coverage of failing program".as_ptr(),
            {
                <basic_string<i8>>::ctor_0(
                    t_48.p(),
                    c"let q = []; q.push(1); throw 1;".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_48.live()
            },
            result,
        )
    } {
        {
            rt::temp!(t_49, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"failed executions do not advance coverage".as_ptr(),
                (*result).execution.outcome == outcome::kFailed
                    && vector_BigO::empty(&raw const (*result).new_edges)
                    && (*result).edges_hit > 0,
                {
                    StringPrintf(
                        t_49.p(),
                        c"%zu new edges, %u hit".as_ptr(),
                        rt::va!(vector_BigO::size(&raw const (*result).new_edges), (*result).edges_hit),
                    );
                    t_49.live()
                },
            );
        }
    }
    // Determinism of edges across runs. V8 is not deterministic at the edge
    // level: GC timing, tiering decisions and concurrent compiler threads make
    // 5-15% of the edges of any script flaky (even `let x = 1 + 2;` shows ~6%).
    // This is the reason for the multi-run determinism check in the fuzzing
    // loop; here we only sanity-check that the stable core is large (a broken
    // coverage map would show up as near-random bitmaps) and report the rate.
    {
        let kProbes: [RunSelftest_Probe; 2] = [
            RunSelftest_Probe { name: c"trivial script".as_ptr(), script: c"let x = 1 + 2;".as_ptr() },
            RunSelftest_Probe { name: c"program A".as_ptr(), script: kProgramA },
        ];
        for probe in rt::each_in(&raw const kProbes) {
            let mut all_runs = vector_BigO::new();
            let _all_runs = rt::guard(&raw mut all_runs);
            rt::local!(any_run, set_u32);
            set_u32::ctor(any_run);
            let _any_run = rt::guard(any_run);
            let mut ok = true;
            for i in 0..5i32 {
                rt::local!(execution, Execution);
                Execution::ctor(execution);
                let _execution = rt::guard(execution);
                if !ScriptRunner::RunWithoutEvaluation(
                    runner.op_arrow(),
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*probe).script),
                    (*target).timeout_us,
                    execution,
                    error,
                ) {
                    ok = false;
                    break;
                }
                rt::local!(current, vector_BigO);
                CoverageMap::CurrentEdges(current, ScriptRunner::coverage(runner.op_arrow()));
                let _current = rt::guard(current);
                if i == 0 {
                    vector_BigO::__Cr_op_assign_T_d372b(&raw mut all_runs, current);
                } else {
                    let mut intersection = vector_BigO::new();
                    let _intersection = rt::guard(&raw mut intersection);
                    set_intersection_8470(
                        vector_BigO::begin(&raw mut all_runs),
                        vector_BigO::end(&raw mut all_runs),
                        vector_BigO::begin(current),
                        vector_BigO::end(current),
                        back_inserter::<vector_BigO>(&raw mut intersection),
                    );
                    vector_BigO::swap(&raw mut all_runs, &raw mut intersection);
                }
                set_u32::insert___wrap_iter_u32_ptr(any_run, vector_BigO::begin(current), vector_BigO::end(current));
            }
            let stable_pct: f64 = if set_u32::__Cr_empty_const_bcfa1(any_run) {
                0.0
            } else {
                100.0 * vector_BigO::size(&raw const all_runs) as f64 / set_u32::__Cr_size_const_35003(any_run) as f64
            };
            {
                rt::temp!(t_50, basic_string<i8>);
                rt::temp!(t_51, basic_string<i8>);
                StringPrintf(t_50.p(), c"edge nondeterminism of %s".as_ptr(), rt::va!((*probe).name));
                Checker::Info(&raw mut checker, <basic_string<i8>>::__Cr_c_str_const_e0295(t_50.live()), {
                    StringPrintf(
                        t_51.p(),
                        c"%zu edges in every one of 5 runs, %zu in at least one run (%.1f%% stable)".as_ptr(),
                        rt::va!(
                            vector_BigO::size(&raw const all_runs),
                            set_u32::__Cr_size_const_35003(any_run),
                            stable_pct
                        ),
                    );
                    t_51.live()
                });
            }
            {
                rt::temp!(t_52, basic_string<i8>);
                rt::temp!(t_53, basic_string<i8>);
                StringPrintf(
                    t_52.p(),
                    c"stable edge core of %s is >= 75%% of the union".as_ptr(),
                    rt::va!((*probe).name),
                );
                Checker::Check(
                    &raw mut checker,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(t_52.live()),
                    ok && !vector_BigO::empty(&raw const all_runs) && stable_pct >= 75.0,
                    {
                        StringPrintf(t_53.p(), c"%.1f%%".as_ptr(), rt::va!(stable_pct));
                        t_53.live()
                    },
                );
            }
        }
    }
    // Respawning.
    let spawns_before = ReprlChild::total_spawns(ScriptRunner::child(runner.op_arrow()));
    let runs = (*target).max_execs_before_respawn.wrapping_mul(2).wrapping_add(1);
    let mut ok = true;
    for _ in 0..runs {
        if !ScriptRunner::Run(
            runner.op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            result,
            error,
        ) || !Execution::succeeded(&raw const (*result).execution)
        {
            ok = false;
            break;
        }
    }
    let spawns = ReprlChild::total_spawns(ScriptRunner::child(runner.op_arrow())).wrapping_sub(spawns_before);
    {
        rt::temp!(t_54, basic_string<i8>);
        Checker::Check(
            &raw mut checker,
            c"target is respawned every max_execs_before_respawn runs".as_ptr(),
            ok && spawns >= 2,
            {
                StringPrintf(t_54.p(), c"%llu spawns in %d runs".as_ptr(), rt::va!(spawns as u64, runs));
                t_54.live()
            },
        );
    }
    // Random flags (randomize_d8_flags): a new target process gets new
    // flags, except while the flags are pinned.
    {
        rt::local!(random_target, TargetOptions);
        TargetOptions::redline_ctor_TargetOptions_ref_5ac21(random_target, target);
        let _random_target = rt::guard(random_target);
        let mut draws: i32 = 0;
        <__Cr_function_703b7<*mut vector_string>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_caeb0(
            &raw mut (*random_target).random_args,
            &mut RunSelftest_Lambda_1274 { draws: &raw mut draws },
        );
        let mut random_runner = ScriptRunner::Create(random_target, 1, error);
        let _random_runner = rt::guard(&raw mut random_runner);
        let mut ok = !op_eq::<ScriptRunner, __Cr_default_delete_b7b17<ScriptRunner>>(
            random_runner,
            std::ptr::null_mut::<rt::c_void>(),
        ) && ScriptRunner::Initialize(random_runner.op_arrow(), error);
        let mut first = vector_string::new();
        let _first = rt::guard(&raw mut first);
        let mut second = vector_string::new();
        let _second = rt::guard(&raw mut second);
        let mut pinned = vector_string::new();
        let _pinned = rt::guard(&raw mut pinned);
        let mut released = vector_string::new();
        let _released = rt::guard(&raw mut released);
        let respawn = RunSelftest_Lambda_1285 { random_runner: &raw mut random_runner, ok: &raw mut ok, result, error };
        if ok {
            {
                rt::temp!(t_55, vector_string);
                ReprlChild::CurrentArgs(t_55.p(), ScriptRunner::child(random_runner.op_arrow()));
                vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut first, t_55.live());
            }
            RunSelftest_Lambda_1285::call(&raw const respawn, &raw mut second);
            ReprlChild::Pin(ScriptRunner::child(random_runner.op_arrow()), true);
            RunSelftest_Lambda_1285::call(&raw const respawn, &raw mut pinned);
            ReprlChild::Pin(ScriptRunner::child(random_runner.op_arrow()), false);
            RunSelftest_Lambda_1285::call(&raw const respawn, &raw mut released);
        }
        let starts_with = RunSelftest_Lambda_1299 { _empty: 0 };
        {
            rt::temp!(t_56, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"random flags: a new target gets new flags, a pinned one keeps them".as_ptr(),
                ok && RunSelftest_Lambda_1299::call(&raw const starts_with, &raw const first, c"--stress-ic".as_ptr())
                    && RunSelftest_Lambda_1299::call(
                        &raw const starts_with,
                        &raw const second,
                        c"--no-stress-ic".as_ptr(),
                    )
                    && op_eq_string_allocator_string(&raw const pinned, &raw const second)
                    && RunSelftest_Lambda_1299::call(
                        &raw const starts_with,
                        &raw const released,
                        c"--stress-ic".as_ptr(),
                    )
                    && draws == 3,
                {
                    if ok {
                        StringPrintf(t_56.p(), c"%d draws".as_ptr(), rt::va!(draws));
                    } else {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_56.p(), error);
                    }
                    t_56.live()
                },
            );
        }
        // A respawn while pinned keeps the flags. Then Pin(false) kills the
        // target, because its flags ran max_execs_before_respawn runs, and the
        // next target draws new flags.
        let mut respawned = false;
        let mut killed = false;
        let mut kept = vector_string::new();
        let _kept = rt::guard(&raw mut kept);
        let mut renewed = vector_string::new();
        let _renewed = rt::guard(&raw mut renewed);
        if ok {
            ReprlChild::Pin(ScriptRunner::child(random_runner.op_arrow()), true);
            let spawns_before = ReprlChild::total_spawns(ScriptRunner::child(random_runner.op_arrow()));
            let mut i: i32 = 0;
            while ok && i < (*random_target).max_execs_before_respawn {
                ok = ScriptRunner::Run(
                    random_runner.op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    result,
                    error,
                ) && Execution::succeeded(&raw const (*result).execution);
                i = i.wrapping_add(1);
            }
            respawned = ReprlChild::total_spawns(ScriptRunner::child(random_runner.op_arrow())) > spawns_before;
            {
                rt::temp!(t_57, vector_string);
                ReprlChild::CurrentArgs(t_57.p(), ScriptRunner::child(random_runner.op_arrow()));
                vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut kept, t_57.live());
            }
            ReprlChild::Pin(ScriptRunner::child(random_runner.op_arrow()), false);
            killed = !ReprlChild::is_running(ScriptRunner::child(random_runner.op_arrow()));
            ok =
                ok && ScriptRunner::Run(
                    random_runner.op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    result,
                    error,
                ) && Execution::succeeded(&raw const (*result).execution);
            {
                rt::temp!(t_58, vector_string);
                ReprlChild::CurrentArgs(t_58.p(), ScriptRunner::child(random_runner.op_arrow()));
                vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut renewed, t_58.live());
            }
        }
        {
            rt::temp!(t_59, basic_string<i8>);
            Checker::Check(
                &raw mut checker,
                c"random flags: unpinning replaces a target with old flags".as_ptr(),
                ok && respawned
                    && op_eq_string_allocator_string(&raw const kept, &raw const released)
                    && killed
                    && RunSelftest_Lambda_1299::call(
                        &raw const starts_with,
                        &raw const renewed,
                        c"--no-stress-ic".as_ptr(),
                    )
                    && draws == 4,
                {
                    if ok {
                        StringPrintf(t_59.p(), c"%d draws".as_ptr(), rt::va!(draws));
                    } else {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_59.p(), error);
                    }
                    t_59.live()
                },
            );
        }
    }
    // Speed (informational).
    if speed_runs > 0 {
        let stopwatch = Stopwatch::new();
        let mut ok = true;
        for _ in 0..speed_runs {
            if !ScriptRunner::Run(
                runner.op_arrow(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"let x = 1 + 1;".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                result,
                error,
            ) {
                ok = false;
                break;
            }
        }
        let seconds = Stopwatch::ElapsedSeconds(&raw const stopwatch);
        {
            rt::temp!(t_60, basic_string<i8>);
            Checker::Info(&raw mut checker, c"execution speed".as_ptr(), {
                if ok {
                    StringPrintf(
                        t_60.p(),
                        c"%.0f execs/s for a trivial script (%d runs)".as_ptr(),
                        rt::va!(speed_runs as f64 / seconds, speed_runs),
                    );
                } else {
                    op_add_i8_char_traits_i8_allocator_i8(t_60.p(), c"failed: ".as_ptr(), error);
                }
                t_60.live()
            });
        }
    }
    rt::printf(c"selftest: %d passed, %d failed\n".as_ptr(), rt::va!(checker.passed(), checker.failed()));
    if checker.failed() == 0 { kExitOk } else { kExitFailure }
}

pub static RunSelftest_kKinds: rt::Const<[*const i8; 4]> =
    rt::Const::new([c"?".as_ptr(), c"code".as_ptr(), c"builtins".as_ptr(), c"optimized".as_ptr()]);

/// Crashes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftest_CrashCase {
    pub description: *const i8,
    pub kind: i32,
    pub required: bool,
}

pub static RunSelftest_crash_cases: rt::Const<[RunSelftest_CrashCase; 6]> = rt::Const::new([
    RunSelftest_CrashCase { description: c"IMMEDIATE_CRASH".as_ptr(), kind: 0, required: true },
    RunSelftest_CrashCase { description: c"CHECK failure".as_ptr(), kind: 1, required: true },
    RunSelftest_CrashCase { description: c"DCHECK failure".as_ptr(), kind: 2, required: false },
    RunSelftest_CrashCase { description: c"wild write".as_ptr(), kind: 3, required: true },
    RunSelftest_CrashCase { description: c"DEBUG build check".as_ptr(), kind: 8, required: false },
    RunSelftest_CrashCase { description: c"sandbox violation".as_ptr(), kind: 9, required: false },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftest_Probe {
    pub name: *const i8,
    pub script: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftest_Lambda_1274 {
    pub draws: *mut i32,
}

impl RunSelftest_Lambda_1274 {
    #[inline]
    pub unsafe fn call(ret: *mut vector_string, this: *const Self) {
        *(*this).draws = (*(*this).draws).wrapping_add(1);
        // Two harmless flags, so that the check can see which draw a target
        // process got.
        {
            rt::temp!(t_1, [basic_string<i8>; 1]);
            <basic_string<i8>>::ctor_0(
                t_1.p() as *mut basic_string<i8>,
                if *(*this).draws % 2 == 1 { c"--stress-ic".as_ptr() } else { c"--no-stress-ic".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                ret,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 1 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftest_Lambda_1285 {
    pub random_runner: *mut unique_ptr_ScriptRunner,
    pub ok: *mut bool,
    pub result: *mut ScriptRunner_Result_,
    pub error: *mut basic_string<i8>,
}

impl RunSelftest_Lambda_1285 {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut vector_string) {
        ReprlChild::Kill(ScriptRunner::child((*(*this).random_runner).op_arrow()));
        *(*this).ok = *(*this).ok
            && ScriptRunner::Run(
                (*(*this).random_runner).op_arrow(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                (*this).result,
                (*this).error,
            )
            && Execution::succeeded(&raw const (*(*this).result).execution);
        {
            rt::temp!(t_1, vector_string);
            ReprlChild::CurrentArgs(t_1.p(), ScriptRunner::child((*(*this).random_runner).op_arrow()));
            vector_string::__Cr_op_assign_vector_string_ref_03688(args, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftest_Lambda_1299 {
    pub _empty: u8,
}

impl RunSelftest_Lambda_1299 {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *const vector_string, flag: *const i8) -> bool {
        !vector_string::empty(args) && op_eq_i8_char_traits_i8_allocator_i8(vector_string::front_const(args), flag)
    }
}

pub static kSelftestCommand: rt::Const<Command> = rt::Const::new(Command { name: c"selftest".as_ptr(), summary: c"Check that the execution layer works against a target".as_ptr(), usage: c"usage: redline selftest --d8=PATH [options] | --offline [options]\n\nRuns a series of checks against the target: REPRL handshake, outcome\nclassification (success, exception, timeout, crash), output capture,\ncoverage evaluation, edge determinism and respawning. Prints PASS/FAIL\nper check and exits with 1 if any check failed.\n\nBefore the target checks it runs the offline selection checks: the\ndefault seed, partner, mutator and generator strategies must reproduce\nthe picks recorded in experimental/redline/testdata/selection/*.trace.\n\noptions:\n  --speed-runs=N     executions for the speed measurement (200)\n  --offline          only the checks that need no target (--d8 not needed)\n  --testdata=DIR     experimental/redline/testdata (default: found next to the binary)\n  --write-golden     rewrite the selection traces instead of comparing them\n                     (only for an intended change of the default picks)\n".as_ptr(), run: Some(RunSelftest) });
