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
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, MemberSlot};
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
use crate::experimental::redline::fast::ast::{ClassBody, Node};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::algorithm::max_element_with_comp;
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapStringMapUsize, MapUsizeString, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{
    UniquePtrEnvironment, UniquePtrGeneratorSet, UniquePtrMutatorSet, UniquePtrScriptRunner, UniquePtrTree, allocator,
    default_delete, eq_unique_ptr, eq_x_const, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, add_move, add_move_str, add_str_string, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorStringValueTypeStringMap, TreeConstIteratorStringValueTypeUsize, __tree_node};
use crate::lib::utility::{
    PairStringBasicStringConstStringBasicStringConst, PairStringBasicStringConstStringMapUsize,
    PairStringBasicStringConstUsize,
};
use crate::lib::vector::{
    VectorComponent, VectorDiscoveredApi, VectorExploreProbe, VectorGeneratorPtrAllocator,
    VectorGeneratorUniquePtrAllocator, VectorMemberSlot, VectorMutatorPtrAllocator, VectorMutatorUniquePtrAllocator,
    VectorNodePtrAllocator, VectorProgramPtr, VectorStatementPtrAllocator, VectorStringAllocator,
    VectorStringPairAllocatorString, VectorU32Allocator, VectorVariableAllocator,
};
use crate::opaque::ValueTypeStringMapUsize;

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
    pub files: VectorStringAllocator,
    pub source: basic_string<i8>,
    pub generate: bool,
    pub mutators: VectorStringAllocator,
    pub generators: VectorStringAllocator,
    pub generator_mode: bool,
    pub n: i32,
    pub rounds: i32,
    pub seed: usize,
    pub partner: basic_string<i8>,
    pub print: bool,
    pub print_invalid: bool,
    pub print_failed: bool,
    pub out_dir: basic_string<i8>,
    pub run: bool,
    pub list: bool,
    pub quiet: bool,
    pub introspect: bool,
    pub v8_flags: basic_string<i8>,
    pub prelude: basic_string<i8>,
    /// redline audit: crash signatures per generator, judged by `threshold`.
    pub audit: bool,
    pub threshold: f64,
}

impl Options {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).files = VectorStringAllocator::new();
        <basic_string<i8>>::construct(&raw mut (*this).source);
        (*this).generate = false;
        (*this).mutators = VectorStringAllocator::new();
        (*this).generators = VectorStringAllocator::new();
        (*this).generator_mode = false;
        (*this).n = 20;
        (*this).rounds = 1;
        (*this).seed = 1;
        <basic_string<i8>>::construct(&raw mut (*this).partner);
        (*this).print = false;
        (*this).print_invalid = false;
        (*this).print_failed = false;
        <basic_string<i8>>::construct(&raw mut (*this).out_dir);
        (*this).run = false;
        (*this).list = false;
        (*this).quiet = false;
        (*this).introspect = true;
        <basic_string<i8>>::construct(&raw mut (*this).v8_flags);
        <basic_string<i8>>::construct(&raw mut (*this).prelude);
        (*this).audit = false;
        (*this).threshold = 0.5;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).prelude);
        <basic_string<i8>>::destroy(&raw mut (*this).v8_flags);
        <basic_string<i8>>::destroy(&raw mut (*this).out_dir);
        <basic_string<i8>>::destroy(&raw mut (*this).partner);
        VectorStringAllocator::destroy_2(&raw mut (*this).generators);
        VectorStringAllocator::destroy_2(&raw mut (*this).mutators);
        <basic_string<i8>>::destroy(&raw mut (*this).source);
        VectorStringAllocator::destroy_2(&raw mut (*this).files);
    }
}

impl rt::Destroy for Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut Options) { Options::destroy(this) }
}

