// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_command.cc

use crate::experimental::redline::base::file_util::redline_data_dir;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::commands::selftest_checker::Checker;
use crate::experimental::redline::commands::selftest_selection::{
    run_node_kind_checks, run_preset_checks, run_selection_checks,
};
use crate::experimental::redline::copies::lib::memory;
use crate::experimental::redline::copies::lib::algorithm::any_of_str;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{SelectionConfig, SelectorRegistry};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::corpus::feature_weights::{FeatureWeights, FeatureWeightsParams};
use crate::experimental::redline::d8::cov::{
    HEADER_SIZE, Header, MAGIC, MAX_BUILD_ID_SIZE, MAX_REGIONS, Mode, Region, VERSION, max_edges, region_kind,
};
use crate::experimental::redline::engine::config::FuzzConfig;
use crate::experimental::redline::engine::crash::{CrashSignature, make_reprl_bundle};
use crate::experimental::redline::engine::d8_flags::{
    D8FlagProfile, combine_d8_flags, effective_target_guided_chance, parse_d8_flag_profile, random_d8_flags,
    sanitize_d8_flags,
};
use crate::experimental::redline::engine::fuzzer::Fuzzer;
use crate::experimental::redline::engine::shared_coverage::SharedCoverage;
use crate::experimental::redline::exec::coverage::{CoverageMap, CoverageMapWatch, FeatureKind};
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome_name};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunnerResult};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::minimizer::minimizer::{MinimizationResult, Minimizer, MinimizerOptions};
use crate::imports::{__errno_location, close, mmap, munmap, pwrite, shm_open, strcmp, strerror, strtoll};
use crate::lib::algorithm;
use crate::lib::algorithm::{find_string, find_wrap_iter_2, find_wrap_iter_4, set_intersection};
use crate::lib::atomic::{__atomic_base, __cxx_atomic_base_impl};
use crate::lib::functional::{function, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::abs_f64;
use crate::lib::memory::{
    ProgramPtr, UniquePtrProgram, allocator, default_delete, eq_unique_ptr, eq_x_const, shared_ptr, unique_ptr,
};
use crate::lib::set::{SetStringString, SetU32Allocator};
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{CallWithSeed, Call_3};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorU32PairF64, VectorU32PairU32, eq, vector};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;

// "redline selftest": end-to-end checks of the execution layer against a
// real target. Modeled on Fuzzilli's startup tests, extended with the
// behaviours the fuzzer relies on (timeouts, respawning, output capture,
// coverage evaluation and edge determinism). Prints one PASS/FAIL line per
// check and exits non-zero if any check failed.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"selftest".as_ptr());

pub unsafe fn describe(ret: *mut string, e: *const Execution) {
    string_printf(
        ret,
        c"%s (exit code %d, signal %d, %.1f ms)".as_ptr(),
        rt::va!(outcome_name((*e).outcome), (*e).exit_code, (*e).signal, (*e).exec_time_us as f64 / 1000.0),
    );
}

/// Runs `script` and returns false on infrastructure failure (reported as
/// a failed check).
pub unsafe fn run_or_fail(
    checker: *mut Checker,
    runner: *mut ScriptRunner,
    name: *const i8,
    script: *const string,
    result: *mut ScriptRunnerResult,
) -> bool {
    rt::scoped!(string, error = string::new());
    if !ScriptRunner::run(runner, string::to_string_view(script), result, &raw mut error) {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"execution failed: ".as_ptr(), &raw const error);
            Checker::check(checker, name, false, t.live());
        }
        return false;
    }
    true
}

/// experimental/redline/testdata, found from the location of the binary, or
/// empty. Look for testdata/selection so we do not pick up unrelated
/// out/<dir>/testdata directories created by other build targets.
pub unsafe fn default_testdata_dir(ret: *mut string) {
    rt::object!(
        string,
        selection =
            redline_data_dir(&rt::scoped(string::with_s(c"testdata/selection".as_ptr(), rt::zeroed!(allocator<i8>))).0)
    );
    if !string::empty(selection) {
        string::substr(ret, selection, 0, string::rfind_2(selection, b'/' as i8, usize::MAX));
        return;
    }
    redline_data_dir(ret, &rt::scoped(string::with_s(c"testdata".as_ptr(), rt::zeroed!(allocator<i8>))).0);
}

