// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_command.cc

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::file_util::redline_data_dir;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::commands::selftest_checker::Checker;
use crate::experimental::redline::commands::selftest_selection::{
    run_node_kind_checks, run_preset_checks, run_selection_checks,
};
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{SelectionConfig, SelectorRegistry};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::corpus::feature_weights::{FeatureWeights, FeatureWeightsParams};
use crate::experimental::redline::d8::cov::{
    HEADER_SIZE, Header, MAGIC, MAX_BUILD_ID_SIZE, MAX_REGIONS, Region, VERSION, max_edges, mode, region_kind,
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
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunnerResult};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions};
use crate::imports::{__errno_location, close, mmap, munmap, pwrite, shm_open, strcmp, strerror, strtoll};
use crate::lib::algorithm;
use crate::lib::algorithm::{any_of, find_ptr_wrap_iter, find_ptr_wrap_iter_4, find_ptr_wrap_iter_5, set_intersection};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{back_inserter, eq_wrap_iter};
use crate::lib::math::abs_f64;
use crate::lib::memory::{
    ProgramPtr, UniquePtrProgram, allocator, default_delete, eq_unique_ptr, eq_value, eq_value_ptrrtcvoid, unique_ptr,
};
use crate::lib::set::{SetStringString, SetU32Allocator};
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorU32PairF64, VectorU32PairU32, eq, eq_2, vector};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use rt::{Place as _, Ptr, Text as _};

// "redline selftest": end-to-end checks of the execution layer against a
// real target. Modeled on Fuzzilli's startup tests, extended with the
// behaviours the fuzzer relies on (timeouts, respawning, output capture,
// coverage evaluation and edge determinism). Prints one PASS/FAIL line per
// check and exits non-zero if any check failed.

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"selftest".as_ptr()));

pub unsafe fn describe(ret: Ptr<string>, e: Ptr<Execution>) {
    string_printf(
        ret,
        c"%s (exit code %d, signal %d, %.1f ms)".p(),
        rt::va!(outcome_name(e.outcome), e.exit_code, e.signal, e.exec_time_us as f64 / 1000.0),
    );
}

/// Runs `script` and returns false on infrastructure failure (reported as
/// a failed check).
pub unsafe fn run_or_fail(
    checker: Ptr<Checker>,
    runner: Ptr<ScriptRunner>,
    name: Ptr<i8>,
    script: Ptr<string>,
    result: Ptr<ScriptRunnerResult>,
) -> bool {
    rt::scoped!(string, error = string::new());
    if !runner.run(script.to_basic_string_view(), result, error.p()) {
        {
            rt::object!(string, t = add_str_copy(c"execution failed: ".p(), error.p()));
            checker.check(name, false, t);
        }
        return false;
    }
    true
}

/// experimental/redline/testdata, found from the location of the binary, or
/// empty. Look for testdata/selection so we do not pick up unrelated
/// out/<dir>/testdata directories created by other build targets.
pub unsafe fn default_testdata_dir(ret: Ptr<string>) {
    rt::object!(
        string,
        selection = redline_data_dir(Ptr::to(
            &mut rt::scoped(string::with_value(c"testdata/selection".p(), rt::zeroed!(allocator<i8>))).0
        ))
    );
    if !selection.empty() {
        selection.substr(ret, 0, selection.rfind_2(b'/' as i8, usize::MAX));
        return;
    }
    redline_data_dir(ret, Ptr::to(&mut rt::scoped(string::with_value(c"testdata".p(), rt::zeroed!(allocator<i8>))).0));
}