pub unsafe fn parse_options(flags: *const Flags, o: *mut Options, audit: bool) -> bool {
    VectorStringAllocator::assign_x_string_basic_string(&raw mut (*o).files, Flags::positional(flags));
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"source".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*o).source, t_2.live());
    }
    (*o).generate = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generate".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        false,
    );
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generator".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        (*o).generator_mode = true;
        rt::local!(g, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            Flags::get_string(
                g,
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"generator".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"all".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
        let _g = rt::guard(g);
        if !eq_str(g, c"all".as_ptr()) {
            {
                rt::temp!(t, VectorStringAllocator);
                Flags::get_list(
                    t.p(),
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"generator".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    b',' as i8,
                );
                VectorStringAllocator::assign_move_move(&raw mut (*o).generators, t.live());
            }
        }
    }
    rt::local!(m, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            m,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"mutator".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"all".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _m = rt::guard(m);
    if !eq_str(m, c"all".as_ptr()) {
        {
            rt::temp!(t, VectorStringAllocator);
            Flags::get_list(
                t.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mutator".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            VectorStringAllocator::assign_move_move(&raw mut (*o).mutators, t.live());
        }
    }
    (*o).n = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        if audit { 400i32 } else { 20i32 } as isize,
    ) as i32;
    (*o).rounds = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"rounds".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        1,
    ) as i32;
    (*o).seed = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"seed".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        1,
    ) as usize;
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"partner".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*o).partner, t_2.live());
    }
    (*o).print = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"print".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        false,
    );
    (*o).print_invalid = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"print-invalid".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        false,
    );
    (*o).print_failed = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"print-failed".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        false,
    );
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"out-dir".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*o).out_dir, t_2.live());
    }
    (*o).run = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"run".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        false,
    );
    (*o).list = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"list".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        false,
    );
    (*o).quiet = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"quiet".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        false,
    );
    (*o).introspect = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"introspect".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        true,
    );
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"v8-flags".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*o).v8_flags, t_2.live());
    }
    rt::local!(prelude, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            prelude,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prelude".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _prelude = rt::guard(prelude);
    if <basic_string<i8>>::empty(prelude) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), default_prelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::assign_move(&raw mut (*o).prelude, t.live());
        }
    } else if !eq_str(prelude, c"none".as_ptr()) {
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !read_file_to_string(prelude, &raw mut (*o).prelude, error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return false;
        }
    }
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"tunable".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            !TunableRegistry::set_from_list(
                TunableRegistry::instance(),
                <basic_string<i8>>::to_string_view({
                    Flags::get_string(
                        t_2.p(),
                        flags,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"tunable".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                    );
                    t_2.live()
                }),
                error,
            )
        } {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return false;
        }
    }
    if audit {
        (*o).audit = true;
        (*o).generate = true;
        (*o).generator_mode = true;
        (*o).run = true;
        (*o).threshold = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"threshold".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*o).threshold,
        );
    }
    true
}

pub unsafe fn print_program(title: *const i8, source: *const basic_string<i8>) {
    rt::printf(c"----- %s -----\n".as_ptr(), rt::va!(title));
    fwrite(<basic_string<i8>>::data(source) as *const rt::c_void, 1, <basic_string<i8>>::size(source), *stdout.p());
    if <basic_string<i8>>::empty(source) || *<basic_string<i8>>::back_const(source) as u8 != b'\n' {
        fputc(b'\n' as i32, *stdout.p());
    }
}

