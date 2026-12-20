// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/mutate_command.cc

use crate::experimental::redline::base::file_util::{make_directories, read_file_to_string, write_string_to_file};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, redline_warn, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, MemberSlot, Variable};
use crate::experimental::redline::core_::component::{Component, format_stats_table};
use crate::experimental::redline::core_::environment::{DiscoveredApi, Environment};
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::engine::config::FuzzConfig;
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::exec::execution::{Execution, Outcome};
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunnerResult};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{ClassBody, Node, Statement};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
use crate::experimental::redline::mutators::explore::ExploreProbe;
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::algorithm::max_element_with_comp;
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{
    MapConstIteratorStringMap, MapConstIteratorUsizeString, MapStringMapUsize, MapUsizeString, ne_tree_const_iterator,
};
use crate::lib::memory::{ProgramPtr, allocator, default_delete, eq_unique_ptr, eq_x_const, unique_ptr};
use crate::lib::string::{add_copy, add_copy_copy_str, add_str_string, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeStringMapUsize;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorGenerator, VectorMutator, VectorStringPairString, vector};

// "redline mutate": applies mutators or generators to a program and measures
// how often the result is accepted by V8's parser and, optionally, how it
// behaves when executed. This is the black-box test bench for every
// mutator/generator and the way to look at what they produce.
//
// "redline audit" is the same bench in one fixed mode: every generator from
// an empty program, run in the target, crashes counted per signature.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"mutate".as_ptr());

pub static USAGE: rt::Const<[i8; 1864]> = rt::Const::new(rt::chars(b"usage: redline mutate [flags] FILE...\n       redline mutate [flags] --source=CODE\n       redline mutate [flags] --generate\n\nApplies mutators (or generators) to the input program(s) and reports\nhow many results V8 accepts syntactically and, with --run, how they\nbehave in d8. Use it to test and look at every mutator/generator.\n\nflags:\n  --mutator=NAME,...|all   mutators to apply (default: all)\n  --generator=NAME,...|all test generators instead: each sample inserts\n                           generated code at a random place of the input\n  --generate               start from an empty program\n  --n=K                    samples per mutator/generator and input (20)\n  --rounds=R               sub-mutations per sample (1)\n  --seed=S                 base seed (1); sample i uses seed S+i\n  --partner=FILE           donor program for Splice/Combine (default:\n                           the next input file, or the input itself)\n  --print                  print every produced program\n  --print-invalid          print programs V8 rejects, with the error\n  --print-failed           print programs that fail at runtime (--run)\n  --out-dir=DIR            also write samples to DIR/<name>-<i>.js\n  --run                    execute results in d8 (--d8=PATH or $REDLINE_D8)\n  --d8-args=ARGS --timeout-ms=N   target options for --run\n  --prelude=FILE|none      JS prepended at execution time (default: the\n                           built-in mjsunit assertion stubs)\n  --v8-flags=FLAGS         flags for the in-process V8 syntax oracle\n  --tunable=NAME=V,...     set numbers inside generators/mutators (the same\n                           names as redline fuzz --help-tunables)\n  --list                   list mutators and generators and exit\n  --no-introspect          with --run: do not ask the target about its globals\n  --quiet                  only print the summary\n"));

pub static AUDIT_USAGE: rt::Const<[i8; 1065]> = rt::Const::new(rt::chars(b"usage: redline audit --d8=PATH [flags]\n\nOverfitting check for generators (DESIGN.md 10). Generates --n programs\nper generator from an empty program, runs each one in d8 and counts the\ncrashes per crash signature. A generator fails if one signature takes\nmore than --threshold percent of its programs: it is then closer to a\ntemplate of that crash than to a general generator. Run it against a\nd8 with known bugs. Exits non-zero if a generator fails.\n\nflags:\n  --generator=NAME,...|all generators to check (default: all)\n  --n=K                    programs per generator (400)\n  --threshold=PCT          largest allowed share of one signature (0.5)\n  --seed=S                 base seed (1)\n  --d8-args=ARGS --d8-extra-args=ARGS --timeout-ms=N   target options\n  --tunable=NAME=V,...     audit with these tunable values\n  --print                  print every program\n  --out-dir=DIR            write every program to DIR/<name>-0-<i>.js\n  --quiet                  no line per crash, only the tables\n  --no-introspect          do not ask the target about its globals\n"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub files: vector<string, allocator<string>>,
    pub source: string,
    pub generate: bool,
    pub mutators: vector<string, allocator<string>>,
    pub generators: vector<string, allocator<string>>,
    pub generator_mode: bool,
    pub n: i32,
    pub rounds: i32,
    pub seed: usize,
    pub partner: string,
    pub print: bool,
    pub print_invalid: bool,
    pub print_failed: bool,
    pub out_dir: string,
    pub run: bool,
    pub list: bool,
    pub quiet: bool,
    pub introspect: bool,
    pub v8_flags: string,
    pub prelude: string,
    /// redline audit: crash signatures per generator, judged by `threshold`.
    pub audit: bool,
    pub threshold: f64,
}

impl Options {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).files = vector::<string, allocator<string>>::new();
        (*this).source = string::new();
        (*this).generate = false;
        (*this).mutators = vector::<string, allocator<string>>::new();
        (*this).generators = vector::<string, allocator<string>>::new();
        (*this).generator_mode = false;
        (*this).n = 20;
        (*this).rounds = 1;
        (*this).seed = 1;
        (*this).partner = string::new();
        (*this).print = false;
        (*this).print_invalid = false;
        (*this).print_failed = false;
        (*this).out_dir = string::new();
        (*this).run = false;
        (*this).list = false;
        (*this).quiet = false;
        (*this).introspect = true;
        (*this).v8_flags = string::new();
        (*this).prelude = string::new();
        (*this).audit = false;
        (*this).threshold = 0.5;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).prelude);
        string::destroy(&raw mut (*this).v8_flags);
        string::destroy(&raw mut (*this).out_dir);
        string::destroy(&raw mut (*this).partner);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).generators);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).mutators);
        string::destroy(&raw mut (*this).source);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).files);
    }
}