/// Offline: the profiles of the random d8 flags. The Turbolev profile must not
/// draw the flags that only Maglev reads, and the Maglev profile must not draw
/// the Turbolev and Turboshaft flags.
pub unsafe fn run_d8_flag_profile_checks(checker: *mut Checker) {
    // Returns the first flag of 500 draws that starts with one of `prefixes`
    // and is not in `allowed`.
    let draws_any = |ret: *mut string,
                     profile: D8FlagProfile,
                     prefixes: initializer_list<*const i8>,
                     allowed: initializer_list<*const i8>| {
        let mut rng = Random::new(7);
        *ret = string::new();
        let _found = rt::guard(ret);
        let mut i: i32 = 0;
        while i < 500 && string::empty(ret) {
            {
                rt::object!(vector<string, allocator<string>>, range = random_d8_flags(&raw mut rng, profile, &rt::scoped(vector::<string, allocator<string>>::new()).0));
                for flag in rt::each(
                    vector::<string, allocator<string>>::begin_mut(range).__i,
                    vector::<string, allocator<string>>::end_mut(range).__i,
                ) {
                    if any_of_str(allowed.begin(), allowed.end(), move |name: *const i8| eq_str(flag, name)) {
                        continue;
                    }
                    for prefix in rt::values(prefixes.begin(), prefixes.end()) {
                        if string::rfind_str(flag, prefix, 0) == 0 {
                            string::assign_str_str_2(ret, flag);
                        }
                    }
                }
            }
            i += 1;
        }
        core::mem::forget(_found);
    };
    let mut parsed = D8FlagProfile::Maglev;
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        Checker::check(
            checker,
            c"random flags: the profile names parse".as_ptr(),
            parse_d8_flag_profile(
                {
                    *t.p() = string::with_s(c"turbolev".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw mut parsed,
            ) && matches!(parsed, D8FlagProfile::Turbolev)
                && parse_d8_flag_profile(
                    {
                        *t_2.p() = string::with_s(c"maglev".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw mut parsed,
                )
                && matches!(parsed, D8FlagProfile::Maglev)
                && !parse_d8_flag_profile(
                    {
                        *t_3.p() = string::with_s(c"turbofan".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw mut parsed,
                ),
            {
                *t_4.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
        );
    }
    // Turbolev builds its graph with the Maglev graph builder, so it also reads
    // the Maglev assertions and the allowed --no-maglev- flags. Only Turbolev
    // reads --maglev-range-analysis.
    let mut maglev_only = rt::room!(string);
    draws_any(
        &raw mut maglev_only,
        D8FlagProfile::Turbolev,
        initializer_list::<*const i8>::of(&[
            c"--maglev-future".as_ptr(),
            c"--maglev-non-eager".as_ptr(),
            c"--max-maglev".as_ptr(),
            c"--optimize-on-next-call-optimizes-to-maglev".as_ptr(),
            c"--no-maglev-".as_ptr(),
            c"--maglev-as-top-tier".as_ptr(),
            c"--maglev-inline-api-calls".as_ptr(),
        ]),
        initializer_list::<*const i8>::of(&[
            c"--no-maglev-inlining".as_ptr(),
            c"--no-maglev-poly-calls".as_ptr(),
            c"--no-maglev-escape-analysis".as_ptr(),
            c"--no-maglev-optimistic-peeled-loops".as_ptr(),
            c"--no-maglev-truncation".as_ptr(),
            c"--no-maglev-cse".as_ptr(),
            c"--no-maglev-range-analysis".as_ptr(),
        ]),
    );
    let _maglev_only = rt::guard(&raw mut maglev_only);
    Checker::check(
        checker,
        c"random flags: the turbolev profile draws no Maglev-only flag".as_ptr(),
        string::empty(&raw const maglev_only),
        &raw const maglev_only,
    );
    let turbolev_has_maglev_assert: bool = {
        let mut t = rt::room!([*const i8; 1]);
        let mut t_2 = rt::room!([*const i8; 1]);
        rt::temp!(t_3, string);
        let mut t_4 = rt::room!([*const i8; 1]);
        rt::temp!(t_5, string);
        draws_any(
            t_3.p(),
            D8FlagProfile::Turbolev,
            initializer_list::<*const i8>::of({
                t = [c"--maglev-assert".as_ptr()];
                &raw const t
            }),
            initializer_list::<*const i8>::of({
                t_2 = [c"--maglev-assert-types".as_ptr()];
                &raw const t_2
            }),
        );
        !string::empty(t_3.live())
            && !string::empty({
                draws_any(
                    t_5.p(),
                    D8FlagProfile::Turbolev,
                    initializer_list::<*const i8>::of({
                        t_4 = [c"--maglev-assert-types".as_ptr()];
                        &raw const t_4
                    }),
                    initializer_list::<*const i8>::new(),
                );
                t_5.live()
            })
    };
    Checker::check(
        checker,
        c"random flags: the turbolev profile draws Maglev assertions".as_ptr(),
        turbolev_has_maglev_assert,
        &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    let mut turbolev_only = rt::room!(string);
    draws_any(
        &raw mut turbolev_only,
        D8FlagProfile::Maglev,
        initializer_list::<*const i8>::of(&[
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
        ]),
        initializer_list::<*const i8>::new(),
    );
    let _turbolev_only = rt::guard(&raw mut turbolev_only);
    Checker::check(
        checker,
        c"random flags: the maglev profile draws no Turbolev flag".as_ptr(),
        string::empty(&raw const turbolev_only),
        &raw const turbolev_only,
    );
    // The rules of the draw. A draw names each flag at most once. A flag that
    // needs another flag comes only with that flag. The cumulative inlining
    // limit is not smaller than the limit for one function.
    let name_of = |ret: *mut string, flag: *const string| {
        string::substr(ret, flag, 0, string::find_2(flag, b'=' as i8, 0));
    };
    let value_of = |flag: *const string| -> isize {
        let eq = string::find_2(flag, b'=' as i8, 0);
        (if eq == usize::MAX {
            -1i64
        } else {
            strtoll(string::c_str(flag).add(eq).add(1), std::ptr::null_mut::<*mut i8>(), 10)
        }) as isize
    };
    rt::scoped!(string, bad_draw = string::new());
    {
        let mut t = rt::room!([D8FlagProfile; 2]);
        *(&raw mut t as *mut D8FlagProfile) = D8FlagProfile::Maglev;
        *(&raw mut t as *mut D8FlagProfile).add(1) = D8FlagProfile::Turbolev;
        let range = initializer_list::<D8FlagProfile>::of(&raw mut t);
        for profile in rt::values(range.begin(), range.end()) {
            let mut rng = Random::new(11);
            let mut i: i32 = 0;
            while i < 500 && string::empty(&raw const bad_draw) {
                {
                    rt::object!(vector<string, allocator<string>>, flags = random_d8_flags(&raw mut rng, profile, &rt::scoped(vector::<string, allocator<string>>::new()).0));
                    rt::object!(names = SetStringString::construct());
                    let mut size: isize = -1;
                    let mut chaos = false;
                    for flag in rt::each(
                        vector::<string, allocator<string>>::begin_mut(flags).__i,
                        vector::<string, allocator<string>>::end_mut(flags).__i,
                    ) {
                        let mut name = rt::room!(string);
                        name_of(&raw mut name, flag);
                        let _name = rt::guard(&raw mut name);
                        if !SetStringString::insert_copy_string(names, &raw const name).second {
                            {
                                rt::temp!(t_2, string);
                                add_str_copy(t_2.p(), c"two ".as_ptr(), &raw const name);
                                string::assign_move(&raw mut bad_draw, t_2.live());
                            }
                        } else if eq_str(&raw const name, c"--max-inlined-bytecode-size".as_ptr()) {
                            size = value_of(flag);
                        } else if eq_str(&raw const name, c"--max-inlined-bytecode-size-cumulative".as_ptr())
                            && (size < 0 || value_of(flag) < size)
                        {
                            {
                                rt::temp!(t_2, string);
                                add_copy_copy_str(
                                    t_2.p(),
                                    flag,
                                    c" without a smaller --max-inlined-bytecode-size".as_ptr(),
                                );
                                string::assign_move(&raw mut bad_draw, t_2.live());
                            }
                        } else if eq_str(&raw const name, c"--scavenger-chaos-mode".as_ptr()) {
                            chaos = true;
                        } else if eq_str(&raw const name, c"--scavenger-chaos-mode-threshold".as_ptr()) && !chaos {
                            {
                                rt::temp!(t_2, string);
                                add_copy_copy_str(t_2.p(), flag, c" without --scavenger-chaos-mode".as_ptr());
                                string::assign_move(&raw mut bad_draw, t_2.live());
                            }
                        }
                    }
                    if string::empty(&raw const bad_draw) {
                        if {
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, string);
                            *t_2.p() = string::with_s(c"--verify-bytecode-full".as_ptr(), rt::zeroed!(allocator<i8>));
                            SetStringString::count_string(names, t_2.live()) > 0
                                && SetStringString::count_string(names, {
                                    *t_3.p() =
                                        string::with_s(c"--verify-bytecode-light".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_3.live()
                                }) > 0
                        } {
                            string::assign_str_2(
                                &raw mut bad_draw,
                                c"both --verify-bytecode-full and --verify-bytecode-light".as_ptr(),
                            );
                        } else if {
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, string);
                            *t_2.p() = string::with_s(c"--no-sparkplug".as_ptr(), rt::zeroed!(allocator<i8>));
                            SetStringString::count_string(names, t_2.live()) > 0
                                && SetStringString::count_string(names, {
                                    *t_3.p() =
                                        string::with_s(c"--always-sparkplug".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_3.live()
                                }) > 0
                        } {
                            string::assign_str_2(
                                &raw mut bad_draw,
                                c"both --no-sparkplug and --always-sparkplug".as_ptr(),
                            );
                        } else if {
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, string);
                            rt::temp!(t_4, string);
                            *t_2.p() = string::with_s(c"--assert-types".as_ptr(), rt::zeroed!(allocator<i8>));
                            SetStringString::count_string(names, t_2.live()) > 0
                                && (SetStringString::count_string(names, {
                                    *t_3.p() = string::with_s(
                                        c"--stress-concurrent-inlining".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                }) > 0
                                    || SetStringString::count_string(names, {
                                        *t_4.p() = string::with_s(
                                            c"--stress-concurrent-inlining-attach-code".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_4.live()
                                    }) > 0)
                        } {
                            string::assign_str_2(
                                &raw mut bad_draw,
                                c"--assert-types with --stress-concurrent-inlining".as_ptr(),
                            );
                        }
                    }
                }
                i += 1;
            }
        }
    }
    Checker::check(
        checker,
        c"random flags: a draw names each flag once, with the flags it needs".as_ptr(),
        string::empty(&raw const bad_draw),
        &raw const bad_draw,
    );
    // --single-threaded and --assert-types stop the extra jobs of
    // --stress-concurrent-inlining.
    let registry = TunableRegistry::instance();
    rt::scoped!(string, error = string::new());
    let set = TunableRegistry::set(registry, string_view::of(c"flags.single_threaded"), 1.0, &raw mut error)
        && TunableRegistry::set(registry, string_view::of(c"flags.stress_concurrent_inlining"), 1.0, &raw mut error)
        && TunableRegistry::set(
            registry,
            string_view::of(c"flags.stress_concurrent_inlining_attach_code"),
            1.0,
            &raw mut error,
        );
    let mut concurrent = rt::room!(string);
    if set {
        draws_any(
            &raw mut concurrent,
            D8FlagProfile::Turbolev,
            initializer_list::<*const i8>::of(&[c"--stress-concurrent-inlining".as_ptr()]),
            initializer_list::<*const i8>::new(),
        );
    } else {
        concurrent = string::new_copy(&raw const error);
    }
    let _concurrent = rt::guard(&raw mut concurrent);
    TunableRegistry::reset(registry);
    Checker::check(
        checker,
        c"random flags: --single-threaded comes without --stress-concurrent-inlining".as_ptr(),
        set && string::empty(&raw const concurrent),
        &raw const concurrent,
    );
    let set_assert = TunableRegistry::set(registry, string_view::of(c"flags.assert_types"), 1.0, &raw mut error)
        && TunableRegistry::set(registry, string_view::of(c"flags.stress_concurrent_inlining"), 1.0, &raw mut error)
        && TunableRegistry::set(
            registry,
            string_view::of(c"flags.stress_concurrent_inlining_attach_code"),
            1.0,
            &raw mut error,
        );
    let mut assert_concurrent = rt::room!(string);
    if set_assert {
        draws_any(
            &raw mut assert_concurrent,
            D8FlagProfile::Turbolev,
            initializer_list::<*const i8>::of(&[c"--stress-concurrent-inlining".as_ptr()]),
            initializer_list::<*const i8>::new(),
        );
    } else {
        assert_concurrent = string::new_copy(&raw const error);
    }
    let _assert_concurrent = rt::guard(&raw mut assert_concurrent);
    TunableRegistry::reset(registry);
    Checker::check(
        checker,
        c"random flags: --assert-types comes without --stress-concurrent-inlining".as_ptr(),
        set_assert && string::empty(&raw const assert_concurrent),
        &raw const assert_concurrent,
    );
    // A fixed --single-threaded or --assert-types also removes the
    // --stress-concurrent-inlining flags. Without a fixed flag, the same
    // tunables give these flags in each draw.
    let fixed_draws = |fixed: *const vector<string, allocator<string>>| -> i32 {
        let mut rng = Random::new(19);
        let mut with_concurrent: i32 = 0;
        for _ in 0..100i32 {
            {
                rt::object!(vector<string, allocator<string>>, range = random_d8_flags(&raw mut rng, D8FlagProfile::Turbolev, fixed));
                for flag in rt::each(
                    vector::<string, allocator<string>>::begin_mut(range).__i,
                    vector::<string, allocator<string>>::end_mut(range).__i,
                ) {
                    if string::rfind_str(flag, c"--stress-concurrent-inlining".as_ptr(), 0) == 0 {
                        with_concurrent = with_concurrent.wrapping_add(1);
                        break;
                    }
                }
            }
        }
        with_concurrent
    };
    let set_concurrent =
        TunableRegistry::set(registry, string_view::of(c"flags.stress_concurrent_inlining"), 1.0, &raw mut error)
            && TunableRegistry::set(
                registry,
                string_view::of(c"flags.stress_concurrent_inlining_attach_code"),
                1.0,
                &raw mut error,
            );
    let no_fixed: i32 = fixed_draws(&rt::scoped(vector::<string, allocator<string>>::new()).0);
    let fixed_st: i32 = fixed_draws(
        &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
            string,
        >::of(
            &rt::scoped([string::with_s(c"--single-threaded".as_ptr(), rt::zeroed!(allocator<i8>))]).0,
        )))
        .0,
    );
    let fixed_assert: i32 = fixed_draws(
        &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
            string,
        >::of(
            &rt::scoped([string::with_s(c"--assert-types".as_ptr(), rt::zeroed!(allocator<i8>))]).0,
        )))
        .0,
    );
    TunableRegistry::reset(registry);
    {
        rt::temp!(t, string);
        Checker::check(
            checker,
            c"random flags: a fixed --single-threaded or --assert-types removes --stress-concurrent-inlining".as_ptr(),
            set_concurrent && no_fixed == 100 && fixed_st == 0 && fixed_assert == 0,
            {
                string_printf(
                    t.p(),
                    c"no fixed flag %d, --single-threaded %d, --assert-types %d".as_ptr(),
                    rt::va!(no_fixed, fixed_st, fixed_assert),
                );
                t.live()
            },
        );
    }
    // --maglev-as-top-tier turns off Turbofan and Turbolev, and turns on Maglev.
    // Like Fuzzilli, the Maglev profile draws it only with a fixed
    // --no-turbofan. A fixed or drawn --turbofan, --turbolev or --no-maglev
    // removes it.
    let top_tier_draws = |fixed: *const vector<string, allocator<string>>| -> i32 {
        let mut rng = Random::new(23);
        let mut with_top_tier: i32 = 0;
        for _ in 0..100i32 {
            rt::object!(vector<string, allocator<string>>, flags = random_d8_flags(&raw mut rng, D8FlagProfile::Maglev, fixed));
            if !eq_wrap_iter_wrap_iter::<string>(
                find_string::<[i8; 21]>(
                    vector::<string, allocator<string>>::begin(flags),
                    vector::<string, allocator<string>>::end(flags),
                    rt::literal(b"--maglev-as-top-tier\0"),
                ),
                vector::<string, allocator<string>>::end(flags),
            ) {
                with_top_tier = with_top_tier.wrapping_add(1);
            }
        }
        with_top_tier
    };
    let sanitized_has_top_tier = |other: *const i8| -> bool {
        rt::scoped!(vector<string, allocator<string>>, flags = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(&rt::scoped([string::with_s(c"--maglev-as-top-tier".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(other, rt::zeroed!(allocator<i8>))]).0)));
        sanitize_d8_flags(&raw mut flags, &rt::scoped(vector::<string, allocator<string>>::new()).0);
        !eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 21]>(
                vector::<string, allocator<string>>::begin_mut(&raw mut flags),
                vector::<string, allocator<string>>::end_mut(&raw mut flags),
                rt::literal(b"--maglev-as-top-tier\0"),
            ),
            vector::<string, allocator<string>>::end_mut(&raw mut flags),
        )
    };
    let set_top_tier =
        TunableRegistry::set(registry, string_view::of(c"flags.maglev_as_top_tier"), 1.0, &raw mut error);
    let top_no_fixed: i32 = top_tier_draws(&rt::scoped(vector::<string, allocator<string>>::new()).0);
    let top_no_turbofan: i32 = top_tier_draws(
        &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
            string,
        >::of(
            &rt::scoped([string::with_s(c"--no-turbofan".as_ptr(), rt::zeroed!(allocator<i8>))]).0,
        )))
        .0,
    );
    let top_turbolev: i32 = top_tier_draws(
        &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
            string,
        >::of(
            &rt::scoped([
                string::with_s(c"--no-turbofan".as_ptr(), rt::zeroed!(allocator<i8>)),
                string::with_s(c"--turbolev".as_ptr(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        )))
        .0,
    );
    let top_no_maglev: i32 = top_tier_draws(
        &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
            string,
        >::of(
            &rt::scoped([
                string::with_s(c"--no-turbofan".as_ptr(), rt::zeroed!(allocator<i8>)),
                string::with_s(c"--no-maglev".as_ptr(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        )))
        .0,
    );
    let top_disabled: i32 = top_tier_draws(
        &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
            string,
        >::of(
            &rt::scoped([
                string::with_s(c"--no-turbofan".as_ptr(), rt::zeroed!(allocator<i8>)),
                string::with_s(c"--disable-optimizing-compilers".as_ptr(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        )))
        .0,
    );
    TunableRegistry::reset(registry);
    let drawn_removed = !sanitized_has_top_tier(c"--turbofan".as_ptr())
        && !sanitized_has_top_tier(c"--turbolev".as_ptr())
        && !sanitized_has_top_tier(c"--no-maglev".as_ptr())
        && sanitized_has_top_tier(c"--no-turbofan".as_ptr());
    {
        rt::temp!(t, string);
        Checker::check(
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
                string_printf(t.p(), c"no fixed flag %d, --no-turbofan %d, --turbolev %d, --no-maglev %d, --disable-optimizing-compilers %d, drawn %d".as_ptr(), rt::va!(top_no_fixed, top_no_turbofan, top_turbolev, top_no_maglev, top_disabled, if drawn_removed { 1i32 } else { 0i32 }));
                t.live()
            },
        );
    }
}

/// Offline: crash signatures. A recursion that overflows the stack must get
/// the same signature wherever the stack ran out; other crashes keep their
/// first frames.
pub unsafe fn run_crash_signature_checks(checker: *mut Checker) {
    let frame = |ret: *mut string, mangled: *const i8| {
        string_printf(ret, c"./d8(%s+0x10)[0x5555]\n".as_ptr(), rt::va!(mangled));
    };
    let trace = move |ret: *mut string, top: *const i8, depth: i32| {
        rt::scoped!(
            string,
            text =
                string::with_s(c"Received signal 11 SEGV_MAPERR 7ffd00000ff8\n\n".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        string::add_assign_2(&raw mut text, c"==== C stack trace ===============================\n\n".as_ptr());
        {
            rt::temp!(t, string);
            frame(t.p(), top);
            string::add_assign(&raw mut text, t.live());
        }
        let mut cycle: [*const i8; 3] =
            [c"_ZN2v88internal3FooEv".as_ptr(), c"_ZN2v88internal3BarEv".as_ptr(), c"_ZN2v88internal3BazEv".as_ptr()];
        for i in 0..depth {
            {
                rt::temp!(t, string);
                frame(t.p(), *(&raw mut cycle as *mut *const i8).offset((i % 3) as isize));
                string::add_assign(&raw mut text, t.live());
            }
        }
        add_copy_copy_str(ret, &raw const text, c"[end of stack trace]\n".as_ptr());
    };
    rt::local!(a, CrashSignature);
    {
        rt::temp!(t, string);
        trace(t.p(), c"_ZN2v88internal4Top1Ev".as_ptr(), 57);
        CrashSignature::from_output(a, 11, 0, t.live());
    }
    let _a = rt::guard(a);
    rt::local!(b, CrashSignature);
    {
        rt::temp!(t, string);
        trace(t.p(), c"_ZN2v88internal4Top2Ev".as_ptr(), 55);
        CrashSignature::from_output(b, 11, 0, t.live());
    }
    let _b = rt::guard(b);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Checker::check(
            checker,
            c"crash signature: a stack overflow does not depend on the faulting frame".as_ptr(),
            CrashSignature::eq(a, b),
            {
                add_copy(
                    t_2.p(),
                    {
                        add_copy_copy_str(t.p(), &raw const (*a).text, c" vs ".as_ptr());
                        t.live()
                    },
                    &raw const (*b).text,
                );
                t_2.live()
            },
        );
    }
    Checker::check(
        checker,
        c"crash signature: a stack overflow names its recursion".as_ptr(),
        eq_str(
            &raw const (*a).text,
            c"sig11 SEGV_MAPERR stack-overflow v8::internal::Bar | v8::internal::Baz | v8::internal::Foo".as_ptr(),
        ),
        &raw const (*a).text,
    );
    rt::local!(c, CrashSignature);
    {
        rt::temp!(t, string);
        trace(t.p(), c"_ZN2v88internal4Top1Ev".as_ptr(), 2);
        CrashSignature::from_output(c, 11, 0, t.live());
    }
    let _c = rt::guard(c);
    Checker::check(
        checker,
        c"crash signature: other crashes keep their first three frames".as_ptr(),
        eq_str(
            &raw const (*c).text,
            c"sig11 SEGV_MAPERR v8::internal::Top1 < v8::internal::Foo < v8::internal::Bar".as_ptr(),
        ),
        &raw const (*c).text,
    );
    rt::object!(d = CrashSignature::from_output(5, 0, &rt::scoped(string::with_s(c"abort: CSA_DCHECK failed: Torque assert 'Is<A>(o)' failed [src/builtins/cast.tq:1025] [gen/torque-generated/src/builtins/regexp-test-tq-csa.cc:174]\n\nStacktrace:\n".as_ptr(), rt::zeroed!(allocator<i8>))).0));
    Checker::check(
        checker,
        c"crash signature: a failed CSA_DCHECK names its builtin and message".as_ptr(),
        eq_str(&raw const (*d).text, c"csa regexp-test-tq-csa.cc:174 Torque assert 'Is<A>(o)' failed".as_ptr()),
        &raw const (*d).text,
    );
}

/// Offline: the d8 bundle of a state-dependent crash (make_reprl_bundle).
pub unsafe fn run_reprl_bundle_checks(checker: *mut Checker) {
    rt::scoped!(string, bundle = string::new());
    let ok = make_reprl_bundle(
        &rt::scoped(string::with_s(c"// header\n//\n".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
            string,
        >::of(
            &rt::scoped([
                string::with_s(c"let x = 1;".as_ptr(), rt::zeroed!(allocator<i8>)),
                string::with_s(c"let x = 2;\n".as_ptr(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        )))
        .0,
        &raw mut bundle,
    );
    Checker::check(
        checker,
        c"bundle: one script part for each script, in order".as_ptr(),
        ok && eq_str(
            &raw const bundle,
            c"// header\n//\n// JS_BUNDLE_SCRIPT\nlet x = 1;\n// JS_BUNDLE_SCRIPT\nlet x = 2;\n".as_ptr(),
        ),
        &raw const bundle,
    );
    Checker::check(
        checker,
        c"bundle: a script with the marker prefix is refused".as_ptr(),
        !make_reprl_bundle(
            &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(
                    &rt::scoped([string::with_s(
                        c"s = '// JS_BUNDLE_MODULE:a.mjs';".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    )])
                    .0,
                ),
            ))
            .0,
            &raw mut bundle,
        ),
        &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    Checker::check(
        checker,
        c"bundle: a header line that is not a comment is refused".as_ptr(),
        !make_reprl_bundle(
            &rt::scoped(string::with_s(c"// a\nvar b;\n".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(
                    &rt::scoped([string::with_s(c"1;".as_ptr(), rt::zeroed!(allocator<i8>))]).0,
                ),
            ))
            .0,
            &raw mut bundle,
        ),
        &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
}

/// Offline: the coverage header (experimental/redline/d8/cov.h) on synthetic
/// shared memory.
pub unsafe fn run_coverage_header_checks(checker: *mut Checker) {
    rt::scoped!(string, error = string::new());
    rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, map = CoverageMap::create(9998, &raw mut error));
    if !Checker::check(
        checker,
        c"coverage header: create a coverage map".as_ptr(),
        !eq_unique_ptr::<CoverageMap, default_delete<CoverageMap>>(map, std::ptr::null_mut::<rt::c_void>()),
        &raw const error,
    ) {
        return;
    }
    let fd = shm_open(string::c_str(CoverageMap::shm_name(map.arrow())), 2, 0);
    let mapping: *mut rt::c_void = if fd < 0 {
        usize::MAX as *mut rt::c_void
    } else {
        mmap(std::ptr::null_mut::<rt::c_void>(), CoverageMap::SHM_SIZE, 1 | 2, 1, fd, 0)
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != usize::MAX as *mut rt::c_void;
    if !Checker::check(
        checker,
        c"coverage header: map the shared memory".as_ptr(),
        mapped,
        &rt::scoped(string::with_s(
            if mapped { rt::EMPTY.as_ptr() } else { strerror(*__errno_location()) },
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    ) {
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
        build_id: [0; MAX_BUILD_ID_SIZE as usize],
        regions: [Region { kind: 0, first: 0, count: 0 }; MAX_REGIONS as usize],
    };
    header.magic = MAGIC;
    header.version = VERSION;
    header.header_size = HEADER_SIZE;
    header.shm_size = CoverageMap::SHM_SIZE as u32;
    header.mode = Mode::InlineBoolFlag as u32;
    header.bits_per_edge = 1;
    header.num_edges = 90;
    header.max_edges = max_edges(header.shm_size as usize, 1);
    header.num_regions = 2;
    header.regions[0] = Region { kind: region_kind::CODE, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::BUILTINS, first: 81, count: 10 };
    header.build_id_size = 2;
    header.build_id[0] = 0xab;
    header.build_id[1] = 1;
    memcpy(shm as *mut rt::c_void, &raw mut header as *const rt::c_void, size_of::<Header>());
    let ok = CoverageMap::finish_initialization(map.arrow(), &raw mut error);
    Checker::check(checker, c"coverage header: read a valid header".as_ptr(), ok, &raw const error);
    if ok {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            Checker::check(
                checker,
                c"coverage header: geometry".as_ptr(),
                CoverageMap::num_edges(map.arrow()) == 90
                    && strcmp(CoverageMap::mode_name(map.arrow()), c"inline-bool-flag".as_ptr()) == 0
                    && eq_str(
                        {
                            CoverageMap::build_id(t.p(), map.arrow());
                            t.live()
                        },
                        c"ab01".as_ptr(),
                    ),
                {
                    string_printf(
                        t_2.p(),
                        c"%u edges, mode %s, build id %s".as_ptr(),
                        rt::va!(
                            CoverageMap::num_edges(map.arrow()),
                            CoverageMap::mode_name(map.arrow()),
                            string::c_str({
                                CoverageMap::build_id(t_3.p(), map.arrow());
                                t_3.live()
                            })
                        ),
                    );
                    t_2.live()
                },
            );
        }
        // The bitmap starts after the header.
        let bits = shm.offset(HEADER_SIZE as isize);
        *bits.offset((5i32 / 8) as isize) |= (1u32 << (5i32 % 8)) as u8;
        *bits.offset((85i32 / 8) as isize) |= (1u32 << (85i32 % 8)) as u8;
        rt::scoped!(vector<u32, allocator<u32>>, expected = vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of(&[5, 85])));
        {
            rt::temp!(t, vector<u32, allocator<u32>>);
            rt::temp!(t_2, vector<u32, allocator<u32>>);
            rt::temp!(t_3, string);
            Checker::check(
                checker,
                c"coverage header: bits after the header".as_ptr(),
                eq::<u32>(
                    {
                        CoverageMap::current_edges(t.p(), map.arrow());
                        t.live()
                    },
                    &raw const expected,
                ),
                {
                    string_printf(
                        t_3.p(),
                        c"%zu edges".as_ptr(),
                        rt::va!(vector::<u32, allocator<u32>>::size({
                            CoverageMap::current_edges(t_2.p(), map.arrow());
                            t_2.live()
                        })),
                    );
                    t_3.live()
                },
            );
        }
        // A new target process with other edges is another binary.
        let mut other = header;
        other.num_edges = 91;
        other.regions[1].count = 11;
        memcpy(shm as *mut rt::c_void, &raw mut other as *const rt::c_void, size_of::<Header>());
        rt::scoped!(string, changed = string::new());
        Checker::check(
            checker,
            c"coverage header: a changed header is an error".as_ptr(),
            !CoverageMap::finish_initialization(map.arrow(), &raw mut changed)
                && string::find_str(&raw const changed, c"mixing binaries".as_ptr(), 0) != usize::MAX,
            &raw const changed,
        );
    }
    // Headers that this Redline rejects.
    let mut bad: [BadHeader; 4] = [
        BadHeader { name: c"no magic".as_ptr(), header },
        BadHeader { name: c"a region beyond the edges".as_ptr(), header },
        BadHeader { name: c"no instrumentation".as_ptr(), header },
        BadHeader { name: c"a wrong edge size".as_ptr(), header },
    ];
    bad[0].header.magic = 0;
    bad[1].header.regions[1].count = 11;
    bad[2].header.mode = Mode::None as u32;
    bad[3].header.mode = Mode::Inline8bitCounters as u32;
    for b in rt::each_in(&raw mut bad) {
        rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, fresh = CoverageMap::create(9997, &raw mut error));
        if eq_unique_ptr::<CoverageMap, default_delete<CoverageMap>>(fresh, std::ptr::null_mut::<rt::c_void>()) {
            Checker::check(checker, c"coverage header: create a coverage map".as_ptr(), false, &raw const error);
            break;
        }
        let mut bad_fd = shm_open(string::c_str(CoverageMap::shm_name(fresh.arrow())), 2, 0);
        if bad_fd >= 0 {
            if pwrite(bad_fd, &raw const (*b).header as *const rt::c_void, size_of::<Header>(), 0)
                != size_of::<Header>() as isize
            {
                bad_fd = -1;
            }
            close(bad_fd);
        }
        rt::scoped!(string, reason = string::new());
        {
            rt::temp!(t, string);
            string_printf(t.p(), c"coverage header: reject %s".as_ptr(), rt::va!((*b).name));
            Checker::check(
                checker,
                string::c_str(t.live()),
                bad_fd >= 0 && !CoverageMap::finish_initialization(fresh.arrow(), &raw mut reason),
                &raw const reason,
            );
        }
    }
    munmap(mapping, CoverageMap::SHM_SIZE);
}

/// Headers that this Redline rejects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadHeader {
    pub name: *const i8,
    pub header: Header,
}

/// Offline: the counters layout of the coverage (exec/coverage.h) on a
/// synthetic header, and the feature weights (corpus/feature_weights.h).
pub unsafe fn run_coverage_counter_checks(checker: *mut Checker) {
    let mut buckets_ok = true;
    for at_1 in rt::each_in(RUN_COVERAGE_COUNTER_CHECKS_BUCKETS.p()) {
        let parts = at_1;
        buckets_ok = buckets_ok && CoverageMap::bucket((*parts)[0] as u8) == (*parts)[1];
    }
    Checker::check(
        checker,
        c"coverage counters: AFL bucket table".as_ptr(),
        buckets_ok,
        &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    rt::scoped!(string, error = string::new());
    rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, map = CoverageMap::create(9999, &raw mut error));
    if !Checker::check(
        checker,
        c"coverage counters: create a coverage map".as_ptr(),
        !eq_unique_ptr::<CoverageMap, default_delete<CoverageMap>>(map, std::ptr::null_mut::<rt::c_void>()),
        &raw const error,
    ) {
        return;
    }
    // A target with 80 code edges, 10 builtins blocks and 10 optimized code
    // features writes this header.
    let fd = shm_open(string::c_str(CoverageMap::shm_name(map.arrow())), 2, 0);
    let mapping: *mut rt::c_void = if fd < 0 {
        usize::MAX as *mut rt::c_void
    } else {
        mmap(std::ptr::null_mut::<rt::c_void>(), CoverageMap::SHM_SIZE, 1 | 2, 1, fd, 0)
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != usize::MAX as *mut rt::c_void;
    if !Checker::check(
        checker,
        c"coverage counters: map the shared memory".as_ptr(),
        mapped,
        &rt::scoped(string::with_s(
            if mapped { rt::EMPTY.as_ptr() } else { strerror(*__errno_location()) },
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    ) {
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
        build_id: [0; MAX_BUILD_ID_SIZE as usize],
        regions: [Region { kind: 0, first: 0, count: 0 }; MAX_REGIONS as usize],
    };
    header.magic = MAGIC;
    header.version = VERSION;
    header.header_size = HEADER_SIZE;
    header.shm_size = CoverageMap::SHM_SIZE as u32;
    header.mode = Mode::Inline8bitCounters as u32;
    header.bits_per_edge = 8;
    header.num_edges = 100;
    header.max_edges = max_edges(header.shm_size as usize, 8);
    header.num_regions = 3;
    header.regions[0] = Region { kind: region_kind::CODE, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::BUILTINS, first: 81, count: 10 };
    header.regions[2] = Region { kind: region_kind::OPTIMIZED, first: 91, count: 10 };
    memcpy(shm as *mut rt::c_void, &raw mut header as *const rt::c_void, size_of::<Header>());
    rt::scoped!(CoverageMapWatch, watch = CoverageMapWatch::new());
    vector::<u32, allocator<u32>>::assign_initializer_list(&raw mut watch.edges, initializer_list::<u32>::of(&[7, 5]));
    CoverageMap::set_watch(map.arrow(), &mut rt::scoped(CoverageMapWatch::new_copy(&raw const watch)).0);
    let ok = CoverageMap::finish_initialization(map.arrow(), &raw mut error);
    Checker::check(checker, c"coverage counters: read the header".as_ptr(), ok, &raw const error);
    if ok {
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"coverage counters: geometry".as_ptr(),
                CoverageMap::counters_mode(map.arrow())
                    && CoverageMap::real_edges(map.arrow()) == 100
                    && CoverageMap::counted_edges(map.arrow()) == 90
                    && vector::<u32, allocator<u32>>::size(CoverageMap::watched(map.arrow())) == 12
                    && CoverageMap::num_edges(map.arrow()) == 100 + 12 * CoverageMap::BUCKETS,
                {
                    string_printf(
                        t.p(),
                        c"features %u, counted %u, watched %zu".as_ptr(),
                        rt::va!(
                            CoverageMap::num_edges(map.arrow()),
                            CoverageMap::counted_edges(map.arrow()),
                            vector::<u32, allocator<u32>>::size(CoverageMap::watched(map.arrow()))
                        ),
                    );
                    t.live()
                },
            );
        }
        let counters = shm.offset(HEADER_SIZE as isize);
        *counters.add(5) = 3;
        *counters.add(50) = 1;
        *counters.add(91) = 200;
        CoverageMap::refresh(map.arrow());
        // Edge 5 is watched edge 0 (bucket 2), edge 91 is watched edge 2
        // (bucket 7). Bucket features start at 101.
        rt::scoped!(vector<u32, allocator<u32>>, expected = vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of(&[5, 50, 91, 103, 124])));
        {
            rt::temp!(t, vector<u32, allocator<u32>>);
            rt::temp!(t_2, vector<u32, allocator<u32>>);
            rt::temp!(t_3, string);
            Checker::check(
                checker,
                c"coverage counters: hit bits and bucket features".as_ptr(),
                eq::<u32>(
                    {
                        CoverageMap::current_edges(t.p(), map.arrow());
                        t.live()
                    },
                    &raw const expected,
                ) && CoverageMap::count_current_edges(map.arrow()) == 2,
                {
                    string_printf(
                        t_3.p(),
                        c"%zu features, %u counted edges".as_ptr(),
                        rt::va!(
                            vector::<u32, allocator<u32>>::size({
                                CoverageMap::current_edges(t_2.p(), map.arrow());
                                t_2.live()
                            }),
                            CoverageMap::count_current_edges(map.arrow())
                        ),
                    );
                    t_3.live()
                },
            );
        }
        // Several counters in one 8-byte word. Also a watched edge in the middle
        // of the optimized region: watched edge 10, bucket 4 for a count of 9.
        CoverageMap::clear_bitmap(map.arrow());
        *counters.add(8) = 1;
        *counters.add(12) = 255;
        *counters.add(15) = 128;
        *counters.add(99) = 9;
        CoverageMap::refresh(map.arrow());
        rt::scoped!(vector<u32, allocator<u32>>, packed = vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of(&[8, 12, 15, 99, 185])));
        {
            rt::temp!(t, vector<u32, allocator<u32>>);
            rt::temp!(t_2, vector<u32, allocator<u32>>);
            rt::temp!(t_3, string);
            Checker::check(
                checker,
                c"coverage counters: packed hit bits".as_ptr(),
                eq::<u32>(
                    {
                        CoverageMap::current_edges(t.p(), map.arrow());
                        t.live()
                    },
                    &raw const packed,
                ),
                {
                    string_printf(
                        t_3.p(),
                        c"%zu features".as_ptr(),
                        rt::va!(vector::<u32, allocator<u32>>::size({
                            CoverageMap::current_edges(t_2.p(), map.arrow());
                            t_2.live()
                        })),
                    );
                    t_3.live()
                },
            );
        }
        // Crash deduplication counts only the edges. Edge 100 and the bucket
        // features of edge 5 (101 to 108) are in the same 8-byte word.
        rt::scoped!(SharedCoverage, shared = SharedCoverage::new());
        let shared_ok = SharedCoverage::initialize(
            &raw mut shared,
            CoverageMap::num_edges(map.arrow()),
            CoverageMap::bitmap_size(map.arrow()),
            &raw mut error,
            CoverageMap::counted_edges(map.arrow()),
            CoverageMap::real_edges(map.arrow()),
        );
        CoverageMap::reset_state(map.arrow());
        rt::scoped!(string, crash_results = string::new());
        let crash = {
            let map = &raw const map;
            let shared = &raw mut shared;
            let crash_results = &raw mut crash_results;
            move |hits: initializer_list<pair<u32, u8>>| {
                CoverageMap::clear_bitmap((*map).arrow());
                for at_2 in rt::each(hits.begin(), hits.end()) {
                    let parts = at_2;
                    let edge = &raw const (*parts).first;
                    let count = &raw const (*parts).second;
                    *counters.offset(*edge as isize) = *count;
                }
                CoverageMap::refresh((*map).arrow());
                let local = CoverageMap::evaluate_crash((*map).arrow());
                let session = SharedCoverage::claim_new_crash_edges(shared, CoverageMap::bitmap((*map).arrow()));
                {
                    rt::temp!(t, string);
                    string::add_assign(crash_results, {
                        string_printf(
                            t.p(),
                            c"%s%d%d".as_ptr(),
                            rt::va!(
                                if string::empty(crash_results) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
                                local as i32,
                                session as i32
                            ),
                        );
                        t.live()
                    });
                }
            }
        };
        // A new edge, the same edge with a different hit count, a new edge.
        crash(initializer_list::of(&[pair::<u32, u8>::with_u1_i32_u32(5, 1)]));
        crash(initializer_list::of(&[pair::<u32, u8>::with_u1_i32_u32(5, 2)]));
        crash(initializer_list::of(&[
            pair::<u32, u8>::with_u1_i32_u32(5, 2),
            pair::<u32, u8>::with_u1_i32_u32(100, 1),
        ]));
        Checker::check(
            checker,
            c"coverage counters: crash edges ignore bucket features".as_ptr(),
            shared_ok && eq_str(&raw const crash_results, c"11 00 11".as_ptr()),
            &raw const crash_results,
        );
        // A flaky feature that is not a counted edge (an optimized code feature
        // or a bucket feature) does not change coverage_fraction(). The packed
        // bitmap has 3 counted edges: 8, 12 and 15.
        rt::scoped!(SharedCoverage, flaky = SharedCoverage::new());
        let flaky_ok = SharedCoverage::initialize(
            &raw mut flaky,
            CoverageMap::num_edges(map.arrow()),
            CoverageMap::bitmap_size(map.arrow()),
            &raw mut error,
            CoverageMap::counted_edges(map.arrow()),
            CoverageMap::real_edges(map.arrow()),
        );
        CoverageMap::clear_bitmap(map.arrow());
        *counters.add(8) = 1;
        *counters.add(12) = 255;
        *counters.add(15) = 128;
        *counters.add(99) = 9;
        CoverageMap::refresh(map.arrow());
        let claimed_packed: bool = {
            rt::temp!(t, vector<u32, allocator<u32>>);
            SharedCoverage::claim_new_edges(t.p(), &raw mut flaky, CoverageMap::bitmap(map.arrow()));
            eq::<u32>(t.live(), &raw const packed)
        };
        let denominator = CoverageMap::counted_edges(map.arrow()).wrapping_add(1) as f64;
        SharedCoverage::record_flaky(&raw mut flaky, 99, 1);
        SharedCoverage::record_flaky(&raw mut flaky, 185, 1);
        let three_edges = SharedCoverage::coverage_fraction(&raw const flaky);
        SharedCoverage::record_flaky(&raw mut flaky, 12, 1);
        let two_edges = SharedCoverage::coverage_fraction(&raw const flaky);
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"coverage counters: only flaky counted edges reduce the coverage".as_ptr(),
                flaky_ok
                    && claimed_packed
                    && SharedCoverage::found_edges(&raw const flaky) == 3
                    && SharedCoverage::suppressed_flaky_edges(&raw const flaky) == 1
                    && three_edges == 3.0 / denominator
                    && two_edges == 2.0 / denominator,
                {
                    string_printf(
                        t.p(),
                        c"found %u, suppressed %llu, coverage %g then %g edges".as_ptr(),
                        rt::va!(
                            SharedCoverage::found_edges(&raw const flaky),
                            SharedCoverage::suppressed_flaky_edges(&raw const flaky) as u64,
                            three_edges * denominator,
                            two_edges * denominator
                        ),
                    );
                    t.live()
                },
            );
        }
        CoverageMap::clear_bitmap(map.arrow());
        *counters.add(5) = 3;
        *counters.add(50) = 1;
        *counters.add(91) = 200;
        CoverageMap::refresh(map.arrow());
        let params = FeatureWeightsParams::new();
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, weights = FeatureWeights::build(map.deref(), &raw const params, &rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_4(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_i32(5, 1.0), pair::<u32, f64>::with_u1_i32_i32(50, 0.3)]))).0, &rt::scoped(VectorU32PairU32::new()).0));
        let near = |a: f64, b: f64| rt::math::fabs(a - b) < 1e-6;
        {
            rt::temp!(t, vector<u32, allocator<u32>>);
            rt::temp!(t_2, string);
            Checker::check(
                checker,
                c"coverage counters: feature weights".as_ptr(),
                near(FeatureWeights::of(weights.arrow(), 5), 21.0)
                    && near(FeatureWeights::of(weights.arrow(), 50), 7.0)
                    && near(FeatureWeights::of(weights.arrow(), 85), 0.5)
                    && near(FeatureWeights::of(weights.arrow(), 91), 5.0)
                    && near(FeatureWeights::of(weights.arrow(), 101), 0.0)
                    && near(FeatureWeights::of(weights.arrow(), 103), 10.5)
                    && near(FeatureWeights::of(weights.arrow(), 124), 2.5)
                    && near(FeatureWeights::of(weights.arrow(), 10), 1.0)
                    && eq::<u32>(FeatureWeights::target_edges(weights.arrow()), {
                        *t.p() =
                            vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of(&[5, 50]));
                        t.live()
                    }),
                {
                    string_printf(
                        t_2.p(),
                        c"%g %g %g %g %g %g %g".as_ptr(),
                        rt::va!(
                            FeatureWeights::of(weights.arrow(), 5),
                            FeatureWeights::of(weights.arrow(), 50),
                            FeatureWeights::of(weights.arrow(), 85),
                            FeatureWeights::of(weights.arrow(), 91),
                            FeatureWeights::of(weights.arrow(), 101),
                            FeatureWeights::of(weights.arrow(), 103),
                            FeatureWeights::of(weights.arrow(), 124)
                        ),
                    );
                    t_2.live()
                },
            );
        }
        // A focus on code edges 40 to 60. The focus edges, the target edges and
        // the buckets of the targets are in the focus. Optimized code features are
        // excluded by default and included when optimized_in_focus is true.
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, focused = FeatureWeights::build(map.deref(), &raw const params, &rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_4(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_i32(5, 1.0)]))).0, &rt::scoped(VectorU32PairU32::from_initializer_list_initializer_list_4(initializer_list::of(&[pair::<u32, u32>::with_u1_i32_u32(40, 60)]))).0));
        let mut opt_params = params;
        opt_params.optimized_in_focus = true;
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, focused_opt = FeatureWeights::build(map.deref(), &raw const opt_params, &rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_4(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_i32(5, 1.0)]))).0, &rt::scoped(VectorU32PairU32::from_initializer_list_initializer_list_4(initializer_list::of(&[pair::<u32, u32>::with_u1_i32_u32(40, 60)]))).0));
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, weights_opt = FeatureWeights::build(map.deref(), &raw const opt_params, &rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_4(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_i32(5, 1.0), pair::<u32, f64>::with_u1_i32_i32(50, 0.3)]))).0, &rt::scoped(VectorU32PairU32::new()).0));
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"coverage counters: focus".as_ptr(),
                FeatureWeights::has_focus(focused.arrow())
                    && FeatureWeights::filters_admission(focused.arrow())
                    && FeatureWeights::focus_edges(focused.arrow()) == 21
                    && FeatureWeights::in_focus(focused.arrow(), 40)
                    && FeatureWeights::in_focus(focused.arrow(), 60)
                    && !FeatureWeights::in_focus(focused.arrow(), 61)
                    && FeatureWeights::in_focus(focused.arrow(), 5)
                    && !FeatureWeights::in_focus(focused.arrow(), 95)
                    && FeatureWeights::in_focus(focused_opt.arrow(), 95)
                    && FeatureWeights::in_focus(focused.arrow(), 103)
                    && !FeatureWeights::in_focus(focused.arrow(), 10)
                    && !FeatureWeights::in_focus(focused.arrow(), 85)
                    && near(FeatureWeights::of(focused.arrow(), 10), 0.1)
                    && near(FeatureWeights::of(focused.arrow(), 50), 1.0)
                    && near(FeatureWeights::of(focused.arrow(), 85), 0.05)
                    && near(FeatureWeights::of(focused.arrow(), 5), 21.0)
                    && !FeatureWeights::has_focus(weights.arrow())
                    && FeatureWeights::filters_admission(weights.arrow())
                    && FeatureWeights::in_focus(weights.arrow(), 10)
                    && !FeatureWeights::in_focus(weights.arrow(), 95)
                    && !FeatureWeights::filters_admission(weights_opt.arrow())
                    && FeatureWeights::in_focus(weights_opt.arrow(), 95),
                {
                    string_printf(
                        t.p(),
                        c"focus edges %u, w(10) %g, w(85) %g".as_ptr(),
                        rt::va!(
                            FeatureWeights::focus_edges(focused.arrow()),
                            FeatureWeights::of(focused.arrow(), 10),
                            FeatureWeights::of(focused.arrow(), 85)
                        ),
                    );
                    t.live()
                },
            );
        }
        // Target features stay active in the rarity scheduler past rare_edge_limit.
        // Slow programs get less energy than fast ones, and partner picks favour
        // target programs in change-based fuzzing.
        FeatureWeights::set_active(weights.get());
        let sel_reg = SelectorRegistry::<Program>::instance();
        rt::scoped!(string, sel_err = string::new());
        rt::scoped!(
            UniquePtrProgram,
            seeds = SelectorRegistry::<Program>::create(
                sel_reg,
                &rt::scoped(SelectionConfig {
                    strategy: string::with_s(c"rarity".as_ptr(), rt::zeroed!(allocator<i8>)),
                    params: JsonValue::new()
                })
                .0,
                &raw mut sel_err
            )
        );
        rt::scoped!(
            UniquePtrProgram,
            partners = SelectorRegistry::<Program>::create(
                sel_reg,
                &rt::scoped(SelectionConfig {
                    strategy: string::with_s(c"rarity-partner".as_ptr(), rt::zeroed!(allocator<i8>)),
                    params: JsonValue::new()
                })
                .0,
                &raw mut sel_err
            )
        );
        rt::object!(
            rarity_corpus = Corpus::construct(
                UniquePtrProgram::new_move(&raw mut seeds),
                UniquePtrProgram::new_move(&raw mut partners)
            )
        );
        rt::scoped!(ProgramPtr, last_target = ProgramPtr::new());
        rt::scoped!(ProgramPtr, last_non_target = ProgramPtr::new());
        for i in 0..10i32 {
            rt::scoped!(Lineage, l = Lineage::new());
            rt::scoped!(
                shared_ptr<Program>,
                pt = Program::parse(
                    string_view::of(c"let a = 1;"),
                    &mut rt::scoped(Lineage::new_copy(&raw const l)).0,
                    &raw mut sel_err
                )
            );
            vector::<u32, allocator<u32>>::assign_initializer_list(
                &raw mut (*pt.arrow()).edges,
                initializer_list::<u32>::of(&[5]),
            );
            if i == 9 {
                let mut e: u32 = 15;
                while e < 155 {
                    if e != 50 {
                        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*pt.arrow()).edges, e);
                    }
                    e = e.wrapping_add(1);
                }
            }
            (*pt.arrow()).exec_time_us = if i == 9 { 1000i32 } else { 100000i32 } as usize;
            ProgramPtr::assign_move(
                &raw mut last_target,
                &mut rt::scoped(Corpus::add(rarity_corpus, <shared_ptr<Program>>::new_copy(pt))).0,
            );
            rt::scoped!(
                shared_ptr<Program>,
                pn = Program::parse(
                    string_view::of(c"let b = 2;"),
                    &mut rt::scoped(Lineage::new_copy(&raw const l)).0,
                    &raw mut sel_err
                )
            );
            vector::<u32, allocator<u32>>::assign_initializer_list(
                &raw mut (*pn.arrow()).edges,
                initializer_list::<u32>::of(&[10]),
            );
            (*pn.arrow()).exec_time_us = 1000;
            ProgramPtr::assign_move(
                &raw mut last_non_target,
                &mut rt::scoped(Corpus::add(rarity_corpus, <shared_ptr<Program>>::new_copy(pn))).0,
            );
        }
        let mut rng = Random::new(42);
        let mut partner_picked_target = false;
        for _ in 0..8i32 {
            rt::scoped!(ProgramPtr, p = Corpus::pick_partner(rarity_corpus, last_non_target.deref(), &raw mut rng));
            if !eq_x_const::<Program>(p, std::ptr::null_mut::<rt::c_void>())
                && eq::<u32>(
                    &raw const (*p.arrow()).edges,
                    &rt::scoped(vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of(&[
                        5,
                    ])))
                    .0,
                )
            {
                partner_picked_target = true;
            }
        }
        FeatureWeights::set_active(std::ptr::null::<FeatureWeights>());
        // Without active targets, pick() pops the max-energy seed first: the fast
        // program (1 ms) beats the slow one (100 ms) with equal edge rarity.
        rt::scoped!(
            UniquePtrProgram,
            time_seeds = SelectorRegistry::<Program>::create(
                sel_reg,
                &rt::scoped(SelectionConfig {
                    strategy: string::with_s(c"rarity".as_ptr(), rt::zeroed!(allocator<i8>)),
                    params: JsonValue::new()
                })
                .0,
                &raw mut sel_err
            )
        );
        rt::scoped!(
            UniquePtrProgram,
            time_partners = SelectorRegistry::<Program>::create(
                sel_reg,
                &rt::scoped(SelectionConfig {
                    strategy: string::with_s(c"uniform-partner".as_ptr(), rt::zeroed!(allocator<i8>)),
                    params: JsonValue::new()
                })
                .0,
                &raw mut sel_err
            )
        );
        rt::object!(
            time_corpus = Corpus::construct(
                UniquePtrProgram::new_move(&raw mut time_seeds),
                UniquePtrProgram::new_move(&raw mut time_partners)
            )
        );
        rt::scoped!(Lineage, l = Lineage::new());
        rt::scoped!(
            shared_ptr<Program>,
            slow_p = Program::parse(
                string_view::of(c"let x = 1;"),
                &mut rt::scoped(Lineage::new_copy(&raw const l)).0,
                &raw mut sel_err
            )
        );
        vector::<u32, allocator<u32>>::assign_initializer_list(
            &raw mut (*slow_p.arrow()).edges,
            initializer_list::<u32>::of(&[20]),
        );
        (*slow_p.arrow()).exec_time_us = 100000;
        &mut rt::scoped(Corpus::add(time_corpus, <shared_ptr<Program>>::new_copy(slow_p))).0 as *mut ProgramPtr;
        rt::scoped!(
            shared_ptr<Program>,
            fast_p = Program::parse(
                string_view::of(c"let y = 1;"),
                &mut rt::scoped(Lineage::new_copy(&raw const l)).0,
                &raw mut sel_err
            )
        );
        vector::<u32, allocator<u32>>::assign_initializer_list(
            &raw mut (*fast_p.arrow()).edges,
            initializer_list::<u32>::of(&[21]),
        );
        (*fast_p.arrow()).exec_time_us = 1000;
        rt::scoped!(ProgramPtr, fast_added = Corpus::add(time_corpus, <shared_ptr<Program>>::new_copy(fast_p)));
        rt::scoped!(ProgramPtr, first_pick = Corpus::pick(time_corpus, &raw mut rng));
        let kept_target_5 = !eq_wrap_iter::<u32>(
            find_wrap_iter_4::<u32>(
                vector::<u32, allocator<u32>>::begin_mut(&raw mut (*(last_target.arrow() as *mut Program)).rare_edges),
                vector::<u32, allocator<u32>>::end_mut(&raw mut (*(last_target.arrow() as *mut Program)).rare_edges),
                5,
            ),
            vector::<u32, allocator<u32>>::end_mut(&raw mut (*(last_target.arrow() as *mut Program)).rare_edges),
        );
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"coverage counters: rarity target retention and time weighting".as_ptr(),
                kept_target_5
                    && vector::<u32, allocator<u32>>::size(
                        &raw const (*(last_target.arrow() as *mut Program)).rare_edges,
                    ) == 128
                    && vector::<u32, allocator<u32>>::empty(
                        &raw const (*(last_non_target.arrow() as *mut Program)).rare_edges,
                    )
                    && partner_picked_target
                    && memory::eq(first_pick, fast_added),
                {
                    string_printf(
                        t.p(),
                        c"target rare_edges %zu, non-target %zu".as_ptr(),
                        rt::va!(
                            vector::<u32, allocator<u32>>::size(
                                &raw const (*(last_target.arrow() as *mut Program)).rare_edges
                            ),
                            vector::<u32, allocator<u32>>::size(
                                &raw const (*(last_non_target.arrow() as *mut Program)).rare_edges
                            )
                        ),
                    );
                    t.live()
                },
            );
        }
        rt::scoped!(vector<string, allocator<string>>, base_flags = {
            rt::temp!(t, [string; 6]);
            let a_2 = t.p() as *mut string;
            *a_2 = string::with_s(c"--single-threaded".as_ptr(), rt::zeroed!(allocator<i8>));
            *a_2.add(1) = string::with_s(c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(), rt::zeroed!(allocator<i8>));
            *a_2.add(2) = string::with_s(c"--max-maglev-inlined-bytecode-size-small=0".as_ptr(), rt::zeroed!(allocator<i8>));
            *a_2.add(3) = string::with_s(c"--always-sparkplug".as_ptr(), rt::zeroed!(allocator<i8>));
            *a_2.add(4) = string::with_s(c"--verify-bytecode-light".as_ptr(), rt::zeroed!(allocator<i8>));
            *a_2.add(5) = string::with_s(c"--stress-concurrent-inlining".as_ptr(), rt::zeroed!(allocator<i8>));
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(t.live()))
        });
        rt::scoped!(vector<string, allocator<string>>, extra_flags = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(&rt::scoped([string::with_s(c"--single-threaded".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"--maglev-assert".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"--no-sparkplug".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"--verify-bytecode-full".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"--assert-types".as_ptr(), rt::zeroed!(allocator<i8>))]).0)));
        // Keep all base flags, so that only sanitize_d8_flags removes flags.
        rt::scoped!(string, keep_error = string::new());
        let set_keep = TunableRegistry::set(
            TunableRegistry::instance(),
            string_view::of(c"flags.target_keep_chance"),
            1.0,
            &raw mut keep_error,
        );
        rt::object!(vector<string, allocator<string>>, combined = combine_d8_flags(&raw const base_flags, &raw const extra_flags, &raw mut rng, &rt::scoped(vector::<string, allocator<string>>::new()).0));
        TunableRegistry::reset(TunableRegistry::instance());
        let stripped_orphan = eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 43]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--max-maglev-eager-inlined-bytecode-size=0\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        ) && eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 43]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--max-maglev-inlined-bytecode-size-small=0\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        ) && eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 19]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--always-sparkplug\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        ) && eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 24]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--verify-bytecode-light\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        ) && eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 29]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--stress-concurrent-inlining\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        );
        let has_assert = !eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 16]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--maglev-assert\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        ) && !eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 15]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--no-sparkplug\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        ) && !eq_wrap_iter::<string>(
            find_wrap_iter_2::<string, [i8; 23]>(
                vector::<string, allocator<string>>::begin_mut(combined),
                vector::<string, allocator<string>>::end_mut(combined),
                rt::literal(b"--verify-bytecode-full\0"),
            ),
            vector::<string, allocator<string>>::end_mut(combined),
        );
        let st_count = algorithm::count::<__wrap_iter<*mut string>, *const [i8; 18]>(
            vector::<string, allocator<string>>::begin_mut(combined),
            vector::<string, allocator<string>>::end_mut(combined),
            rt::literal(b"--single-threaded\0"),
        );
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"d8 flags: CombineD8Flags deduplication and orphan stripping".as_ptr(),
                set_keep && stripped_orphan && has_assert && st_count == 1,
                {
                    string_printf(
                        t.p(),
                        c"size %zu, st_count %td".as_ptr(),
                        rt::va!(vector::<string, allocator<string>>::size(combined), st_count),
                    );
                    t.live()
                },
            );
        }
        let formula_ok = abs_f64(effective_target_guided_chance(0, 0) - 0.75) < 1e-9
            && abs_f64(effective_target_guided_chance(3, 3) - 0.75) < 1e-9
            && abs_f64(effective_target_guided_chance(4, 0) - 0.75) < 1e-9
            && abs_f64(effective_target_guided_chance(10, 2) - 0.60) < 1e-9
            && abs_f64(effective_target_guided_chance(8, 4) - 0.375) < 1e-9
            && abs_f64(effective_target_guided_chance(10, 8) - 0.15) < 1e-9
            && abs_f64(effective_target_guided_chance(4, 4) - 0.0) < 1e-9
            && abs_f64(effective_target_guided_chance(20, 20) - 0.0) < 1e-9;
        Checker::check(
            checker,
            c"d8 flags: EffectiveTargetGuidedChance warmup and scaling".as_ptr(),
            formula_ok,
            &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        let count_sentinel_draws = |completed: usize, hit: usize, populate_pool: bool| -> i32 {
            rt::object!(cfg = FuzzConfig::construct());
            (*cfg).randomize_d8_flags = true;
            rt::local!(fuzzer, Fuzzer);
            {
                rt::temp!(t, FuzzConfig);
                FuzzConfig::construct_move(t.p(), cfg);
                Fuzzer::construct(fuzzer, t.live());
            }
            let _fuzzer = rt::guard(fuzzer);
            Fuzzer::set_targets_for_test(
                fuzzer,
                &mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_4(initializer_list::of(&[
                    pair::<u32, f64>::with_u1_i32_i32(5, 100.0),
                ])))
                .0,
            );
            if populate_pool {
                Fuzzer::record_target_flags(
                    fuzzer,
                    &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([string::with_s(c"--sentinel-pool-flag".as_ptr(), rt::zeroed!(allocator<i8>))])
                                .0,
                        ),
                    ))
                    .0,
                    100.0,
                );
            }
            for i in 0..completed {
                Fuzzer::record_target_child(fuzzer, i < hit);
            }
            let mut draw_rng = Random::new(12345);
            let mut sentinel_count: i32 = 0;
            for _ in 0..400i32 {
                rt::object!(vector<string, allocator<string>>, drawn = Fuzzer::draw_d8_flags(fuzzer, &raw mut draw_rng));
                if !eq_wrap_iter::<string>(
                    find_wrap_iter_2::<string, [i8; 21]>(
                        vector::<string, allocator<string>>::begin_mut(drawn),
                        vector::<string, allocator<string>>::end_mut(drawn),
                        rt::literal(b"--sentinel-pool-flag\0"),
                    ),
                    vector::<string, allocator<string>>::end_mut(drawn),
                ) {
                    sentinel_count = sentinel_count.wrapping_add(1);
                }
            }
            sentinel_count
        };
        let tunable_reg = TunableRegistry::instance();
        rt::scoped!(string, tunable_err = string::new());
        let set_no_mutate = TunableRegistry::set(
            tunable_reg,
            string_view::of(c"flags.target_mutate_chance"),
            0.0,
            &raw mut tunable_err,
        );
        let empty_pool_draws: i32 = count_sentinel_draws(10, 0, false);
        let warmup_draws: i32 = count_sentinel_draws(3, 3, true);
        let zero_hit_draws: i32 = count_sentinel_draws(20, 0, true);
        let low_hit_draws: i32 = count_sentinel_draws(20, 2, true);
        let high_hit_draws: i32 = count_sentinel_draws(20, 18, true);
        let all_hit_draws: i32 = count_sentinel_draws(20, 20, true);
        TunableRegistry::reset(tunable_reg);
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"d8 flags: Fuzzer scales target-guided draws by child hit rate".as_ptr(),
                set_no_mutate
                    && empty_pool_draws == 0
                    && warmup_draws > 240
                    && zero_hit_draws > 240
                    && low_hit_draws > 200
                    && high_hit_draws > 0
                    && high_hit_draws < 80
                    && low_hit_draws > high_hit_draws + 120
                    && all_hit_draws == 0,
                {
                    string_printf(
                        t.p(),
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
                    t.live()
                },
            );
        }
        // draw_d8_flags gives the d8 flags of the configuration to the new draws
        // and to the combined draws. A fixed --single-threaded thus removes
        // --stress-concurrent-inlining from all draws. A fixed
        // --maglev-non-eager-inlining keeps the inlining size 0 of the pool
        // flags in the combined draws. The Turbolev profile does not draw
        // --maglev-non-eager-inlining.
        let set_combined_st = TunableRegistry::set(
            tunable_reg,
            string_view::of(c"flags.stress_concurrent_inlining"),
            1.0,
            &raw mut tunable_err,
        ) && TunableRegistry::set(
            tunable_reg,
            string_view::of(c"flags.stress_concurrent_inlining_attach_code"),
            1.0,
            &raw mut tunable_err,
        ) && TunableRegistry::set(
            tunable_reg,
            string_view::of(c"flags.target_mutate_chance"),
            1.0,
            &raw mut tunable_err,
        ) && TunableRegistry::set(
            tunable_reg,
            string_view::of(c"flags.target_keep_chance"),
            1.0,
            &raw mut tunable_err,
        );
        rt::object!(st_cfg = FuzzConfig::construct());
        (*st_cfg).randomize_d8_flags = true;
        string::assign_str_2(&raw mut (*st_cfg).d8_flag_profile, c"turbolev".as_ptr());
        vector::<string, allocator<string>>::assign_initializer_list_initializer_list_2(
            &raw mut (*st_cfg).target.args,
            initializer_list::<string>::of(
                &rt::scoped([
                    string::with_s(c"--single-threaded".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"--maglev-non-eager-inlining".as_ptr(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            ),
        );
        rt::local!(st_fuzzer, Fuzzer);
        {
            rt::temp!(t, FuzzConfig);
            FuzzConfig::construct_move(t.p(), st_cfg);
            Fuzzer::construct(st_fuzzer, t.live());
        }
        let _st_fuzzer = rt::guard(st_fuzzer);
        Fuzzer::set_targets_for_test(
            st_fuzzer,
            &mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_4(initializer_list::of(&[
                pair::<u32, f64>::with_u1_i32_i32(5, 100.0),
            ])))
            .0,
        );
        Fuzzer::record_target_flags(
            st_fuzzer,
            &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_s(c"--sentinel-pool-flag".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(
                            c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ),
                    ])
                    .0,
                ),
            ))
            .0,
            100.0,
        );
        Fuzzer::record_target_child(st_fuzzer, false);
        let mut st_rng = Random::new(4242);
        let mut st_sentinel: i32 = 0;
        let mut st_size_zero: i32 = 0;
        let mut st_had_concurrent = false;
        for _ in 0..100i32 {
            rt::object!(vector<string, allocator<string>>, drawn = Fuzzer::draw_d8_flags(st_fuzzer, &raw mut st_rng));
            if !eq_wrap_iter::<string>(
                find_wrap_iter_2::<string, [i8; 21]>(
                    vector::<string, allocator<string>>::begin_mut(drawn),
                    vector::<string, allocator<string>>::end_mut(drawn),
                    rt::literal(b"--sentinel-pool-flag\0"),
                ),
                vector::<string, allocator<string>>::end_mut(drawn),
            ) {
                st_sentinel = st_sentinel.wrapping_add(1);
                if !eq_wrap_iter::<string>(
                    find_wrap_iter_2::<string, [i8; 43]>(
                        vector::<string, allocator<string>>::begin_mut(drawn),
                        vector::<string, allocator<string>>::end_mut(drawn),
                        rt::literal(b"--max-maglev-eager-inlined-bytecode-size=0\0"),
                    ),
                    vector::<string, allocator<string>>::end_mut(drawn),
                ) {
                    st_size_zero = st_size_zero.wrapping_add(1);
                }
            }
            for flag in rt::each(
                vector::<string, allocator<string>>::begin_mut(drawn).__i,
                vector::<string, allocator<string>>::end_mut(drawn).__i,
            ) {
                if string::rfind_str(flag, c"--stress-concurrent-inlining".as_ptr(), 0) == 0 {
                    st_had_concurrent = true;
                }
            }
        }
        TunableRegistry::reset(tunable_reg);
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"d8 flags: Fuzzer draws keep the fixed d8 flags".as_ptr(),
                set_combined_st
                    && st_sentinel > 40
                    && st_sentinel < 100
                    && st_size_zero == st_sentinel
                    && !st_had_concurrent,
                {
                    string_printf(
                        t.p(),
                        c"sentinel %d, size 0 %d, concurrent %d".as_ptr(),
                        rt::va!(st_sentinel, st_size_zero, if st_had_concurrent { 1i32 } else { 0i32 }),
                    );
                    t.live()
                },
            );
        }
        rt::object!(min_check = Minimizer::construct(MinimizerOptions::new()));
        rt::scoped!(
            shared_ptr<Program>,
            min_prog = Program::parse(
                string_view::of(c"let u0 = 1;\nlet u1 = 2;\nlet keep = 1;\nlet u2 = 3;\nlet u3 = 4;\nkeep.m(1);\n"),
                &mut rt::scoped(Lineage::new_copy(&raw const l)).0,
                &raw mut sel_err
            )
        );
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, min_tree = Program::copy_tree(min_prog.arrow()));
        let min_res: MinimizationResult = {
            rt::temp!(t, function_3<*const string>);
            Minimizer::minimize(
                min_check,
                min_tree.get(),
                {
                    <function_3<*const string>>::construct_2::<RunCoverageCounterChecksClosure>(
                        t.p(),
                        RunCoverageCounterChecksClosure { _empty: 0 },
                    );
                    t.live()
                },
                std::ptr::null_mut::<SyntaxChecker>(),
            )
        };
        let stmt_invocations = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
            &raw const (*Component::stats_mut(
                Minimizer::find(min_check, string_view::of(c"statements")) as *mut Component
            ))
            .invocations
            .base
            .base,
        );
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"minimizer: unreferenced declarations and fixed-point stopping".as_ptr(),
                min_res.accepted == 1 && min_res.tests <= 8 && stmt_invocations == 1,
                {
                    string_printf(
                        t.p(),
                        c"tests %d, accepted %d, stmt_invocations %llu".as_ptr(),
                        rt::va!(min_res.tests, min_res.accepted, stmt_invocations as u64),
                    );
                    t.live()
                },
            );
        }
    }
    munmap(mapping, CoverageMap::SHM_SIZE);
}

