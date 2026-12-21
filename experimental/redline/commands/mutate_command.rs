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
use crate::experimental::redline::core_::environment::Environment;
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
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::algorithm::max_element_with_comp;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{MapStringMapUsize, MapUsizeString, ne_tree_const_iterator};
use crate::lib::memory::{ProgramPtr, allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, unique_ptr};
use crate::lib::string::{add_string, add_string_copy, add_string_string_copy, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairString, vector};
use rt::{Place as _, Ptr, Text as _};

// "redline mutate": applies mutators or generators to a program and measures
// how often the result is accepted by V8's parser and, optionally, how it
// behaves when executed. This is the black-box test bench for every
// mutator/generator and the way to look at what they produce.
//
// "redline audit" is the same bench in one fixed mode: every generator from
// an empty program, run in the target, crashes counted per signature.

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"mutate".as_ptr()));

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
    pub unsafe fn construct(&self) {
        self.m().files = vector::<string, allocator<string>>::new();
        self.m().source = string::new();
        self.m().generate = false;
        self.m().mutators = vector::<string, allocator<string>>::new();
        self.m().generators = vector::<string, allocator<string>>::new();
        self.m().generator_mode = false;
        self.m().n = 20;
        self.m().rounds = 1;
        self.m().seed = 1;
        self.m().partner = string::new();
        self.m().print = false;
        self.m().print_invalid = false;
        self.m().print_failed = false;
        self.m().out_dir = string::new();
        self.m().run = false;
        self.m().list = false;
        self.m().quiet = false;
        self.m().introspect = true;
        self.m().v8_flags = string::new();
        self.m().prelude = string::new();
        self.m().audit = false;
        self.m().threshold = 0.5;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.prelude.destroy();
        self.v8_flags.destroy();
        self.out_dir.destroy();
        self.partner.destroy();
        self.generators.destroy_2();
        self.mutators.destroy_2();
        self.source.destroy();
        self.files.destroy_2();
    }
}

impl rt::Destroy for Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut Options) { Options::destroy(&*this) }
}

