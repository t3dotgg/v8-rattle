// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/mutate_command.cc

use crate::experimental::redline::base::file_util::{MakeDirectories, ReadFileToString, WriteStringToFile};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::{InitializeV8, SyntaxChecker};
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::copies::lib::__algorithm::max_element::max_element_07c8;
use crate::experimental::redline::core_::builder::{Builder, Builder_Context, Builder_MemberSlot, Builder_Slot};
use crate::experimental::redline::core_::component::{Component, FormatStatsTable};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::engine::config::FuzzConfig;
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::engine::prelude::DefaultPrelude;
use crate::experimental::redline::exec::execution::{Execution, outcome};
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunner_Result_};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{ClassBody, Node};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet, kClassSlot, kLiteralSlot};
use crate::experimental::redline::generators::generators::{FnGenerator, MakeGenContext};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::ApplyMutation;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_Environment, unique_ptr_ScriptRunner};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_663f, __tree_const_iterator_7675};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_const_string, pair_const_string_map_string_usize,
    pair_const_string_usize,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77, vector_BigO, vector_DiscoveredApi,
    vector_ExploreProbe, vector_Generator_ptr, vector_MemberSlot, vector_Mutator_ptr, vector_ProgramPtr,
    vector_Variable, vector_const_Component_ptr, vector_pair_string_string, vector_string, vector_unique_ptr_Generator,
    vector_unique_ptr_Mutator,
};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_string_map_string_usize, map_string_usize};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::basic_string_view;
use crate::opaque::{__value_type_string_map_string_usize, __value_type_string_usize};

// "redline mutate": applies mutators or generators to a program and measures
// how often the result is accepted by V8's parser and, optionally, how it
// behaves when executed. This is the black-box test bench for every
// mutator/generator and the way to look at what they produce.
//
// "redline audit" is the same bench in one fixed mode: every generator from
// an empty program, run in the target, crashes counted per signature.

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"mutate".as_ptr());

pub static kUsage: rt::Const<[i8; 1864]> = rt::Const::new(rt::chars(b"usage: redline mutate [flags] FILE...\n       redline mutate [flags] --source=CODE\n       redline mutate [flags] --generate\n\nApplies mutators (or generators) to the input program(s) and reports\nhow many results V8 accepts syntactically and, with --run, how they\nbehave in d8. Use it to test and look at every mutator/generator.\n\nflags:\n  --mutator=NAME,...|all   mutators to apply (default: all)\n  --generator=NAME,...|all test generators instead: each sample inserts\n                           generated code at a random place of the input\n  --generate               start from an empty program\n  --n=K                    samples per mutator/generator and input (20)\n  --rounds=R               sub-mutations per sample (1)\n  --seed=S                 base seed (1); sample i uses seed S+i\n  --partner=FILE           donor program for Splice/Combine (default:\n                           the next input file, or the input itself)\n  --print                  print every produced program\n  --print-invalid          print programs V8 rejects, with the error\n  --print-failed           print programs that fail at runtime (--run)\n  --out-dir=DIR            also write samples to DIR/<name>-<i>.js\n  --run                    execute results in d8 (--d8=PATH or $REDLINE_D8)\n  --d8-args=ARGS --timeout-ms=N   target options for --run\n  --prelude=FILE|none      JS prepended at execution time (default: the\n                           built-in mjsunit assertion stubs)\n  --v8-flags=FLAGS         flags for the in-process V8 syntax oracle\n  --tunable=NAME=V,...     set numbers inside generators/mutators (the same\n                           names as redline fuzz --help-tunables)\n  --list                   list mutators and generators and exit\n  --no-introspect          with --run: do not ask the target about its globals\n  --quiet                  only print the summary\n"));

pub static kAuditUsage: rt::Const<[i8; 1065]> = rt::Const::new(rt::chars(b"usage: redline audit --d8=PATH [flags]\n\nOverfitting check for generators (DESIGN.md 10). Generates --n programs\nper generator from an empty program, runs each one in d8 and counts the\ncrashes per crash signature. A generator fails if one signature takes\nmore than --threshold percent of its programs: it is then closer to a\ntemplate of that crash than to a general generator. Run it against a\nd8 with known bugs. Exits non-zero if a generator fails.\n\nflags:\n  --generator=NAME,...|all generators to check (default: all)\n  --n=K                    programs per generator (400)\n  --threshold=PCT          largest allowed share of one signature (0.5)\n  --seed=S                 base seed (1)\n  --d8-args=ARGS --d8-extra-args=ARGS --timeout-ms=N   target options\n  --tunable=NAME=V,...     audit with these tunable values\n  --print                  print every program\n  --out-dir=DIR            write every program to DIR/<name>-0-<i>.js\n  --quiet                  no line per crash, only the tables\n  --no-introspect          do not ask the target about its globals\n"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub files: vector_string,
    pub source: basic_string<i8>,
    pub generate: bool,
    pub mutators: vector_string,
    pub generators: vector_string,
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

impl rt::Destroy for Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut Options) { Options::dtor(this) }
}

impl Options {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).files = vector_string::new();
        <basic_string<i8>>::ctor(&raw mut (*this).source);
        (*this).generate = false;
        (*this).mutators = vector_string::new();
        (*this).generators = vector_string::new();
        (*this).generator_mode = false;
        (*this).n = 20;
        (*this).rounds = 1;
        (*this).seed = 1;
        <basic_string<i8>>::ctor(&raw mut (*this).partner);
        (*this).print = false;
        (*this).print_invalid = false;
        (*this).print_failed = false;
        <basic_string<i8>>::ctor(&raw mut (*this).out_dir);
        (*this).run = false;
        (*this).list = false;
        (*this).quiet = false;
        (*this).introspect = true;
        <basic_string<i8>>::ctor(&raw mut (*this).v8_flags);
        <basic_string<i8>>::ctor(&raw mut (*this).prelude);
        (*this).audit = false;
        (*this).threshold = 0.5;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).prelude);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).v8_flags);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).out_dir);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).partner);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).generators);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).mutators);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).source);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).files);
    }
}