/// Offline: the profiles of the random d8 flags. The Turbolev profile must not
/// draw the flags that only Maglev reads, and the Maglev profile must not draw
/// the Turbolev and Turboshaft flags.
pub unsafe fn run_d8_flag_profile_checks(checker: Ptr<Checker>) {
    // Returns the first flag of 500 draws that starts with one of `prefixes`
    // and is not in `allowed`.
    let draws_any = |ret: Ptr<string>,
                     profile: D8FlagProfile,
                     prefixes: initializer_list<Ptr<i8>>,
                     allowed: initializer_list<Ptr<i8>>| {
        let mut rng = Random::new(7);
        *ret.m() = string::new();
        let _found = rt::guard(ret);
        let mut i: i32 = 0;
        while i < 500 && ret.empty() {
            {
                rt::object!(vector<string, allocator<string>>, range = random_d8_flags(rng.p(), profile, Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0)));
                for flag in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    if any_of(allowed.begin(), allowed.end(), move |name: Ptr<i8>| eq_str(flag, name)) {
                        continue;
                    }
                    for prefix in rt::values(prefixes.begin(), prefixes.end()) {
                        if flag.rfind_str(prefix, 0) == 0 {
                            ret.assign_str_str_2(flag);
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
        rt::scoped!(string, t = string::with_value(c"turbolev".p(), rt::zeroed!(allocator<i8>)));
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        checker.check(
            c"random flags: the profile names parse".p(),
            parse_d8_flag_profile(t.p(), parsed.p())
                && matches!(parsed, D8FlagProfile::Turbolev)
                && parse_d8_flag_profile(
                    {
                        *t_2.p().m() = string::with_value(c"maglev".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    parsed.p(),
                )
                && matches!(parsed, D8FlagProfile::Maglev)
                && !parse_d8_flag_profile(
                    {
                        *t_3.p().m() = string::with_value(c"turbofan".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    parsed.p(),
                ),
            {
                *t_4.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
        );
    }
    // Turbolev builds its graph with the Maglev graph builder, so it also reads
    // the Maglev assertions and the allowed --no-maglev- flags. Only Turbolev
    // reads --maglev-range-analysis.
    let mut maglev_only = rt::room!(string);
    draws_any(
        maglev_only.p(),
        D8FlagProfile::Turbolev,
        initializer_list::of(&[
            c"--maglev-future".p(),
            c"--maglev-non-eager".p(),
            c"--max-maglev".p(),
            c"--optimize-on-next-call-optimizes-to-maglev".p(),
            c"--no-maglev-".p(),
            c"--maglev-as-top-tier".p(),
            c"--maglev-inline-api-calls".p(),
        ]),
        initializer_list::of(&[
            c"--no-maglev-inlining".p(),
            c"--no-maglev-poly-calls".p(),
            c"--no-maglev-escape-analysis".p(),
            c"--no-maglev-optimistic-peeled-loops".p(),
            c"--no-maglev-truncation".p(),
            c"--no-maglev-cse".p(),
            c"--no-maglev-range-analysis".p(),
        ]),
    );
    let _maglev_only = rt::guard(maglev_only.p());
    checker.check(
        c"random flags: the turbolev profile draws no Maglev-only flag".p(),
        maglev_only.empty(),
        maglev_only.p(),
    );
    let turbolev_has_maglev_assert: bool = {
        let mut t = rt::room!([Ptr<i8>; 1]);
        rt::temp!(t_2, string);
        let mut t_3 = rt::room!([Ptr<i8>; 1]);
        let mut t_4: [Ptr<i8>; 1] = [c"--maglev-assert".p()];
        draws_any(
            t_2.p(),
            D8FlagProfile::Turbolev,
            initializer_list::<Ptr<i8>>::of(t_4.p().raw()),
            initializer_list::<Ptr<i8>>::of({
                t = [c"--maglev-assert-types".p()];
                t.p().raw()
            }),
        );
        !t_2.live().empty() && {
            t_3 = [c"--maglev-assert-types".p()];
            rt::temp!(t_5, string);
            draws_any(
                t_5.p(),
                D8FlagProfile::Turbolev,
                initializer_list::<Ptr<i8>>::of(t_3.p().raw()),
                initializer_list::<Ptr<i8>>::new(),
            );
            !t_5.live().empty()
        }
    };
    checker.check(
        c"random flags: the turbolev profile draws Maglev assertions".p(),
        turbolev_has_maglev_assert,
        Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
    );
    let mut turbolev_only = rt::room!(string);
    draws_any(
        turbolev_only.p(),
        D8FlagProfile::Maglev,
        initializer_list::of(&[
            c"--no-turbolev".p(),
            c"--no-turboshaft".p(),
            c"--turboshaft-".p(),
            c"--verify-turboshaft".p(),
            c"--maglev-range-verification".p(),
            c"--always-osr-from-maglev".p(),
            c"--no-additive-safe-int-feedback".p(),
            c"--max-inlined-bytecode-size".p(),
            c"--no-maglev-range-analysis".p(),
            c"--no-turbo-".p(),
            c"--turbo-".p(),
            c"--optimize-maglev-optimizes-to-turbofan".p(),
            c"--stress-concurrent-inlining".p(),
            c"--concurrent-recompilation-".p(),
        ]),
        initializer_list::<Ptr<i8>>::new(),
    );
    let _turbolev_only = rt::guard(turbolev_only.p());
    checker.check(
        c"random flags: the maglev profile draws no Turbolev flag".p(),
        turbolev_only.empty(),
        turbolev_only.p(),
    );
    // The rules of the draw. A draw names each flag at most once. A flag that
    // needs another flag comes only with that flag. The cumulative inlining
    // limit is not smaller than the limit for one function.
    let name_of = |ret: Ptr<string>, flag: Ptr<string>| {
        flag.substr(ret, 0, flag.find_2(b'=' as i8, 0));
    };
    let value_of = |flag: Ptr<string>| -> isize {
        let eq = flag.find_2(b'=' as i8, 0);
        (if eq == usize::MAX { -1i64 } else { strtoll(flag.c_str().add(eq).add(1).raw(), ptr::null_mut(), 10) })
            as isize
    };
    rt::scoped!(string, bad_draw = string::new());
    {
        let mut t = rt::room!([D8FlagProfile; 2]);
        *t.p().cast::<D8FlagProfile>().m() = D8FlagProfile::Maglev;
        *t.p().cast::<D8FlagProfile>().add(1).m() = D8FlagProfile::Turbolev;
        let range = initializer_list::<D8FlagProfile>::of(t.p().raw());
        for profile in rt::values(range.begin(), range.end()) {
            let mut rng = Random::new(11);
            let mut i: i32 = 0;
            while i < 500 && bad_draw.empty() {
                {
                    rt::object!(vector<string, allocator<string>>, flags = random_d8_flags(rng.p(), profile, Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0)));
                    rt::object!(names = SetStringString::construct());
                    let mut size: isize = -1;
                    let mut chaos = false;
                    for flag in rt::each(flags.begin_mut().__i, flags.end_mut().__i) {
                        let mut name = rt::room!(string);
                        name_of(name.p(), flag);
                        let _name = rt::guard(name.p());
                        if !names.insert_copy_3(name.p()).second {
                            rt::object!(string, t_2 = add_str_copy(c"two ".p(), name.p()));
                            bad_draw.assign_move(t_2);
                        } else if eq_str(name.p(), c"--max-inlined-bytecode-size".p()) {
                            size = value_of(flag);
                        } else if eq_str(name.p(), c"--max-inlined-bytecode-size-cumulative".p())
                            && (size < 0 || value_of(flag) < size)
                        {
                            rt::object!(
                                string,
                                t_2 = add_string_copy(flag, c" without a smaller --max-inlined-bytecode-size".p())
                            );
                            bad_draw.assign_move(t_2);
                        } else if eq_str(name.p(), c"--scavenger-chaos-mode".p()) {
                            chaos = true;
                        } else if eq_str(name.p(), c"--scavenger-chaos-mode-threshold".p()) && !chaos {
                            rt::object!(string, t_2 = add_string_copy(flag, c" without --scavenger-chaos-mode".p()));
                            bad_draw.assign_move(t_2);
                        }
                    }
                    if bad_draw.empty() {
                        if {
                            rt::scoped!(
                                string,
                                t_2 = string::with_value(c"--verify-bytecode-full".p(), rt::zeroed!(allocator<i8>))
                            );
                            names.count_string(t_2.p()) > 0 && {
                                rt::scoped!(
                                    string,
                                    t_3 =
                                        string::with_value(c"--verify-bytecode-light".p(), rt::zeroed!(allocator<i8>))
                                );
                                names.count_string(t_3.p()) > 0
                            }
                        } {
                            bad_draw.assign_str_2(c"both --verify-bytecode-full and --verify-bytecode-light".p());
                        } else if {
                            rt::scoped!(
                                string,
                                t_2 = string::with_value(c"--no-sparkplug".p(), rt::zeroed!(allocator<i8>))
                            );
                            names.count_string(t_2.p()) > 0 && {
                                rt::scoped!(
                                    string,
                                    t_3 = string::with_value(c"--always-sparkplug".p(), rt::zeroed!(allocator<i8>))
                                );
                                names.count_string(t_3.p()) > 0
                            }
                        } {
                            bad_draw.assign_str_2(c"both --no-sparkplug and --always-sparkplug".p());
                        } else if {
                            rt::scoped!(
                                string,
                                t_2 = string::with_value(c"--assert-types".p(), rt::zeroed!(allocator<i8>))
                            );
                            names.count_string(t_2.p()) > 0 && {
                                rt::scoped!(
                                    string,
                                    t_3 = string::with_value(
                                        c"--stress-concurrent-inlining".p(),
                                        rt::zeroed!(allocator<i8>)
                                    )
                                );
                                names.count_string(t_3.p()) > 0 || {
                                    rt::scoped!(
                                        string,
                                        t_4 = string::with_value(
                                            c"--stress-concurrent-inlining-attach-code".p(),
                                            rt::zeroed!(allocator<i8>)
                                        )
                                    );
                                    names.count_string(t_4.p()) > 0
                                }
                            }
                        } {
                            bad_draw.assign_str_2(c"--assert-types with --stress-concurrent-inlining".p());
                        }
                    }
                }
                i += 1;
            }
        }
    }
    checker.check(
        c"random flags: a draw names each flag once, with the flags it needs".p(),
        bad_draw.empty(),
        bad_draw.p(),
    );
    // --single-threaded and --assert-types stop the extra jobs of
    // --stress-concurrent-inlining.
    let registry = TunableRegistry::instance();
    rt::scoped!(string, error = string::new());
    let set = registry.set(string_view::of(c"flags.single_threaded"), 1.0, error.p())
        && registry.set(string_view::of(c"flags.stress_concurrent_inlining"), 1.0, error.p())
        && registry.set(string_view::of(c"flags.stress_concurrent_inlining_attach_code"), 1.0, error.p());
    let mut concurrent = rt::room!(string);
    if set {
        draws_any(
            concurrent.p(),
            D8FlagProfile::Turbolev,
            initializer_list::of(&[c"--stress-concurrent-inlining".p()]),
            initializer_list::<Ptr<i8>>::new(),
        );
    } else {
        concurrent = string::new_copy(error.p());
    }
    let _concurrent = rt::guard(concurrent.p());
    registry.reset();
    checker.check(
        c"random flags: --single-threaded comes without --stress-concurrent-inlining".p(),
        set && concurrent.empty(),
        concurrent.p(),
    );
    let set_assert = registry.set(string_view::of(c"flags.assert_types"), 1.0, error.p())
        && registry.set(string_view::of(c"flags.stress_concurrent_inlining"), 1.0, error.p())
        && registry.set(string_view::of(c"flags.stress_concurrent_inlining_attach_code"), 1.0, error.p());
    let mut assert_concurrent = rt::room!(string);
    if set_assert {
        draws_any(
            assert_concurrent.p(),
            D8FlagProfile::Turbolev,
            initializer_list::of(&[c"--stress-concurrent-inlining".p()]),
            initializer_list::<Ptr<i8>>::new(),
        );
    } else {
        assert_concurrent = string::new_copy(error.p());
    }
    let _assert_concurrent = rt::guard(assert_concurrent.p());
    registry.reset();
    checker.check(
        c"random flags: --assert-types comes without --stress-concurrent-inlining".p(),
        set_assert && assert_concurrent.empty(),
        assert_concurrent.p(),
    );
    // A fixed --single-threaded or --assert-types also removes the
    // --stress-concurrent-inlining flags. Without a fixed flag, the same
    // tunables give these flags in each draw.
    let fixed_draws = |fixed: Ptr<vector<string, allocator<string>>>| -> i32 {
        let mut rng = Random::new(19);
        let mut with_concurrent: i32 = 0;
        for _ in 0..100i32 {
            rt::object!(vector<string, allocator<string>>, range = random_d8_flags(rng.p(), D8FlagProfile::Turbolev, fixed));
            for flag in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if flag.rfind_str(c"--stress-concurrent-inlining".p(), 0) == 0 {
                    with_concurrent = with_concurrent.wrapping_add(1);
                    break;
                }
            }
        }
        with_concurrent
    };
    let set_concurrent = registry.set(string_view::of(c"flags.stress_concurrent_inlining"), 1.0, error.p())
        && registry.set(string_view::of(c"flags.stress_concurrent_inlining_attach_code"), 1.0, error.p());
    let no_fixed: i32 = fixed_draws(Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0));
    let fixed_st: i32 = fixed_draws(Ptr::to(
        &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
            &rt::scoped([string::with_value(c"--single-threaded".p(), rt::zeroed!(allocator<i8>))]).0,
        )))
        .0,
    ));
    let fixed_assert: i32 = fixed_draws(Ptr::to(
        &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
            &rt::scoped([string::with_value(c"--assert-types".p(), rt::zeroed!(allocator<i8>))]).0,
        )))
        .0,
    ));
    registry.reset();
    {
        let a = set_concurrent && no_fixed == 100 && fixed_st == 0 && fixed_assert == 0;
        rt::object!(
            string,
            t = string_printf(
                c"no fixed flag %d, --single-threaded %d, --assert-types %d".p(),
                rt::va!(no_fixed, fixed_st, fixed_assert)
            )
        );
        checker.check(
            c"random flags: a fixed --single-threaded or --assert-types removes --stress-concurrent-inlining".p(),
            a,
            t,
        );
    }
    // --maglev-as-top-tier turns off Turbofan and Turbolev, and turns on Maglev.
    // Like Fuzzilli, the Maglev profile draws it only with a fixed
    // --no-turbofan. A fixed or drawn --turbofan, --turbolev or --no-maglev
    // removes it.
    let top_tier_draws = |fixed: Ptr<vector<string, allocator<string>>>| -> i32 {
        let mut rng = Random::new(23);
        let mut with_top_tier: i32 = 0;
        for _ in 0..100i32 {
            rt::object!(vector<string, allocator<string>>, flags = random_d8_flags(rng.p(), D8FlagProfile::Maglev, fixed));
            if !eq_wrap_iter(
                find_ptr_wrap_iter_5::<[i8; 21], _>(
                    flags.begin(),
                    flags.end(),
                    Ptr::new(rt::literal(b"--maglev-as-top-tier\0")),
                ),
                flags.end(),
            ) {
                with_top_tier = with_top_tier.wrapping_add(1);
            }
        }
        with_top_tier
    };
    let sanitized_has_top_tier = |other: Ptr<i8>| -> bool {
        rt::scoped!(vector<string, allocator<string>>, flags = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(c"--maglev-as-top-tier".p(), rt::zeroed!(allocator<i8>)), string::with_value(other, rt::zeroed!(allocator<i8>))]).0)));
        sanitize_d8_flags(flags.p(), Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0));
        !eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 21], _>(
                flags.begin_mut(),
                flags.end_mut(),
                Ptr::new(rt::literal(b"--maglev-as-top-tier\0")),
            ),
            flags.end_mut(),
        )
    };
    let set_top_tier = registry.set(string_view::of(c"flags.maglev_as_top_tier"), 1.0, error.p());
    let top_no_fixed: i32 = top_tier_draws(Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0));
    let top_no_turbofan: i32 = top_tier_draws(Ptr::to(
        &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
            &rt::scoped([string::with_value(c"--no-turbofan".p(), rt::zeroed!(allocator<i8>))]).0,
        )))
        .0,
    ));
    let top_turbolev: i32 = top_tier_draws(Ptr::to(
        &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(c"--no-turbofan".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"--turbolev".p(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        )))
        .0,
    ));
    let top_no_maglev: i32 = top_tier_draws(Ptr::to(
        &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(c"--no-turbofan".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"--no-maglev".p(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        )))
        .0,
    ));
    let top_disabled: i32 = top_tier_draws(Ptr::to(
        &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(c"--no-turbofan".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"--disable-optimizing-compilers".p(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        )))
        .0,
    ));
    registry.reset();
    let drawn_removed = !sanitized_has_top_tier(c"--turbofan".p())
        && !sanitized_has_top_tier(c"--turbolev".p())
        && !sanitized_has_top_tier(c"--no-maglev".p())
        && sanitized_has_top_tier(c"--no-turbofan".p());
    let a = set_top_tier
        && top_no_fixed == 0
        && top_no_turbofan == 100
        && top_turbolev == 0
        && top_no_maglev == 0
        && top_disabled == 0
        && drawn_removed;
    rt::object!(string, t = string_printf(c"no fixed flag %d, --no-turbofan %d, --turbolev %d, --no-maglev %d, --disable-optimizing-compilers %d, drawn %d".p(), rt::va!(top_no_fixed, top_no_turbofan, top_turbolev, top_no_maglev, top_disabled, if drawn_removed { 1i32 } else { 0i32 })));
    checker.check(c"random flags: --maglev-as-top-tier needs --no-turbofan and no clash".p(), a, t);
}