pub unsafe fn first_line(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    let nl = <basic_string<i8>>::find_2(s, b'\n' as i8, 0);
    if nl == usize::MAX {
        <basic_string<i8>>::construct_copy(ret, s);
    } else {
        <basic_string<i8>>::substr(ret, s, 0, nl);
    }
    let _line = rt::guard(ret);
    if <basic_string<i8>>::size(ret) > 100 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::substr(t.p(), ret, 0, 97);
                    t.live()
                },
                c"...".as_ptr(),
            );
            <basic_string<i8>>::assign_move(ret, t_2.live());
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
        MapUsizeString::destroy_7(&raw mut (*this).samples);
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
        name: *const basic_string<i8>,
        index: i32,
        source: *const basic_string<i8>,
        detail: *const basic_string<i8>,
    ) {
        let stats = Component::stats(component);
        rt::object!(
            basic_string<i8>,
            title = string_printf(
                c"%s #%d: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(name), index, <basic_string<i8>>::c_str(detail))
            )
        );
        let p = MapUsizeString::index(&raw mut (*this).samples, name);
        *p = (*p).wrapping_add(1);
        if !<basic_string<i8>>::empty(&raw const (*(*this).options).out_dir) {
            rt::object!(
                basic_string<i8>,
                path = string_printf(
                    c"%s/%s-%zu-%d.js".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(&raw const (*(*this).options).out_dir),
                        <basic_string<i8>>::c_str(name),
                        (*this).input_index,
                        index
                    )
                )
            );
            rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
            if !write_string_to_file(path, <basic_string<i8>>::to_string_view(source), error) {
                redline_warn!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            }
        }
        rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
        let accepted = SyntaxChecker::accepts((*this).checker, <basic_string<i8>>::to_string_view(source), message);
        (*this).total = (*this).total.wrapping_add(1);
        if !accepted {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).invalid.base, 0);
            (*this).invalid = (*this).invalid.wrapping_add(1);
            if (*(*this).options).print_invalid || (*(*this).options).print {
                print_program(<basic_string<i8>>::c_str(title), source);
                rt::printf(c"REJECTED: %s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(message)));
            }
            return;
        }
        if (*(*this).options).print {
            print_program(<basic_string<i8>>::c_str(title), source);
        }
        if (*this).runner.is_null() {
            return;
        }
        rt::object!(result = ScriptRunnerResult::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        // The prelude is an execution-time detail (test harness shims); it is
        // never part of the program itself, so it is not printed or saved.
        let mut exec_source = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            if <basic_string<i8>>::empty(&raw const (*(*this).options).prelude) {
                <basic_string<i8>>::construct_copy(&raw mut exec_source, source);
            } else {
                add_str_string(t.p(), &raw const (*(*this).options).prelude, c"\n".as_ptr());
                add_move(&raw mut exec_source, t.live(), source);
            }
        }
        let _exec_source = rt::guard(&raw mut exec_source);
        if !ScriptRunner::run((*this).runner, <basic_string<i8>>::to_string_view(&raw const exec_source), result, error)
        {
            redline_warn!(*LOG.p(), c"execution failed: %s".as_ptr(), <basic_string<i8>>::c_str(error));
            return;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).executed.base, 0);
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*stats).time_us.base, (*result).execution.exec_time_us);
        (*this).executed = (*this).executed.wrapping_add(1);
        match (*result).execution.outcome {
            Outcome::Succeeded => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).succeeded.base, 0);
                (*this).succeeded = (*this).succeeded.wrapping_add(1);
            }
            Outcome::Failed => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).failed.base, 0);
                if (*(*this).options).print_failed {
                    if !(*(*this).options).print {
                        print_program(<basic_string<i8>>::c_str(title), source);
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::printf(
                            c"FAILED (exit %d): %s\n".as_ptr(),
                            rt::va!(
                                (*result).execution.exit_code,
                                <basic_string<i8>>::c_str({
                                    first_line(
                                        t.p(),
                                        if <basic_string<i8>>::empty(&raw const (*result).execution.stderr_output) {
                                            &raw mut (*result).execution.stdout_output
                                        } else {
                                            &raw mut (*result).execution.stderr_output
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
                    print_program(<basic_string<i8>>::c_str(title), source);
                }
                if (*(*this).options).print_failed {
                    rt::printf(c"TIMED OUT\n".as_ptr(), rt::va!());
                }
            }
            Outcome::Crashed => 'switch: {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).crashed.base, 0);
                (*this).crashed = (*this).crashed.wrapping_add(1);
                if (*(*this).options).audit {
                    rt::local!(signature, basic_string<i8>);
                    {
                        rt::temp!(t, CrashSignature);
                        CrashSignature::from_execution(t.p(), &raw const (*result).execution);
                        <basic_string<i8>>::construct_move(signature, &raw mut (*t.live()).text);
                    }
                    let _signature = rt::guard(signature);
                    let p_2 =
                        MapUsizeString::index(MapStringMapUsize::index(&raw mut (*this).crashes, name), signature);
                    *p_2 = (*p_2).wrapping_add(1);
                    if !(*(*this).options).quiet {
                        rt::printf(
                            c"CRASH %s: %s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str(title), <basic_string<i8>>::c_str(signature)),
                        );
                    }
                    break 'switch;
                }
                print_program(<basic_string<i8>>::c_str(title), source);
                rt::printf(c"CRASHED (signal %d)\n".as_ptr(), rt::va!((*result).execution.signal));
            }
        }
        if !VectorU32Allocator::empty(&raw const (*result).new_edges) {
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
        let mut begin = MapStringMapUsize::begin_const(&raw const (*this).crashes);
        let end = MapStringMapUsize::end_const(&raw const (*this).crashes);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            MapUsizeString,
            __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
        >(begin, end)
        {
            let parts = __map_const_iterator::<TreeConstIteratorStringValueTypeStringMap>::deref(&raw const begin);
            let name = &raw const (*parts).first;
            let signatures = &raw const (*parts).second;
            let top = max_element_with_comp::<
                __map_const_iterator<TreeConstIteratorStringValueTypeUsize>,
                PrintAuditClosure,
            >(
                MapUsizeString::begin_const(signatures),
                MapUsizeString::end_const(signatures),
                PrintAuditClosure { _empty: 0 },
            );
            let samples = *MapUsizeString::at_string(&raw const (*this).samples, name);
            let share: f64 = 100.0
                * (*__map_const_iterator::<TreeConstIteratorStringValueTypeUsize>::arrow(&raw const top)).second as f64
                / samples as f64;
            let over = share > (*(*this).options).threshold;
            failing = failing.wrapping_add(if over { 1 } else { 0 });
            rt::printf(
                c"  %s %-26s %4llu of %4llu (%5.2f%%)  %s\n".as_ptr(),
                rt::va!(
                    if over { rt::literal(b"FAIL\0") } else { rt::literal(b"ok  \0") } as *const i8,
                    <basic_string<i8>>::c_str(name),
                    (*__map_const_iterator::<TreeConstIteratorStringValueTypeUsize>::arrow(&raw const top)).second
                        as u64,
                    samples as u64,
                    share,
                    <basic_string<i8>>::c_str(
                        &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeUsize>::arrow(
                            &raw const top
                        ))
                        .first
                    )
                ),
            );
            __map_const_iterator::<TreeConstIteratorStringValueTypeStringMap>::inc(&raw mut begin);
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
    pub unsafe fn call(
        this: *const Self,
        a: *const PairStringBasicStringConstUsize,
        b: *const PairStringBasicStringConstUsize,
    ) -> bool {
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
    rt::scoped!(UniquePtrMutatorSet, mutators = MutatorSet::create_default());
    rt::scoped!(UniquePtrGeneratorSet, generators = GeneratorSet::create_default());
    if (*options).list {
        rt::printf(c"mutators:\n".as_ptr(), rt::va!());
        let range = MutatorSet::all(mutators.arrow());
        for m in rt::each(
            VectorMutatorUniquePtrAllocator::begin_const(range).__i,
            VectorMutatorUniquePtrAllocator::end_const(range).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::printf(
                    c"  %-14s w=%-4g %s%s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(Component::name((*m).arrow() as *const Component)),
                        Mutator::weight((*m).arrow()),
                        <basic_string<i8>>::c_str({
                            <basic_string<i8>>::construct_with_t(
                                t.p(),
                                {
                                    let object = (*m).arrow() as *const Mutator;
                                    Mutator::description(object)
                                },
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        }),
                        if Mutator::needs_partner((*m).arrow()) {
                            c" [needs partner]".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }
                    ),
                );
            }
        }
        rt::printf(c"generators:\n".as_ptr(), rt::va!());
        let range_2 = GeneratorSet::all(generators.arrow());
        for g in rt::each(
            VectorGeneratorUniquePtrAllocator::begin_const(range_2).__i,
            VectorGeneratorUniquePtrAllocator::end_const(range_2).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::printf(
                    c"  %-18s w=%-4g %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(Component::name((*g).arrow() as *const Component)),
                        Generator::weight((*g).arrow()),
                        <basic_string<i8>>::c_str({
                            <basic_string<i8>>::construct_with_t(
                                t.p(),
                                {
                                    let object = (*g).arrow() as *const Generator;
                                    Generator::description(object)
                                },
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        })
                    ),
                );
            }
        }
        return EXIT_OK;
    }
    // Inputs.
    rt::scoped!(VectorStringPairAllocatorString, inputs = VectorStringPairAllocatorString::new()); // name, source
    if (*options).generate {
        VectorStringPairAllocatorString::emplace_back::<*const [i8; 6], *const [i8; 1], *const [i8; 6], *const [i8; 1]>(
            &raw mut inputs,
            rt::literal(b"empty\0"),
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
    } else if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"source".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        VectorStringPairAllocatorString::emplace_back::<
            *const [i8; 9],
            *mut basic_string<i8>,
            *const [i8; 9],
            *mut basic_string<i8>,
        >(&raw mut inputs, rt::literal(b"<source>\0"), &raw mut (*options).source);
    } else {
        for path in rt::each(
            VectorStringAllocator::begin(&raw mut (*options).files).__i,
            VectorStringAllocator::end(&raw mut (*options).files).__i,
        ) {
            rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
            rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
            if !read_file_to_string(path, source, error) {
                redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
                return EXIT_FAILURE;
            }
            VectorStringPairAllocatorString::emplace_back::<
                *const basic_string<i8>,
                *mut basic_string<i8>,
                *const basic_string<i8>,
                *mut basic_string<i8>,
            >(&raw mut inputs, path, source);
        }
    }
    if VectorStringPairAllocatorString::empty(&raw const inputs) {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    rt::scoped!(VectorProgramPtr, programs = VectorProgramPtr::new());
    let mut begin = VectorStringPairAllocatorString::begin(&raw mut inputs);
    let end = VectorStringPairAllocatorString::end(&raw mut inputs);
    while !eq_wrap_iter::<PairStringBasicStringConstStringBasicStringConst>(begin, end) {
        {
            let parts = begin.deref() as *const PairStringBasicStringConstStringBasicStringConst;
            let name = &raw const (*parts).first;
            let source = &raw const (*parts).second;
            rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
            rt::object!(lineage = Lineage::construct());
            <basic_string<i8>>::assign_str_2(&raw mut (*lineage).origin, c"import".as_ptr());
            <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, name);
            rt::scoped!(shared_ptr<Program, *const Program>, program = {
                rt::temp!(t, Lineage);
                rt::temp!(t_2, shared_ptr<Program>);
                *t_2.p() = Program::parse(<basic_string<i8>>::to_string_view(source), {
                    Lineage::construct_copy(t.p(), lineage);
                    t.live()
                }, error);
                shared_ptr::<Program, *const Program>::from_shared_ptr_move(t_2.live())
            });
            if eq_x_const::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
                log(
                    LogLevel::Error,
                    *LOG.p(),
                    c"%s: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), <basic_string<i8>>::c_str(error)),
                );
                return EXIT_FAILURE;
            }
            VectorProgramPtr::push_back_7(&raw mut programs, &raw const program);
        }
        __wrap_iter::<*mut PairStringBasicStringConstStringBasicStringConst>::inc_2(&raw mut begin);
    }
    rt::scoped!(shared_ptr<Program, *const Program>, explicit_partner = shared_ptr::<Program, *const Program>::new_2());
    if !<basic_string<i8>>::empty(&raw const (*options).partner) {
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !read_file_to_string(&raw const (*options).partner, source, error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return EXIT_FAILURE;
        }
        rt::object!(lineage = Lineage::construct());
        <basic_string<i8>>::assign_str_2(&raw mut (*lineage).origin, c"import".as_ptr());
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, &raw const (*options).partner);
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            *t_2.p() = Program::parse(
                <basic_string<i8>>::to_string_view(source),
                {
                    Lineage::construct_copy(t.p(), lineage);
                    t.live()
                },
                error,
            );
            shared_ptr::<Program, *const Program>::assign_shared_ptr_move::<Program>(
                &raw mut explicit_partner,
                t_2.live(),
            );
        }
        if eq_x_const::<Program>(explicit_partner, std::ptr::null_mut::<rt::c_void>()) {
            log(
                LogLevel::Error,
                *LOG.p(),
                c"%s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*options).partner), <basic_string<i8>>::c_str(error)),
            );
            return EXIT_FAILURE;
        }
    }
    // Selection.
    rt::scoped!(VectorMutatorPtrAllocator, selected_mutators = VectorMutatorPtrAllocator::new());
    rt::scoped!(VectorGeneratorPtrAllocator, selected_generators = VectorGeneratorPtrAllocator::new());
    if (*options).generator_mode {
        if VectorStringAllocator::empty(&raw const (*options).generators) {
            let range = GeneratorSet::all(generators.arrow());
            for g in rt::each(
                VectorGeneratorUniquePtrAllocator::begin_const(range).__i,
                VectorGeneratorUniquePtrAllocator::end_const(range).__i,
            ) {
                VectorGeneratorPtrAllocator::push_back_move_move(&raw mut selected_generators, (*g).get());
            }
        } else {
            for name in rt::each(
                VectorStringAllocator::begin(&raw mut (*options).generators).__i,
                VectorStringAllocator::end(&raw mut (*options).generators).__i,
            ) {
                let g = GeneratorSet::find(generators.arrow(), <basic_string<i8>>::to_string_view(name));
                if g.is_null() {
                    redline_error!(
                        *LOG.p(),
                        c"unknown generator '%s' (see --list)".as_ptr(),
                        <basic_string<i8>>::c_str(name)
                    );
                    return EXIT_USAGE;
                }
                VectorGeneratorPtrAllocator::push_back(&raw mut selected_generators, g);
            }
        }
    } else if VectorStringAllocator::empty(&raw const (*options).mutators) {
        let range = MutatorSet::all(mutators.arrow());
        for m in rt::each(
            VectorMutatorUniquePtrAllocator::begin_const(range).__i,
            VectorMutatorUniquePtrAllocator::end_const(range).__i,
        ) {
            VectorMutatorPtrAllocator::push_back_move_move(&raw mut selected_mutators, (*m).get());
        }
    } else {
        for name in rt::each(
            VectorStringAllocator::begin(&raw mut (*options).mutators).__i,
            VectorStringAllocator::end(&raw mut (*options).mutators).__i,
        ) {
            let m = MutatorSet::find(mutators.arrow(), <basic_string<i8>>::to_string_view(name));
            if m.is_null() {
                redline_error!(
                    *LOG.p(),
                    c"unknown mutator '%s' (see --list)".as_ptr(),
                    <basic_string<i8>>::c_str(name)
                );
                return EXIT_USAGE;
            }
            VectorMutatorPtrAllocator::push_back(&raw mut selected_mutators, m);
        }
    }
    // Oracle and target.
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !initialize_v8(&raw const (*options).v8_flags, error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    rt::object!(checker = SyntaxChecker::construct());
    rt::scoped!(UniquePtrScriptRunner, runner = UniquePtrScriptRunner::new());
    rt::scoped!(UniquePtrEnvironment, discovered = UniquePtrEnvironment::new());
    if (*options).run {
        rt::object!(target = TargetOptions::construct());
        if !TargetOptions::from_flags(flags, target, error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return EXIT_USAGE;
        }
        UniquePtrScriptRunner::assign_move_unique_ptr_move(
            &raw mut runner,
            &mut rt::scoped(ScriptRunner::create(target, 0, error)).0,
        );
        if eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>())
            || !ScriptRunner::initialize(runner.arrow(), error)
        {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return EXIT_FAILURE;
        }
        // Like a fuzzing session: ask the target what it offers, so that the
        // generators using the discovered API produce the same code here.
        if (*options).introspect {
            rt::object!(execution = Execution::construct());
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
                execution,
                error,
            ) && Execution::succeeded(execution)
            {
                UniquePtrEnvironment::assign_move_unique_ptr_move(
                    &raw mut discovered,
                    &mut rt::scoped(Environment::with_discovered(&raw const (*execution).fuzzout, error)).0,
                );
            }
            if eq_unique_ptr::<Environment, default_delete<Environment>>(discovered, std::ptr::null_mut::<rt::c_void>())
            {
                redline_warn!(
                    *LOG.p(),
                    c"environment introspection failed (%s); using the built-in model".as_ptr(),
                    <basic_string<i8>>::c_str(error)
                );
            } else {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"environment: %zu globals/namespaces with %zu members discovered in the target".as_ptr(),
                    rt::va!(
                        VectorDiscoveredApi::size(Environment::discovered(discovered.arrow())),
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
    if !<basic_string<i8>>::empty(&raw const (*options).out_dir)
        && !make_directories(&raw const (*options).out_dir, error)
    {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    rt::object!(evaluator = Evaluator::construct(options, checker, runner.get()));
    let stopwatch = Stopwatch::new();
    let mut noop: usize = 0;
    let mut mutation_time_us: usize = 0;
    let mut input: usize = 0;
    while input < VectorProgramPtr::size(&raw const programs) {
        'next: {
            Evaluator::set_input_index(evaluator, input);
            let parent =
                VectorProgramPtr::index(&raw mut programs, input) as *const shared_ptr<Program, *const Program>;
            rt::scoped!(shared_ptr<Program, *const Program>, partner = shared_ptr::<Program, *const Program>::new_copy(explicit_partner));
            if eq_x_const::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                shared_ptr::<Program, *const Program>::assign(
                    &raw mut partner,
                    if VectorProgramPtr::size(&raw const programs) > 1 {
                        *VectorProgramPtr::index(
                            &raw mut programs,
                            rt::rem(input + 1, VectorProgramPtr::size(&raw const programs)),
                        )
                    } else {
                        *parent
                    },
                );
            }
            if (*options).generator_mode {
                for g in rt::values(
                    VectorGeneratorPtrAllocator::begin(&raw mut selected_generators).__i,
                    VectorGeneratorPtrAllocator::end(&raw mut selected_generators).__i,
                ) {
                    let mut i: i32 = 0;
                    while i < (*options).n {
                        'next2: {
                            let mut rng = Random::new(
                                (*options)
                                    .seed
                                    .wrapping_add((i as usize).wrapping_mul(7919))
                                    .wrapping_add(Program::hash_source(<basic_string<i8>>::to_string_view(
                                        Component::name(g as *const Component),
                                    )))
                                    .wrapping_add(input.wrapping_mul(104729)),
                            );
                            rt::scoped!(UniquePtrTree, tree = Program::copy_tree((*parent).arrow()));
                            rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
                            let sw = Stopwatch::new();
                            rt::scoped!(VectorStatementPtrAllocator, out = VectorStatementPtrAllocator::new());
                            let mut slot = BuilderSlot::new();
                            let mut generated = false;
                            if (Generator::requirements(g)
                                & (GenRequirement::ClassSlot as u32 | GenRequirement::LiteralSlot as u32))
                                != 0
                            {
                                // A member generator: a new member of a class body or object
                                // literal of the input.
                                rt::scoped!(VectorMemberSlot, slots = VectorMemberSlot::new());
                                {
                                    rt::object!(VectorMemberSlot, range = Builder::member_slots(builder));
                                    for s in
                                        rt::each(VectorMemberSlot::begin(range).__i, VectorMemberSlot::end(range).__i)
                                    {
                                        if (*(*s).owner).is::<{ ClassBody::KIND as u8 }>()
                                            == ((Generator::requirements(g) & GenRequirement::ClassSlot as u32) != 0)
                                        {
                                            VectorMemberSlot::push_back(&raw mut slots, *s);
                                        }
                                    }
                                }
                                rt::scoped!(VectorNodePtrAllocator, members = VectorNodePtrAllocator::new());
                                if !VectorMemberSlot::empty(&raw const slots) {
                                    let mut member_slot = *Random::pick_ref::<MemberSlot>(&raw mut rng, &raw mut slots);
                                    rt::object!(ctx = GenContext::construct(builder, generators.deref(), env));
                                    {
                                        rt::temp!(t, BuilderContext);
                                        Builder::context_at(t.p(), builder, member_slot.owner);
                                        BuilderContext::assign_move(&raw mut (*ctx).syntax, t.live());
                                    }
                                    {
                                        rt::temp!(t, VectorVariableAllocator);
                                        Builder::visible_at(t.p(), builder, member_slot.owner);
                                        VectorVariableAllocator::assign_move(&raw mut (*ctx).visible, t.live());
                                    }
                                    (*ctx).member_owner = member_slot.owner;
                                    (*ctx).member_out = &raw mut members;
                                    AtomicBaseTrue::<usize>::post_inc(
                                        &raw mut (*Component::stats(g as *mut Component)).invocations.base,
                                        0,
                                    );
                                    if FnGenerator::generate(g as *mut FnGenerator, ctx, &raw mut out)
                                        && !VectorNodePtrAllocator::empty(&raw const members)
                                    {
                                        AtomicBaseTrue::<usize>::post_inc(
                                            &raw mut (*Component::stats(g as *mut Component)).produced.base,
                                            0,
                                        );
                                        for member in rt::values(
                                            VectorNodePtrAllocator::begin(&raw mut members).__i,
                                            VectorNodePtrAllocator::end(&raw mut members).__i,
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
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, basic_string<i8>);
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
                                                rt::va!(VectorNodePtrAllocator::size(&raw const members)),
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
                                        &raw mut (*Component::stats(g as *mut Component)).invocations.base,
                                        0,
                                    );
                                    if FnGenerator::generate(g as *mut FnGenerator, ctx, &raw mut out)
                                        && !VectorStatementPtrAllocator::empty(&raw const out)
                                    {
                                        AtomicBaseTrue::<usize>::post_inc(
                                            &raw mut (*Component::stats(g as *mut Component)).produced.base,
                                            0,
                                        );
                                        generated = true;
                                    } else {
                                        VectorStatementPtrAllocator::clear(&raw mut out);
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
                                basic_string<i8>,
                                source = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new())
                            );
                            {
                                rt::temp!(t, basic_string<i8>);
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
                                            rt::va!(VectorStatementPtrAllocator::size(&raw const out)),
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
                VectorMutatorPtrAllocator::begin(&raw mut selected_mutators).__i,
                VectorMutatorPtrAllocator::end(&raw mut selected_mutators).__i,
            ) {
                let mut i: i32 = 0;
                while i < (*options).n {
                    'next2: {
                        let mut rng = Random::new(
                            (*options)
                                .seed
                                .wrapping_add((i as usize).wrapping_mul(7919))
                                .wrapping_add(Program::hash_source(<basic_string<i8>>::to_string_view(
                                    Component::name(m as *const Component),
                                )))
                                .wrapping_add(input.wrapping_mul(104729)),
                        );
                        let sw = Stopwatch::new();
                        rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
                        rt::scoped!(
                            UniquePtrTree,
                            tree = apply_mutation(
                                m,
                                (*parent).deref(),
                                &raw const partner,
                                &raw mut rng,
                                env,
                                generators.deref(),
                                (*options).rounds,
                                detail,
                                std::ptr::null_mut::<VectorExploreProbe>()
                            )
                        );
                        mutation_time_us = mutation_time_us.wrapping_add(Stopwatch::elapsed_us(&raw const sw));
                        if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                            noop = noop.wrapping_add(1);
                            break 'next2;
                        }
                        rt::object!(
                            basic_string<i8>,
                            source = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new())
                        );
                        Evaluator::evaluate(
                            evaluator,
                            m as *mut Component,
                            Component::name(m as *const Component),
                            i,
                            source,
                            detail,
                        );
                    }
                    i += 1;
                }
            }
        }
        input += 1;
    }
    // Summary.
    rt::scoped!(VectorComponent, components = VectorComponent::new());
    if (*options).generator_mode {
        for g in rt::values(
            VectorGeneratorPtrAllocator::begin(&raw mut selected_generators).__i,
            VectorGeneratorPtrAllocator::end(&raw mut selected_generators).__i,
        ) {
            VectorComponent::push_back_move_move(&raw mut components, g as *const Component);
        }
    } else {
        for m in rt::values(
            VectorMutatorPtrAllocator::begin(&raw mut selected_mutators).__i,
            VectorMutatorPtrAllocator::end(&raw mut selected_mutators).__i,
        ) {
            VectorComponent::push_back_move_move(&raw mut components, m as *const Component);
        }
    }
    rt::object!(
        basic_string<i8>,
        table = format_stats_table(
            if (*options).generator_mode {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"generators".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mutators".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                }
            },
            &raw const components
        )
    );
    fputs(<basic_string<i8>>::c_str(table), *stdout.p());
    if !(*options).generator_mode {
        rt::local!(gtable, basic_string<i8>);
        {
            rt::temp!(t, VectorComponent);
            format_stats_table(
                gtable,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"generators (used by mutators)".as_ptr(),
                    __size: 29,
                    _of: std::marker::PhantomData,
                },
                {
                    GeneratorSet::components(t.p(), generators.arrow());
                    t.live()
                },
            );
        }
        let _gtable = rt::guard(gtable);
        fputs(<basic_string<i8>>::c_str(gtable), *stdout.p());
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