pub static RUN_COVERAGE_COUNTER_CHECKS_BUCKETS: rt::Const<[[u32; 2]; 13]> = rt::Const::new([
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
pub struct RunCoverageCounterChecksClosure {
    pub _empty: u8,
}

impl RunCoverageCounterChecksClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, src: *const string) -> bool {
        string::find_str(src, c"let keep = 1".as_ptr(), 0) != usize::MAX
            && string::find_str(src, c"keep.m(1)".as_ptr(), 0) != usize::MAX
    }
}

rt::forward!(RunCoverageCounterChecksClosure as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, src: *const string) -> bool = Self::call);

/// Offline: optimized code features with one bit per edge. As with counters,
/// they do not count for the coverage, they weigh in the rarity strategy and
/// they do not admit a program.
pub unsafe fn run_coverage_bits_checks(checker: *mut Checker) {
    rt::scoped!(string, error = string::new());
    rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, map = CoverageMap::create(9996, &raw mut error));
    if !Checker::check(
        checker,
        c"coverage bits: create a coverage map".as_ptr(),
        !eq_unique_ptr::<CoverageMap, default_delete<CoverageMap>>(map, std::ptr::null_mut::<rt::c_void>()),
        &raw const error,
    ) {
        return;
    }
    let fd = shm_open(string::c_str(CoverageMap::shm_name(map.arrow())), 2, 0);
    let mapping: *mut rt::c_void = if fd < 0 {
        usize::MAX as *mut rt::c_void
    } else {
        mmap(std::ptr::null_mut::<rt::c_void>(), CoverageMap::SHM_SIZE, 1 | 2, 1, fd, 0)
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != usize::MAX as *mut rt::c_void;
    if !Checker::check(
        checker,
        c"coverage bits: map the shared memory".as_ptr(),
        mapped,
        &rt::scoped(string::with_s(
            if mapped { rt::EMPTY.as_ptr() } else { strerror(*__errno_location()) },
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    ) {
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
        build_id: [0; MAX_BUILD_ID_SIZE as usize],
        regions: [Region { kind: 0, first: 0, count: 0 }; MAX_REGIONS as usize],
    };
    header.magic = MAGIC;
    header.version = VERSION;
    header.header_size = HEADER_SIZE;
    header.shm_size = CoverageMap::SHM_SIZE as u32;
    header.mode = Mode::InlineBoolFlag as u32;
    header.bits_per_edge = 1;
    header.num_edges = 100;
    header.max_edges = max_edges(header.shm_size as usize, 1);
    header.num_regions = 3;
    header.regions[0] = Region { kind: region_kind::CODE, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::BUILTINS, first: 81, count: 10 };
    header.regions[2] = Region { kind: region_kind::OPTIMIZED, first: 91, count: 10 };
    memcpy(mapping, &raw mut header as *const rt::c_void, size_of::<Header>());
    let ok = CoverageMap::finish_initialization(map.arrow(), &raw mut error);
    Checker::check(checker, c"coverage bits: read the header".as_ptr(), ok, &raw const error);
    if ok {
        let params = FeatureWeightsParams::new();
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, weights = FeatureWeights::build(map.deref(), &raw const params, &rt::scoped(VectorU32PairF64::new()).0, &rt::scoped(VectorU32PairU32::new()).0));
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"coverage bits: optimized code features".as_ptr(),
                !CoverageMap::counters_mode(map.arrow())
                    && CoverageMap::num_edges(map.arrow()) == 100
                    && CoverageMap::counted_edges(map.arrow()) == 90
                    && matches!(CoverageMap::kind_of(map.arrow(), 95), FeatureKind::Optimized)
                    && FeatureWeights::of(weights.arrow(), 95) == params.optimized
                    && FeatureWeights::of(weights.arrow(), 85) == params.builtins
                    && FeatureWeights::of(weights.arrow(), 10) == 1.0
                    && FeatureWeights::in_focus(weights.arrow(), 10)
                    && !FeatureWeights::in_focus(weights.arrow(), 95),
                {
                    string_printf(
                        t.p(),
                        c"counted %u, w(95) %g, w(85) %g, admits 95: %d".as_ptr(),
                        rt::va!(
                            CoverageMap::counted_edges(map.arrow()),
                            FeatureWeights::of(weights.arrow(), 95),
                            FeatureWeights::of(weights.arrow(), 85),
                            FeatureWeights::in_focus(weights.arrow(), 95) as i32
                        ),
                    );
                    t.live()
                },
            );
        }
    }
    munmap(mapping, CoverageMap::SHM_SIZE);
}