/// Offline: crash signatures. A recursion that overflows the stack must get
/// the same signature wherever the stack ran out; other crashes keep their
/// first frames.
pub unsafe fn run_crash_signature_checks(checker: Ptr<Checker>) {
    let frame = |ret: Ptr<string>, mangled: Ptr<i8>| {
        string_printf(ret, c"./d8(%s+0x10)[0x5555]\n".p(), rt::va!(mangled));
    };
    let trace = move |ret: Ptr<string>, top: Ptr<i8>, depth: i32| {
        rt::scoped!(
            string,
            text =
                string::with_value(c"Received signal 11 SEGV_MAPERR 7ffd00000ff8\n\n".p(), rt::zeroed!(allocator<i8>))
        );
        text.add_assign_2(c"==== C stack trace ===============================\n\n".p());
        {
            rt::temp!(t, string);
            text.add_assign({
                frame(t.p(), top);
                t.live()
            });
        }
        let mut cycle: [Ptr<i8>; 3] =
            [c"_ZN2v88internal3FooEv".p(), c"_ZN2v88internal3BarEv".p(), c"_ZN2v88internal3BazEv".p()];
        for i in 0..depth {
            rt::temp!(t, string);
            text.add_assign({
                frame(t.p(), *cycle.p().cast::<Ptr<i8>>().offset((i % 3) as isize));
                t.live()
            });
        }
        add_string_copy(ret, text.p(), c"[end of stack trace]\n".p());
    };
    rt::local!(a, CrashSignature);
    {
        rt::temp!(t, string);
        trace(t.p(), c"_ZN2v88internal4Top1Ev".p(), 57);
        CrashSignature::from_output(a, 11, 0, t.live());
    }
    let _a = rt::guard(a);
    rt::local!(b, CrashSignature);
    {
        rt::temp!(t, string);
        trace(t.p(), c"_ZN2v88internal4Top2Ev".p(), 55);
        CrashSignature::from_output(b, 11, 0, t.live());
    }
    let _b = rt::guard(b);
    {
        let a_2 = (*a).eq(b);
        rt::object!(string, t = add_string_copy(a.text.p(), c" vs ".p()));
        rt::object!(string, t_2 = add_string_string_copy(t, b.text.p()));
        checker.check(c"crash signature: a stack overflow does not depend on the faulting frame".p(), a_2, t_2);
    }
    checker.check(
        c"crash signature: a stack overflow names its recursion".p(),
        eq_str(
            a.text.p(),
            c"sig11 SEGV_MAPERR stack-overflow v8::internal::Bar | v8::internal::Baz | v8::internal::Foo".p(),
        ),
        a.text.p(),
    );
    rt::local!(c, CrashSignature);
    {
        rt::temp!(t, string);
        trace(t.p(), c"_ZN2v88internal4Top1Ev".p(), 2);
        CrashSignature::from_output(c, 11, 0, t.live());
    }
    let _c = rt::guard(c);
    checker.check(
        c"crash signature: other crashes keep their first three frames".p(),
        eq_str(c.text.p(), c"sig11 SEGV_MAPERR v8::internal::Top1 < v8::internal::Foo < v8::internal::Bar".p()),
        c.text.p(),
    );
    rt::object!(d = CrashSignature::from_output(5, 0, Ptr::to(&mut rt::scoped(string::with_value(c"abort: CSA_DCHECK failed: Torque assert 'Is<A>(o)' failed [src/builtins/cast.tq:1025] [gen/torque-generated/src/builtins/regexp-test-tq-csa.cc:174]\n\nStacktrace:\n".p(), rt::zeroed!(allocator<i8>))).0)));
    checker.check(
        c"crash signature: a failed CSA_DCHECK names its builtin and message".p(),
        eq_str(d.text.p(), c"csa regexp-test-tq-csa.cc:174 Torque assert 'Is<A>(o)' failed".p()),
        d.text.p(),
    );
}

/// Offline: the d8 bundle of a state-dependent crash (make_reprl_bundle).
pub unsafe fn run_reprl_bundle_checks(checker: Ptr<Checker>) {
    rt::scoped!(string, bundle = string::new());
    let ok = make_reprl_bundle(
        Ptr::to(&mut rt::scoped(string::with_value(c"// header\n//\n".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"let x = 1;".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"let x = 2;\n".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
        bundle.p(),
    );
    checker.check(
        c"bundle: one script part for each script, in order".p(),
        ok && eq_str(
            bundle.p(),
            c"// header\n//\n// JS_BUNDLE_SCRIPT\nlet x = 1;\n// JS_BUNDLE_SCRIPT\nlet x = 2;\n".p(),
        ),
        bundle.p(),
    );
    checker.check(
        c"bundle: a script with the marker prefix is refused".p(),
        !make_reprl_bundle(
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([string::with_value(
                        c"s = '// JS_BUNDLE_MODULE:a.mjs';".p(),
                        rt::zeroed!(allocator<i8>),
                    )])
                    .0,
                )))
                .0,
            ),
            bundle.p(),
        ),
        Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
    );
    checker.check(
        c"bundle: a header line that is not a comment is refused".p(),
        !make_reprl_bundle(
            Ptr::to(&mut rt::scoped(string::with_value(c"// a\nvar b;\n".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([string::with_value(c"1;".p(), rt::zeroed!(allocator<i8>))]).0,
                )))
                .0,
            ),
            bundle.p(),
        ),
        Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
    );
}

/// Offline: the coverage header (experimental/redline/d8/cov.h) on synthetic
/// shared memory.
pub unsafe fn run_coverage_header_checks(checker: Ptr<Checker>) {
    rt::scoped!(string, error = string::new());
    rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, map = CoverageMap::create(9998, error.p()));
    if !checker.check(c"coverage header: create a coverage map".p(), !eq_unique_ptr(map, Ptr::null()), error.p()) {
        return;
    }
    let fd = shm_open(map.shm_name().c_str().raw(), 2, 0);
    let mapping: Ptr<rt::c_void> = if fd < 0 {
        Ptr::new(usize::MAX as *mut rt::c_void)
    } else {
        Ptr::new(mmap(ptr::null_mut(), CoverageMap::SHM_SIZE, 1 | 2, 1, fd, 0))
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != Ptr::new(usize::MAX as *mut rt::c_void);
    if !checker.check(
        c"coverage header: map the shared memory".p(),
        mapped,
        Ptr::to(
            &mut rt::scoped(string::with_value(
                if mapped { Ptr::new(rt::EMPTY.as_ptr()) } else { Ptr::new(strerror(*__errno_location())) },
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
    ) {
        return;
    }
    let shm = mapping.cast::<u8>();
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
    header.mode = mode::INLINE_BOOL_FLAG;
    header.bits_per_edge = 1;
    header.num_edges = 90;
    header.max_edges = max_edges(header.shm_size as usize, 1);
    header.num_regions = 2;
    header.regions[0] = Region { kind: region_kind::CODE, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::BUILTINS, first: 81, count: 10 };
    header.build_id_size = 2;
    header.build_id[0] = 0xab;
    header.build_id[1] = 1;
    memcpy(shm.raw() as *mut rt::c_void, header.p().raw() as *const rt::c_void, size_of::<Header>());
    let ok = map.finish_initialization(error.p());
    checker.check(c"coverage header: read a valid header".p(), ok, error.p());
    if ok {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            checker.check(
                c"coverage header: geometry".p(),
                map.num_edges() == 90
                    && strcmp(map.mode_name().raw(), c"inline-bool-flag".as_ptr()) == 0
                    && eq_str(
                        {
                            map.build_id(t.p());
                            t.live()
                        },
                        c"ab01".p(),
                    ),
                {
                    let a = map.num_edges();
                    let a_2 = map.mode_name();
                    map.build_id(t_3.p());
                    string_printf(t_2.p(), c"%u edges, mode %s, build id %s".p(), rt::va!(a, a_2, t_3.live().c_str()));
                    t_2.live()
                },
            );
        }
        // The bitmap starts after the header.
        let bits = shm.offset(HEADER_SIZE as isize);
        *bits.offset((5i32 / 8) as isize).m() |= (1u32 << (5i32 % 8)) as u8;
        *bits.offset((85i32 / 8) as isize).m() |= (1u32 << (85i32 % 8)) as u8;
        rt::scoped!(vector<u32, allocator<u32>>, expected = vector::from_initializer_list(initializer_list::<u32>::of(&[5, 85])));
        {
            rt::object!(vector<u32, allocator<u32>>, t = map.current_edges());
            let a = eq(t, expected.p());
            rt::object!(vector<u32, allocator<u32>>, t_2 = map.current_edges());
            rt::object!(string, t_3 = string_printf(c"%zu edges".p(), rt::va!(t_2.size())));
            checker.check(c"coverage header: bits after the header".p(), a, t_3);
        }
        // A new target process with other edges is another binary.
        let mut other = header;
        other.num_edges = 91;
        other.regions[1].count = 11;
        memcpy(shm.raw() as *mut rt::c_void, other.p().raw() as *const rt::c_void, size_of::<Header>());
        rt::scoped!(string, changed = string::new());
        checker.check(
            c"coverage header: a changed header is an error".p(),
            !map.finish_initialization(changed.p()) && changed.find_str(c"mixing binaries".p(), 0) != usize::MAX,
            changed.p(),
        );
    }
    // Headers that this Redline rejects.
    let mut bad: [BadHeader; 4] = [
        BadHeader { name: c"no magic".p(), header },
        BadHeader { name: c"a region beyond the edges".p(), header },
        BadHeader { name: c"no instrumentation".p(), header },
        BadHeader { name: c"a wrong edge size".p(), header },
    ];
    bad[0].header.magic = 0;
    bad[1].header.regions[1].count = 11;
    bad[2].header.mode = mode::NONE;
    bad[3].header.mode = mode::INLINE8BIT_COUNTERS;
    for b in rt::each_in(bad.p()) {
        rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, fresh = CoverageMap::create(9997, error.p()));
        if eq_unique_ptr(fresh, Ptr::null()) {
            checker.check(c"coverage header: create a coverage map".p(), false, error.p());
            break;
        }
        let mut bad_fd = shm_open(fresh.shm_name().c_str().raw(), 2, 0);
        if bad_fd >= 0 {
            if pwrite(bad_fd, b.header.p().raw() as *const rt::c_void, size_of::<Header>(), 0)
                != size_of::<Header>() as isize
            {
                bad_fd = -1;
            }
            close(bad_fd);
        }
        rt::scoped!(string, reason = string::new());
        rt::object!(string, t = string_printf(c"coverage header: reject %s".p(), rt::va!(b.name)));
        checker.check(t.c_str(), bad_fd >= 0 && !fresh.finish_initialization(reason.p()), reason.p());
    }
    munmap(mapping.raw(), CoverageMap::SHM_SIZE);
}

/// Headers that this Redline rejects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadHeader {
    pub name: Ptr<i8>,
    pub header: Header,
}