pub unsafe fn ParseOptions(flags: *const Flags, o: *mut Options, audit: bool) -> bool {
    vector_string::__Cr_op_assign_vector_string_ref_aa8bf(&raw mut (*o).files, Flags::positional(flags));
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        Flags::GetString(
            t_1.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"source".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*o).source, t_1.live());
    }
    (*o).generate = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generate".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        false,
    );
    if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generator".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        (*o).generator_mode = true;
        rt::local!(g, basic_string<i8>);
        {
            rt::temp!(t_3, basic_string<i8>);
            Flags::GetString(
                g,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"generator".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"all".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        let _g = rt::guard(g);
        if !op_eq_i8_char_traits_i8_allocator_i8(g, c"all".as_ptr()) {
            {
                rt::temp!(t_4, vector_string);
                Flags::GetList(
                    t_4.p(),
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"generator".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    b',' as i8,
                );
                vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*o).generators, t_4.live());
            }
        }
    }
    rt::local!(m, basic_string<i8>);
    {
        rt::temp!(t_5, basic_string<i8>);
        Flags::GetString(
            m,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"mutator".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_5.p(), c"all".as_ptr(), rt::zeroed!(allocator<i8>));
                t_5.live()
            },
        );
    }
    let _m = rt::guard(m);
    if !op_eq_i8_char_traits_i8_allocator_i8(m, c"all".as_ptr()) {
        {
            rt::temp!(t_6, vector_string);
            Flags::GetList(
                t_6.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"mutator".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*o).mutators, t_6.live());
        }
    }
    (*o).n = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> { __data_: c"n".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        if audit { 400i32 } else { 20i32 } as isize,
    ) as i32;
    (*o).rounds = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"rounds".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        1,
    ) as i32;
    (*o).seed = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"seed".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        1,
    ) as usize;
    {
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        Flags::GetString(
            t_7.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"partner".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_8.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_8.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*o).partner, t_7.live());
    }
    (*o).print = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"print".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        false,
    );
    (*o).print_invalid = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"print-invalid".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        false,
    );
    (*o).print_failed = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"print-failed".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        false,
    );
    {
        rt::temp!(t_10, basic_string<i8>);
        rt::temp!(t_9, basic_string<i8>);
        Flags::GetString(
            t_9.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"out-dir".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_10.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*o).out_dir, t_9.live());
    }
    (*o).run = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> { __data_: c"run".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
        false,
    );
    (*o).list = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"list".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        false,
    );
    (*o).quiet = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"quiet".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        false,
    );
    (*o).introspect = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"introspect".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        true,
    );
    {
        rt::temp!(t_12, basic_string<i8>);
        rt::temp!(t_11, basic_string<i8>);
        Flags::GetString(
            t_11.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v8-flags".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(
                    t_12.p(),
                    c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_12.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*o).v8_flags, t_11.live());
    }
    rt::local!(prelude, basic_string<i8>);
    {
        rt::temp!(t_13, basic_string<i8>);
        Flags::GetString(
            prelude,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prelude".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_13.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_13.live()
            },
        );
    }
    let _prelude = rt::guard(prelude);
    if <basic_string<i8>>::__Cr_empty_const_672c8(prelude) {
        {
            rt::temp!(t_14, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_14.p(), DefaultPrelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*o).prelude, t_14.live());
        }
    } else if !op_eq_i8_char_traits_i8_allocator_i8(prelude, c"none".as_ptr()) {
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !ReadFileToString(prelude, &raw mut (*o).prelude, error) {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return false;
        }
    }
    if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"tunable".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) {
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error_2 = rt::guard(error);
        if {
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            !TunableRegistry::SetFromList(
                TunableRegistry::Instance(),
                <basic_string<i8>>::to_string_view({
                    Flags::GetString(
                        t_15.p(),
                        flags,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"tunable".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_16.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t_16.live()
                        },
                    );
                    t_15.live()
                }),
                error,
            )
        } {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return false;
        }
    }
    if audit {
        (*o).audit = true;
        (*o).generate = true;
        (*o).generator_mode = true;
        (*o).run = true;
        (*o).threshold = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"threshold".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*o).threshold,
        );
    }
    true
}

pub unsafe fn PrintProgram(title: *const i8, source: *const basic_string<i8>) {
    rt::printf(c"----- %s -----\n".as_ptr(), rt::va!(title));
    fwrite(
        <basic_string<i8>>::__Cr_data_const_40dc9(source) as *const rt::c_void,
        1,
        <basic_string<i8>>::__Cr_size_const_a6eef(source),
        *stdout.p(),
    );
    if <basic_string<i8>>::__Cr_empty_const_672c8(source) || *<basic_string<i8>>::back_const(source) as u8 != b'\n' {
        fputc(b'\n' as i32, *stdout.p());
    }
}

pub unsafe fn FirstLine(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    let nl = <basic_string<i8>>::find(s, b'\n' as i8, 0);
    if nl == usize::MAX {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, s);
    } else {
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(ret, s, 0, nl);
    }
    let _line = rt::guard(ret);
    if <basic_string<i8>>::__Cr_size_const_a6eef(ret) > 100 {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), ret, 0, 97);
                    t_2.live()
                },
                c"...".as_ptr(),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
        }
    }
    core::mem::forget(_line);
}

/// Shared evaluation of one produced program: syntax oracle, optional
/// execution, printing and statistics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evaluator {
    pub options_: *const Options,
    pub checker_: *mut SyntaxChecker,
    pub runner_: *mut ScriptRunner,
    pub input_index_: usize,
    pub total_: usize,
    pub invalid_: usize,
    pub executed_: usize,
    pub succeeded_: usize,
    pub crashed_: usize,
    /// Programs per component, and crash signature -> count per component.
    pub samples_: map_string_usize,
    pub crashes_: map_string_map_string_usize,
}

impl rt::Destroy for Evaluator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Evaluator) { Evaluator::dtor(this) }
}