impl rt::Destroy for Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut Options) { Options::destroy(this) }
}

pub unsafe fn parse_options(flags: *const Flags, o: *mut Options, audit: bool) -> bool {
    vector::<string, allocator<string>>::assign_x_vector_2(&raw mut (*o).files, Flags::positional(flags));
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Flags::get_string(t_2.p(), flags, string_view::of(c"source"), {
            *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        });
        string::assign_move(&raw mut (*o).source, t_2.live());
    }
    (*o).generate = Flags::get_bool(flags, string_view::of(c"generate"), false);
    if Flags::has(flags, string_view::of(c"generator")) {
        (*o).generator_mode = true;
        rt::object!(
            string,
            g = Flags::get_string(
                flags,
                string_view::of(c"generator"),
                &mut rt::scoped(string::with_s(c"all".as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        if !eq_str(g, c"all".as_ptr()) {
            {
                rt::temp!(t, vector<string, allocator<string>>);
                Flags::get_list(t.p(), flags, string_view::of(c"generator"), b',' as i8);
                vector::<string, allocator<string>>::assign_move_move(&raw mut (*o).generators, t.live());
            }
        }
    }
    rt::object!(
        string,
        m = Flags::get_string(
            flags,
            string_view::of(c"mutator"),
            &mut rt::scoped(string::with_s(c"all".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if !eq_str(m, c"all".as_ptr()) {
        {
            rt::temp!(t, vector<string, allocator<string>>);
            Flags::get_list(t.p(), flags, string_view::of(c"mutator"), b',' as i8);
            vector::<string, allocator<string>>::assign_move_move(&raw mut (*o).mutators, t.live());
        }
    }
    (*o).n = Flags::get_int(flags, string_view::of(c"n"), if audit { 400i32 } else { 20i32 } as isize) as i32;
    (*o).rounds = Flags::get_int(flags, string_view::of(c"rounds"), 1) as i32;
    (*o).seed = Flags::get_int(flags, string_view::of(c"seed"), 1) as usize;
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Flags::get_string(t_2.p(), flags, string_view::of(c"partner"), {
            *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        });
        string::assign_move(&raw mut (*o).partner, t_2.live());
    }
    (*o).print = Flags::get_bool(flags, string_view::of(c"print"), false);
    (*o).print_invalid = Flags::get_bool(flags, string_view::of(c"print-invalid"), false);
    (*o).print_failed = Flags::get_bool(flags, string_view::of(c"print-failed"), false);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Flags::get_string(t_2.p(), flags, string_view::of(c"out-dir"), {
            *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        });
        string::assign_move(&raw mut (*o).out_dir, t_2.live());
    }
    (*o).run = Flags::get_bool(flags, string_view::of(c"run"), false);
    (*o).list = Flags::get_bool(flags, string_view::of(c"list"), false);
    (*o).quiet = Flags::get_bool(flags, string_view::of(c"quiet"), false);
    (*o).introspect = Flags::get_bool(flags, string_view::of(c"introspect"), true);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Flags::get_string(t_2.p(), flags, string_view::of(c"v8-flags"), {
            *t.p() = string::with_s(
                c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        });
        string::assign_move(&raw mut (*o).v8_flags, t_2.live());
    }
    rt::object!(
        string,
        prelude = Flags::get_string(
            flags,
            string_view::of(c"prelude"),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if string::empty(prelude) {
        string::assign_move(
            &raw mut (*o).prelude,
            &mut rt::scoped(string::with_t(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        );
    } else if !eq_str(prelude, c"none".as_ptr()) {
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(prelude, &raw mut (*o).prelude, &raw mut error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
            return false;
        }
    }
    if Flags::has(flags, string_view::of(c"tunable")) {
        rt::scoped!(string, error = string::new());
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            !TunableRegistry::set_from_list(
                TunableRegistry::instance(),
                string::to_string_view({
                    Flags::get_string(t_2.p(), flags, string_view::of(c"tunable"), {
                        *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                }),
                &raw mut error,
            )
        } {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
            return false;
        }
    }
    if audit {
        (*o).audit = true;
        (*o).generate = true;
        (*o).generator_mode = true;
        (*o).run = true;
        (*o).threshold = Flags::get_double(flags, string_view::of(c"threshold"), (*o).threshold);
    }
    true
}

pub unsafe fn print_program(title: *const i8, source: *const string) {
    rt::printf(c"----- %s -----\n".as_ptr(), rt::va!(title));
    fwrite(string::data(source) as *const rt::c_void, 1, string::size(source), *stdout.p());
    if string::empty(source) || *string::back(source) as u8 != b'\n' {
        fputc(b'\n' as i32, *stdout.p());
    }
}

pub unsafe fn first_line(ret: *mut string, s: *const string) {
    let nl = string::find_2(s, b'\n' as i8, 0);
    if nl == usize::MAX {
        *ret = string::new_copy(s);
    } else {
        string::substr(ret, s, 0, nl);
    }
    let _line = rt::guard(ret);
    if string::size(ret) > 100 {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                t_2.p(),
                {
                    string::substr(t.p(), ret, 0, 97);
                    t.live()
                },
                c"...".as_ptr(),
            );
            string::assign_move(ret, t_2.live());
        }
    }
    core::mem::forget(_line);
}

/// Shared evaluation of one produced program: syntax oracle, optional
/// execution, printing and statistics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evaluator {
    pub options: *const Options,
    pub checker: *mut SyntaxChecker,
    pub runner: *mut ScriptRunner,
    pub input_index: usize,
    pub total: usize,
    pub invalid: usize,
    pub executed: usize,
    pub succeeded: usize,
    pub crashed: usize,
    /// Programs per component, and crash signature -> count per component.
    pub samples: MapUsizeString,
    pub crashes: MapStringMapUsize,
}

impl Evaluator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapStringMapUsize::destroy_string(&raw mut (*this).crashes);
        MapUsizeString::destroy_3(&raw mut (*this).samples);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        options: *const Options,
        checker: *mut SyntaxChecker,
        runner: *mut ScriptRunner,
    ) {
        (*this).options = options;
        (*this).checker = checker;
        (*this).runner = runner;
        (*this).input_index = 0;
        (*this).total = 0;
        (*this).invalid = 0;
        (*this).executed = 0;
        (*this).succeeded = 0;
        (*this).crashed = 0;
        MapUsizeString::construct(&raw mut (*this).samples);
        MapStringMapUsize::construct(&raw mut (*this).crashes);
    }

    #[inline]
    pub unsafe fn evaluate(
        this: *mut Self,
        component: *mut Component,
        name: *const string,
        index: i32,
        source: *const string,
        detail: *const string,
    ) {
        let stats = Component::stats_mut(component);
        rt::object!(
            string,
            title = string_printf(c"%s #%d: %s".as_ptr(), rt::va!(string::c_str(name), index, string::c_str(detail)))
        );
        let p = MapUsizeString::index_copy_usize(&raw mut (*this).samples, name);
        *p = (*p).wrapping_add(1);
        if !string::empty(&raw const (*(*this).options).out_dir) {
            rt::object!(
                string,
                path = string_printf(
                    c"%s/%s-%zu-%d.js".as_ptr(),
                    rt::va!(
                        string::c_str(&raw const (*(*this).options).out_dir),
                        string::c_str(name),
                        (*this).input_index,
                        index
                    )
                )
            );
            rt::scoped!(string, error = string::new());
            if !write_string_to_file(path, string::to_string_view(source), &raw mut error) {
                redline_warn!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
            }
        }
        rt::scoped!(string, message = string::new());
        let accepted = SyntaxChecker::accepts((*this).checker, string::to_string_view(source), &raw mut message);
        (*this).total = (*this).total.wrapping_add(1);
        if !accepted {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).invalid.base, 0);
            (*this).invalid = (*this).invalid.wrapping_add(1);
            if (*(*this).options).print_invalid || (*(*this).options).print {
                print_program(string::c_str(title), source);
                rt::printf(c"REJECTED: %s\n".as_ptr(), rt::va!(string::c_str(&raw const message)));
            }
            return;
        }
        if (*(*this).options).print {
            print_program(string::c_str(title), source);
        }
        if (*this).runner.is_null() {
            return;
        }
        rt::scoped!(ScriptRunnerResult, result = ScriptRunnerResult::new());
        rt::scoped!(string, error = string::new());
        // The prelude is an execution-time detail (test harness shims); it is
        // never part of the program itself, so it is not printed or saved.
        let mut exec_source = rt::room!(string);
        {
            rt::temp!(t, string);
            if string::empty(&raw const (*(*this).options).prelude) {
                exec_source = string::new_copy(source);
            } else {
                add_copy_copy_str(t.p(), &raw const (*(*this).options).prelude, c"\n".as_ptr());
                add_copy(&raw mut exec_source, t.live(), source);
            }
        }
        let _exec_source = rt::guard(&raw mut exec_source);
        if !ScriptRunner::run(
            (*this).runner,
            string::to_string_view(&raw const exec_source),
            &raw mut result,
            &raw mut error,
        ) {
            redline_warn!(*LOG.p(), c"execution failed: %s".as_ptr(), string::c_str(&raw const error));
            return;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).executed.base, 0);
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*stats).time_us.base, result.execution.exec_time_us);
        (*this).executed = (*this).executed.wrapping_add(1);
        match result.execution.outcome {
            Outcome::Succeeded => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).succeeded.base, 0);
                (*this).succeeded = (*this).succeeded.wrapping_add(1);
            }
            Outcome::Failed => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).failed.base, 0);
                if (*(*this).options).print_failed {
                    if !(*(*this).options).print {
                        print_program(string::c_str(title), source);
                    }
                    {
                        rt::temp!(t, string);
                        rt::printf(
                            c"FAILED (exit %d): %s\n".as_ptr(),
                            rt::va!(
                                result.execution.exit_code,
                                string::c_str({
                                    first_line(
                                        t.p(),
                                        if string::empty(&raw const result.execution.stderr_output) {
                                            &raw mut result.execution.stdout_output
                                        } else {
                                            &raw mut result.execution.stderr_output
                                        },
                                    );
                                    t.live()
                                })
                            ),
                        );
                    }
                }
            }
            Outcome::TimedOut => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).timed_out.base, 0);
                if (*(*this).options).print_failed && !(*(*this).options).print {
                    print_program(string::c_str(title), source);
                }
                if (*(*this).options).print_failed {
                    rt::printf(c"TIMED OUT\n".as_ptr(), rt::va!());
                }
            }
            Outcome::Crashed => 'switch: {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).crashed.base, 0);
                (*this).crashed = (*this).crashed.wrapping_add(1);
                if (*(*this).options).audit {
                    rt::scoped!(
                        string,
                        signature = {
                            rt::temp!(t, CrashSignature);
                            CrashSignature::from_execution(t.p(), &raw const result.execution);
                            string::new_move(&raw mut (*t.live()).text)
                        }
                    );
                    let p_2 = MapUsizeString::index_copy_usize(
                        MapStringMapUsize::index_copy_string_map(&raw mut (*this).crashes, name),
                        &raw const signature,
                    );
                    *p_2 = (*p_2).wrapping_add(1);
                    if !(*(*this).options).quiet {
                        rt::printf(
                            c"CRASH %s: %s\n".as_ptr(),
                            rt::va!(string::c_str(title), string::c_str(&raw const signature)),
                        );
                    }
                    break 'switch;
                }
                print_program(string::c_str(title), source);
                rt::printf(c"CRASHED (signal %d)\n".as_ptr(), rt::va!(result.execution.signal));
            }
        }
        if !vector::<u32, allocator<u32>>::empty(&raw const result.new_edges) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).interesting.base, 0);
        }
    }

    #[inline]
    pub unsafe fn total(this: *const Self) -> usize { (*this).total }

    #[inline]
    pub unsafe fn invalid(this: *const Self) -> usize { (*this).invalid }

    #[inline]
    pub unsafe fn executed(this: *const Self) -> usize { (*this).executed }

    #[inline]
    pub unsafe fn succeeded(this: *const Self) -> usize { (*this).succeeded }

    #[inline]
    pub unsafe fn crashed(this: *const Self) -> usize { (*this).crashed }

    /// The index of the input program being processed (part of --out-dir names).
    #[inline]
    pub unsafe fn set_input_index(this: *mut Self, index: usize) { (*this).input_index = index; }

    /// redline audit: one line per generator that crashed, the generator's
    /// largest share of one signature, and the verdict. Returns the number of
    /// generators above the threshold.
    #[inline]
    pub unsafe fn print_audit(this: *const Self) -> i32 {
        rt::printf(
            c"\naudit: largest share of one crash signature per generator (threshold %.2f%%)\n".as_ptr(),
            rt::va!((*(*this).options).threshold),
        );
        let mut failing: i32 = 0;
        let mut begin = MapStringMapUsize::begin(&raw const (*this).crashes);
        let end = MapStringMapUsize::end(&raw const (*this).crashes);
        while ne_tree_const_iterator::<string, MapUsizeString, TreeNodeStringMapUsize>(begin, end) {
            let parts = MapConstIteratorStringMap::deref(&raw const begin);
            let name = &raw const (*parts).first;
            let signatures = &raw const (*parts).second;
            let top = max_element_with_comp::<MapConstIteratorUsizeString, PrintAuditClosure>(
                MapUsizeString::begin(signatures),
                MapUsizeString::end(signatures),
                PrintAuditClosure { _empty: 0 },
            );
            let samples = *MapUsizeString::at_string(&raw const (*this).samples, name);
            let share: f64 =
                100.0 * (*MapConstIteratorUsizeString::arrow(&raw const top)).second as f64 / samples as f64;
            let over = share > (*(*this).options).threshold;
            failing = failing.wrapping_add(if over { 1 } else { 0 });
            rt::printf(
                c"  %s %-26s %4llu of %4llu (%5.2f%%)  %s\n".as_ptr(),
                rt::va!(
                    if over { rt::literal(b"FAIL\0") } else { rt::literal(b"ok  \0") } as *const i8,
                    string::c_str(name),
                    (*MapConstIteratorUsizeString::arrow(&raw const top)).second as u64,
                    samples as u64,
                    share,
                    string::c_str(&raw const (*MapConstIteratorUsizeString::arrow(&raw const top)).first)
                ),
            );
            MapConstIteratorStringMap::inc(&raw mut begin);
        }
        rt::printf(
            c"audit: %zu of %zu generators crashed, %d above the threshold\n".as_ptr(),
            rt::va!(
                MapStringMapUsize::size(&raw const (*this).crashes),
                MapUsizeString::size(&raw const (*this).samples),
                failing
            ),
        );
        failing
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintAuditClosure {
    pub _empty: u8,
}

impl PrintAuditClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const pair<string, usize>, b: *const pair<string, usize>) -> bool {
        (*a).second < (*b).second
    }
}