pub unsafe fn run_selftest(flags: *const Flags) -> i32 {
    let mut checker = Checker::new();
    rt::scoped!(string, error = string::new());
    // Offline checks first: they need no target.
    run_crash_signature_checks(&raw mut checker);
    run_reprl_bundle_checks(&raw mut checker);
    run_coverage_header_checks(&raw mut checker);
    run_d8_flag_profile_checks(&raw mut checker);
    run_coverage_counter_checks(&raw mut checker);
    run_coverage_bits_checks(&raw mut checker);
    run_node_kind_checks(&raw mut checker);
    run_preset_checks(&raw mut checker);
    rt::local!(testdata, string);
    {
        rt::temp!(t, string);
        Flags::get_string(testdata, flags, string_view::of(c"testdata"), {
            default_testdata_dir(t.p());
            t.live()
        });
    }
    let _testdata = rt::guard(testdata);
    if string::empty(testdata) {
        Checker::check(
            &raw mut checker,
            c"selection: locate experimental/redline/testdata".as_ptr(),
            false,
            &rt::scoped(string::with_s(
                c"not found next to the binary; pass --testdata=DIR".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    } else {
        run_selection_checks(
            &raw mut checker,
            testdata,
            Flags::get_bool(flags, string_view::of(c"write-golden"), false),
        );
    }
    if Flags::get_bool(flags, string_view::of(c"offline"), false) {
        rt::printf(c"selftest: %d passed, %d failed\n".as_ptr(), rt::va!(checker.passed(), checker.failed()));
        return if checker.failed() == 0 { EXIT_OK } else { EXIT_FAILURE };
    }
    rt::object!(target = TargetOptions::construct());
    if !TargetOptions::from_flags(flags, target, &raw mut error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_USAGE;
    }
    // The respawn behaviour is part of what is tested; use a small value.
    (*target).max_execs_before_respawn = Flags::get_int(flags, string_view::of(c"max-execs-before-respawn"), 50) as i32;
    let speed_runs = Flags::get_int(flags, string_view::of(c"speed-runs"), 200) as i32;
    {
        rt::temp!(t, string);
        rt::printf(
            c"target: %s\n".as_ptr(),
            rt::va!(string::c_str({
                TargetOptions::command_line(t.p(), target);
                t.live()
            })),
        );
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = ScriptRunner::create(target, 0, &raw mut error));
    if !Checker::check(
        &raw mut checker,
        c"create runner".as_ptr(),
        !eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>()),
        &raw const error,
    ) {
        return EXIT_FAILURE;
    }
    if !Checker::check(
        &raw mut checker,
        c"REPRL handshake and coverage initialization".as_ptr(),
        ScriptRunner::initialize(runner.arrow(), &raw mut error),
        &raw const error,
    ) {
        return EXIT_FAILURE;
    }
    {
        rt::temp!(t, string);
        Checker::info(&raw mut checker, c"instrumented edges".as_ptr(), {
            string_printf(
                t.p(),
                c"%u".as_ptr(),
                rt::va!(CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow()))),
            );
            t.live()
        });
    }
    {
        let coverage = ScriptRunner::coverage(runner.arrow()) as *const CoverageMap;
        let header = CoverageMap::header(coverage);
        rt::scoped!(string, regions = string::new());
        let mut i: u32 = 0;
        while i < (*header).num_regions {
            let region = (&raw const (*header).regions as *const Region).offset(i as isize);
            {
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c" %s %u..%u".as_ptr(),
                    rt::va!(
                        *(RUN_SELFTEST_KINDS.p() as *const *const i8).offset(if (*region).kind <= 3 {
                            (*region).kind
                        } else {
                            0u32
                        } as isize),
                        (*region).first,
                        (*region).first.wrapping_add((*region).count).wrapping_sub(1)
                    ),
                );
                string::add_assign(&raw mut regions, t.live());
            }
            i += 1;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Checker::info(&raw mut checker, c"coverage header".as_ptr(), {
                string_printf(
                    t_2.p(),
                    c"%s, %u bit(s) per edge,%s, build id %s".as_ptr(),
                    rt::va!(
                        CoverageMap::mode_name(coverage),
                        (*header).bits_per_edge,
                        string::c_str(&raw const regions),
                        string::c_str({
                            CoverageMap::build_id(t.p(), coverage);
                            t.live()
                        })
                    ),
                );
                t_2.live()
            });
        }
    }
    rt::scoped!(ScriptRunnerResult, result = ScriptRunnerResult::new());
    // Basic outcomes.
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"empty script".as_ptr(),
        &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"empty script succeeds".as_ptr(),
                Execution::succeeded(&raw const result.execution),
                {
                    describe(t.p(), &raw const result.execution);
                    t.live()
                },
            );
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"uncaught exception".as_ptr(),
        &rt::scoped(string::with_s(c"throw new Error('expected');".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"uncaught exception is reported as failed".as_ptr(),
                matches!(result.execution.outcome, Outcome::Failed),
                {
                    describe(t.p(), &raw const result.execution);
                    t.live()
                },
            );
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"syntax error".as_ptr(),
        &rt::scoped(string::with_s(c"let let = ;".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"syntax error is reported as failed".as_ptr(),
                matches!(result.execution.outcome, Outcome::Failed),
                {
                    describe(t.p(), &raw const result.execution);
                    t.live()
                },
            );
        }
    }
    // Output channels.
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"fuzzout".as_ptr(),
        &rt::scoped(string::with_s(c"redline('REDLINE_PRINT', 'hello fuzzout');".as_ptr(), rt::zeroed!(allocator<i8>)))
            .0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            Checker::check(
                &raw mut checker,
                c"redline('REDLINE_PRINT') is captured".as_ptr(),
                Execution::succeeded(&raw const result.execution)
                    && string::find_str(&raw const result.execution.fuzzout, c"hello fuzzout".as_ptr(), 0)
                        != usize::MAX,
                {
                    add_str_string(
                        t_4.p(),
                        {
                            add_copy(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_2.p(),
                                        {
                                            describe(t.p(), &raw const result.execution);
                                            t.live()
                                        },
                                        c", fuzzout=\"".as_ptr(),
                                    );
                                    t_2.live()
                                },
                                &raw const result.execution.fuzzout,
                            );
                            t_3.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_4.live()
                },
            );
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"stdout".as_ptr(),
        &rt::scoped(string::with_s(
            c"print('hello stdout'); console.log('hello console');".as_ptr(),
            rt::zeroed!(allocator<i8>),
        ))
        .0,
        &raw mut result,
    ) {
        let mut ok = Execution::succeeded(&raw const result.execution)
            && string::find_str(&raw const result.execution.stdout_output, c"hello stdout".as_ptr(), 0) != usize::MAX
            && string::find_str(&raw const result.execution.stdout_output, c"hello console".as_ptr(), 0) != usize::MAX;
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            Checker::check(&raw mut checker, c"stdout is captured".as_ptr(), ok, {
                add_str_string(
                    t_4.p(),
                    {
                        add_copy(
                            t_3.p(),
                            {
                                add_str_string(
                                    t_2.p(),
                                    {
                                        describe(t.p(), &raw const result.execution);
                                        t.live()
                                    },
                                    c", stdout=\"".as_ptr(),
                                );
                                t_2.live()
                            },
                            &raw const result.execution.stdout_output,
                        );
                        t_3.live()
                    },
                    c"\"".as_ptr(),
                );
                t_4.live()
            });
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"stderr".as_ptr(),
        &rt::scoped(string::with_s(c"console.error('to stderr')".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Checker::check(
                &raw mut checker,
                c"stderr is captured".as_ptr(),
                string::find_str(&raw const result.execution.stderr_output, c"to stderr".as_ptr(), 0) != usize::MAX,
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"stderr=\"".as_ptr(), &raw const result.execution.stderr_output);
                            t.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_2.live()
                },
            );
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"output isolation".as_ptr(),
        &rt::scoped(string::with_s(c"print('second')".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Checker::check(
                &raw mut checker,
                c"output of earlier executions is not leaked".as_ptr(),
                string::find_str(&raw const result.execution.stdout_output, c"hello".as_ptr(), 0) == usize::MAX
                    && string::empty(&raw const result.execution.fuzzout),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"stdout=\"".as_ptr(), &raw const result.execution.stdout_output);
                            t.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_2.live()
                },
            );
        }
    }
    // Timeouts.
    let timeout_us: usize = 300 * 1000;
    let stopwatch = Stopwatch::new();
    if ScriptRunner::run_usize(
        runner.arrow(),
        string_view::of(c"while (true) {}"),
        timeout_us,
        &raw mut result,
        &raw mut error,
    ) {
        let elapsed = Stopwatch::elapsed_us(&raw const stopwatch);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            Checker::check(
                &raw mut checker,
                c"infinite loop times out".as_ptr(),
                matches!(result.execution.outcome, Outcome::TimedOut)
                    && elapsed >= timeout_us
                    && elapsed < timeout_us * 20,
                {
                    add(
                        t_3.p(),
                        {
                            describe(t.p(), &raw const result.execution);
                            t.live()
                        },
                        {
                            string_printf(t_2.p(), c", wall %.1f ms".as_ptr(), rt::va!(elapsed as f64 / 1000.0));
                            t_2.live()
                        },
                    );
                    t_3.live()
                },
            );
        }
    } else {
        Checker::check(&raw mut checker, c"infinite loop times out".as_ptr(), false, &raw const error);
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"after timeout".as_ptr(),
        &rt::scoped(string::with_s(c"1 + 1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"target is respawned after a timeout".as_ptr(),
                Execution::succeeded(&raw const result.execution),
                {
                    describe(t.p(), &raw const result.execution);
                    t.live()
                },
            );
        }
    }
    // Crashes.
    for c in rt::each_in(CRASH_CASES.p()) {
        rt::object!(string, script = string_printf(c"redline('REDLINE_CRASH', %d)".as_ptr(), rt::va!((*c).kind)));
        rt::object!(
            string,
            name = string_printf(c"redline('REDLINE_CRASH', %d) [%s]".as_ptr(), rt::va!((*c).kind, (*c).description))
        );
        if !run_or_fail(&raw mut checker, runner.get(), string::c_str(name), script, &raw mut result) {
            continue;
        }
        let crashed = Execution::crashed(&raw const result.execution);
        if (*c).required {
            {
                rt::temp!(t, string);
                Checker::check(&raw mut checker, string::c_str(name), crashed, {
                    describe(t.p(), &raw const result.execution);
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                Checker::info(&raw mut checker, string::c_str(name), {
                    add(
                        t_4.p(),
                        {
                            add_str(t_2.p(), if crashed { c"crashes".as_ptr() } else { c"does not crash".as_ptr() }, {
                                *t.p() = string::with_s(c" -- ".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            describe(t_3.p(), &raw const result.execution);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
            }
        }
        if run_or_fail(
            &raw mut checker,
            runner.get(),
            c"after crash".as_ptr(),
            &rt::scoped(string::with_s(c"1 + 1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &raw mut result,
        ) {
            {
                rt::temp!(t, string);
                Checker::check(
                    &raw mut checker,
                    c"target is respawned after a crash".as_ptr(),
                    Execution::succeeded(&raw const result.execution),
                    {
                        describe(t.p(), &raw const result.execution);
                        t.live()
                    },
                );
            }
        }
    }
    // Coverage.
    let program_a: *const i8 = c"function f(a) { let s = 0; for (let i = 0; i < a.length; i++) s += a[i]; return s; }\nlet arr = [1, 2.5, 'x', {}, null];\nfor (let j = 0; j < 100; j++) f(arr);\nclass C { #p = 1; get p() { return this.#p; } }\nnew C().p;\n".as_ptr();
    let program_b: *const i8 = c"let m = new Map(); for (let i = 0; i < 50; i++) m.set(i, 'v' + i);\nlet s = new Set([1, 2, 3]); [...m.keys()].filter(x => s.has(x));\nJSON.parse(JSON.stringify({a: [1, {b: 2}], c: 'd'}));\n/a(b+)c/.exec('xxabbbcxx'); new Date(0).toISOString();\n".as_ptr();
    rt::scoped!(vector<u32, allocator<u32>>, edges_a = vector::<u32, allocator<u32>>::new());
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"coverage A".as_ptr(),
        &rt::scoped(string::with_s(program_a, rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        vector::<u32, allocator<u32>>::assign_x(&raw mut edges_a, &raw const result.new_edges);
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"first execution of a program finds new edges".as_ptr(),
                Execution::succeeded(&raw const result.execution)
                    && !vector::<u32, allocator<u32>>::empty(&raw const result.new_edges),
                {
                    string_printf(
                        t.p(),
                        c"%zu new edges, %u hit".as_ptr(),
                        rt::va!(vector::<u32, allocator<u32>>::size(&raw const result.new_edges), result.edges_hit),
                    );
                    t.live()
                },
            );
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"coverage A again".as_ptr(),
        &rt::scoped(string::with_s(program_a, rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"re-running the same program finds (almost) no new edges".as_ptr(),
                vector::<u32, allocator<u32>>::size(&raw const result.new_edges).wrapping_mul(100)
                    < vector::<u32, allocator<u32>>::size(&raw const edges_a).max(1),
                {
                    string_printf(
                        t.p(),
                        c"%zu new edges on second run vs %zu on first".as_ptr(),
                        rt::va!(
                            vector::<u32, allocator<u32>>::size(&raw const result.new_edges),
                            vector::<u32, allocator<u32>>::size(&raw const edges_a)
                        ),
                    );
                    t.live()
                },
            );
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"coverage B".as_ptr(),
        &rt::scoped(string::with_s(program_b, rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"a different program finds new edges".as_ptr(),
                Execution::succeeded(&raw const result.execution)
                    && !vector::<u32, allocator<u32>>::empty(&raw const result.new_edges),
                {
                    string_printf(
                        t.p(),
                        c"%zu new edges".as_ptr(),
                        rt::va!(vector::<u32, allocator<u32>>::size(&raw const result.new_edges)),
                    );
                    t.live()
                },
            );
        }
    }
    if run_or_fail(
        &raw mut checker,
        runner.get(),
        c"coverage of failing program".as_ptr(),
        &rt::scoped(string::with_s(c"let q = []; q.push(1); throw 1;".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &raw mut result,
    ) {
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"failed executions do not advance coverage".as_ptr(),
                matches!(result.execution.outcome, Outcome::Failed)
                    && vector::<u32, allocator<u32>>::empty(&raw const result.new_edges)
                    && result.edges_hit > 0,
                {
                    string_printf(
                        t.p(),
                        c"%zu new edges, %u hit".as_ptr(),
                        rt::va!(vector::<u32, allocator<u32>>::size(&raw const result.new_edges), result.edges_hit),
                    );
                    t.live()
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
        let probes: [RunSelftestProbe; 2] = [
            RunSelftestProbe { name: c"trivial script".as_ptr(), script: c"let x = 1 + 2;".as_ptr() },
            RunSelftestProbe { name: c"program A".as_ptr(), script: program_a },
        ];
        for probe in rt::each_in(&raw const probes) {
            rt::scoped!(vector<u32, allocator<u32>>, all_runs = vector::<u32, allocator<u32>>::new());
            rt::object!(any_run = SetU32Allocator::construct());
            let mut ok = true;
            for i in 0..5i32 {
                rt::scoped!(Execution, execution = Execution::new());
                if !ScriptRunner::run_without_evaluation(
                    runner.arrow(),
                    string_view::from_s((*probe).script),
                    (*target).timeout_us,
                    &raw mut execution,
                    &raw mut error,
                ) {
                    ok = false;
                    break;
                }
                rt::object!(vector<u32, allocator<u32>>, current = CoverageMap::current_edges(ScriptRunner::coverage(runner.arrow())));
                if i == 0 {
                    vector::<u32, allocator<u32>>::assign_x(&raw mut all_runs, current);
                } else {
                    rt::scoped!(vector<u32, allocator<u32>>, intersection = vector::<u32, allocator<u32>>::new());
                    set_intersection::<__wrap_iter<*mut u32>, u32>(
                        vector::<u32, allocator<u32>>::begin_mut(&raw mut all_runs),
                        vector::<u32, allocator<u32>>::end_mut(&raw mut all_runs),
                        vector::<u32, allocator<u32>>::begin_mut(current),
                        vector::<u32, allocator<u32>>::end_mut(current),
                        back_inserter::<vector<u32, allocator<u32>>>(&raw mut intersection),
                    );
                    vector::<u32, allocator<u32>>::swap(&raw mut all_runs, &raw mut intersection);
                }
                SetU32Allocator::insert_copy_with_last::<__wrap_iter<*mut u32>>(
                    any_run,
                    vector::<u32, allocator<u32>>::begin_mut(current),
                    vector::<u32, allocator<u32>>::end_mut(current),
                );
            }
            let stable_pct: f64 = if SetU32Allocator::empty(any_run) {
                0.0
            } else {
                100.0 * vector::<u32, allocator<u32>>::size(&raw const all_runs) as f64
                    / SetU32Allocator::size(any_run) as f64
            };
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string_printf(t.p(), c"edge nondeterminism of %s".as_ptr(), rt::va!((*probe).name));
                Checker::info(&raw mut checker, string::c_str(t.live()), {
                    string_printf(
                        t_2.p(),
                        c"%zu edges in every one of 5 runs, %zu in at least one run (%.1f%% stable)".as_ptr(),
                        rt::va!(
                            vector::<u32, allocator<u32>>::size(&raw const all_runs),
                            SetU32Allocator::size(any_run),
                            stable_pct
                        ),
                    );
                    t_2.live()
                });
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string_printf(
                    t.p(),
                    c"stable edge core of %s is >= 75%% of the union".as_ptr(),
                    rt::va!((*probe).name),
                );
                Checker::check(
                    &raw mut checker,
                    string::c_str(t.live()),
                    ok && !vector::<u32, allocator<u32>>::empty(&raw const all_runs) && stable_pct >= 75.0,
                    {
                        string_printf(t_2.p(), c"%.1f%%".as_ptr(), rt::va!(stable_pct));
                        t_2.live()
                    },
                );
            }
        }
    }
    // Respawning.
    let spawns_before = ReprlChild::total_spawns(ScriptRunner::child(runner.arrow()));
    let runs = (*target).max_execs_before_respawn.wrapping_mul(2).wrapping_add(1);
    let mut ok = true;
    for _ in 0..runs {
        if !ScriptRunner::run(
            runner.arrow(),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &raw mut result,
            &raw mut error,
        ) || !Execution::succeeded(&raw const result.execution)
        {
            ok = false;
            break;
        }
    }
    let spawns = ReprlChild::total_spawns(ScriptRunner::child(runner.arrow())).wrapping_sub(spawns_before);
    {
        rt::temp!(t, string);
        Checker::check(
            &raw mut checker,
            c"target is respawned every max_execs_before_respawn runs".as_ptr(),
            ok && spawns >= 2,
            {
                string_printf(t.p(), c"%llu spawns in %d runs".as_ptr(), rt::va!(spawns as u64, runs));
                t.live()
            },
        );
    }
    // Random flags (randomize_d8_flags): a new target process gets new
    // flags, except while the flags are pinned.
    {
        rt::object!(random_target = TargetOptions::construct_copy(target));
        let mut draws: i32 = 0;
        <function<*mut vector<string, allocator<string>>>>::assign_move_::<RunSelftestClosure>(
            &raw mut (*random_target).random_args,
            &mut RunSelftestClosure { draws: &raw mut draws },
        );
        rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, random_runner = ScriptRunner::create(random_target, 1, &raw mut error));
        let mut ok = !eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(
            random_runner,
            std::ptr::null_mut::<rt::c_void>(),
        ) && ScriptRunner::initialize(random_runner.arrow(), &raw mut error);
        rt::scoped!(vector<string, allocator<string>>, first = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, second = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, pinned = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, released = vector::<string, allocator<string>>::new());
        let respawn = {
            let random_runner = &raw const random_runner;
            let ok = &raw mut ok;
            let result = &raw mut result;
            let error = &raw mut error;
            move |args: *mut vector<string, allocator<string>>| {
                ReprlChild::kill(ScriptRunner::child((*random_runner).arrow()));
                *ok =
                    *ok && ScriptRunner::run(
                        (*random_runner).arrow(),
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        result,
                        error,
                    ) && Execution::succeeded(&raw const (*result).execution);
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    ReprlChild::current_args(t.p(), ScriptRunner::child((*random_runner).arrow()));
                    vector::<string, allocator<string>>::assign_move_move(args, t.live());
                }
            }
        };
        if ok {
            {
                rt::temp!(t, vector<string, allocator<string>>);
                ReprlChild::current_args(t.p(), ScriptRunner::child(random_runner.arrow()));
                vector::<string, allocator<string>>::assign_move_move(&raw mut first, t.live());
            }
            respawn(&raw mut second);
            ReprlChild::pin_(ScriptRunner::child(random_runner.arrow()), true);
            respawn(&raw mut pinned);
            ReprlChild::pin_(ScriptRunner::child(random_runner.arrow()), false);
            respawn(&raw mut released);
        }
        let starts_with = |args: *const vector<string, allocator<string>>, flag: *const i8| {
            !vector::<string, allocator<string>>::empty(args)
                && eq_str(vector::<string, allocator<string>>::front(args), flag)
        };
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"random flags: a new target gets new flags, a pinned one keeps them".as_ptr(),
                ok && starts_with(&raw const first, c"--stress-ic".as_ptr())
                    && starts_with(&raw const second, c"--no-stress-ic".as_ptr())
                    && crate::src::copies::lib::vector::eq(&raw const pinned, &raw const second)
                    && starts_with(&raw const released, c"--stress-ic".as_ptr())
                    && draws == 3,
                {
                    if ok {
                        string_printf(t.p(), c"%d draws".as_ptr(), rt::va!(draws));
                    } else {
                        *t.p() = string::new_copy(&raw const error);
                    }
                    t.live()
                },
            );
        }
        // A respawn while pinned keeps the flags. Then pin(false) kills the
        // target, because its flags ran max_execs_before_respawn runs, and the
        // next target draws new flags.
        let mut respawned = false;
        let mut killed = false;
        rt::scoped!(vector<string, allocator<string>>, kept = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, renewed = vector::<string, allocator<string>>::new());
        if ok {
            ReprlChild::pin_(ScriptRunner::child(random_runner.arrow()), true);
            let spawns_before = ReprlChild::total_spawns(ScriptRunner::child(random_runner.arrow()));
            let mut i: i32 = 0;
            while ok && i < (*random_target).max_execs_before_respawn {
                ok = ScriptRunner::run(
                    random_runner.arrow(),
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &raw mut result,
                    &raw mut error,
                ) && Execution::succeeded(&raw const result.execution);
                i += 1;
            }
            respawned = ReprlChild::total_spawns(ScriptRunner::child(random_runner.arrow())) > spawns_before;
            {
                rt::temp!(t, vector<string, allocator<string>>);
                ReprlChild::current_args(t.p(), ScriptRunner::child(random_runner.arrow()));
                vector::<string, allocator<string>>::assign_move_move(&raw mut kept, t.live());
            }
            ReprlChild::pin_(ScriptRunner::child(random_runner.arrow()), false);
            killed = !ReprlChild::is_running(ScriptRunner::child(random_runner.arrow()));
            ok =
                ok && ScriptRunner::run(
                    random_runner.arrow(),
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &raw mut result,
                    &raw mut error,
                ) && Execution::succeeded(&raw const result.execution);
            {
                rt::temp!(t, vector<string, allocator<string>>);
                ReprlChild::current_args(t.p(), ScriptRunner::child(random_runner.arrow()));
                vector::<string, allocator<string>>::assign_move_move(&raw mut renewed, t.live());
            }
        }
        {
            rt::temp!(t, string);
            Checker::check(
                &raw mut checker,
                c"random flags: unpinning replaces a target with old flags".as_ptr(),
                ok && respawned
                    && crate::src::copies::lib::vector::eq(&raw const kept, &raw const released)
                    && killed
                    && starts_with(&raw const renewed, c"--no-stress-ic".as_ptr())
                    && draws == 4,
                {
                    if ok {
                        string_printf(t.p(), c"%d draws".as_ptr(), rt::va!(draws));
                    } else {
                        *t.p() = string::new_copy(&raw const error);
                    }
                    t.live()
                },
            );
        }
    }
    // Speed (informational).
    if speed_runs > 0 {
        let stopwatch = Stopwatch::new();
        let mut ok = true;
        for _ in 0..speed_runs {
            if !ScriptRunner::run(runner.arrow(), string_view::of(c"let x = 1 + 1;"), &raw mut result, &raw mut error) {
                ok = false;
                break;
            }
        }
        let seconds = Stopwatch::elapsed_seconds(&raw const stopwatch);
        {
            rt::temp!(t, string);
            Checker::info(&raw mut checker, c"execution speed".as_ptr(), {
                if ok {
                    string_printf(
                        t.p(),
                        c"%.0f execs/s for a trivial script (%d runs)".as_ptr(),
                        rt::va!(speed_runs as f64 / seconds, speed_runs),
                    );
                } else {
                    add_str_copy(t.p(), c"failed: ".as_ptr(), &raw const error);
                }
                t.live()
            });
        }
    }
    rt::printf(c"selftest: %d passed, %d failed\n".as_ptr(), rt::va!(checker.passed(), checker.failed()));
    if checker.failed() == 0 { EXIT_OK } else { EXIT_FAILURE }
}

pub static RUN_SELFTEST_KINDS: rt::Const<[*const i8; 4]> =
    rt::Const::new([c"?".as_ptr(), c"code".as_ptr(), c"builtins".as_ptr(), c"optimized".as_ptr()]);

/// Crashes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashCase {
    pub description: *const i8,
    pub kind: i32,
    pub required: bool,
}

pub static CRASH_CASES: rt::Const<[CrashCase; 6]> = rt::Const::new([
    CrashCase { description: c"IMMEDIATE_CRASH".as_ptr(), kind: 0, required: true },
    CrashCase { description: c"CHECK failure".as_ptr(), kind: 1, required: true },
    CrashCase { description: c"DCHECK failure".as_ptr(), kind: 2, required: false },
    CrashCase { description: c"wild write".as_ptr(), kind: 3, required: true },
    CrashCase { description: c"DEBUG build check".as_ptr(), kind: 8, required: false },
    CrashCase { description: c"sandbox violation".as_ptr(), kind: 9, required: false },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftestProbe {
    pub name: *const i8,
    pub script: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftestClosure {
    pub draws: *mut i32,
}

impl RunSelftestClosure {
    #[inline]
    pub unsafe fn call(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *(*this).draws = (*(*this).draws).wrapping_add(1);
        // Two harmless flags, so that the check can see which draw a target
        // process got.
        *ret = {
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(
                    &rt::scoped([string::with_s(
                        if *(*this).draws % 2 == 1 { c"--stress-ic".as_ptr() } else { c"--no-stress-ic".as_ptr() },
                        rt::zeroed!(allocator<i8>),
                    )])
                    .0,
                ),
            )
        };
    }
}

rt::forward!(RunSelftestClosure as Call_3<vector<string, allocator<string>>>: call(ret: *mut vector<string, allocator<string>>, this: *const Self) = Self::call);

pub static SELFTEST_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: c"selftest".as_ptr(), summary: c"Check that the execution layer works against a target".as_ptr(), usage: c"usage: redline selftest --d8=PATH [options] | --offline [options]\n\nRuns a series of checks against the target: REPRL handshake, outcome\nclassification (success, exception, timeout, crash), output capture,\ncoverage evaluation, edge determinism and respawning. Prints PASS/FAIL\nper check and exits with 1 if any check failed.\n\nBefore the target checks it runs the offline selection checks: the\ndefault seed, partner, mutator and generator strategies must reproduce\nthe picks recorded in experimental/redline/testdata/selection/*.trace.\n\noptions:\n  --speed-runs=N     executions for the speed measurement (200)\n  --offline          only the checks that need no target (--d8 not needed)\n  --testdata=DIR     experimental/redline/testdata (default: found next to the binary)\n  --write-golden     rewrite the selection traces instead of comparing them\n                     (only for an intended change of the default picks)\n".as_ptr(), run: Some(run_selftest) });