/// Offline: the counters layout of the coverage (exec/coverage.h) on a
/// synthetic header, and the feature weights (corpus/feature_weights.h).
pub unsafe fn run_coverage_counter_checks(checker: Ptr<Checker>) {
    let mut buckets_ok = true;
    for at_1 in rt::each_in(RUN_COVERAGE_COUNTER_CHECKS_BUCKETS.p()) {
        let parts = at_1;
        buckets_ok = buckets_ok && CoverageMap::bucket(parts[0] as u8) == parts[1];
    }
    checker.check(
        c"coverage counters: AFL bucket table".p(),
        buckets_ok,
        Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
    );
    rt::scoped!(string, error = string::new());
    rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, map = CoverageMap::create(9999, error.p()));
    if !checker.check(c"coverage counters: create a coverage map".p(), !eq_unique_ptr(map, Ptr::null()), error.p()) {
        return;
    }
    // A target with 80 code edges, 10 builtins blocks and 10 optimized code
    // features writes this header.
    let fd = shm_open(map.shm_name().c_str().raw(), 2, 0);
    let mapping: Ptr<rt::c_void> = if fd < 0 {
        Ptr::new(usize::MAX as *mut rt::c_void)
    } else {
        Ptr::new(mmap(ptr::null_mut(), CoverageMap::SHM_SIZE, 1 | 2, 1, fd, 0))
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != Ptr::new(usize::MAX as *mut rt::c_void);
    if !checker.check(
        c"coverage counters: map the shared memory".p(),
        mapped,
        Ptr::to(
            &mut rt::scoped(string::with_value(
                if mapped { Ptr::new(rt::EMPTY.as_ptr()) } else { Ptr::new(strerror(*__errno_location())) },
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
    ) {
        return;
    }
    let shm = mapping.cast::<u8>();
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
    header.mode = mode::INLINE8BIT_COUNTERS;
    header.bits_per_edge = 8;
    header.num_edges = 100;
    header.max_edges = max_edges(header.shm_size as usize, 8);
    header.num_regions = 3;
    header.regions[0] = Region { kind: region_kind::CODE, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::BUILTINS, first: 81, count: 10 };
    header.regions[2] = Region { kind: region_kind::OPTIMIZED, first: 91, count: 10 };
    memcpy(shm.raw() as *mut rt::c_void, header.p().raw() as *const rt::c_void, size_of::<Header>());
    rt::scoped!(CoverageMapWatch, watch = CoverageMapWatch::new());
    watch.edges.assign_initializer_list(initializer_list::<u32>::of(&[7, 5]));
    map.set_watch(Ptr::to(&mut rt::scoped(CoverageMapWatch::new_copy(watch.p())).0));
    let ok = map.finish_initialization(error.p());
    checker.check(c"coverage counters: read the header".p(), ok, error.p());
    if ok {
        {
            let a_2 = map.counters_mode()
                && map.real_edges() == 100
                && map.counted_edges() == 90
                && map.watched().size() == 12
                && map.num_edges() == 100 + 12 * CoverageMap::BUCKETS;
            rt::object!(
                string,
                t = string_printf(
                    c"features %u, counted %u, watched %zu".p(),
                    rt::va!(map.num_edges(), map.counted_edges(), map.watched().size())
                )
            );
            checker.check(c"coverage counters: geometry".p(), a_2, t);
        }
        let counters = shm.offset(HEADER_SIZE as isize);
        *counters.add(5).m() = 3;
        *counters.add(50).m() = 1;
        *counters.add(91).m() = 200;
        map.refresh();
        // Edge 5 is watched edge 0 (bucket 2), edge 91 is watched edge 2
        // (bucket 7). Bucket features start at 101.
        rt::scoped!(vector<u32, allocator<u32>>, expected = vector::from_initializer_list(initializer_list::<u32>::of(&[5, 50, 91, 103, 124])));
        {
            rt::object!(vector<u32, allocator<u32>>, t = map.current_edges());
            let a_2 = eq(t, expected.p()) && map.count_current_edges() == 2;
            rt::object!(vector<u32, allocator<u32>>, t_2 = map.current_edges());
            rt::object!(
                string,
                t_3 = string_printf(
                    c"%zu features, %u counted edges".p(),
                    rt::va!(t_2.size(), map.count_current_edges())
                )
            );
            checker.check(c"coverage counters: hit bits and bucket features".p(), a_2, t_3);
        }
        // Several counters in one 8-byte word. Also a watched edge in the middle
        // of the optimized region: watched edge 10, bucket 4 for a count of 9.
        map.clear_bitmap();
        *counters.add(8).m() = 1;
        *counters.add(12).m() = 255;
        *counters.add(15).m() = 128;
        *counters.add(99).m() = 9;
        map.refresh();
        rt::scoped!(vector<u32, allocator<u32>>, packed = vector::from_initializer_list(initializer_list::<u32>::of(&[8, 12, 15, 99, 185])));
        {
            rt::object!(vector<u32, allocator<u32>>, t = map.current_edges());
            let a_2 = eq(t, packed.p());
            rt::object!(vector<u32, allocator<u32>>, t_2 = map.current_edges());
            rt::object!(string, t_3 = string_printf(c"%zu features".p(), rt::va!(t_2.size())));
            checker.check(c"coverage counters: packed hit bits".p(), a_2, t_3);
        }
        // Crash deduplication counts only the edges. Edge 100 and the bucket
        // features of edge 5 (101 to 108) are in the same 8-byte word.
        rt::scoped!(SharedCoverage, shared = SharedCoverage::new());
        let shared_ok =
            shared.initialize(map.num_edges(), map.bitmap_size(), error.p(), map.counted_edges(), map.real_edges());
        map.reset_state();
        rt::scoped!(string, crash_results = string::new());
        let crash = {
            let map = map.p();
            let shared = shared.p();
            let crash_results = crash_results.p();
            move |hits: initializer_list<pair<u32, u8>>| {
                map.clear_bitmap();
                for at_2 in rt::each(hits.begin(), hits.end()) {
                    let parts = at_2;
                    let edge = parts.first.p();
                    let count = parts.second.p();
                    *counters.offset(*edge as isize).m() = *count;
                }
                map.refresh();
                let local = map.evaluate_crash();
                let session = shared.claim_new_crash_edges(map.bitmap());
                rt::temp!(t, string);
                crash_results.add_assign({
                    string_printf(
                        t.p(),
                        c"%s%d%d".p(),
                        rt::va!(
                            if crash_results.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c" ".p() },
                            local as i32,
                            session as i32
                        ),
                    );
                    t.live()
                });
            }
        };
        // A new edge, the same edge with a different hit count, a new edge.
        crash(initializer_list::of(&[pair::<u32, u8>::with_u1_u32(5, 1)]));
        crash(initializer_list::of(&[pair::<u32, u8>::with_u1_u32(5, 2)]));
        crash(initializer_list::of(&[pair::<u32, u8>::with_u1_u32(5, 2), pair::<u32, u8>::with_u1_u32(100, 1)]));
        checker.check(
            c"coverage counters: crash edges ignore bucket features".p(),
            shared_ok && eq_str(crash_results.p(), c"11 00 11".p()),
            crash_results.p(),
        );
        // A flaky feature that is not a counted edge (an optimized code feature
        // or a bucket feature) does not change coverage_fraction(). The packed
        // bitmap has 3 counted edges: 8, 12 and 15.
        rt::scoped!(SharedCoverage, flaky = SharedCoverage::new());
        let flaky_ok =
            flaky.initialize(map.num_edges(), map.bitmap_size(), error.p(), map.counted_edges(), map.real_edges());
        map.clear_bitmap();
        *counters.add(8).m() = 1;
        *counters.add(12).m() = 255;
        *counters.add(15).m() = 128;
        *counters.add(99).m() = 9;
        map.refresh();
        let claimed_packed: bool = {
            rt::object!(vector<u32, allocator<u32>>, t = flaky.claim_new_edges(map.bitmap()));
            eq(t, packed.p())
        };
        let denominator = map.counted_edges().wrapping_add(1) as f64;
        flaky.record_flaky(99, 1);
        flaky.record_flaky(185, 1);
        let three_edges = flaky.coverage_fraction();
        flaky.record_flaky(12, 1);
        let two_edges = flaky.coverage_fraction();
        {
            let a_2 = flaky_ok
                && claimed_packed
                && flaky.found_edges() == 3
                && flaky.suppressed_flaky_edges() == 1
                && three_edges == 3.0 / denominator
                && two_edges == 2.0 / denominator;
            rt::object!(
                string,
                t = string_printf(
                    c"found %u, suppressed %llu, coverage %g then %g edges".p(),
                    rt::va!(
                        flaky.found_edges(),
                        flaky.suppressed_flaky_edges() as u64,
                        three_edges * denominator,
                        two_edges * denominator
                    )
                )
            );
            checker.check(c"coverage counters: only flaky counted edges reduce the coverage".p(), a_2, t);
        }
        map.clear_bitmap();
        *counters.add(5).m() = 3;
        *counters.add(50).m() = 1;
        *counters.add(91).m() = 200;
        map.refresh();
        let params = FeatureWeightsParams::new();
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, weights = FeatureWeights::build(map.deref(), params.p(), Ptr::to(&mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_3(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_move(5, 1.0), pair::<u32, f64>::with_u1_i32_move(50, 0.3)]))).0), Ptr::to(&mut rt::scoped(VectorU32PairU32::new()).0)));
        let near = |a: f64, b: f64| rt::math::fabs(a - b) < 1e-6;
        {
            rt::temp!(t, vector<u32, allocator<u32>>);
            rt::temp!(t_2, string);
            checker.check(
                c"coverage counters: feature weights".p(),
                near(weights.of(5), 21.0)
                    && near(weights.of(50), 7.0)
                    && near(weights.of(85), 0.5)
                    && near(weights.of(91), 5.0)
                    && near(weights.of(101), 0.0)
                    && near(weights.of(103), 10.5)
                    && near(weights.of(124), 2.5)
                    && near(weights.of(10), 1.0)
                    && eq(weights.target_edges(), {
                        *t.p().m() = vector::from_initializer_list(initializer_list::<u32>::of(&[5, 50]));
                        t.live()
                    }),
                {
                    string_printf(
                        t_2.p(),
                        c"%g %g %g %g %g %g %g".p(),
                        rt::va!(
                            weights.of(5),
                            weights.of(50),
                            weights.of(85),
                            weights.of(91),
                            weights.of(101),
                            weights.of(103),
                            weights.of(124)
                        ),
                    );
                    t_2.live()
                },
            );
        }
        // A focus on code edges 40 to 60. The focus edges, the target edges and
        // the buckets of the targets are in the focus. Optimized code features are
        // excluded by default and included when optimized_in_focus is true.
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, focused = FeatureWeights::build(map.deref(), params.p(), Ptr::to(&mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_3(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_move(5, 1.0)]))).0), Ptr::to(&mut rt::scoped(VectorU32PairU32::from_initializer_list_initializer_list_3(initializer_list::of(&[pair::<u32, u32>::with_u1_u32(40, 60)]))).0)));
        let mut opt_params = params;
        opt_params.optimized_in_focus = true;
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, focused_opt = FeatureWeights::build(map.deref(), opt_params.p(), Ptr::to(&mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_3(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_move(5, 1.0)]))).0), Ptr::to(&mut rt::scoped(VectorU32PairU32::from_initializer_list_initializer_list_3(initializer_list::of(&[pair::<u32, u32>::with_u1_u32(40, 60)]))).0)));
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, weights_opt = FeatureWeights::build(map.deref(), opt_params.p(), Ptr::to(&mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_3(initializer_list::of(&[pair::<u32, f64>::with_u1_i32_move(5, 1.0), pair::<u32, f64>::with_u1_i32_move(50, 0.3)]))).0), Ptr::to(&mut rt::scoped(VectorU32PairU32::new()).0)));
        {
            let a_2 = focused.has_focus()
                && focused.filters_admission()
                && focused.focus_edges() == 21
                && focused.in_focus(40)
                && focused.in_focus(60)
                && !focused.in_focus(61)
                && focused.in_focus(5)
                && !focused.in_focus(95)
                && focused_opt.in_focus(95)
                && focused.in_focus(103)
                && !focused.in_focus(10)
                && !focused.in_focus(85)
                && near(focused.of(10), 0.1)
                && near(focused.of(50), 1.0)
                && near(focused.of(85), 0.05)
                && near(focused.of(5), 21.0)
                && !weights.has_focus()
                && weights.filters_admission()
                && weights.in_focus(10)
                && !weights.in_focus(95)
                && !weights_opt.filters_admission()
                && weights_opt.in_focus(95);
            rt::object!(
                string,
                t = string_printf(
                    c"focus edges %u, w(10) %g, w(85) %g".p(),
                    rt::va!(focused.focus_edges(), focused.of(10), focused.of(85))
                )
            );
            checker.check(c"coverage counters: focus".p(), a_2, t);
        }
        // Target features stay active in the rarity scheduler past rare_edge_limit.
        // Slow programs get less energy than fast ones, and partner picks favour
        // target programs in change-based fuzzing.
        FeatureWeights::set_active(weights.get());
        let sel_reg = SelectorRegistry::<Program>::instance();
        rt::scoped!(string, sel_err = string::new());
        rt::scoped!(
            UniquePtrProgram,
            seeds = sel_reg.create(
                Ptr::to(
                    &mut rt::scoped(SelectionConfig {
                        strategy: string::with_value(c"rarity".p(), rt::zeroed!(allocator<i8>)),
                        params: JsonValue::new()
                    })
                    .0
                ),
                sel_err.p()
            )
        );
        rt::scoped!(
            UniquePtrProgram,
            partners = sel_reg.create(
                Ptr::to(
                    &mut rt::scoped(SelectionConfig {
                        strategy: string::with_value(c"rarity-partner".p(), rt::zeroed!(allocator<i8>)),
                        params: JsonValue::new()
                    })
                    .0
                ),
                sel_err.p()
            )
        );
        rt::object!(
            rarity_corpus =
                Corpus::construct(UniquePtrProgram::new_move(seeds.p()), UniquePtrProgram::new_move(partners.p()))
        );
        rt::scoped!(ProgramPtr, last_target = ProgramPtr::new());
        rt::scoped!(ProgramPtr, last_non_target = ProgramPtr::new());
        for i in 0..10i32 {
            rt::scoped!(Lineage, l = Lineage::new());
            rt::scoped!(
                ProgramPtr,
                pt = Program::parse(
                    string_view::of(c"let a = 1;"),
                    Ptr::to(&mut rt::scoped(Lineage::new_copy(l.p())).0),
                    sel_err.p()
                )
            );
            pt.edges.assign_initializer_list(initializer_list::<u32>::of(&[5]));
            if i == 9 {
                let mut e: u32 = 15;
                while e < 155 {
                    if e != 50 {
                        pt.edges.push_back_copy(e);
                    }
                    e = e.wrapping_add(1);
                }
            }
            pt.m().exec_time_us = if i == 9 { 1000i32 } else { 100000i32 } as usize;
            last_target.assign_move(Ptr::to(&mut rt::scoped((*rarity_corpus).add(ProgramPtr::new_copy(pt))).0));
            rt::scoped!(
                ProgramPtr,
                pn = Program::parse(
                    string_view::of(c"let b = 2;"),
                    Ptr::to(&mut rt::scoped(Lineage::new_copy(l.p())).0),
                    sel_err.p()
                )
            );
            pn.edges.assign_initializer_list(initializer_list::<u32>::of(&[10]));
            pn.m().exec_time_us = 1000;
            last_non_target.assign_move(Ptr::to(&mut rt::scoped((*rarity_corpus).add(ProgramPtr::new_copy(pn))).0));
        }
        let mut rng = Random::new(42);
        let mut partner_picked_target = false;
        for _ in 0..8i32 {
            rt::scoped!(ProgramPtr, p = rarity_corpus.pick_partner(last_non_target.deref(), rng.p()));
            if !eq_value_ptrrtcvoid(p, Ptr::null())
                && eq(
                    p.arrow().edges.p(),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u32>::of(&[5]))).0),
                )
            {
                partner_picked_target = true;
            }
        }
        FeatureWeights::set_active(Ptr::null());
        // Without active targets, pick() pops the max-energy seed first: the fast
        // program (1 ms) beats the slow one (100 ms) with equal edge rarity.
        rt::scoped!(
            UniquePtrProgram,
            time_seeds = sel_reg.create(
                Ptr::to(
                    &mut rt::scoped(SelectionConfig {
                        strategy: string::with_value(c"rarity".p(), rt::zeroed!(allocator<i8>)),
                        params: JsonValue::new()
                    })
                    .0
                ),
                sel_err.p()
            )
        );
        rt::scoped!(
            UniquePtrProgram,
            time_partners = sel_reg.create(
                Ptr::to(
                    &mut rt::scoped(SelectionConfig {
                        strategy: string::with_value(c"uniform-partner".p(), rt::zeroed!(allocator<i8>)),
                        params: JsonValue::new()
                    })
                    .0
                ),
                sel_err.p()
            )
        );
        rt::object!(
            time_corpus = Corpus::construct(
                UniquePtrProgram::new_move(time_seeds.p()),
                UniquePtrProgram::new_move(time_partners.p())
            )
        );
        rt::scoped!(Lineage, l = Lineage::new());
        rt::scoped!(
            ProgramPtr,
            slow_p = Program::parse(
                string_view::of(c"let x = 1;"),
                Ptr::to(&mut rt::scoped(Lineage::new_copy(l.p())).0),
                sel_err.p()
            )
        );
        slow_p.edges.assign_initializer_list(initializer_list::<u32>::of(&[20]));
        slow_p.m().exec_time_us = 100000;
        Ptr::to(&mut rt::scoped((*time_corpus).add(ProgramPtr::new_copy(slow_p))).0);
        rt::scoped!(
            ProgramPtr,
            fast_p = Program::parse(
                string_view::of(c"let y = 1;"),
                Ptr::to(&mut rt::scoped(Lineage::new_copy(l.p())).0),
                sel_err.p()
            )
        );
        fast_p.edges.assign_initializer_list(initializer_list::<u32>::of(&[21]));
        fast_p.m().exec_time_us = 1000;
        rt::scoped!(ProgramPtr, fast_added = (*time_corpus).add(ProgramPtr::new_copy(fast_p)));
        rt::scoped!(ProgramPtr, first_pick = time_corpus.pick(rng.p()));
        let kept_target_5 = !eq_wrap_iter(
            find_ptr_wrap_iter_4(
                last_target.arrow().rare_edges.begin_mut(),
                last_target.arrow().rare_edges.end_mut(),
                5,
            ),
            last_target.arrow().rare_edges.end_mut(),
        );
        {
            let a_2 = kept_target_5
                && last_target.arrow().rare_edges.size() == 128
                && last_non_target.arrow().rare_edges.empty()
                && partner_picked_target
                && eq_value(first_pick, fast_added);
            rt::object!(
                string,
                t = string_printf(
                    c"target rare_edges %zu, non-target %zu".p(),
                    rt::va!(last_target.arrow().rare_edges.size(), last_non_target.arrow().rare_edges.size())
                )
            );
            checker.check(c"coverage counters: rarity target retention and time weighting".p(), a_2, t);
        }
        rt::scoped!(vector<string, allocator<string>>, base_flags = {
            rt::temp!(t, [string; 6]);
            let a_2 = t.p().cast::<string>();
            *a_2.m() = string::with_value(c"--single-threaded".p(), rt::zeroed!(allocator<i8>));
            *a_2.add(1).m() = string::with_value(c"--max-maglev-eager-inlined-bytecode-size=0".p(), rt::zeroed!(allocator<i8>));
            *a_2.add(2).m() = string::with_value(c"--max-maglev-inlined-bytecode-size-small=0".p(), rt::zeroed!(allocator<i8>));
            *a_2.add(3).m() = string::with_value(c"--always-sparkplug".p(), rt::zeroed!(allocator<i8>));
            *a_2.add(4).m() = string::with_value(c"--verify-bytecode-light".p(), rt::zeroed!(allocator<i8>));
            *a_2.add(5).m() = string::with_value(c"--stress-concurrent-inlining".p(), rt::zeroed!(allocator<i8>));
            vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()))
        });
        rt::scoped!(vector<string, allocator<string>>, extra_flags = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(c"--single-threaded".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"--maglev-assert".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"--no-sparkplug".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"--verify-bytecode-full".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"--assert-types".p(), rt::zeroed!(allocator<i8>))]).0)));
        // Keep all base flags, so that only sanitize_d8_flags removes flags.
        rt::scoped!(string, keep_error = string::new());
        let set_keep =
            TunableRegistry::instance().set(string_view::of(c"flags.target_keep_chance"), 1.0, keep_error.p());
        rt::object!(vector<string, allocator<string>>, combined = combine_d8_flags(base_flags.p(), extra_flags.p(), rng.p(), Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0)));
        TunableRegistry::instance().reset();
        let stripped_orphan = eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 43], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--max-maglev-eager-inlined-bytecode-size=0\0")),
            ),
            combined.end_mut(),
        ) && eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 43], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--max-maglev-inlined-bytecode-size-small=0\0")),
            ),
            combined.end_mut(),
        ) && eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 19], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--always-sparkplug\0")),
            ),
            combined.end_mut(),
        ) && eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 24], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--verify-bytecode-light\0")),
            ),
            combined.end_mut(),
        ) && eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 29], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--stress-concurrent-inlining\0")),
            ),
            combined.end_mut(),
        );
        let has_assert = !eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 16], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--maglev-assert\0")),
            ),
            combined.end_mut(),
        ) && !eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 15], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--no-sparkplug\0")),
            ),
            combined.end_mut(),
        ) && !eq_wrap_iter(
            find_ptr_wrap_iter::<[i8; 23], _>(
                combined.begin_mut(),
                combined.end_mut(),
                Ptr::new(rt::literal(b"--verify-bytecode-full\0")),
            ),
            combined.end_mut(),
        );
        let st_count = algorithm::count::<_, Ptr<[i8; 18]>>(
            combined.begin_mut(),
            combined.end_mut(),
            Ptr::new(rt::literal(b"--single-threaded\0")),
        );
        {
            let a_2 = set_keep && stripped_orphan && has_assert && st_count == 1;
            rt::object!(string, t = string_printf(c"size %zu, st_count %td".p(), rt::va!(combined.size(), st_count)));
            checker.check(c"d8 flags: CombineD8Flags deduplication and orphan stripping".p(), a_2, t);
        }
        let formula_ok = abs_f64(effective_target_guided_chance(0, 0) - 0.75) < 1e-9
            && abs_f64(effective_target_guided_chance(3, 3) - 0.75) < 1e-9
            && abs_f64(effective_target_guided_chance(4, 0) - 0.75) < 1e-9
            && abs_f64(effective_target_guided_chance(10, 2) - 0.60) < 1e-9
            && abs_f64(effective_target_guided_chance(8, 4) - 0.375) < 1e-9
            && abs_f64(effective_target_guided_chance(10, 8) - 0.15) < 1e-9
            && abs_f64(effective_target_guided_chance(4, 4) - 0.0) < 1e-9
            && abs_f64(effective_target_guided_chance(20, 20) - 0.0) < 1e-9;
        checker.check(
            c"d8 flags: EffectiveTargetGuidedChance warmup and scaling".p(),
            formula_ok,
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
        let count_sentinel_draws = |completed: usize, hit: usize, populate_pool: bool| -> i32 {
            rt::object!(cfg = FuzzConfig::construct());
            cfg.m().randomize_d8_flags = true;
            rt::local!(fuzzer, Fuzzer);
            {
                rt::object!(t = FuzzConfig::construct_move(cfg));
                fuzzer.construct(t);
            }
            let _fuzzer = rt::guard(fuzzer);
            fuzzer.set_targets_for_test(Ptr::to(
                &mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_3(initializer_list::of(&[
                    pair::<u32, f64>::with_u1_i32_move(5, 100.0),
                ])))
                .0,
            ));
            if populate_pool {
                fuzzer.record_target_flags(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list_initializer_list(
                            initializer_list::<string>::of(
                                &rt::scoped([string::with_value(
                                    c"--sentinel-pool-flag".p(),
                                    rt::zeroed!(allocator<i8>),
                                )])
                                .0,
                            ),
                        ))
                        .0,
                    ),
                    100.0,
                );
            }
            for i in 0..completed {
                fuzzer.record_target_child(i < hit);
            }
            let mut draw_rng = Random::new(12345);
            let mut sentinel_count: i32 = 0;
            for _ in 0..400i32 {
                rt::object!(vector<string, allocator<string>>, drawn = fuzzer.draw_d8_flags(draw_rng.p()));
                if !eq_wrap_iter(
                    find_ptr_wrap_iter::<[i8; 21], _>(
                        drawn.begin_mut(),
                        drawn.end_mut(),
                        Ptr::new(rt::literal(b"--sentinel-pool-flag\0")),
                    ),
                    drawn.end_mut(),
                ) {
                    sentinel_count = sentinel_count.wrapping_add(1);
                }
            }
            sentinel_count
        };
        let tunable_reg = TunableRegistry::instance();
        rt::scoped!(string, tunable_err = string::new());
        let set_no_mutate = tunable_reg.set(string_view::of(c"flags.target_mutate_chance"), 0.0, tunable_err.p());
        let empty_pool_draws: i32 = count_sentinel_draws(10, 0, false);
        let warmup_draws: i32 = count_sentinel_draws(3, 3, true);
        let zero_hit_draws: i32 = count_sentinel_draws(20, 0, true);
        let low_hit_draws: i32 = count_sentinel_draws(20, 2, true);
        let high_hit_draws: i32 = count_sentinel_draws(20, 18, true);
        let all_hit_draws: i32 = count_sentinel_draws(20, 20, true);
        tunable_reg.reset();
        {
            let a_2 = set_no_mutate
                && empty_pool_draws == 0
                && warmup_draws > 240
                && zero_hit_draws > 240
                && low_hit_draws > 200
                && high_hit_draws > 0
                && high_hit_draws < 80
                && low_hit_draws > high_hit_draws + 120
                && all_hit_draws == 0;
            rt::object!(
                string,
                t = string_printf(
                    c"empty %d, warmup %d, zero %d, low %d, high %d, all %d".p(),
                    rt::va!(
                        empty_pool_draws,
                        warmup_draws,
                        zero_hit_draws,
                        low_hit_draws,
                        high_hit_draws,
                        all_hit_draws
                    )
                )
            );
            checker.check(c"d8 flags: Fuzzer scales target-guided draws by child hit rate".p(), a_2, t);
        }
        // draw_d8_flags gives the d8 flags of the configuration to the new draws
        // and to the combined draws. A fixed --single-threaded thus removes
        // --stress-concurrent-inlining from all draws. A fixed
        // --maglev-non-eager-inlining keeps the inlining size 0 of the pool
        // flags in the combined draws. The Turbolev profile does not draw
        // --maglev-non-eager-inlining.
        let set_combined_st =
            tunable_reg.set(string_view::of(c"flags.stress_concurrent_inlining"), 1.0, tunable_err.p())
                && tunable_reg.set(
                    string_view::of(c"flags.stress_concurrent_inlining_attach_code"),
                    1.0,
                    tunable_err.p(),
                )
                && tunable_reg.set(string_view::of(c"flags.target_mutate_chance"), 1.0, tunable_err.p())
                && tunable_reg.set(string_view::of(c"flags.target_keep_chance"), 1.0, tunable_err.p());
        rt::object!(st_cfg = FuzzConfig::construct());
        st_cfg.m().randomize_d8_flags = true;
        st_cfg.d8_flag_profile.assign_str_2(c"turbolev".p());
        st_cfg.target.args.assign_initializer_list_initializer_list_2(initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(c"--single-threaded".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"--maglev-non-eager-inlining".p(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        ));
        rt::local!(st_fuzzer, Fuzzer);
        {
            rt::object!(t = FuzzConfig::construct_move(st_cfg));
            st_fuzzer.construct(t);
        }
        let _st_fuzzer = rt::guard(st_fuzzer);
        st_fuzzer.set_targets_for_test(Ptr::to(
            &mut rt::scoped(VectorU32PairF64::from_initializer_list_initializer_list_3(initializer_list::of(&[
                pair::<u32, f64>::with_u1_i32_move(5, 100.0),
            ])))
            .0,
        ));
        st_fuzzer.record_target_flags(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"--sentinel-pool-flag".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(
                            c"--max-maglev-eager-inlined-bytecode-size=0".p(),
                            rt::zeroed!(allocator<i8>),
                        ),
                    ])
                    .0,
                )))
                .0,
            ),
            100.0,
        );
        st_fuzzer.record_target_child(false);
        let mut st_rng = Random::new(4242);
        let mut st_sentinel: i32 = 0;
        let mut st_size_zero: i32 = 0;
        let mut st_had_concurrent = false;
        for _ in 0..100i32 {
            rt::object!(vector<string, allocator<string>>, drawn = st_fuzzer.draw_d8_flags(st_rng.p()));
            if !eq_wrap_iter(
                find_ptr_wrap_iter::<[i8; 21], _>(
                    drawn.begin_mut(),
                    drawn.end_mut(),
                    Ptr::new(rt::literal(b"--sentinel-pool-flag\0")),
                ),
                drawn.end_mut(),
            ) {
                st_sentinel = st_sentinel.wrapping_add(1);
                if !eq_wrap_iter(
                    find_ptr_wrap_iter::<[i8; 43], _>(
                        drawn.begin_mut(),
                        drawn.end_mut(),
                        Ptr::new(rt::literal(b"--max-maglev-eager-inlined-bytecode-size=0\0")),
                    ),
                    drawn.end_mut(),
                ) {
                    st_size_zero = st_size_zero.wrapping_add(1);
                }
            }
            for flag in rt::each(drawn.begin_mut().__i, drawn.end_mut().__i) {
                if flag.rfind_str(c"--stress-concurrent-inlining".p(), 0) == 0 {
                    st_had_concurrent = true;
                }
            }
        }
        tunable_reg.reset();
        {
            let a_2 = set_combined_st
                && st_sentinel > 40
                && st_sentinel < 100
                && st_size_zero == st_sentinel
                && !st_had_concurrent;
            rt::object!(
                string,
                t = string_printf(
                    c"sentinel %d, size 0 %d, concurrent %d".p(),
                    rt::va!(st_sentinel, st_size_zero, if st_had_concurrent { 1i32 } else { 0i32 })
                )
            );
            checker.check(c"d8 flags: Fuzzer draws keep the fixed d8 flags".p(), a_2, t);
        }
        rt::object!(min_check = Minimizer::construct(MinimizerOptions::new()));
        rt::scoped!(
            ProgramPtr,
            min_prog = Program::parse(
                string_view::of(c"let u0 = 1;\nlet u1 = 2;\nlet keep = 1;\nlet u2 = 3;\nlet u3 = 4;\nkeep.m(1);\n"),
                Ptr::to(&mut rt::scoped(Lineage::new_copy(l.p())).0),
                sel_err.p()
            )
        );
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, min_tree = min_prog.copy_tree());
        let min_res = min_check.minimize(
            min_tree.get(),
            Ptr::to(
                &mut rt::scoped::<function_2<*const string>>(rt::function!(|src: Ptr<string>| src
                    .find_str(c"let keep = 1".p(), 0)
                    != usize::MAX
                    && src.find_str(c"keep.m(1)".p(), 0) != usize::MAX))
                .0,
            ),
            Ptr::null(),
        );
        let stmt_invocations = min_check.find(string_view::of(c"statements")).stats_mut().invocations.to_value();
        let a_2 = min_res.accepted == 1 && min_res.tests <= 8 && stmt_invocations == 1;
        rt::object!(
            string,
            t = string_printf(
                c"tests %d, accepted %d, stmt_invocations %llu".p(),
                rt::va!(min_res.tests, min_res.accepted, stmt_invocations as u64)
            )
        );
        checker.check(c"minimizer: unreferenced declarations and fixed-point stopping".p(), a_2, t);
    }
    munmap(mapping.raw(), CoverageMap::SHM_SIZE);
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