impl rt::Destroy for Evaluator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Evaluator) { Evaluator::destroy(this) }
}

pub unsafe fn run_bench(flags: *const Flags, audit: bool) -> i32 {
    rt::object!(options = Options::construct());
    if !parse_options(flags, options, audit) {
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<MutatorSet, default_delete<MutatorSet>>, mutators = MutatorSet::create_default());
    rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
    if (*options).list {
        rt::printf(c"mutators:\n".as_ptr(), rt::va!());
        let range = MutatorSet::all(mutators.arrow());
        for m in rt::each(VectorMutator::begin(range).__i, VectorMutator::end(range).__i) {
            rt::printf(
                c"  %-14s w=%-4g %s%s\n".as_ptr(),
                rt::va!(
                    string::c_str(Component::name((*m).arrow() as *const Component)),
                    Mutator::weight((*m).arrow()),
                    string::c_str(
                        &rt::scoped(string::with_t(Mutator::description((*m).arrow()), rt::zeroed!(allocator<i8>))).0
                    ),
                    if Mutator::needs_partner((*m).arrow()) {
                        c" [needs partner]".as_ptr()
                    } else {
                        rt::EMPTY.as_ptr()
                    }
                ),
            );
        }
        rt::printf(c"generators:\n".as_ptr(), rt::va!());
        let range_2 = GeneratorSet::all(generators.arrow());
        for g in rt::each(VectorGenerator::begin(range_2).__i, VectorGenerator::end(range_2).__i) {
            rt::printf(
                c"  %-18s w=%-4g %s\n".as_ptr(),
                rt::va!(
                    string::c_str(Component::name((*g).arrow() as *const Component)),
                    Generator::weight((*g).arrow()),
                    string::c_str(
                        &rt::scoped(string::with_t(Generator::description((*g).arrow()), rt::zeroed!(allocator<i8>))).0
                    )
                ),
            );
        }
        return EXIT_OK;
    }
    // Inputs.
    rt::scoped!(VectorStringPairString, inputs = VectorStringPairString::new()); // name, source
    if (*options).generate {
        VectorStringPairString::emplace_back::<*const [i8; 6], *const [i8; 1], *const [i8; 6], *const [i8; 1]>(
            &raw mut inputs,
            rt::literal(b"empty\0"),
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
    } else if Flags::has(flags, string_view::of(c"source")) {
        VectorStringPairString::emplace_back::<*const [i8; 9], *mut string, *const [i8; 9], *mut string>(
            &raw mut inputs,
            rt::literal(b"<source>\0"),
            &raw mut (*options).source,
        );
    } else {
        for path in rt::each(
            vector::<string, allocator<string>>::begin_mut(&raw mut (*options).files).__i,
            vector::<string, allocator<string>>::end_mut(&raw mut (*options).files).__i,
        ) {
            rt::scoped!(string, source = string::new());
            rt::scoped!(string, error = string::new());
            if !read_file_to_string(path, &raw mut source, &raw mut error) {
                redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
                return EXIT_FAILURE;
            }
            VectorStringPairString::emplace_back::<*const string, *mut string, *const string, *mut string>(
                &raw mut inputs,
                path,
                &raw mut source,
            );
        }
    }
    if VectorStringPairString::empty(&raw const inputs) {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    rt::scoped!(vector<ProgramPtr, allocator<ProgramPtr>>, programs = vector::<ProgramPtr, allocator<ProgramPtr>>::new());
    let mut begin = VectorStringPairString::begin_mut(&raw mut inputs);
    let end = VectorStringPairString::end_mut(&raw mut inputs);
    while !eq_wrap_iter::<pair<string, string>>(begin, end) {
        {
            let parts = begin.deref() as *const pair<string, string>;
            let name = &raw const (*parts).first;
            let mut source = &raw const (*parts).second;
            rt::scoped!(string, error = string::new());
            rt::scoped!(Lineage, lineage = Lineage::new());
            string::assign_str_2(&raw mut lineage.origin, c"import".as_ptr());
            string::assign_str_str_2(&raw mut lineage.detail, name);
            rt::scoped!(
                ProgramPtr,
                program = ProgramPtr::from_shared_ptr(
                    &mut rt::scoped(Program::parse(
                        string::to_string_view(source),
                        &mut rt::scoped(Lineage::new_copy(&raw const lineage)).0,
                        &raw mut error
                    ))
                    .0
                )
            );
            if eq_x_const::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
                log(
                    LogLevel::Error,
                    *LOG.p(),
                    c"%s: %s".as_ptr(),
                    rt::va!(string::c_str(name), string::c_str(&raw const error)),
                );
                return EXIT_FAILURE;
            }
            vector::<ProgramPtr, allocator<ProgramPtr>>::push_back_copy_8(&raw mut programs, &raw const program);
        }
        __wrap_iter::<*mut pair<string, string>>::inc(&raw mut begin);
    }
    rt::scoped!(ProgramPtr, explicit_partner = ProgramPtr::new());
    if !string::empty(&raw const (*options).partner) {
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(&raw const (*options).partner, &raw mut source, &raw mut error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
            return EXIT_FAILURE;
        }
        rt::scoped!(Lineage, lineage = Lineage::new());
        string::assign_str_2(&raw mut lineage.origin, c"import".as_ptr());
        string::assign_str_str_2(&raw mut lineage.detail, &raw const (*options).partner);
        ProgramPtr::assign_shared_ptr::<Program>(
            &raw mut explicit_partner,
            &mut rt::scoped(Program::parse(
                string::to_string_view(&raw const source),
                &mut rt::scoped(Lineage::new_copy(&raw const lineage)).0,
                &raw mut error,
            ))
            .0,
        );
        if eq_x_const::<Program>(explicit_partner, std::ptr::null_mut::<rt::c_void>()) {
            log(
                LogLevel::Error,
                *LOG.p(),
                c"%s: %s".as_ptr(),
                rt::va!(string::c_str(&raw const (*options).partner), string::c_str(&raw const error)),
            );
            return EXIT_FAILURE;
        }
    }
    // Selection.
    rt::scoped!(
        vector<*mut Mutator, allocator<*mut Mutator>>,
        selected_mutators = vector::<*mut Mutator, allocator<*mut Mutator>>::new()
    );
    rt::scoped!(
        vector<*mut Generator, allocator<*mut Generator>>,
        selected_generators = vector::<*mut Generator, allocator<*mut Generator>>::new()
    );
    if (*options).generator_mode {
        if vector::<string, allocator<string>>::empty(&raw const (*options).generators) {
            let range = GeneratorSet::all(generators.arrow());
            for g in rt::each(VectorGenerator::begin(range).__i, VectorGenerator::end(range).__i) {
                vector::<*mut Generator, allocator<*mut Generator>>::push_back_move(
                    &raw mut selected_generators,
                    (*g).get(),
                );
            }
        } else {
            for name in rt::each(
                vector::<string, allocator<string>>::begin_mut(&raw mut (*options).generators).__i,
                vector::<string, allocator<string>>::end_mut(&raw mut (*options).generators).__i,
            ) {
                let g = GeneratorSet::find(generators.arrow(), string::to_string_view(name));
                if g.is_null() {
                    redline_error!(*LOG.p(), c"unknown generator '%s' (see --list)".as_ptr(), string::c_str(name));
                    return EXIT_USAGE;
                }
                vector::<*mut Generator, allocator<*mut Generator>>::push_back_copy(&raw mut selected_generators, g);
            }
        }
    } else if vector::<string, allocator<string>>::empty(&raw const (*options).mutators) {
        let range = MutatorSet::all(mutators.arrow());
        for m in rt::each(VectorMutator::begin(range).__i, VectorMutator::end(range).__i) {
            vector::<*mut Mutator, allocator<*mut Mutator>>::push_back_move(&raw mut selected_mutators, (*m).get());
        }
    } else {
        for name in rt::each(
            vector::<string, allocator<string>>::begin_mut(&raw mut (*options).mutators).__i,
            vector::<string, allocator<string>>::end_mut(&raw mut (*options).mutators).__i,
        ) {
            let m = MutatorSet::find(mutators.arrow(), string::to_string_view(name));
            if m.is_null() {
                redline_error!(*LOG.p(), c"unknown mutator '%s' (see --list)".as_ptr(), string::c_str(name));
                return EXIT_USAGE;
            }
            vector::<*mut Mutator, allocator<*mut Mutator>>::push_back_copy(&raw mut selected_mutators, m);
        }
    }
    // Oracle and target.
    rt::scoped!(string, error = string::new());
    if !initialize_v8(&raw const (*options).v8_flags, &raw mut error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    rt::object!(checker = SyntaxChecker::construct());
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::new());
    rt::scoped!(unique_ptr<Environment, default_delete<Environment>>, discovered = unique_ptr::<Environment, default_delete<Environment>>::new());
    if (*options).run {
        rt::object!(target = TargetOptions::construct());
        if !TargetOptions::from_flags(flags, target, &raw mut error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
            return EXIT_USAGE;
        }
        unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::assign_move_unique_ptr(
            &raw mut runner,
            &mut rt::scoped(ScriptRunner::create(target, 0, &raw mut error)).0,
        );
        if eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>())
            || !ScriptRunner::initialize(runner.arrow(), &raw mut error)
        {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
            return EXIT_FAILURE;
        }
        // Like a fuzzing session: ask the target what it offers, so that the
        // generators using the discovered API produce the same code here.
        if (*options).introspect {
            rt::scoped!(Execution, execution = Execution::new());
            let timeout_us: usize = {
                rt::temp!(t, FuzzConfig);
                *t.p() = rt::zeroed!(FuzzConfig);
                FuzzConfig::construct(t.p());
                rt::f64_to_usize((*t.live()).introspect_timeout_ms * 1000.0)
            };
            if ScriptRunner::run_without_evaluation(
                runner.arrow(),
                Environment::introspection_script(),
                timeout_us,
                &raw mut execution,
                &raw mut error,
            ) && Execution::succeeded(&raw const execution)
            {
                unique_ptr::<Environment, default_delete<Environment>>::assign_move_unique_ptr(
                    &raw mut discovered,
                    &mut rt::scoped(Environment::with_discovered(&raw const execution.fuzzout, &raw mut error)).0,
                );
            }
            if eq_unique_ptr::<Environment, default_delete<Environment>>(discovered, std::ptr::null_mut::<rt::c_void>())
            {
                redline_warn!(
                    *LOG.p(),
                    c"environment introspection failed (%s); using the built-in model".as_ptr(),
                    string::c_str(&raw const error)
                );
            } else {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"environment: %zu globals/namespaces with %zu members discovered in the target".as_ptr(),
                    rt::va!(
                        vector::<DiscoveredApi, allocator<DiscoveredApi>>::size(Environment::discovered(
                            discovered.arrow()
                        )),
                        Environment::discovered_member_count(discovered.arrow())
                    ),
                );
            }
        }
    }
    let env: *const Environment =
        if !eq_unique_ptr::<Environment, default_delete<Environment>>(discovered, std::ptr::null_mut::<rt::c_void>()) {
            discovered.deref()
        } else {
            Environment::default()
        };
    if !string::empty(&raw const (*options).out_dir) && !make_directories(&raw const (*options).out_dir, &raw mut error)
    {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    rt::object!(evaluator = Evaluator::construct(options, checker, runner.get()));
    let stopwatch = Stopwatch::new();
    let mut noop: usize = 0;
    let mut mutation_time_us: usize = 0;
    let mut input: usize = 0;
    while input < vector::<ProgramPtr, allocator<ProgramPtr>>::size(&raw const programs) {
        'next: {
            Evaluator::set_input_index(evaluator, input);
            let parent =
                vector::<ProgramPtr, allocator<ProgramPtr>>::index_mut(&raw mut programs, input) as *const ProgramPtr;
            rt::scoped!(ProgramPtr, partner = ProgramPtr::new_copy(explicit_partner));
            if eq_x_const::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                ProgramPtr::assign(
                    &raw mut partner,
                    if vector::<ProgramPtr, allocator<ProgramPtr>>::size(&raw const programs) > 1 {
                        *vector::<ProgramPtr, allocator<ProgramPtr>>::index_mut(
                            &raw mut programs,
                            rt::rem(input + 1, vector::<ProgramPtr, allocator<ProgramPtr>>::size(&raw const programs)),
                        )
                    } else {
                        *parent
                    },
                );
            }
            if (*options).generator_mode {
                for g in rt::values(
                    vector::<*mut Generator, allocator<*mut Generator>>::begin_mut(&raw mut selected_generators).__i,
                    vector::<*mut Generator, allocator<*mut Generator>>::end_mut(&raw mut selected_generators).__i,
                ) {
                    let mut i: i32 = 0;
                    while i < (*options).n {
                        'next2: {
                            let mut rng = Random::new(
                                (*options)
                                    .seed
                                    .wrapping_add((i as usize).wrapping_mul(7919))
                                    .wrapping_add(Program::hash_source(string::to_string_view(Component::name(
                                        g as *const Component,
                                    ))))
                                    .wrapping_add(input.wrapping_mul(104729)),
                            );
                            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Program::copy_tree((*parent).arrow()));
                            rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
                            let sw = Stopwatch::new();
                            rt::scoped!(
                                vector<*mut Statement, allocator<*mut Statement>>,
                                out = vector::<*mut Statement, allocator<*mut Statement>>::new()
                            );
                            let mut slot = BuilderSlot::new();
                            let mut generated = false;
                            if (Generator::requirements(g)
                                & (GenRequirement::ClassSlot as u32 | GenRequirement::LiteralSlot as u32))
                                != 0
                            {
                                // A member generator: a new member of a class body or object
                                // literal of the input.
                                rt::scoped!(vector<MemberSlot, allocator<MemberSlot>>, slots = vector::<MemberSlot, allocator<MemberSlot>>::new());
                                {
                                    rt::object!(vector<MemberSlot, allocator<MemberSlot>>, range = Builder::member_slots(builder));
                                    for s in rt::each(
                                        vector::<MemberSlot, allocator<MemberSlot>>::begin_mut(range).__i,
                                        vector::<MemberSlot, allocator<MemberSlot>>::end_mut(range).__i,
                                    ) {
                                        if (*(*s).owner).is::<{ ClassBody::KIND as u8 }>()
                                            == ((Generator::requirements(g) & GenRequirement::ClassSlot as u32) != 0)
                                        {
                                            vector::<MemberSlot, allocator<MemberSlot>>::push_back_copy(
                                                &raw mut slots,
                                                *s,
                                            );
                                        }
                                    }
                                }
                                rt::scoped!(
                                    vector<*mut Node, allocator<*mut Node>>,
                                    members = vector::<*mut Node, allocator<*mut Node>>::new()
                                );
                                if !vector::<MemberSlot, allocator<MemberSlot>>::empty(&raw const slots) {
                                    let mut member_slot = *Random::pick_mut::<MemberSlot>(&raw mut rng, &raw mut slots);
                                    rt::object!(ctx = GenContext::construct(builder, generators.deref(), env));
                                    {
                                        rt::temp!(t, BuilderContext);
                                        Builder::context_at(t.p(), builder, member_slot.owner);
                                        BuilderContext::assign_move(&raw mut (*ctx).syntax, t.live());
                                    }
                                    {
                                        rt::temp!(t, vector<Variable, allocator<Variable>>);
                                        Builder::visible_at(t.p(), builder, member_slot.owner);
                                        vector::<Variable, allocator<Variable>>::assign_move(
                                            &raw mut (*ctx).visible,
                                            t.live(),
                                        );
                                    }
                                    (*ctx).member_owner = member_slot.owner;
                                    (*ctx).member_out = &raw mut members;
                                    AtomicBaseTrue::<usize>::post_inc(
                                        &raw mut (*Component::stats_mut(g as *mut Component)).invocations.base,
                                        0,
                                    );
                                    if FnGenerator::generate(g as *mut FnGenerator, ctx, &raw mut out)
                                        && !vector::<*mut Node, allocator<*mut Node>>::empty(&raw const members)
                                    {
                                        AtomicBaseTrue::<usize>::post_inc(
                                            &raw mut (*Component::stats_mut(g as *mut Component)).produced.base,
                                            0,
                                        );
                                        for member in rt::values(
                                            vector::<*mut Node, allocator<*mut Node>>::begin_mut(&raw mut members).__i,
                                            vector::<*mut Node, allocator<*mut Node>>::end_mut(&raw mut members).__i,
                                        ) {
                                            Builder::insert_member(builder, &raw const member_slot, member);
                                            member_slot.index = member_slot.index.wrapping_add(1);
                                        }
                                        generated = true;
                                    }
                                }
                                mutation_time_us = mutation_time_us.wrapping_add(Stopwatch::elapsed_us(&raw const sw));
                                if !generated {
                                    noop = noop.wrapping_add(1);
                                    break 'next2;
                                }
                                {
                                    let mut t = rt::room!(PrintOptions);
                                    rt::temp!(t_2, string);
                                    rt::temp!(t_3, string);
                                    Evaluator::evaluate(
                                        evaluator,
                                        g as *mut Component,
                                        Component::name(g as *const Component),
                                        i,
                                        {
                                            print(t_2.p(), Tree::root(tree.arrow()) as *const Node, {
                                                t = PrintOptions::new();
                                                &raw const t
                                            });
                                            t_2.live()
                                        },
                                        {
                                            string_printf(
                                                t_3.p(),
                                                c"%zu members".as_ptr(),
                                                rt::va!(vector::<*mut Node, allocator<*mut Node>>::size(
                                                    &raw const members
                                                )),
                                            );
                                            t_3.live()
                                        },
                                    );
                                }
                                break 'next2;
                            }
                            let mut attempt: i32 = 0;
                            'outer: while attempt < 10 && !generated {
                                'next3: {
                                    slot = Builder::random_insertion_slot(builder);
                                    if !BuilderSlot::valid(&raw const slot) {
                                        break 'outer;
                                    }
                                    rt::object!(
                                        GenContext,
                                        ctx = make_gen_context(builder, &raw const slot, generators.deref(), env)
                                    );
                                    if !Generator::applicable(g, ctx) {
                                        break 'next3;
                                    }
                                    (*ctx).out = &raw mut out;
                                    AtomicBaseTrue::<usize>::post_inc(
                                        &raw mut (*Component::stats_mut(g as *mut Component)).invocations.base,
                                        0,
                                    );
                                    if FnGenerator::generate(g as *mut FnGenerator, ctx, &raw mut out)
                                        && !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const out)
                                    {
                                        AtomicBaseTrue::<usize>::post_inc(
                                            &raw mut (*Component::stats_mut(g as *mut Component)).produced.base,
                                            0,
                                        );
                                        generated = true;
                                    } else {
                                        vector::<*mut Statement, allocator<*mut Statement>>::clear(&raw mut out);
                                    }
                                }
                                attempt += 1;
                            }
                            mutation_time_us = mutation_time_us.wrapping_add(Stopwatch::elapsed_us(&raw const sw));
                            if !generated {
                                noop = noop.wrapping_add(1);
                                break 'next2;
                            }
                            Builder::insert_all(builder, &raw const slot, &raw const out);
                            rt::object!(
                                string,
                                source = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new())
                            );
                            {
                                rt::temp!(t, string);
                                Evaluator::evaluate(
                                    evaluator,
                                    g as *mut Component,
                                    Component::name(g as *const Component),
                                    i,
                                    source,
                                    {
                                        string_printf(
                                            t.p(),
                                            c"%zu statements".as_ptr(),
                                            rt::va!(vector::<*mut Statement, allocator<*mut Statement>>::size(
                                                &raw const out
                                            )),
                                        );
                                        t.live()
                                    },
                                );
                            }
                        }
                        i += 1;
                    }
                }
                break 'next;
            }
            for m in rt::values(
                vector::<*mut Mutator, allocator<*mut Mutator>>::begin_mut(&raw mut selected_mutators).__i,
                vector::<*mut Mutator, allocator<*mut Mutator>>::end_mut(&raw mut selected_mutators).__i,
            ) {
                let mut i: i32 = 0;
                while i < (*options).n {
                    'next2: {
                        let mut rng = Random::new(
                            (*options)
                                .seed
                                .wrapping_add((i as usize).wrapping_mul(7919))
                                .wrapping_add(Program::hash_source(string::to_string_view(Component::name(
                                    m as *const Component,
                                ))))
                                .wrapping_add(input.wrapping_mul(104729)),
                        );
                        let sw = Stopwatch::new();
                        rt::scoped!(string, detail = string::new());
                        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(m, (*parent).deref(), &raw const partner, &raw mut rng, env, generators.deref(), (*options).rounds, &raw mut detail, std::ptr::null_mut::<vector<ExploreProbe, allocator<ExploreProbe>>>()));
                        mutation_time_us = mutation_time_us.wrapping_add(Stopwatch::elapsed_us(&raw const sw));
                        if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                            noop = noop.wrapping_add(1);
                            break 'next2;
                        }
                        rt::object!(
                            string,
                            source = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new())
                        );
                        Evaluator::evaluate(
                            evaluator,
                            m as *mut Component,
                            Component::name(m as *const Component),
                            i,
                            source,
                            &raw const detail,
                        );
                    }
                    i += 1;
                }
            }
        }
        input += 1;
    }
    // Summary.
    rt::scoped!(
        vector<*const Component, allocator<*const Component>>,
        components = vector::<*const Component, allocator<*const Component>>::new()
    );
    if (*options).generator_mode {
        for g in rt::values(
            vector::<*mut Generator, allocator<*mut Generator>>::begin_mut(&raw mut selected_generators).__i,
            vector::<*mut Generator, allocator<*mut Generator>>::end_mut(&raw mut selected_generators).__i,
        ) {
            vector::<*const Component, allocator<*const Component>>::push_back_move(
                &raw mut components,
                g as *const Component,
            );
        }
    } else {
        for m in rt::values(
            vector::<*mut Mutator, allocator<*mut Mutator>>::begin_mut(&raw mut selected_mutators).__i,
            vector::<*mut Mutator, allocator<*mut Mutator>>::end_mut(&raw mut selected_mutators).__i,
        ) {
            vector::<*const Component, allocator<*const Component>>::push_back_move(
                &raw mut components,
                m as *const Component,
            );
        }
    }
    rt::object!(
        string,
        table = format_stats_table(
            if (*options).generator_mode { string_view::of(c"generators") } else { string_view::of(c"mutators") },
            &raw const components
        )
    );
    fputs(string::c_str(table), *stdout.p());
    if !(*options).generator_mode {
        rt::local!(gtable, string);
        {
            rt::temp!(t, vector<*const Component, allocator<*const Component>>);
            format_stats_table(gtable, string_view::of(c"generators (used by mutators)"), {
                GeneratorSet::components(t.p(), generators.arrow());
                t.live()
            });
        }
        let _gtable = rt::guard(gtable);
        fputs(string::c_str(gtable), *stdout.p());
    }
    let total = Evaluator::total(evaluator);
    let valid = total.wrapping_sub(Evaluator::invalid(evaluator));
    rt::printf(
        c"summary: %llu produced, %llu no-op, %llu V8-accepted (%.1f%%)".as_ptr(),
        rt::va!(
            total as u64,
            noop as u64,
            valid as u64,
            if total != 0 { 100.0 * valid as f64 / total as f64 } else { 0.0f64 }
        ),
    );
    if !eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>()) {
        rt::printf(
            c", %llu executed, %llu succeeded (%.1f%%), %llu crashed".as_ptr(),
            rt::va!(
                Evaluator::executed(evaluator) as u64,
                Evaluator::succeeded(evaluator) as u64,
                if Evaluator::executed(evaluator) != 0 {
                    100.0 * Evaluator::succeeded(evaluator) as f64 / Evaluator::executed(evaluator) as f64
                } else {
                    0.0f64
                },
                Evaluator::crashed(evaluator) as u64
            ),
        );
    }
    rt::printf(
        c"; mutation time %.1f ms total (%.2f ms/sample), wall %.1f s\n".as_ptr(),
        rt::va!(
            mutation_time_us as f64 / 1000.0,
            if total.wrapping_add(noop) != 0 {
                mutation_time_us as f64 / 1000.0 / total.wrapping_add(noop) as f64
            } else {
                0.0f64
            },
            Stopwatch::elapsed_seconds(&raw const stopwatch)
        ),
    );
    if (*options).audit && Evaluator::print_audit(evaluator) > 0 {
        return EXIT_FAILURE;
    }
    EXIT_OK
}

pub unsafe fn run(flags: *const Flags) -> i32 {
    run_bench(flags, /* audit= */ false)
}

pub unsafe fn run_audit(flags: *const Flags) -> i32 {
    run_bench(flags, /* audit= */ true)
}

pub static MUTATE_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"mutate".as_ptr(),
    summary: c"apply mutators/generators to a program and measure validity".as_ptr(),
    usage: USAGE.p() as *const i8,
    run: Some(run),
});

pub static AUDIT_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"audit".as_ptr(),
    summary: c"overfitting check: crash signatures per generator, against a threshold".as_ptr(),
    usage: AUDIT_USAGE.p() as *const i8,
    run: Some(run_audit),
});