pub unsafe fn parse_options(flags: Ptr<Flags>, o: Ptr<Options>, audit: bool) -> bool {
    o.files.assign_value_vector(flags.positional());
    {
        let a = string_view::of(c"source");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        o.source.assign_move(t_2);
    }
    o.m().generate = flags.get_bool(string_view::of(c"generate"), false);
    if flags.has(string_view::of(c"generator")) {
        o.m().generator_mode = true;
        rt::object!(
            string,
            g = flags.get_string(
                string_view::of(c"generator"),
                Ptr::to(&mut rt::scoped(string::with_value(c"all".p(), rt::zeroed!(allocator<i8>))).0)
            )
        );
        if !eq_str(g, c"all".p()) {
            rt::object!(vector<string, allocator<string>>, t = flags.get_list(string_view::of(c"generator"), b',' as i8));
            o.generators.assign_move_move(t);
        }
    }
    rt::object!(
        string,
        m = flags.get_string(
            string_view::of(c"mutator"),
            Ptr::to(&mut rt::scoped(string::with_value(c"all".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    if !eq_str(m, c"all".p()) {
        rt::object!(vector<string, allocator<string>>, t = flags.get_list(string_view::of(c"mutator"), b',' as i8));
        o.mutators.assign_move_move(t);
    }
    o.m().n = flags.get_int(string_view::of(c"n"), if audit { 400i32 } else { 20i32 } as isize) as i32;
    o.m().rounds = flags.get_int(string_view::of(c"rounds"), 1) as i32;
    o.m().seed = flags.get_int(string_view::of(c"seed"), 1) as usize;
    {
        let a = string_view::of(c"partner");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        o.partner.assign_move(t_2);
    }
    o.m().print = flags.get_bool(string_view::of(c"print"), false);
    o.m().print_invalid = flags.get_bool(string_view::of(c"print-invalid"), false);
    o.m().print_failed = flags.get_bool(string_view::of(c"print-failed"), false);
    {
        let a = string_view::of(c"out-dir");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        o.out_dir.assign_move(t_2);
    }
    o.m().run = flags.get_bool(string_view::of(c"run"), false);
    o.m().list = flags.get_bool(string_view::of(c"list"), false);
    o.m().quiet = flags.get_bool(string_view::of(c"quiet"), false);
    o.m().introspect = flags.get_bool(string_view::of(c"introspect"), true);
    {
        let a = string_view::of(c"v8-flags");
        rt::scoped!(
            string,
            t = string::with_value(
                c"--allow-natives-syntax --js-staging --js-decorators".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        o.v8_flags.assign_move(t_2);
    }
    rt::object!(
        string,
        prelude = flags.get_string(
            string_view::of(c"prelude"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    if prelude.empty() {
        o.prelude.assign_move(Ptr::to(
            &mut rt::scoped(string::with_string_view(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        ));
    } else if !eq_str(prelude, c"none".p()) {
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(prelude, o.prelude.p(), error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return false;
        }
    }
    if flags.has(string_view::of(c"tunable")) {
        rt::scoped!(string, error = string::new());
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            !TunableRegistry::instance().set_from_list(
                ({
                    let a = string_view::of(c"tunable");
                    *t.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                    flags.get_string(t_2.p(), a, t.live());
                    t_2.live()
                })
                .to_basic_string_view(),
                error.p(),
            )
        } {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return false;
        }
    }
    if audit {
        o.m().audit = true;
        o.m().generate = true;
        o.m().generator_mode = true;
        o.m().run = true;
        o.m().threshold = flags.get_double(string_view::of(c"threshold"), o.threshold);
    }
    true
}

pub unsafe fn print_program(title: Ptr<i8>, source: Ptr<string>) {
    rt::printf(c"----- %s -----\n".p(), rt::va!(title));
    fwrite(source.data().raw() as *const rt::c_void, 1, source.size(), (*stdout.p()).raw());
    if source.empty() || *source.back() as u8 != b'\n' {
        fputc(b'\n' as i32, (*stdout.p()).raw());
    }
}

pub unsafe fn first_line(ret: Ptr<string>, s: Ptr<string>) {
    let nl = s.find_2(b'\n' as i8, 0);
    if nl == usize::MAX {
        *ret.m() = string::new_copy(s);
    } else {
        s.substr(ret, 0, nl);
    }
    let _line = rt::guard(ret);
    if ret.size() > 100 {
        rt::object!(string, t = ret.substr(0, 97));
        rt::object!(string, t_2 = add_string(t, c"...".p()));
        ret.assign_move(t_2);
    }
    core::mem::forget(_line);
}

/// Shared evaluation of one produced program: syntax oracle, optional
/// execution, printing and statistics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evaluator {
    pub options: Ptr<Options>,
    pub checker: Ptr<SyntaxChecker>,
    pub runner: Ptr<ScriptRunner>,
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
    pub unsafe fn destroy(&self) {
        self.crashes.destroy();
        self.samples.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, options: Ptr<Options>, checker: Ptr<SyntaxChecker>, runner: Ptr<ScriptRunner>) {
        self.m().options = options;
        self.m().checker = checker;
        self.m().runner = runner;
        self.m().input_index = 0;
        self.m().total = 0;
        self.m().invalid = 0;
        self.m().executed = 0;
        self.m().succeeded = 0;
        self.m().crashed = 0;
        self.samples.construct();
        self.crashes.construct();
    }

    #[inline]
    pub unsafe fn evaluate(
        &self,
        component: Ptr<Component>,
        name: Ptr<string>,
        index: i32,
        source: Ptr<string>,
        detail: Ptr<string>,
    ) {
        let stats = component.stats_mut();
        rt::object!(string, title = string_printf(c"%s #%d: %s".p(), rt::va!(name.c_str(), index, detail.c_str())));
        let p = self.samples.index_copy(name);
        *p.m() = (*p).wrapping_add(1);
        if !self.options.out_dir.empty() {
            rt::object!(
                string,
                path = string_printf(
                    c"%s/%s-%zu-%d.js".p(),
                    rt::va!(self.options.out_dir.c_str(), name.c_str(), self.input_index, index)
                )
            );
            rt::scoped!(string, error = string::new());
            if !write_string_to_file(path, source.to_basic_string_view(), error.p()) {
                redline_warn!(*LOG.p(), c"%s".p(), error.c_str());
            }
        }
        rt::scoped!(string, message = string::new());
        let accepted = self.checker.accepts(source.to_basic_string_view(), message.p());
        self.m().total = self.total.wrapping_add(1);
        if !accepted {
            stats.invalid.post_inc(0);
            self.m().invalid = self.invalid.wrapping_add(1);
            if self.options.print_invalid || self.options.print {
                print_program(title.c_str(), source);
                rt::printf(c"REJECTED: %s\n".p(), rt::va!(message.c_str()));
            }
            return;
        }
        if self.options.print {
            print_program(title.c_str(), source);
        }
        if self.runner.is_null() {
            return;
        }
        rt::scoped!(ScriptRunnerResult, result = ScriptRunnerResult::new());
        rt::scoped!(string, error = string::new());
        // The prelude is an execution-time detail (test harness shims); it is
        // never part of the program itself, so it is not printed or saved.
        let mut exec_source = rt::room!(string);
        if self.options.prelude.empty() {
            exec_source = string::new_copy(source);
        } else {
            rt::object!(string, t = add_string_copy(self.options.prelude.p(), c"\n".p()));
            add_string_string_copy(exec_source.p(), t, source);
        }
        let _exec_source = rt::guard(exec_source.p());
        if !self.runner.run(exec_source.to_basic_string_view(), result.p(), error.p()) {
            redline_warn!(*LOG.p(), c"execution failed: %s".p(), error.c_str());
            return;
        }
        stats.executed.post_inc(0);
        stats.time_us.add_assign(result.execution.exec_time_us);
        self.m().executed = self.executed.wrapping_add(1);
        match result.execution.outcome {
            Outcome::Succeeded => {
                stats.succeeded.post_inc(0);
                self.m().succeeded = self.succeeded.wrapping_add(1);
            }
            Outcome::Failed => {
                stats.failed.post_inc(0);
                if self.options.print_failed {
                    if !self.options.print {
                        print_program(title.c_str(), source);
                    }
                    let exit_code = result.execution.exit_code;
                    rt::object!(
                        string,
                        t = first_line(if result.execution.stderr_output.empty() {
                            result.execution.stdout_output.p()
                        } else {
                            result.execution.stderr_output.p()
                        })
                    );
                    rt::printf(c"FAILED (exit %d): %s\n".p(), rt::va!(exit_code, t.c_str()));
                }
            }
            Outcome::TimedOut => {
                stats.timed_out.post_inc(0);
                if self.options.print_failed && !self.options.print {
                    print_program(title.c_str(), source);
                }
                if self.options.print_failed {
                    rt::printf(c"TIMED OUT\n".p(), rt::va!());
                }
            }
            Outcome::Crashed => 'switch: {
                stats.crashed.post_inc(0);
                self.m().crashed = self.crashed.wrapping_add(1);
                if self.options.audit {
                    rt::scoped!(
                        string,
                        signature = {
                            rt::object!(t = CrashSignature::from_execution(result.execution.p()));
                            string::new_move(t.text.p())
                        }
                    );
                    let p_2 = self.crashes.index_copy(name).index_copy(signature.p());
                    *p_2.m() = (*p_2).wrapping_add(1);
                    if !self.options.quiet {
                        rt::printf(c"CRASH %s: %s\n".p(), rt::va!(title.c_str(), signature.c_str()));
                    }
                    break 'switch;
                }
                print_program(title.c_str(), source);
                rt::printf(c"CRASHED (signal %d)\n".p(), rt::va!(result.execution.signal));
            }
        }
        if !result.new_edges.empty() {
            stats.interesting.post_inc(0);
        }
    }

    #[inline]
    pub unsafe fn total(&self) -> usize { self.total }

    #[inline]
    pub unsafe fn invalid(&self) -> usize { self.invalid }

    #[inline]
    pub unsafe fn executed(&self) -> usize { self.executed }

    #[inline]
    pub unsafe fn succeeded(&self) -> usize { self.succeeded }

    #[inline]
    pub unsafe fn crashed(&self) -> usize { self.crashed }

    /// The index of the input program being processed (part of --out-dir names).
    #[inline]
    pub unsafe fn set_input_index(&self, index: usize) { self.m().input_index = index; }

    /// redline audit: one line per generator that crashed, the generator's
    /// largest share of one signature, and the verdict. Returns the number of
    /// generators above the threshold.
    #[inline]
    pub unsafe fn print_audit(&self) -> i32 {
        rt::printf(
            c"\naudit: largest share of one crash signature per generator (threshold %.2f%%)\n".p(),
            rt::va!(self.options.threshold),
        );
        let mut failing: i32 = 0;
        let begin = self.crashes.begin();
        let end = self.crashes.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let name = parts.first.p();
            let signatures = parts.second.p();
            let top = max_element_with_comp(signatures.begin(), signatures.end(), PrintAuditClosure { _empty: 0 });
            let samples = *self.samples.at_string(name);
            let share: f64 = 100.0 * top.arrow().second as f64 / samples as f64;
            let over = share > self.options.threshold;
            failing = failing.wrapping_add(if over { 1 } else { 0 });
            rt::printf(
                c"  %s %-26s %4llu of %4llu (%5.2f%%)  %s\n".p(),
                rt::va!(
                    (if over { Ptr::new(rt::literal(b"FAIL\0")) } else { Ptr::new(rt::literal(b"ok  \0")) })
                        .cast::<i8>(),
                    name.c_str(),
                    top.arrow().second as u64,
                    samples as u64,
                    share,
                    top.arrow().first.c_str()
                ),
            );
            begin.inc();
        }
        rt::printf(
            c"audit: %zu of %zu generators crashed, %d above the threshold\n".p(),
            rt::va!(self.crashes.size(), self.samples.size(), failing),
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
    pub unsafe fn call(&self, a: Ptr<pair<string, usize>>, b: Ptr<pair<string, usize>>) -> bool { a.second < b.second }
}

impl rt::Destroy for Evaluator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Evaluator) { Evaluator::destroy(&*this) }
}

pub unsafe fn run_bench(flags: Ptr<Flags>, audit: bool) -> i32 {
    rt::object!(options = Options::construct());
    if !parse_options(flags, options, audit) {
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<MutatorSet, default_delete<MutatorSet>>, mutators = MutatorSet::create_default());
    rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
    if options.list {
        rt::printf(c"mutators:\n".p(), rt::va!());
        let range = mutators.all();
        for m in rt::each(range.begin().__i, range.end().__i) {
            rt::printf(
                c"  %-14s w=%-4g %s%s\n".p(),
                rt::va!(
                    m.name().c_str(),
                    m.weight(),
                    rt::scoped(string::with_string_view(m.description(), rt::zeroed!(allocator<i8>))).0.c_str(),
                    if m.needs_partner() { c" [needs partner]".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }
                ),
            );
        }
        rt::printf(c"generators:\n".p(), rt::va!());
        let range_2 = generators.all();
        for g in rt::each(range_2.begin().__i, range_2.end().__i) {
            rt::printf(
                c"  %-18s w=%-4g %s\n".p(),
                rt::va!(
                    g.name().c_str(),
                    g.weight(),
                    rt::scoped(string::with_string_view(g.description(), rt::zeroed!(allocator<i8>))).0.c_str()
                ),
            );
        }
        return EXIT_OK;
    }
    // Inputs.
    rt::scoped!(VectorStringPairString, inputs = VectorStringPairString::new()); // name, source
    if options.generate {
        inputs.emplace_back_with_2_args::<Ptr<[i8; 6]>, Ptr<[i8; 1]>, Ptr<[i8; 6]>, Ptr<[i8; 1]>>(
            Ptr::new(rt::literal(b"empty\0")),
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
        );
    } else if flags.has(string_view::of(c"source")) {
        inputs.emplace_back_with_2_args::<Ptr<[i8; 9]>, Ptr<string>, Ptr<[i8; 9]>, _>(
            Ptr::new(rt::literal(b"<source>\0")),
            options.source.p(),
        );
    } else {
        for path in rt::each(options.files.begin_mut().__i, options.files.end_mut().__i) {
            rt::scoped!(string, source = string::new());
            rt::scoped!(string, error = string::new());
            if !read_file_to_string(path, source.p(), error.p()) {
                redline_error!(*LOG.p(), c"%s".p(), error.c_str());
                return EXIT_FAILURE;
            }
            inputs.emplace_back_with_2_args::<Ptr<string>, Ptr<string>, _, _>(path, source.p());
        }
    }
    if inputs.empty() {
        fputs(USAGE.p().raw() as *const i8, (*stderr.p()).raw());
        return EXIT_USAGE;
    }
    rt::scoped!(vector<ProgramPtr, allocator<ProgramPtr>>, programs = vector::<ProgramPtr, allocator<ProgramPtr>>::new());
    let begin = inputs.begin_mut();
    let end = inputs.end_mut();
    while !eq_wrap_iter(begin, end) {
        {
            let parts = begin.deref();
            let name = parts.first.p();
            let mut source = parts.second.p();
            rt::scoped!(string, error = string::new());
            rt::scoped!(Lineage, lineage = Lineage::new());
            lineage.origin.assign_str_2(c"import".p());
            lineage.detail.assign_str_str_2(name);
            rt::scoped!(
                ProgramPtr,
                program = ProgramPtr::from_shared_ptr_2(Ptr::to(
                    &mut rt::scoped(Program::parse(
                        source.to_basic_string_view(),
                        Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
                        error.p()
                    ))
                    .0
                ))
            );
            if eq_value_ptrrtcvoid(program, Ptr::null()) {
                log(LogLevel::Error, *LOG.p(), c"%s: %s".p(), rt::va!(name.c_str(), error.c_str()));
                return EXIT_FAILURE;
            }
            programs.push_back_copy_7(program.p());
        }
        begin.inc();
    }
    rt::scoped!(ProgramPtr, explicit_partner = ProgramPtr::new());
    if !options.partner.empty() {
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(options.partner.p(), source.p(), error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return EXIT_FAILURE;
        }
        rt::scoped!(Lineage, lineage = Lineage::new());
        lineage.origin.assign_str_2(c"import".p());
        lineage.detail.assign_str_str_2(options.partner.p());
        explicit_partner.assign_shared_ptr(Ptr::to(
            &mut rt::scoped(Program::parse(
                source.to_basic_string_view(),
                Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
                error.p(),
            ))
            .0,
        ));
        if eq_value_ptrrtcvoid(explicit_partner, Ptr::null()) {
            log(LogLevel::Error, *LOG.p(), c"%s: %s".p(), rt::va!(options.partner.c_str(), error.c_str()));
            return EXIT_FAILURE;
        }
    }
    // Selection.
    rt::scoped!(
        vector<Ptr<Mutator>, allocator<Ptr<Mutator>>>,
        selected_mutators = vector::<Ptr<Mutator>, allocator<Ptr<Mutator>>>::new()
    );
    rt::scoped!(
        vector<Ptr<Generator>, allocator<Ptr<Generator>>>,
        selected_generators = vector::<Ptr<Generator>, allocator<Ptr<Generator>>>::new()
    );
    if options.generator_mode {
        if options.generators.empty() {
            let range = generators.all();
            for g in rt::each(range.begin().__i, range.end().__i) {
                selected_generators.push_back_move(g.get());
            }
        } else {
            for name in rt::each(options.generators.begin_mut().__i, options.generators.end_mut().__i) {
                let g = generators.find(name.to_basic_string_view());
                if g.is_null() {
                    redline_error!(*LOG.p(), c"unknown generator '%s' (see --list)".p(), name.c_str());
                    return EXIT_USAGE;
                }
                selected_generators.push_back_copy(g);
            }
        }
    } else if options.mutators.empty() {
        let range = mutators.all();
        for m in rt::each(range.begin().__i, range.end().__i) {
            selected_mutators.push_back_move(m.get());
        }
    } else {
        for name in rt::each(options.mutators.begin_mut().__i, options.mutators.end_mut().__i) {
            let m = mutators.find(name.to_basic_string_view());
            if m.is_null() {
                redline_error!(*LOG.p(), c"unknown mutator '%s' (see --list)".p(), name.c_str());
                return EXIT_USAGE;
            }
            selected_mutators.push_back_copy(m);
        }
    }
    // Oracle and target.
    rt::scoped!(string, error = string::new());
    if !initialize_v8(options.v8_flags.p(), error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    rt::object!(checker = SyntaxChecker::construct());
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::new());
    rt::scoped!(unique_ptr<Environment, default_delete<Environment>>, discovered = unique_ptr::<Environment, default_delete<Environment>>::new());
    if options.run {
        rt::object!(target = TargetOptions::construct());
        if !TargetOptions::from_flags(flags, target, error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return EXIT_USAGE;
        }
        runner.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ScriptRunner::create(target, 0, error.p())).0));
        if eq_unique_ptr(runner, Ptr::null()) || !runner.initialize(error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return EXIT_FAILURE;
        }
        // Like a fuzzing session: ask the target what it offers, so that the
        // generators using the discovered API produce the same code here.
        if options.introspect {
            rt::scoped!(Execution, execution = Execution::new());
            let timeout_us: usize = {
                rt::temp!(t, FuzzConfig);
                *t.p().m() = rt::zeroed!(FuzzConfig);
                t.p().construct();
                rt::f64_to_usize(t.live().introspect_timeout_ms * 1000.0)
            };
            if runner.run_without_evaluation(Environment::introspection_script(), timeout_us, execution.p(), error.p())
                && execution.succeeded()
            {
                discovered.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Environment::with_discovered(execution.fuzzout.p(), error.p())).0,
                ));
            }
            if eq_unique_ptr(discovered, Ptr::null()) {
                redline_warn!(
                    *LOG.p(),
                    c"environment introspection failed (%s); using the built-in model".p(),
                    error.c_str()
                );
            } else {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"environment: %zu globals/namespaces with %zu members discovered in the target".p(),
                    rt::va!(discovered.discovered().size(), discovered.discovered_member_count()),
                );
            }
        }
    }
    let env: Ptr<Environment> =
        if !eq_unique_ptr(discovered, Ptr::null()) { discovered.deref() } else { Environment::default() };
    if !options.out_dir.empty() && !make_directories(options.out_dir.p(), error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    rt::object!(evaluator = Evaluator::construct(options, checker, runner.get()));
    let stopwatch = Stopwatch::new();
    let mut noop: usize = 0;
    let mut mutation_time_us: usize = 0;
    let mut input: usize = 0;
    while input < programs.size() {
        'next: {
            evaluator.set_input_index(input);
            let parent = programs.index_mut(input);
            rt::scoped!(ProgramPtr, partner = ProgramPtr::new_copy(explicit_partner));
            if eq_value_ptrrtcvoid(partner, Ptr::null()) {
                partner.assign(if programs.size() > 1 {
                    *programs.index_mut(rt::rem(input + 1, programs.size()))
                } else {
                    *parent
                });
            }
            if options.generator_mode {
                for g in rt::values(selected_generators.begin_mut().__i, selected_generators.end_mut().__i) {
                    let mut i: i32 = 0;
                    while i < options.n {
                        'next2: {
                            let mut rng = Random::new(
                                options
                                    .seed
                                    .wrapping_add((i as usize).wrapping_mul(7919))
                                    .wrapping_add(Program::hash_source(g.name().to_basic_string_view()))
                                    .wrapping_add(input.wrapping_mul(104729)),
                            );
                            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = parent.arrow().copy_tree());
                            rt::object!(builder = Builder::construct(tree.get(), rng.p()));
                            let sw = Stopwatch::new();
                            rt::scoped!(
                                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                                out = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
                            );
                            let mut slot = BuilderSlot::new();
                            let mut generated = false;
                            if (g.requirements()
                                & (GenRequirement::ClassSlot as u32 | GenRequirement::LiteralSlot as u32))
                                != 0
                            {
                                // A member generator: a new member of a class body or object
                                // literal of the input.
                                rt::scoped!(vector<MemberSlot, allocator<MemberSlot>>, slots = vector::<MemberSlot, allocator<MemberSlot>>::new());
                                {
                                    rt::object!(vector<MemberSlot, allocator<MemberSlot>>, range = builder.member_slots());
                                    for s in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                                        if s.owner.is::<{ ClassBody::KIND as u8 }>()
                                            == ((g.requirements() & GenRequirement::ClassSlot as u32) != 0)
                                        {
                                            slots.push_back_copy(*s);
                                        }
                                    }
                                }
                                rt::scoped!(
                                    vector<Ptr<Node>, allocator<Ptr<Node>>>,
                                    members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
                                );
                                if !slots.empty() {
                                    let mut member_slot = *rng.pick_mut(slots.p());
                                    rt::object!(ctx = GenContext::construct(builder, generators.deref(), env));
                                    {
                                        rt::object!(BuilderContext, t = builder.context_at(member_slot.owner));
                                        ctx.syntax.assign_move(t);
                                    }
                                    {
                                        rt::object!(vector<Variable, allocator<Variable>>, t = builder.visible_at(member_slot.owner));
                                        ctx.visible.assign_move(t);
                                    }
                                    ctx.m().member_owner = member_slot.owner;
                                    ctx.m().member_out = members.p();
                                    g.stats_mut().invocations.post_inc(0);
                                    if g.cast::<FnGenerator>().generate(ctx, out.p()) && !members.empty() {
                                        g.stats_mut().produced.post_inc(0);
                                        for member in rt::values(members.begin_mut().__i, members.end_mut().__i) {
                                            builder.insert_member(member_slot.p(), member);
                                            member_slot.index = member_slot.index.wrapping_add(1);
                                        }
                                        generated = true;
                                    }
                                }
                                mutation_time_us = mutation_time_us.wrapping_add(sw.elapsed_us());
                                if !generated {
                                    noop = noop.wrapping_add(1);
                                    break 'next2;
                                }
                                {
                                    let mut t = rt::room!(PrintOptions);
                                    let a = g.name();
                                    rt::object!(
                                        string,
                                        t_2 = print(tree.root().cast(), {
                                            t = PrintOptions::new();
                                            t.p()
                                        })
                                    );
                                    rt::object!(
                                        string,
                                        t_3 = string_printf(c"%zu members".p(), rt::va!(members.size()))
                                    );
                                    evaluator.evaluate(g.cast(), a, i, t_2, t_3);
                                }
                                break 'next2;
                            }
                            let mut attempt: i32 = 0;
                            'outer: while attempt < 10 && !generated {
                                'next3: {
                                    slot = builder.random_insertion_slot();
                                    if !slot.valid() {
                                        break 'outer;
                                    }
                                    rt::object!(
                                        GenContext,
                                        ctx = make_gen_context(builder, slot.p(), generators.deref(), env)
                                    );
                                    if !g.applicable(ctx) {
                                        break 'next3;
                                    }
                                    ctx.m().out = out.p();
                                    g.stats_mut().invocations.post_inc(0);
                                    if g.cast::<FnGenerator>().generate(ctx, out.p()) && !out.empty() {
                                        g.stats_mut().produced.post_inc(0);
                                        generated = true;
                                    } else {
                                        out.clear();
                                    }
                                }
                                attempt += 1;
                            }
                            mutation_time_us = mutation_time_us.wrapping_add(sw.elapsed_us());
                            if !generated {
                                noop = noop.wrapping_add(1);
                                break 'next2;
                            }
                            builder.insert_all(slot.p(), out.p());
                            rt::object!(string, source = print(tree.root().cast(), Ptr::to(&mut PrintOptions::new())));
                            let a = g.name();
                            let source_2 = source;
                            rt::object!(string, t = string_printf(c"%zu statements".p(), rt::va!(out.size())));
                            evaluator.evaluate(g.cast(), a, i, source_2, t);
                        }
                        i += 1;
                    }
                }
                break 'next;
            }
            for m in rt::values(selected_mutators.begin_mut().__i, selected_mutators.end_mut().__i) {
                let mut i: i32 = 0;
                while i < options.n {
                    'next2: {
                        let mut rng = Random::new(
                            options
                                .seed
                                .wrapping_add((i as usize).wrapping_mul(7919))
                                .wrapping_add(Program::hash_source(m.name().to_basic_string_view()))
                                .wrapping_add(input.wrapping_mul(104729)),
                        );
                        let sw = Stopwatch::new();
                        rt::scoped!(string, detail = string::new());
                        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(m, (*parent).deref(), partner.p(), rng.p(), env, generators.deref(), options.rounds, detail.p(), Ptr::null()));
                        mutation_time_us = mutation_time_us.wrapping_add(sw.elapsed_us());
                        if eq_unique_ptr(tree, Ptr::null()) {
                            noop = noop.wrapping_add(1);
                            break 'next2;
                        }
                        rt::object!(string, source = print(tree.root().cast(), Ptr::to(&mut PrintOptions::new())));
                        evaluator.evaluate(m.cast(), m.name(), i, source, detail.p());
                    }
                    i += 1;
                }
            }
        }
        input += 1;
    }
    // Summary.
    rt::scoped!(
        vector<Ptr<Component>, allocator<Ptr<Component>>>,
        components = vector::<Ptr<Component>, allocator<Ptr<Component>>>::new()
    );
    if options.generator_mode {
        for g in rt::values(selected_generators.begin_mut().__i, selected_generators.end_mut().__i) {
            components.push_back_move(g.cast());
        }
    } else {
        for m in rt::values(selected_mutators.begin_mut().__i, selected_mutators.end_mut().__i) {
            components.push_back_move(m.cast());
        }
    }
    rt::object!(
        string,
        table = format_stats_table(
            if options.generator_mode { string_view::of(c"generators") } else { string_view::of(c"mutators") },
            components.p()
        )
    );
    fputs(table.c_str().raw(), (*stdout.p()).raw());
    if !options.generator_mode {
        rt::local!(gtable, string);
        {
            let a = string_view::of(c"generators (used by mutators)");
            rt::object!(vector<Ptr<Component>, allocator<Ptr<Component>>>, t = generators.components());
            format_stats_table(gtable, a, t);
        }
        let _gtable = rt::guard(gtable);
        fputs(gtable.c_str().raw(), (*stdout.p()).raw());
    }
    let total = evaluator.total();
    let valid = total.wrapping_sub(evaluator.invalid());
    rt::printf(
        c"summary: %llu produced, %llu no-op, %llu V8-accepted (%.1f%%)".p(),
        rt::va!(
            total as u64,
            noop as u64,
            valid as u64,
            if total != 0 { 100.0 * valid as f64 / total as f64 } else { 0.0f64 }
        ),
    );
    if !eq_unique_ptr(runner, Ptr::null()) {
        rt::printf(
            c", %llu executed, %llu succeeded (%.1f%%), %llu crashed".p(),
            rt::va!(
                evaluator.executed() as u64,
                evaluator.succeeded() as u64,
                if evaluator.executed() != 0 {
                    100.0 * evaluator.succeeded() as f64 / evaluator.executed() as f64
                } else {
                    0.0f64
                },
                evaluator.crashed() as u64
            ),
        );
    }
    rt::printf(
        c"; mutation time %.1f ms total (%.2f ms/sample), wall %.1f s\n".p(),
        rt::va!(
            mutation_time_us as f64 / 1000.0,
            if total.wrapping_add(noop) != 0 {
                mutation_time_us as f64 / 1000.0 / total.wrapping_add(noop) as f64
            } else {
                0.0f64
            },
            stopwatch.elapsed_seconds()
        ),
    );
    if options.audit && evaluator.print_audit() > 0 {
        return EXIT_FAILURE;
    }
    EXIT_OK
}

pub unsafe fn run(flags: Ptr<Flags>) -> i32 {
    run_bench(flags, /* audit= */ false)
}

pub unsafe fn run_plain(p0: *const Flags) -> i32 { run(Ptr::new(p0)) }

pub unsafe fn run_audit(flags: Ptr<Flags>) -> i32 {
    run_bench(flags, /* audit= */ true)
}

pub unsafe fn run_audit_plain(p0: *const Flags) -> i32 { run_audit(Ptr::new(p0)) }

pub static MUTATE_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: Ptr::new(c"mutate".as_ptr()),
    summary: Ptr::new(c"apply mutators/generators to a program and measure validity".as_ptr()),
    usage: USAGE.p().cast(),
    run: Some(run_plain),
});

pub static AUDIT_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: Ptr::new(c"audit".as_ptr()),
    summary: Ptr::new(c"overfitting check: crash signatures per generator, against a threshold".as_ptr()),
    usage: AUDIT_USAGE.p().cast(),
    run: Some(run_audit_plain),
});