impl Evaluator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_map_string_usize::__Cr_dtor_108ff(&raw mut (*this).crashes_);
        map_string_usize::__Cr_dtor_10063(&raw mut (*this).samples_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        options: *const Options,
        checker: *mut SyntaxChecker,
        runner: *mut ScriptRunner,
    ) {
        (*this).options_ = options;
        (*this).checker_ = checker;
        (*this).runner_ = runner;
        (*this).input_index_ = 0;
        (*this).total_ = 0;
        (*this).invalid_ = 0;
        (*this).executed_ = 0;
        (*this).succeeded_ = 0;
        (*this).crashed_ = 0;
        map_string_usize::ctor(&raw mut (*this).samples_);
        map_string_map_string_usize::ctor(&raw mut (*this).crashes_);
    }

    #[inline]
    pub unsafe fn Evaluate(
        this: *mut Self,
        component: *mut Component,
        name: *const basic_string<i8>,
        index: i32,
        source: *const basic_string<i8>,
        detail: *const basic_string<i8>,
    ) {
        let stats = Component::stats(component);
        rt::local!(title, basic_string<i8>);
        StringPrintf(
            title,
            c"%s #%d: %s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                index,
                <basic_string<i8>>::__Cr_c_str_const_e0295(detail)
            ),
        );
        let _title = rt::guard(title);
        let p_1 = map_string_usize::__Cr_op_index_string_ref_8ef5c(&raw mut (*this).samples_, name);
        *p_1 = (*p_1).wrapping_add(1);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*(*this).options_).out_dir) {
            rt::local!(path, basic_string<i8>);
            StringPrintf(
                path,
                c"%s/%s-%zu-%d.js".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*(*this).options_).out_dir),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                    (*this).input_index_,
                    index
                ),
            );
            let _path = rt::guard(path);
            rt::local!(error, basic_string<i8>);
            <basic_string<i8>>::ctor(error);
            let _error = rt::guard(error);
            if !WriteStringToFile(path, <basic_string<i8>>::to_string_view(source), error) {
                Log(
                    log_level::kWarning,
                    *kLog.p(),
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                );
            }
        }
        rt::local!(message, basic_string<i8>);
        <basic_string<i8>>::ctor(message);
        let _message = rt::guard(message);
        let accepted = SyntaxChecker::Accepts((*this).checker_, <basic_string<i8>>::to_string_view(source), message);
        (*this).total_ = (*this).total_.wrapping_add(1);
        if !accepted {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).invalid.base, 0);
            (*this).invalid_ = (*this).invalid_.wrapping_add(1);
            if (*(*this).options_).print_invalid || (*(*this).options_).print {
                PrintProgram(<basic_string<i8>>::__Cr_c_str_const_e0295(title), source);
                rt::printf(c"REJECTED: %s\n".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(message)));
            }
            return;
        }
        if (*(*this).options_).print {
            PrintProgram(<basic_string<i8>>::__Cr_c_str_const_e0295(title), source);
        }
        if (*this).runner_.is_null() {
            return;
        }
        rt::local!(result, ScriptRunner_Result_);
        ScriptRunner_Result_::ctor(result);
        let _result = rt::guard(result);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error_2 = rt::guard(error);
        // The prelude is an execution-time detail (test harness shims); it is
        // never part of the program itself, so it is not printed or saved.
        let mut exec_source = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*(*this).options_).prelude) {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut exec_source, source);
            } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_2.p(),
                    &raw const (*(*this).options_).prelude,
                    c"\n".as_ptr(),
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    &raw mut exec_source,
                    t_2.live(),
                    source,
                );
            }
        }
        let _exec_source = rt::guard(&raw mut exec_source);
        if !ScriptRunner::Run(
            (*this).runner_,
            <basic_string<i8>>::to_string_view(&raw const exec_source),
            result,
            error,
        ) {
            Log(
                log_level::kWarning,
                *kLog.p(),
                c"execution failed: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).executed.base, 0);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*stats).time_us.base,
            (*result).execution.exec_time_us,
        );
        (*this).executed_ = (*this).executed_.wrapping_add(1);
        match (*result).execution.outcome {
            outcome::kSucceeded => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).succeeded.base, 0);
                (*this).succeeded_ = (*this).succeeded_.wrapping_add(1);
            }
            outcome::kFailed => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).failed.base, 0);
                if (*(*this).options_).print_failed {
                    if !(*(*this).options_).print {
                        PrintProgram(<basic_string<i8>>::__Cr_c_str_const_e0295(title), source);
                    }
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        rt::printf(
                            c"FAILED (exit %d): %s\n".as_ptr(),
                            rt::va!(
                                (*result).execution.exit_code,
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    FirstLine(
                                        t_3.p(),
                                        if <basic_string<i8>>::__Cr_empty_const_672c8(
                                            &raw const (*result).execution.stderr_output,
                                        ) {
                                            &raw mut (*result).execution.stdout_output
                                        } else {
                                            &raw mut (*result).execution.stderr_output
                                        },
                                    );
                                    t_3.live()
                                })
                            ),
                        );
                    }
                }
            }
            outcome::kTimedOut => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).timed_out.base, 0);
                if (*(*this).options_).print_failed && !(*(*this).options_).print {
                    PrintProgram(<basic_string<i8>>::__Cr_c_str_const_e0295(title), source);
                }
                if (*(*this).options_).print_failed {
                    rt::printf(c"TIMED OUT\n".as_ptr(), rt::va!());
                }
            }
            outcome::kCrashed => 'switch: {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).crashed.base, 0);
                (*this).crashed_ = (*this).crashed_.wrapping_add(1);
                if (*(*this).options_).audit {
                    rt::local!(signature, basic_string<i8>);
                    {
                        rt::temp!(t_4, CrashSignature);
                        CrashSignature::FromExecution(t_4.p(), &raw const (*result).execution);
                        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(signature, &raw mut (*t_4.live()).text);
                    }
                    let _signature = rt::guard(signature);
                    let p_5 = map_string_usize::__Cr_op_index_string_ref_8ef5c(
                        map_string_map_string_usize::__Cr_op_index_string_ref_7b9c0(&raw mut (*this).crashes_, name),
                        signature,
                    );
                    *p_5 = (*p_5).wrapping_add(1);
                    if !(*(*this).options_).quiet {
                        rt::printf(
                            c"CRASH %s: %s\n".as_ptr(),
                            rt::va!(
                                <basic_string<i8>>::__Cr_c_str_const_e0295(title),
                                <basic_string<i8>>::__Cr_c_str_const_e0295(signature)
                            ),
                        );
                    }
                    break 'switch;
                }
                PrintProgram(<basic_string<i8>>::__Cr_c_str_const_e0295(title), source);
                rt::printf(c"CRASHED (signal %d)\n".as_ptr(), rt::va!((*result).execution.signal));
            }
            _ => {}
        }
        if !vector_BigO::empty(&raw const (*result).new_edges) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).interesting.base, 0);
        }
    }

    #[inline]
    pub unsafe fn total(this: *const Self) -> usize { (*this).total_ }

    #[inline]
    pub unsafe fn invalid(this: *const Self) -> usize { (*this).invalid_ }

    #[inline]
    pub unsafe fn executed(this: *const Self) -> usize { (*this).executed_ }

    #[inline]
    pub unsafe fn succeeded(this: *const Self) -> usize { (*this).succeeded_ }

    #[inline]
    pub unsafe fn crashed(this: *const Self) -> usize { (*this).crashed_ }

    /// The index of the input program being processed (part of --out-dir names).
    #[inline]
    pub unsafe fn set_input_index(this: *mut Self, index: usize) { (*this).input_index_ = index; }

    /// redline audit: one line per generator that crashed, the generator's
    /// largest share of one signature, and the verdict. Returns the number of
    /// generators above the threshold.
    #[inline]
    pub unsafe fn PrintAudit(this: *const Self) -> i32 {
        rt::printf(
            c"\naudit: largest share of one crash signature per generator (threshold %.2f%%)\n".as_ptr(),
            rt::va!((*(*this).options_).threshold),
        );
        let mut failing: i32 = 0;
        let mut begin_1 = map_string_map_string_usize::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
        >(&raw const (*this).crashes_);
        let end_1 = map_string_map_string_usize::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
        >(&raw const (*this).crashes_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            map_string_usize,
            __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
        >(begin_1, end_1)
        {
            let parts =
                __map_const_iterator::<__tree_const_iterator_7675>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, map_string_usize>(parts);
            let signatures = __Cr_get_T_604_94f2d::<basic_string<i8>, map_string_usize>(parts);
            let top = max_element_07c8(
                map_string_usize::begin_const::<
                    __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
                >(signatures),
                map_string_usize::end_const::<__Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>>(
                    signatures,
                ),
                Evaluator_PrintAudit_Lambda { _empty: 0 },
            );
            let samples = *map_string_usize::__Cr_at_string_ref_const_b64b7(&raw const (*this).samples_, name);
            let share: f64 = 100.0
                * (*__map_const_iterator::<__tree_const_iterator_663f>::__Cr_op_arrow_const_d574b(&raw const top))
                    .second as f64
                / samples as f64;
            let over = share > (*(*this).options_).threshold;
            failing = failing.wrapping_add(if over { 1 } else { 0 });
            rt::printf(
                c"  %s %-26s %4llu of %4llu (%5.2f%%)  %s\n".as_ptr(),
                rt::va!(
                    if over { c"FAIL".as_ptr() as *const [i8; 5] } else { c"ok  ".as_ptr() as *const [i8; 5] }
                        as *const i8,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                    (*__map_const_iterator::<__tree_const_iterator_663f>::__Cr_op_arrow_const_d574b(&raw const top))
                        .second as u64,
                    samples as u64,
                    share,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(
                        &raw const (*__map_const_iterator::<__tree_const_iterator_663f>::__Cr_op_arrow_const_d574b(
                            &raw const top
                        ))
                        .first
                    )
                ),
            );
            __map_const_iterator::<__tree_const_iterator_7675>::op_inc(&raw mut begin_1);
        }
        rt::printf(
            c"audit: %zu of %zu generators crashed, %d above the threshold\n".as_ptr(),
            rt::va!(
                map_string_map_string_usize::size(&raw const (*this).crashes_),
                map_string_usize::size(&raw const (*this).samples_),
                failing
            ),
        );
        failing
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evaluator_PrintAudit_Lambda {
    pub _empty: u8,
}

impl Evaluator_PrintAudit_Lambda {
    #[inline]
    pub unsafe fn call_2156(
        this: *const Self,
        a: *const pair_const_string_usize,
        b: *const pair_const_string_usize,
    ) -> bool {
        (*a).second < (*b).second
    }
}

pub unsafe fn RunBench(flags: *const Flags, audit: bool) -> i32 {
    rt::local!(options, Options);
    Options::ctor(options);
    let _options = rt::guard(options);
    if !ParseOptions(flags, options, audit) {
        return kExitUsage;
    }
    let mut mutators = MutatorSet::CreateDefault();
    let _mutators = rt::guard(&raw mut mutators);
    let mut generators = GeneratorSet::CreateDefault();
    let _generators = rt::guard(&raw mut generators);
    if (*options).list {
        rt::printf(c"mutators:\n".as_ptr(), rt::va!());
        let range_1 = MutatorSet::all(mutators.op_arrow());
        for m in rt::each(
            vector_unique_ptr_Mutator::begin_const(range_1).__i_,
            vector_unique_ptr_Mutator::end_const(range_1).__i_,
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::printf(
                    c"  %-14s w=%-4g %s%s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(
                            Component::name((*m).op_arrow() as *const Component)
                        ),
                        Mutator::weight((*m).op_arrow()),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(
                                t_1.p(),
                                {
                                    let this_2 = (*m).op_arrow() as *const Mutator;
                                    Mutator::description(this_2)
                                },
                                rt::zeroed!(allocator<i8>),
                            );
                            t_1.live()
                        }),
                        if Mutator::needs_partner((*m).op_arrow()) {
                            c" [needs partner]".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }
                    ),
                );
            }
        }
        rt::printf(c"generators:\n".as_ptr(), rt::va!());
        let range_2 = GeneratorSet::all(generators.op_arrow());
        for g in rt::each(
            vector_unique_ptr_Generator::begin_const(range_2).__i_,
            vector_unique_ptr_Generator::end_const(range_2).__i_,
        ) {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::printf(
                    c"  %-18s w=%-4g %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(
                            Component::name((*g).op_arrow() as *const Component)
                        ),
                        Generator::weight((*g).op_arrow()),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(
                                t_3.p(),
                                {
                                    let this_4 = (*g).op_arrow() as *const Generator;
                                    Generator::description(this_4)
                                },
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        })
                    ),
                );
            }
        }
        return kExitOk;
    }
    // Inputs.
    let mut inputs = vector_pair_string_string::new(); // name, source
    let _inputs = rt::guard(&raw mut inputs);
    if (*options).generate {
        vector_pair_string_string::emplace_back_i8_array_ref_i8_array_ref_1091::<6, 1>(
            &raw mut inputs,
            c"empty".as_ptr() as *const [i8; 6],
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
    } else if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"source".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_string_ref_i8_array_ref_string_ref_1091_e1ee8(
            &raw mut inputs,
            c"<source>".as_ptr() as *const [i8; 9],
            &raw mut (*options).source,
        );
    } else {
        for path in rt::each(
            vector_string::begin(&raw mut (*options).files).__i_,
            vector_string::end(&raw mut (*options).files).__i_,
        ) {
            rt::local!(source, basic_string<i8>);
            <basic_string<i8>>::ctor(source);
            let _source = rt::guard(source);
            rt::local!(error, basic_string<i8>);
            <basic_string<i8>>::ctor(error);
            let _error = rt::guard(error);
            if !ReadFileToString(path, source, error) {
                Log(
                    log_level::kError,
                    *kLog.p(),
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                );
                return kExitFailure;
            }
            vector_pair_string_string::emplace_back_string_ref_string_ref(&raw mut inputs, path, source);
        }
    }
    if vector_pair_string_string::empty(&raw const inputs) {
        fputs(kUsage.p() as *const i8, *stderr.p());
        return kExitUsage;
    }
    let mut programs = vector_ProgramPtr::new();
    let _programs = rt::guard(&raw mut programs);
    let mut begin_4 = vector_pair_string_string::begin(&raw mut inputs);
    let end_4 = vector_pair_string_string::end(&raw mut inputs);
    while !__Cr_op_eq_T_T_bc68b::<pair_const_string_const_string>(begin_4, end_4) {
        {
            let parts = begin_4.op_deref() as *const pair_const_string_const_string;
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, basic_string<i8>>(parts);
            let source = __Cr_get_T_604_94f2d::<basic_string<i8>, basic_string<i8>>(parts);
            rt::local!(error, basic_string<i8>);
            <basic_string<i8>>::ctor(error);
            let _error_2 = rt::guard(error);
            rt::local!(lineage, Lineage);
            Lineage::ctor(lineage);
            let _lineage = rt::guard(lineage);
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).origin, c"import".as_ptr());
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, name);
            let mut program: shared_ptr<Program, *const Program> = {
                rt::temp!(t_5, Lineage);
                rt::temp!(t_6, shared_ptr<Program>);
                *t_6.p() = Program::Parse(
                    <basic_string<i8>>::to_string_view(source),
                    {
                        Lineage::redline_ctor_Lineage_ref_fa2f5(t_5.p(), lineage);
                        t_5.live()
                    },
                    error,
                );
                shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_6.live())
            };
            let _program = rt::guard(&raw mut program);
            if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
                Log(
                    log_level::kError,
                    *kLog.p(),
                    c"%s: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(error)
                    ),
                );
                return kExitFailure;
            }
            vector_ProgramPtr::__Cr_push_back_T_83bbd(&raw mut programs, &raw const program);
        }
        __wrap_iter::<*mut pair_const_string_const_string>::__Cr_op_inc_0be8d(&raw mut begin_4);
    }
    let mut explicit_partner = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
    let _explicit_partner = rt::guard(&raw mut explicit_partner);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).partner) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor(source);
        let _source_2 = rt::guard(source);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error_3 = rt::guard(error);
        if !ReadFileToString(&raw const (*options).partner, source, error) {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return kExitFailure;
        }
        rt::local!(lineage, Lineage);
        Lineage::ctor(lineage);
        let _lineage_2 = rt::guard(lineage);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).origin, c"import".as_ptr());
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, &raw const (*options).partner);
        {
            rt::temp!(t_7, Lineage);
            rt::temp!(t_8, shared_ptr<Program>);
            *t_8.p() = Program::Parse(
                <basic_string<i8>>::to_string_view(source),
                {
                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_7.p(), lineage);
                    t_7.live()
                },
                error,
            );
            shared_ptr::<Program, *const Program>::op_assign_477(&raw mut explicit_partner, t_8.live());
        }
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(explicit_partner, std::ptr::null_mut::<rt::c_void>()) {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s: %s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*options).partner),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(error)
                ),
            );
            return kExitFailure;
        }
    }
    // Selection.
    let mut selected_mutators = vector_Mutator_ptr::new();
    let _selected_mutators = rt::guard(&raw mut selected_mutators);
    let mut selected_generators = vector_Generator_ptr::new();
    let _selected_generators = rt::guard(&raw mut selected_generators);
    if (*options).generator_mode {
        if vector_string::empty(&raw const (*options).generators) {
            let range_5 = GeneratorSet::all(generators.op_arrow());
            for g in rt::each(
                vector_unique_ptr_Generator::begin_const(range_5).__i_,
                vector_unique_ptr_Generator::end_const(range_5).__i_,
            ) {
                vector_Generator_ptr::__Cr_push_back_T_780bf(&raw mut selected_generators, (*g).get());
            }
        } else {
            for name in rt::each(
                vector_string::begin(&raw mut (*options).generators).__i_,
                vector_string::end(&raw mut (*options).generators).__i_,
            ) {
                let g = GeneratorSet::Find(generators.op_arrow(), <basic_string<i8>>::to_string_view(name));
                if g.is_null() {
                    Log(
                        log_level::kError,
                        *kLog.p(),
                        c"unknown generator '%s' (see --list)".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name)),
                    );
                    return kExitUsage;
                }
                vector_Generator_ptr::__Cr_push_back_T_7444b(&raw mut selected_generators, g);
            }
        }
    } else if vector_string::empty(&raw const (*options).mutators) {
        let range_7 = MutatorSet::all(mutators.op_arrow());
        for m in rt::each(
            vector_unique_ptr_Mutator::begin_const(range_7).__i_,
            vector_unique_ptr_Mutator::end_const(range_7).__i_,
        ) {
            vector_Mutator_ptr::__Cr_push_back_T_780bf(&raw mut selected_mutators, (*m).get());
        }
    } else {
        for name in rt::each(
            vector_string::begin(&raw mut (*options).mutators).__i_,
            vector_string::end(&raw mut (*options).mutators).__i_,
        ) {
            let m = MutatorSet::Find(mutators.op_arrow(), <basic_string<i8>>::to_string_view(name));
            if m.is_null() {
                Log(
                    log_level::kError,
                    *kLog.p(),
                    c"unknown mutator '%s' (see --list)".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name)),
                );
                return kExitUsage;
            }
            vector_Mutator_ptr::__Cr_push_back_T_7444b(&raw mut selected_mutators, m);
        }
    }
    // Oracle and target.
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error_4 = rt::guard(error);
    if !InitializeV8(&raw const (*options).v8_flags, error) {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitFailure;
    }
    rt::local!(checker, SyntaxChecker);
    SyntaxChecker::ctor(checker);
    let _checker = rt::guard(checker);
    let mut runner = unique_ptr_ScriptRunner::new_157();
    let _runner = rt::guard(&raw mut runner);
    let mut discovered = unique_ptr_Environment::new_157();
    let _discovered = rt::guard(&raw mut discovered);
    if (*options).run {
        rt::local!(target, TargetOptions);
        TargetOptions::ctor(target);
        let _target = rt::guard(target);
        if !TargetOptions::FromFlags(flags, target, error) {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return kExitUsage;
        }
        unique_ptr_ScriptRunner::op_assign_unique_ptr_ScriptRunner_ref(
            &raw mut runner,
            &mut rt::scoped(ScriptRunner::Create(target, 0, error)).0,
        );
        if op_eq::<ScriptRunner, __Cr_default_delete_b7b17<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>())
            || !ScriptRunner::Initialize(runner.op_arrow(), error)
        {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return kExitFailure;
        }
        // Like a fuzzing session: ask the target what it offers, so that the
        // generators using the discovered API produce the same code here.
        if (*options).introspect {
            rt::local!(execution, Execution);
            Execution::ctor(execution);
            let _execution = rt::guard(execution);
            let timeout_us: usize = {
                rt::temp!(t_9, FuzzConfig);
                *t_9.p() = rt::zeroed!(FuzzConfig);
                FuzzConfig::ctor(t_9.p());
                rt::f64_to_usize((*t_9.live()).introspect_timeout_ms * 1000.0)
            };
            if ScriptRunner::RunWithoutEvaluation(
                runner.op_arrow(),
                Environment::IntrospectionScript(),
                timeout_us,
                execution,
                error,
            ) && Execution::succeeded(execution)
            {
                unique_ptr_Environment::op_assign_unique_ptr_Environment_ref(
                    &raw mut discovered,
                    &mut rt::scoped(Environment::WithDiscovered(&raw const (*execution).fuzzout, error)).0,
                );
            }
            if op_eq::<Environment, __Cr_default_delete_b7b17<Environment>>(
                discovered,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                Log(
                    log_level::kWarning,
                    *kLog.p(),
                    c"environment introspection failed (%s); using the built-in model".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                );
            } else {
                Log(
                    log_level::kInfo,
                    *kLog.p(),
                    c"environment: %zu globals/namespaces with %zu members discovered in the target".as_ptr(),
                    rt::va!(
                        vector_DiscoveredApi::size(Environment::discovered(discovered.op_arrow())),
                        Environment::discovered_member_count(discovered.op_arrow())
                    ),
                );
            }
        }
    }
    let env: *const Environment = if !op_eq::<Environment, __Cr_default_delete_b7b17<Environment>>(
        discovered,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        discovered.op_deref()
    } else {
        Environment::Default_()
    };
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).out_dir)
        && !MakeDirectories(&raw const (*options).out_dir, error)
    {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitFailure;
    }
    rt::local!(evaluator, Evaluator);
    Evaluator::ctor(evaluator, options, checker, runner.get());
    let _evaluator = rt::guard(evaluator);
    let stopwatch = Stopwatch::new();
    let mut noop: usize = 0;
    let mut mutation_time_us: usize = 0;
    let mut input: usize = 0;
    while input < vector_ProgramPtr::size(&raw const programs) {
        'next: {
            Evaluator::set_input_index(evaluator, input);
            let parent =
                vector_ProgramPtr::op_index(&raw mut programs, input) as *const shared_ptr<Program, *const Program>;
            let mut partner = shared_ptr::<Program, *const Program>::__Cr_new_T_d58d3(explicit_partner);
            let _partner = rt::guard(&raw mut partner);
            if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(
                    &raw mut partner,
                    if vector_ProgramPtr::size(&raw const programs) > 1 {
                        *vector_ProgramPtr::op_index(
                            &raw mut programs,
                            rt::rem(input.wrapping_add(1), vector_ProgramPtr::size(&raw const programs)),
                        )
                    } else {
                        *parent
                    },
                );
            }
            if (*options).generator_mode {
                for g in rt::values(
                    vector_Generator_ptr::begin(&raw mut selected_generators).__i_,
                    vector_Generator_ptr::end(&raw mut selected_generators).__i_,
                ) {
                    let mut i: i32 = 0;
                    while i < (*options).n {
                        'next2: {
                            let mut rng = Random::new(
                                (*options)
                                    .seed
                                    .wrapping_add((i as usize).wrapping_mul(7919))
                                    .wrapping_add(Program::HashSource(<basic_string<i8>>::to_string_view(
                                        Component::name(g as *const Component),
                                    )))
                                    .wrapping_add(input.wrapping_mul(104729)),
                            );
                            let mut tree = Program::CopyTree((*parent).op_arrow());
                            let _tree = rt::guard(&raw mut tree);
                            rt::local!(builder, Builder);
                            Builder::ctor(builder, tree.get(), &raw mut rng);
                            let _builder = rt::guard(builder);
                            let sw = Stopwatch::new();
                            let mut out = __Cr_vector_Statement_ptr_35b77::new();
                            let _out = rt::guard(&raw mut out);
                            let mut slot = Builder_Slot::new();
                            let mut generated = false;
                            if (Generator::requirements(g) & (kClassSlot | kLiteralSlot)) != 0 {
                                // A member generator: a new member of a class body or object
                                // literal of the input.
                                let mut slots = vector_MemberSlot::new();
                                let _slots = rt::guard(&raw mut slots);
                                {
                                    rt::local!(range_10, vector_MemberSlot);
                                    Builder::MemberSlots(range_10, builder);
                                    let _range_10 = rt::guard(range_10);
                                    for s in rt::each(
                                        vector_MemberSlot::begin(range_10).__i_,
                                        vector_MemberSlot::end(range_10).__i_,
                                    ) {
                                        if (*(*s).owner).Is::<{ ClassBody::kKind }>()
                                            == ((Generator::requirements(g) & kClassSlot) != 0)
                                        {
                                            vector_MemberSlot::__Cr_push_back_T_7444b(&raw mut slots, *s);
                                        }
                                    }
                                }
                                let mut members = __Cr_vector_Node_ptr_bfb49::new();
                                let _members = rt::guard(&raw mut members);
                                if !vector_MemberSlot::empty(&raw const slots) {
                                    let mut member_slot =
                                        *Random::Pick_83::<Builder_MemberSlot>(&raw mut rng, &raw mut slots);
                                    rt::local!(ctx, GenContext);
                                    GenContext::ctor_Builder_ref(ctx, builder, generators.op_deref(), env);
                                    let _ctx = rt::guard(ctx);
                                    {
                                        rt::temp!(t_10, Builder_Context);
                                        Builder::ContextAt(t_10.p(), builder, member_slot.owner);
                                        Builder_Context::redline_op_assign_Context_ref_bc580(
                                            &raw mut (*ctx).syntax,
                                            t_10.live(),
                                        );
                                    }
                                    {
                                        rt::temp!(t_11, vector_Variable);
                                        Builder::VisibleAt(t_11.p(), builder, member_slot.owner);
                                        vector_Variable::__Cr_op_assign_T_3184f(&raw mut (*ctx).visible, t_11.live());
                                    }
                                    (*ctx).member_owner = member_slot.owner;
                                    (*ctx).member_out = &raw mut members;
                                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                                        &raw mut (*Component::stats(g as *mut Component)).invocations.base,
                                        0,
                                    );
                                    if FnGenerator::Generate(g as *mut FnGenerator, ctx, &raw mut out)
                                        && !__Cr_vector_Node_ptr_bfb49::empty(&raw const members)
                                    {
                                        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                                            &raw mut (*Component::stats(g as *mut Component)).produced.base,
                                            0,
                                        );
                                        for member in rt::values(
                                            __Cr_vector_Node_ptr_bfb49::begin(&raw mut members).__i_,
                                            __Cr_vector_Node_ptr_bfb49::end(&raw mut members).__i_,
                                        ) {
                                            Builder::InsertMember(builder, &raw const member_slot, member);
                                            member_slot.index = member_slot.index.wrapping_add(1);
                                        }
                                        generated = true;
                                    }
                                }
                                mutation_time_us = mutation_time_us.wrapping_add(Stopwatch::ElapsedUs(&raw const sw));
                                if !generated {
                                    noop = noop.wrapping_add(1);
                                    break 'next2;
                                }
                                {
                                    let mut t_14 = rt::room!(PrintOptions);
                                    rt::temp!(t_12, basic_string<i8>);
                                    rt::temp!(t_13, basic_string<i8>);
                                    Evaluator::Evaluate(
                                        evaluator,
                                        g as *mut Component,
                                        Component::name(g as *const Component),
                                        i,
                                        {
                                            Print(t_12.p(), Tree::root(tree.op_arrow()) as *const Node, {
                                                t_14 = PrintOptions::new();
                                                &raw const t_14
                                            });
                                            t_12.live()
                                        },
                                        {
                                            StringPrintf(
                                                t_13.p(),
                                                c"%zu members".as_ptr(),
                                                rt::va!(__Cr_vector_Node_ptr_bfb49::size(&raw const members)),
                                            );
                                            t_13.live()
                                        },
                                    );
                                }
                                break 'next2;
                            }
                            let mut attempt: i32 = 0;
                            'outer: while attempt < 10 && !generated {
                                'next3: {
                                    slot = Builder::RandomInsertionSlot(builder);
                                    if !Builder_Slot::valid(&raw const slot) {
                                        break 'outer;
                                    }
                                    rt::local!(ctx, GenContext);
                                    MakeGenContext(ctx, builder, &raw const slot, generators.op_deref(), env);
                                    let _ctx_2 = rt::guard(ctx);
                                    if !Generator::Applicable(g, ctx) {
                                        break 'next3;
                                    }
                                    (*ctx).out = &raw mut out;
                                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                                        &raw mut (*Component::stats(g as *mut Component)).invocations.base,
                                        0,
                                    );
                                    if FnGenerator::Generate(g as *mut FnGenerator, ctx, &raw mut out)
                                        && !__Cr_vector_Statement_ptr_35b77::empty(&raw const out)
                                    {
                                        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                                            &raw mut (*Component::stats(g as *mut Component)).produced.base,
                                            0,
                                        );
                                        generated = true;
                                    } else {
                                        __Cr_vector_Statement_ptr_35b77::__Cr_clear_b473f(&raw mut out);
                                    }
                                }
                                attempt = attempt.wrapping_add(1);
                            }
                            mutation_time_us = mutation_time_us.wrapping_add(Stopwatch::ElapsedUs(&raw const sw));
                            if !generated {
                                noop = noop.wrapping_add(1);
                                break 'next2;
                            }
                            Builder::InsertAll(builder, &raw const slot, &raw const out);
                            rt::local!(source, basic_string<i8>);
                            Print(source, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
                            let _source_3 = rt::guard(source);
                            {
                                rt::temp!(t_15, basic_string<i8>);
                                Evaluator::Evaluate(
                                    evaluator,
                                    g as *mut Component,
                                    Component::name(g as *const Component),
                                    i,
                                    source,
                                    {
                                        StringPrintf(
                                            t_15.p(),
                                            c"%zu statements".as_ptr(),
                                            rt::va!(__Cr_vector_Statement_ptr_35b77::size(&raw const out)),
                                        );
                                        t_15.live()
                                    },
                                );
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
                break 'next;
            }
            for m in rt::values(
                vector_Mutator_ptr::begin(&raw mut selected_mutators).__i_,
                vector_Mutator_ptr::end(&raw mut selected_mutators).__i_,
            ) {
                let mut i: i32 = 0;
                while i < (*options).n {
                    'next2: {
                        let mut rng = Random::new(
                            (*options)
                                .seed
                                .wrapping_add((i as usize).wrapping_mul(7919))
                                .wrapping_add(Program::HashSource(<basic_string<i8>>::to_string_view(Component::name(
                                    m as *const Component,
                                ))))
                                .wrapping_add(input.wrapping_mul(104729)),
                        );
                        let sw = Stopwatch::new();
                        rt::local!(detail, basic_string<i8>);
                        <basic_string<i8>>::ctor(detail);
                        let _detail = rt::guard(detail);
                        let mut tree = ApplyMutation(
                            m,
                            (*parent).op_deref(),
                            &raw const partner,
                            &raw mut rng,
                            env,
                            generators.op_deref(),
                            (*options).rounds,
                            detail,
                            std::ptr::null_mut::<vector_ExploreProbe>(),
                        );
                        let _tree_2 = rt::guard(&raw mut tree);
                        mutation_time_us = mutation_time_us.wrapping_add(Stopwatch::ElapsedUs(&raw const sw));
                        if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                            noop = noop.wrapping_add(1);
                            break 'next2;
                        }
                        rt::local!(source, basic_string<i8>);
                        Print(source, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
                        let _source_4 = rt::guard(source);
                        Evaluator::Evaluate(
                            evaluator,
                            m as *mut Component,
                            Component::name(m as *const Component),
                            i,
                            source,
                            detail,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        input = input.wrapping_add(1);
    }
    // Summary.
    let mut components = vector_const_Component_ptr::new();
    let _components = rt::guard(&raw mut components);
    if (*options).generator_mode {
        for g in rt::values(
            vector_Generator_ptr::begin(&raw mut selected_generators).__i_,
            vector_Generator_ptr::end(&raw mut selected_generators).__i_,
        ) {
            vector_const_Component_ptr::__Cr_push_back_T_780bf(&raw mut components, g as *const Component);
        }
    } else {
        for m in rt::values(
            vector_Mutator_ptr::begin(&raw mut selected_mutators).__i_,
            vector_Mutator_ptr::end(&raw mut selected_mutators).__i_,
        ) {
            vector_const_Component_ptr::__Cr_push_back_T_780bf(&raw mut components, m as *const Component);
        }
    }
    rt::local!(table, basic_string<i8>);
    FormatStatsTable(
        table,
        if (*options).generator_mode {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"generators".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"mutators".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            }
        },
        &raw const components,
    );
    let _table = rt::guard(table);
    fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(table), *stdout.p());
    if !(*options).generator_mode {
        rt::local!(gtable, basic_string<i8>);
        {
            rt::temp!(t_16, vector_const_Component_ptr);
            FormatStatsTable(
                gtable,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"generators (used by mutators)".as_ptr(),
                    __size_: 29,
                    _of: std::marker::PhantomData,
                },
                {
                    GeneratorSet::Components(t_16.p(), generators.op_arrow());
                    t_16.live()
                },
            );
        }
        let _gtable = rt::guard(gtable);
        fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(gtable), *stdout.p());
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
    if !op_eq::<ScriptRunner, __Cr_default_delete_b7b17<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>()) {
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
            Stopwatch::ElapsedSeconds(&raw const stopwatch)
        ),
    );
    if (*options).audit && Evaluator::PrintAudit(evaluator) > 0 {
        return kExitFailure;
    }
    kExitOk
}

pub unsafe fn Run(flags: *const Flags) -> i32 {
    RunBench(flags, /* audit= */ false)
}

pub unsafe fn RunAudit(flags: *const Flags) -> i32 {
    RunBench(flags, /* audit= */ true)
}

pub static kMutateCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"mutate".as_ptr(),
    summary: c"apply mutators/generators to a program and measure validity".as_ptr(),
    usage: kUsage.p() as *const i8,
    run: Some(Run),
});

pub static kAuditCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"audit".as_ptr(),
    summary: c"overfitting check: crash signatures per generator, against a threshold".as_ptr(),
    usage: kAuditUsage.p() as *const i8,
    run: Some(RunAudit),
});