/// Offline: optimized code features with one bit per edge. As with counters,
/// they do not count for the coverage, they weigh in the rarity strategy and
/// they do not admit a program.
pub unsafe fn run_coverage_bits_checks(checker: Ptr<Checker>) {
    rt::scoped!(string, error = string::new());
    rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, map = CoverageMap::create(9996, error.p()));
    if !checker.check(c"coverage bits: create a coverage map".p(), !eq_unique_ptr(map, Ptr::null()), error.p()) {
        return;
    }
    let fd = shm_open(map.shm_name().c_str().raw(), 2, 0);
    let mapping: Ptr<rt::c_void> = if fd < 0 {
        Ptr::new(usize::MAX as *mut rt::c_void)
    } else {
        Ptr::new(mmap(ptr::null_mut(), CoverageMap::SHM_SIZE, 1 | 2, 1, fd, 0))
    };
    if fd >= 0 {
        close(fd);
    }
    let mapped = mapping != Ptr::new(usize::MAX as *mut rt::c_void);
    if !checker.check(
        c"coverage bits: map the shared memory".p(),
        mapped,
        Ptr::to(
            &mut rt::scoped(string::with_value(
                if mapped { Ptr::new(rt::EMPTY.as_ptr()) } else { Ptr::new(strerror(*__errno_location())) },
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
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
    header.mode = mode::INLINE_BOOL_FLAG;
    header.bits_per_edge = 1;
    header.num_edges = 100;
    header.max_edges = max_edges(header.shm_size as usize, 1);
    header.num_regions = 3;
    header.regions[0] = Region { kind: region_kind::CODE, first: 1, count: 80 };
    header.regions[1] = Region { kind: region_kind::BUILTINS, first: 81, count: 10 };
    header.regions[2] = Region { kind: region_kind::OPTIMIZED, first: 91, count: 10 };
    memcpy(mapping.raw(), header.p().raw() as *const rt::c_void, size_of::<Header>());
    let ok = map.finish_initialization(error.p());
    checker.check(c"coverage bits: read the header".p(), ok, error.p());
    if ok {
        let params = FeatureWeightsParams::new();
        rt::scoped!(unique_ptr<FeatureWeights, default_delete<FeatureWeights>>, weights = FeatureWeights::build(map.deref(), params.p(), Ptr::to(&mut rt::scoped(VectorU32PairF64::new()).0), Ptr::to(&mut rt::scoped(VectorU32PairU32::new()).0)));
        let a = !map.counters_mode()
            && map.num_edges() == 100
            && map.counted_edges() == 90
            && matches!(map.kind_of(95), FeatureKind::Optimized)
            && weights.of(95) == params.optimized
            && weights.of(85) == params.builtins
            && weights.of(10) == 1.0
            && weights.in_focus(10)
            && !weights.in_focus(95);
        rt::object!(
            string,
            t = string_printf(
                c"counted %u, w(95) %g, w(85) %g, admits 95: %d".p(),
                rt::va!(map.counted_edges(), weights.of(95), weights.of(85), weights.in_focus(95) as i32)
            )
        );
        checker.check(c"coverage bits: optimized code features".p(), a, t);
    }
    munmap(mapping.raw(), CoverageMap::SHM_SIZE);
}

pub unsafe fn run_selftest(flags: Ptr<Flags>) -> i32 {
    let mut checker = Checker::new();
    rt::scoped!(string, error = string::new());
    // Offline checks first: they need no target.
    run_crash_signature_checks(checker.p());
    run_reprl_bundle_checks(checker.p());
    run_coverage_header_checks(checker.p());
    run_d8_flag_profile_checks(checker.p());
    run_coverage_counter_checks(checker.p());
    run_coverage_bits_checks(checker.p());
    run_node_kind_checks(checker.p());
    run_preset_checks(checker.p());
    rt::local!(testdata, string);
    {
        let a = string_view::of(c"testdata");
        rt::object!(string, t = default_testdata_dir());
        flags.get_string(testdata, a, t);
    }
    let _testdata = rt::guard(testdata);
    if testdata.empty() {
        checker.check(
            c"selection: locate experimental/redline/testdata".p(),
            false,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"not found next to the binary; pass --testdata=DIR".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
    } else {
        run_selection_checks(checker.p(), testdata, flags.get_bool(string_view::of(c"write-golden"), false));
    }
    if flags.get_bool(string_view::of(c"offline"), false) {
        rt::printf(c"selftest: %d passed, %d failed\n".p(), rt::va!(checker.passed(), checker.failed()));
        return if checker.failed() == 0 { EXIT_OK } else { EXIT_FAILURE };
    }
    rt::object!(target = TargetOptions::construct());
    if !TargetOptions::from_flags(flags, target, error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_USAGE;
    }
    // The respawn behaviour is part of what is tested; use a small value.
    target.m().max_execs_before_respawn = flags.get_int(string_view::of(c"max-execs-before-respawn"), 50) as i32;
    let speed_runs = flags.get_int(string_view::of(c"speed-runs"), 200) as i32;
    {
        rt::object!(string, t = target.command_line());
        rt::printf(c"target: %s\n".p(), rt::va!(t.c_str()));
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = ScriptRunner::create(target, 0, error.p()));
    if !checker.check(c"create runner".p(), !eq_unique_ptr(runner, Ptr::null()), error.p()) {
        return EXIT_FAILURE;
    }
    if !checker.check(c"REPRL handshake and coverage initialization".p(), runner.initialize(error.p()), error.p()) {
        return EXIT_FAILURE;
    }
    {
        rt::object!(string, t = string_printf(c"%u".p(), rt::va!(runner.coverage().num_edges())));
        checker.info(c"instrumented edges".p(), t);
    }
    {
        let coverage = runner.coverage();
        let header = coverage.header();
        rt::scoped!(string, regions = string::new());
        let mut i: u32 = 0;
        while i < header.num_regions {
            {
                let region = header.regions.p().cast::<Region>().offset(i as isize);
                rt::object!(
                    string,
                    t = string_printf(
                        c" %s %u..%u".p(),
                        rt::va!(
                            *RUN_SELFTEST_KINDS.p().cast::<Ptr<i8>>().offset(if region.kind <= 3 {
                                region.kind
                            } else {
                                0u32
                            } as isize),
                            region.first,
                            region.first.wrapping_add(region.count).wrapping_sub(1)
                        )
                    )
                );
                regions.add_assign(t);
            }
            i += 1;
        }
        rt::temp!(t, string);
        rt::object!(
            string,
            t_2 = string_printf(
                c"%s, %u bit(s) per edge,%s, build id %s".p(),
                rt::va!(
                    coverage.mode_name(),
                    header.bits_per_edge,
                    regions.c_str(),
                    ({
                        coverage.build_id(t.p());
                        t.live()
                    })
                    .c_str()
                )
            )
        );
        checker.info(c"coverage header".p(), t_2);
    }
    rt::scoped!(ScriptRunnerResult, result = ScriptRunnerResult::new());
    // Basic outcomes.
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"empty script".p(),
        Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a = result.execution.succeeded();
        rt::object!(string, t = describe(result.execution.p()));
        checker.check(c"empty script succeeds".p(), a, t);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"uncaught exception".p(),
        Ptr::to(&mut rt::scoped(string::with_value(c"throw new Error('expected');".p(), rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a = matches!(result.execution.outcome, Outcome::Failed);
        rt::object!(string, t = describe(result.execution.p()));
        checker.check(c"uncaught exception is reported as failed".p(), a, t);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"syntax error".p(),
        Ptr::to(&mut rt::scoped(string::with_value(c"let let = ;".p(), rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a = matches!(result.execution.outcome, Outcome::Failed);
        rt::object!(string, t = describe(result.execution.p()));
        checker.check(c"syntax error is reported as failed".p(), a, t);
    }
    // Output channels.
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"fuzzout".p(),
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"redline('REDLINE_PRINT', 'hello fuzzout');".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        result.p(),
    ) {
        let a =
            result.execution.succeeded() && result.execution.fuzzout.find_str(c"hello fuzzout".p(), 0) != usize::MAX;
        rt::object!(string, t = describe(result.execution.p()));
        rt::object!(string, t_2 = add_string(t, c", fuzzout=\"".p()));
        rt::object!(string, t_3 = add_string_string_copy(t_2, result.execution.fuzzout.p()));
        rt::object!(string, t_4 = add_string(t_3, c"\"".p()));
        checker.check(c"redline('REDLINE_PRINT') is captured".p(), a, t_4);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"stdout".p(),
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"print('hello stdout'); console.log('hello console');".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        result.p(),
    ) {
        let mut ok = result.execution.succeeded()
            && result.execution.stdout_output.find_str(c"hello stdout".p(), 0) != usize::MAX
            && result.execution.stdout_output.find_str(c"hello console".p(), 0) != usize::MAX;
        let ok_2 = ok;
        rt::object!(string, t = describe(result.execution.p()));
        rt::object!(string, t_2 = add_string(t, c", stdout=\"".p()));
        rt::object!(string, t_3 = add_string_string_copy(t_2, result.execution.stdout_output.p()));
        rt::object!(string, t_4 = add_string(t_3, c"\"".p()));
        checker.check(c"stdout is captured".p(), ok_2, t_4);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"stderr".p(),
        Ptr::to(&mut rt::scoped(string::with_value(c"console.error('to stderr')".p(), rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a = result.execution.stderr_output.find_str(c"to stderr".p(), 0) != usize::MAX;
        rt::object!(string, t = add_str_copy(c"stderr=\"".p(), result.execution.stderr_output.p()));
        rt::object!(string, t_2 = add_string(t, c"\"".p()));
        checker.check(c"stderr is captured".p(), a, t_2);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"output isolation".p(),
        Ptr::to(&mut rt::scoped(string::with_value(c"print('second')".p(), rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a =
            result.execution.stdout_output.find_str(c"hello".p(), 0) == usize::MAX && result.execution.fuzzout.empty();
        rt::object!(string, t = add_str_copy(c"stdout=\"".p(), result.execution.stdout_output.p()));
        rt::object!(string, t_2 = add_string(t, c"\"".p()));
        checker.check(c"output of earlier executions is not leaked".p(), a, t_2);
    }
    // Timeouts.
    let timeout_us: usize = 300 * 1000;
    let stopwatch = Stopwatch::new();
    if runner.run_usize(string_view::of(c"while (true) {}"), timeout_us, result.p(), error.p()) {
        let elapsed = stopwatch.elapsed_us();
        let a =
            matches!(result.execution.outcome, Outcome::TimedOut) && elapsed >= timeout_us && elapsed < timeout_us * 20;
        rt::object!(string, t = describe(result.execution.p()));
        rt::object!(string, t_2 = string_printf(c", wall %.1f ms".p(), rt::va!(elapsed as f64 / 1000.0)));
        rt::object!(string, t_3 = add_string_string(t, t_2));
        checker.check(c"infinite loop times out".p(), a, t_3);
    } else {
        checker.check(c"infinite loop times out".p(), false, error.p());
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"after timeout".p(),
        Ptr::to(&mut rt::scoped(string::with_value(c"1 + 1".p(), rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a = result.execution.succeeded();
        rt::object!(string, t = describe(result.execution.p()));
        checker.check(c"target is respawned after a timeout".p(), a, t);
    }
    // Crashes.
    for c in rt::each_in(CRASH_CASES.p()) {
        rt::object!(string, script = string_printf(c"redline('REDLINE_CRASH', %d)".p(), rt::va!(c.kind)));
        rt::object!(
            string,
            name = string_printf(c"redline('REDLINE_CRASH', %d) [%s]".p(), rt::va!(c.kind, c.description))
        );
        if !run_or_fail(checker.p(), runner.get(), name.c_str(), script, result.p()) {
            continue;
        }
        let crashed = result.execution.crashed();
        if c.required {
            let a = name.c_str();
            rt::object!(string, t = describe(result.execution.p()));
            checker.check(a, crashed, t);
        } else {
            let a = name.c_str();
            rt::temp!(t, string);
            rt::object!(
                string,
                t_2 = add_str(if crashed { c"crashes".p() } else { c"does not crash".p() }, {
                    *t.p().m() = string::with_value(c" -- ".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            );
            rt::object!(string, t_3 = describe(result.execution.p()));
            rt::object!(string, t_4 = add_string_string(t_2, t_3));
            checker.info(a, t_4);
        }
        if run_or_fail(
            checker.p(),
            runner.get(),
            c"after crash".p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"1 + 1".p(), rt::zeroed!(allocator<i8>))).0),
            result.p(),
        ) {
            let a = result.execution.succeeded();
            rt::object!(string, t = describe(result.execution.p()));
            checker.check(c"target is respawned after a crash".p(), a, t);
        }
    }
    // Coverage.
    let program_a = c"function f(a) { let s = 0; for (let i = 0; i < a.length; i++) s += a[i]; return s; }\nlet arr = [1, 2.5, 'x', {}, null];\nfor (let j = 0; j < 100; j++) f(arr);\nclass C { #p = 1; get p() { return this.#p; } }\nnew C().p;\n".p();
    let program_b = c"let m = new Map(); for (let i = 0; i < 50; i++) m.set(i, 'v' + i);\nlet s = new Set([1, 2, 3]); [...m.keys()].filter(x => s.has(x));\nJSON.parse(JSON.stringify({a: [1, {b: 2}], c: 'd'}));\n/a(b+)c/.exec('xxabbbcxx'); new Date(0).toISOString();\n".p();
    rt::scoped!(vector<u32, allocator<u32>>, edges_a = vector::<u32, allocator<u32>>::new());
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"coverage A".p(),
        Ptr::to(&mut rt::scoped(string::with_value(program_a, rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        edges_a.assign_value(result.new_edges.p());
        let a = result.execution.succeeded() && !result.new_edges.empty();
        rt::object!(
            string,
            t = string_printf(c"%zu new edges, %u hit".p(), rt::va!(result.new_edges.size(), result.edges_hit))
        );
        checker.check(c"first execution of a program finds new edges".p(), a, t);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"coverage A again".p(),
        Ptr::to(&mut rt::scoped(string::with_value(program_a, rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a = result.new_edges.size().wrapping_mul(100) < edges_a.size().max(1);
        rt::object!(
            string,
            t = string_printf(
                c"%zu new edges on second run vs %zu on first".p(),
                rt::va!(result.new_edges.size(), edges_a.size())
            )
        );
        checker.check(c"re-running the same program finds (almost) no new edges".p(), a, t);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"coverage B".p(),
        Ptr::to(&mut rt::scoped(string::with_value(program_b, rt::zeroed!(allocator<i8>))).0),
        result.p(),
    ) {
        let a = result.execution.succeeded() && !result.new_edges.empty();
        rt::object!(string, t = string_printf(c"%zu new edges".p(), rt::va!(result.new_edges.size())));
        checker.check(c"a different program finds new edges".p(), a, t);
    }
    if run_or_fail(
        checker.p(),
        runner.get(),
        c"coverage of failing program".p(),
        Ptr::to(
            &mut rt::scoped(string::with_value(c"let q = []; q.push(1); throw 1;".p(), rt::zeroed!(allocator<i8>))).0,
        ),
        result.p(),
    ) {
        let a = matches!(result.execution.outcome, Outcome::Failed) && result.new_edges.empty() && result.edges_hit > 0;
        rt::object!(
            string,
            t = string_printf(c"%zu new edges, %u hit".p(), rt::va!(result.new_edges.size(), result.edges_hit))
        );
        checker.check(c"failed executions do not advance coverage".p(), a, t);
    }
    // Determinism of edges across runs. V8 is not deterministic at the edge
    // level: GC timing, tiering decisions and concurrent compiler threads make
    // 5-15% of the edges of any script flaky (even `let x = 1 + 2;` shows ~6%).
    // This is the reason for the multi-run determinism check in the fuzzing
    // loop; here we only sanity-check that the stable core is large (a broken
    // coverage map would show up as near-random bitmaps) and report the rate.
    {
        let probes: [RunSelftestProbe; 2] = [
            RunSelftestProbe { name: c"trivial script".p(), script: c"let x = 1 + 2;".p() },
            RunSelftestProbe { name: c"program A".p(), script: program_a },
        ];
        for probe in rt::each_in(probes.p()) {
            rt::scoped!(vector<u32, allocator<u32>>, all_runs = vector::<u32, allocator<u32>>::new());
            rt::object!(any_run = SetU32Allocator::construct());
            let mut ok = true;
            for i in 0..5i32 {
                rt::scoped!(Execution, execution = Execution::new());
                if !runner.run_without_evaluation(
                    string_view::from_value(probe.script),
                    target.timeout_us,
                    execution.p(),
                    error.p(),
                ) {
                    ok = false;
                    break;
                }
                rt::object!(vector<u32, allocator<u32>>, current = runner.coverage().current_edges());
                if i == 0 {
                    all_runs.assign_value(current);
                } else {
                    rt::scoped!(vector<u32, allocator<u32>>, intersection = vector::<u32, allocator<u32>>::new());
                    set_intersection(
                        all_runs.begin_mut(),
                        all_runs.end_mut(),
                        current.begin_mut(),
                        current.end_mut(),
                        back_inserter(intersection.p()),
                    );
                    all_runs.swap(intersection.p());
                }
                any_run.insert_copy_with_last(current.begin_mut(), current.end_mut());
            }
            let stable_pct: f64 =
                if any_run.empty() { 0.0 } else { 100.0 * all_runs.size() as f64 / any_run.size() as f64 };
            {
                rt::object!(string, t = string_printf(c"edge nondeterminism of %s".p(), rt::va!(probe.name)));
                let a = t.c_str();
                rt::object!(
                    string,
                    t_2 = string_printf(
                        c"%zu edges in every one of 5 runs, %zu in at least one run (%.1f%% stable)".p(),
                        rt::va!(all_runs.size(), any_run.size(), stable_pct)
                    )
                );
                checker.info(a, t_2);
            }
            rt::object!(
                string,
                t = string_printf(c"stable edge core of %s is >= 75%% of the union".p(), rt::va!(probe.name))
            );
            let a = t.c_str();
            let a_2 = ok && !all_runs.empty() && stable_pct >= 75.0;
            rt::object!(string, t_2 = string_printf(c"%.1f%%".p(), rt::va!(stable_pct)));
            checker.check(a, a_2, t_2);
        }
    }
    // Respawning.
    {
        let spawns_before = runner.child().total_spawns();
        let runs = target.max_execs_before_respawn.wrapping_mul(2).wrapping_add(1);
        let mut ok = true;
        for _ in 0..runs {
            if !runner.run(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                result.p(),
                error.p(),
            ) || !result.execution.succeeded()
            {
                ok = false;
                break;
            }
        }
        let spawns = runner.child().total_spawns().wrapping_sub(spawns_before);
        let a = ok && spawns >= 2;
        rt::object!(string, t = string_printf(c"%llu spawns in %d runs".p(), rt::va!(spawns as u64, runs)));
        checker.check(c"target is respawned every max_execs_before_respawn runs".p(), a, t);
    }
    // Random flags (randomize_d8_flags): a new target process gets new
    // flags, except while the flags are pinned.
    {
        rt::object!(random_target = TargetOptions::construct_copy(target));
        let mut draws: i32 = 0;
        random_target.random_args.assign_move_(Ptr::to(&mut RunSelftestClosure { draws: draws.p() }));
        rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, random_runner = ScriptRunner::create(random_target, 1, error.p()));
        let mut ok = !eq_unique_ptr(random_runner, Ptr::null()) && random_runner.initialize(error.p());
        rt::scoped!(vector<string, allocator<string>>, first = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, second = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, pinned = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, released = vector::<string, allocator<string>>::new());
        let respawn = {
            let random_runner = random_runner.p();
            let ok = ok.p();
            let result = result.p();
            let error = error.p();
            move |args: Ptr<vector<string, allocator<string>>>| {
                random_runner.child().kill();
                *ok.m() =
                    *ok && random_runner.run(
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        result,
                        error,
                    ) && result.execution.succeeded();
                rt::object!(vector<string, allocator<string>>, t = random_runner.child().current_args());
                args.assign_move_move(t);
            }
        };
        if ok {
            {
                rt::object!(vector<string, allocator<string>>, t = random_runner.child().current_args());
                first.assign_move_move(t);
            }
            respawn(second.p());
            random_runner.child().pin_(true);
            respawn(pinned.p());
            random_runner.child().pin_(false);
            respawn(released.p());
        }
        let starts_with =
            |args: Ptr<vector<string, allocator<string>>>, flag: Ptr<i8>| !args.empty() && eq_str(args.front(), flag);
        {
            rt::temp!(t, string);
            checker.check(
                c"random flags: a new target gets new flags, a pinned one keeps them".p(),
                ok && starts_with(first.p(), c"--stress-ic".p())
                    && starts_with(second.p(), c"--no-stress-ic".p())
                    && eq_2(pinned.p(), second.p())
                    && starts_with(released.p(), c"--stress-ic".p())
                    && draws == 3,
                {
                    if ok {
                        string_printf(t.p(), c"%d draws".p(), rt::va!(draws));
                    } else {
                        *t.p().m() = string::new_copy(error.p());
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
            random_runner.child().pin_(true);
            let spawns_before = random_runner.child().total_spawns();
            let mut i: i32 = 0;
            while ok && i < random_target.max_execs_before_respawn {
                ok = random_runner.run(
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    result.p(),
                    error.p(),
                ) && result.execution.succeeded();
                i += 1;
            }
            respawned = random_runner.child().total_spawns() > spawns_before;
            {
                rt::object!(vector<string, allocator<string>>, t = random_runner.child().current_args());
                kept.assign_move_move(t);
            }
            random_runner.child().pin_(false);
            killed = !random_runner.child().is_running();
            ok =
                ok && random_runner.run(
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    result.p(),
                    error.p(),
                ) && result.execution.succeeded();
            rt::object!(vector<string, allocator<string>>, t = random_runner.child().current_args());
            renewed.assign_move_move(t);
        }
        rt::temp!(t, string);
        checker.check(
            c"random flags: unpinning replaces a target with old flags".p(),
            ok && respawned
                && eq_2(kept.p(), released.p())
                && killed
                && starts_with(renewed.p(), c"--no-stress-ic".p())
                && draws == 4,
            {
                if ok {
                    string_printf(t.p(), c"%d draws".p(), rt::va!(draws));
                } else {
                    *t.p().m() = string::new_copy(error.p());
                }
                t.live()
            },
        );
    }
    // Speed (informational).
    if speed_runs > 0 {
        let stopwatch = Stopwatch::new();
        let mut ok = true;
        for _ in 0..speed_runs {
            if !runner.run(string_view::of(c"let x = 1 + 1;"), result.p(), error.p()) {
                ok = false;
                break;
            }
        }
        let seconds = stopwatch.elapsed_seconds();
        rt::temp!(t, string);
        checker.info(c"execution speed".p(), {
            if ok {
                string_printf(
                    t.p(),
                    c"%.0f execs/s for a trivial script (%d runs)".p(),
                    rt::va!(speed_runs as f64 / seconds, speed_runs),
                );
            } else {
                add_str_copy(t.p(), c"failed: ".p(), error.p());
            }
            t.live()
        });
    }
    rt::printf(c"selftest: %d passed, %d failed\n".p(), rt::va!(checker.passed(), checker.failed()));
    if checker.failed() == 0 { EXIT_OK } else { EXIT_FAILURE }
}

pub unsafe fn run_selftest_plain(p0: *const Flags) -> i32 { run_selftest(Ptr::new(p0)) }

pub static RUN_SELFTEST_KINDS: rt::Const<[Ptr<i8>; 4]> = rt::Const::new([
    Ptr::new(c"?".as_ptr()),
    Ptr::new(c"code".as_ptr()),
    Ptr::new(c"builtins".as_ptr()),
    Ptr::new(c"optimized".as_ptr()),
]);

/// Crashes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashCase {
    pub description: Ptr<i8>,
    pub kind: i32,
    pub required: bool,
}

pub static CRASH_CASES: rt::Const<[CrashCase; 6]> = rt::Const::new([
    CrashCase { description: Ptr::new(c"IMMEDIATE_CRASH".as_ptr()), kind: 0, required: true },
    CrashCase { description: Ptr::new(c"CHECK failure".as_ptr()), kind: 1, required: true },
    CrashCase { description: Ptr::new(c"DCHECK failure".as_ptr()), kind: 2, required: false },
    CrashCase { description: Ptr::new(c"wild write".as_ptr()), kind: 3, required: true },
    CrashCase { description: Ptr::new(c"DEBUG build check".as_ptr()), kind: 8, required: false },
    CrashCase { description: Ptr::new(c"sandbox violation".as_ptr()), kind: 9, required: false },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftestProbe {
    pub name: Ptr<i8>,
    pub script: Ptr<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSelftestClosure {
    pub draws: Ptr<i32>,
}

impl RunSelftestClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *self.draws.m() = (*self.draws).wrapping_add(1);
        // Two harmless flags, so that the check can see which draw a target
        // process got.
        *ret.m() = {
            vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([string::with_value(
                    if *self.draws % 2 == 1 { c"--stress-ic".p() } else { c"--no-stress-ic".p() },
                    rt::zeroed!(allocator<i8>),
                )])
                .0,
            ))
        };
    }
}

pub static SELFTEST_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: Ptr::new(c"selftest".as_ptr()), summary: Ptr::new(c"Check that the execution layer works against a target".as_ptr()), usage: Ptr::new(c"usage: redline selftest --d8=PATH [options] | --offline [options]\n\nRuns a series of checks against the target: REPRL handshake, outcome\nclassification (success, exception, timeout, crash), output capture,\ncoverage evaluation, edge determinism and respawning. Prints PASS/FAIL\nper check and exits with 1 if any check failed.\n\nBefore the target checks it runs the offline selection checks: the\ndefault seed, partner, mutator and generator strategies must reproduce\nthe picks recorded in experimental/redline/testdata/selection/*.trace.\n\noptions:\n  --speed-runs=N     executions for the speed measurement (200)\n  --offline          only the checks that need no target (--d8 not needed)\n  --testdata=DIR     experimental/redline/testdata (default: found next to the binary)\n  --write-golden     rewrite the selection traces instead of comparing them\n                     (only for an intended change of the default picks)\n".as_ptr()), run: Some(run_selftest_plain) });
