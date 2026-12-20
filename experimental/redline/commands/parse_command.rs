// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/parse_command.cc

use crate::experimental::redline::base::file_util::ReadFileToString;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::fast::ast::{CountNodes, Node};
use crate::experimental::redline::fast::parser::{ComputeLineColumn, ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::{RenameAllBindings, RenameScope, ScopeAnalysis, rename_scope};
use crate::experimental::redline::fast::tree::Tree;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_const_string};
use crate::lib::__vector::vector::{
    __Cr_vector_Identifier_ptr_0287e, __Cr_vector_Scope_ptr_89828, vector_Binding_ptr, vector_pair_string_string,
    vector_string,
};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;

// "redline parse": parses JavaScript into FAST, optionally prints it back and
// checks that printing is a fixpoint (parse -> print -> parse -> print gives
// the same text). This is the smallest black-box test of the frontend.

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"parse".as_ptr());

pub static kUsage: rt::Const<[i8; 914]> = rt::Const::new(rt::chars(b"usage: redline parse [flags] FILE...\n       redline parse [flags] --source=CODE\n\nParses JavaScript into the fuzzer's AST (FAST) and checks that\nprinting it is a fixpoint. Exit status is non-zero if any input\nfails to parse or to round-trip.\n\nflags:\n  --source=CODE      parse this snippet instead of files\n  --print            print the program as JavaScript\n  --compact          print everything on one line\n  --ids              annotate printed statements with node ids\n  --no-fixpoint      skip the print/reparse/print check\n  --no-natives       reject %Native() calls\n  --strict           parse as strict mode code\n  --scopes           dump the scope analysis (scopes, bindings, refs)\n  --rename[=all]     rename all variables (or also functions/classes)\n                     to fresh names before printing\n  --stats            print node count and timings per input\n  --quiet            only report failures\n"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Outcome {
    pub parsed: bool,
    pub fixpoint: bool,
    pub nodes: usize,
    pub parse_ms: f64,
    pub print_ms: f64,
    pub message: basic_string<i8>,
}

impl rt::Destroy for Outcome {
    #[inline(always)]
    unsafe fn destroy(this: *mut Outcome) { Outcome::dtor(this) }
}

impl Outcome {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).parsed = false;
        (*this).fixpoint = true;
        (*this).nodes = 0;
        (*this).parse_ms = 0.0;
        (*this).print_ms = 0.0;
        <basic_string<i8>>::ctor(&raw mut (*this).message);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeFlags {
    pub dump: bool,
    pub rename: bool,
    pub rename_scope: RenameScope,
}

impl ScopeFlags {
    #[inline]
    pub unsafe fn new() -> Self { Self { dump: false, rename: false, rename_scope: rename_scope::kVariables } }
}

pub unsafe fn ProcessOne(
    ret: *mut Outcome,
    name: *const basic_string<i8>,
    source: *const basic_string<i8>,
    parse_options: *const ParseOptions,
    print_options: *const PrintOptions,
    do_print: bool,
    do_fixpoint: bool,
    scope_flags: *const ScopeFlags,
) {
    Outcome::ctor(ret);
    let _outcome = rt::guard(ret);
    rt::local!(error, ParseError);
    ParseError::ctor(error);
    let _error = rt::guard(error);
    let mut stopwatch = Stopwatch::new();
    let mut tree = Parser::ParseScript(<basic_string<i8>>::to_string_view(source), parse_options, error);
    let _tree = rt::guard(&raw mut tree);
    (*ret).parse_ms = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
    if !tree.to_bool() {
        {
            rt::temp!(t_1, basic_string<i8>);
            ParseError::ToString(t_1.p(), error);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message, t_1.live());
        }
        core::mem::forget(_outcome);
        return;
    }
    (*ret).parsed = true;
    (*ret).nodes = CountNodes(Tree::root(tree.op_arrow()) as *const Node);
    if (*scope_flags).dump || (*scope_flags).rename {
        Stopwatch::Restart(&raw mut stopwatch);
        let mut analysis = ScopeAnalysis::Analyze(tree.get());
        let _analysis = rt::guard(&raw mut analysis);
        let scope_ms = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
        if (*scope_flags).dump {
            rt::local!(dump, basic_string<i8>);
            ScopeAnalysis::Dump(dump, analysis.op_arrow());
            let _dump = rt::guard(dump);
            fwrite(
                <basic_string<i8>>::__Cr_data_2ff9e(dump) as *const rt::c_void,
                1,
                <basic_string<i8>>::__Cr_size_const_a6eef(dump),
                *stdout.p(),
            );
            rt::printf(
                c"%zu scopes, %zu bindings, %zu unresolved, %.2f ms\n".as_ptr(),
                rt::va!(
                    __Cr_vector_Scope_ptr_89828::size(ScopeAnalysis::scopes(analysis.op_arrow())),
                    vector_Binding_ptr::size(ScopeAnalysis::bindings(analysis.op_arrow())),
                    __Cr_vector_Identifier_ptr_0287e::size(ScopeAnalysis::unresolved(analysis.op_arrow())),
                    scope_ms
                ),
            );
        }
        if (*scope_flags).rename {
            let renamed = RenameAllBindings(
                tree.get(),
                analysis.get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                (*scope_flags).rename_scope,
            );
            Log(
                log_level::kVerbose,
                *kLog.p(),
                c"%s: renamed %zu bindings".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), renamed),
            );
        }
    }
    if !do_print && !do_fixpoint {
        core::mem::forget(_outcome);
        return;
    }
    Stopwatch::Restart(&raw mut stopwatch);
    rt::local!(printed, basic_string<i8>);
    Print(printed, Tree::root(tree.op_arrow()) as *const Node, print_options);
    let _printed = rt::guard(printed);
    (*ret).print_ms = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
    if do_print {
        fwrite(
            <basic_string<i8>>::__Cr_data_2ff9e(printed) as *const rt::c_void,
            1,
            <basic_string<i8>>::__Cr_size_const_a6eef(printed),
            *stdout.p(),
        );
        if <basic_string<i8>>::__Cr_empty_const_672c8(printed) || *<basic_string<i8>>::back(printed) as u8 != b'\n' {
            fputc(b'\n' as i32, *stdout.p());
        }
    }
    if do_fixpoint {
        // Node id comments are not part of the language; reparse without them.
        let mut plain = *print_options;
        plain.node_ids = false;
        let mut first = rt::room!(basic_string<i8>);
        if plain.node_ids == (*print_options).node_ids {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut first, printed);
        } else {
            Print(&raw mut first, Tree::root(tree.op_arrow()) as *const Node, &raw const plain);
        }
        let _first = rt::guard(&raw mut first);
        rt::local!(reparse_error, ParseError);
        ParseError::ctor(reparse_error);
        let _reparse_error = rt::guard(reparse_error);
        let mut second =
            Parser::ParseScript(<basic_string<i8>>::to_string_view(&raw const first), parse_options, reparse_error);
        let _second = rt::guard(&raw mut second);
        if !second.to_bool() {
            (*ret).fixpoint = false;
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"printed program does not reparse: ".as_ptr(), {
                    ParseError::ToString(t_3.p(), reparse_error);
                    t_3.live()
                });
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message, t_2.live());
            }
            core::mem::forget(_outcome);
            return;
        }
        rt::local!(again, basic_string<i8>);
        Print(again, Tree::root(second.op_arrow()) as *const Node, &raw const plain);
        let _again = rt::guard(again);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(again, &raw const first) {
            (*ret).fixpoint = false;
            // Find the first differing line for the report.
            let mut pos: usize = 0;
            let limit = <basic_string<i8>>::__Cr_size_const_a6eef(&raw const first)
                .min(<basic_string<i8>>::__Cr_size_const_a6eef(again));
            while pos < limit
                && *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut first, pos)
                    == *<basic_string<i8>>::__Cr_op_index_usize_7901d(again, pos)
            {
                pos = pos.wrapping_add(1);
            }
            let mut line: i32 = 0;
            let mut column: i32 = 0;
            ComputeLineColumn(
                <basic_string<i8>>::to_string_view(&raw const first),
                pos as i32,
                &raw mut line,
                &raw mut column,
            );
            let mut line_start = <basic_string<i8>>::rfind(
                &raw const first,
                b'\n' as i8,
                if pos == 0 { 0 } else { pos.wrapping_sub(1) },
            );
            line_start = if line_start == usize::MAX { 0 } else { line_start.wrapping_add(1) };
            let line_end = <basic_string<i8>>::find(&raw const first, b'\n' as i8, pos);
            let line_end2 = <basic_string<i8>>::find(again, b'\n' as i8, pos);
            {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                StringPrintf(
                    t_4.p(),
                    c"print is not a fixpoint at %d:%d\n  first:  %s\n  second: %s".as_ptr(),
                    rt::va!(
                        line,
                        column,
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                t_5.p(),
                                &raw const first,
                                line_start,
                                line_end.wrapping_sub(line_start),
                            );
                            t_5.live()
                        }),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                t_6.p(),
                                again,
                                line_start,
                                line_end2.wrapping_sub(line_start),
                            );
                            t_6.live()
                        })
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message, t_4.live());
            }
        }
        if CountNodes(Tree::root(second.op_arrow()) as *const Node) != (*ret).nodes && (*ret).fixpoint {
            // Not necessarily wrong (e.g. parentheses are not nodes) but worth
            // knowing about while the printer is young.
            Log(
                log_level::kVerbose,
                *kLog.p(),
                c"%s: node count changed on reparse: %zu -> %zu".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                    (*ret).nodes,
                    CountNodes(Tree::root(second.op_arrow()) as *const Node)
                ),
            );
        }
    }
    core::mem::forget(_outcome);
}

pub unsafe fn RunParse(flags: *const Flags) -> i32 {
    let mut parse_options = ParseOptions::new();
    parse_options.allow_natives_syntax = !Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"no-natives".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        false,
    );
    parse_options.strict = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"strict".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        false,
    );
    let mut print_options = PrintOptions::new();
    print_options.pretty = !Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"compact".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        false,
    );
    print_options.node_ids = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> { __data_: c"ids".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
        false,
    );
    let mut do_print = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"print".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        false,
    ) || print_options.node_ids;
    let do_fixpoint = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fixpoint".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        true,
    );
    let stats = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"stats".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        false,
    );
    let quiet = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"quiet".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        false,
    );
    let mut scope_flags = ScopeFlags::new();
    scope_flags.dump = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"scopes".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        false,
    );
    if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"rename".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        scope_flags.rename = true;
        rt::local!(which, basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            Flags::GetString(
                which,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rename".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
            );
        }
        let _which = rt::guard(which);
        scope_flags.rename_scope = if op_eq_i8_char_traits_i8_allocator_i8(which, c"all".as_ptr()) {
            rename_scope::kAll
        } else {
            rename_scope::kVariables
        };
        do_print = do_print || !scope_flags.dump;
    }
    rt::local!(inline_source, basic_string<i8>);
    {
        rt::temp!(t_2, basic_string<i8>);
        Flags::GetString(
            inline_source,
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
    }
    let _inline_source = rt::guard(inline_source);
    let mut inputs = vector_pair_string_string::new();
    let _inputs = rt::guard(&raw mut inputs);
    if Flags::Has(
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
            inline_source,
        );
    }
    let range_1 = Flags::positional(flags);
    for path in rt::each(vector_string::begin_const(range_1).__i_, vector_string::end_const(range_1).__i_) {
        rt::local!(contents, basic_string<i8>);
        <basic_string<i8>>::ctor(contents);
        let _contents = rt::guard(contents);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !ReadFileToString(path, contents, error) {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return kExitFailure;
        }
        vector_pair_string_string::emplace_back_string_ref_string(&raw mut inputs, path, contents);
    }
    if vector_pair_string_string::empty(&raw const inputs) {
        fputs(kUsage.p() as *const i8, *stderr.p());
        return kExitUsage;
    }
    let mut failures: i32 = 0;
    let mut total_nodes: usize = 0;
    let mut total_parse_ms: f64 = 0.0;
    let mut begin_2 = vector_pair_string_string::begin(&raw mut inputs);
    let end_2 = vector_pair_string_string::end(&raw mut inputs);
    while !__Cr_op_eq_T_T_bc68b::<pair_const_string_const_string>(begin_2, end_2) {
        'next: {
            let parts = begin_2.op_deref() as *const pair_const_string_const_string;
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, basic_string<i8>>(parts);
            let source = __Cr_get_T_604_94f2d::<basic_string<i8>, basic_string<i8>>(parts);
            rt::local!(outcome, Outcome);
            ProcessOne(
                outcome,
                name,
                source,
                &raw const parse_options,
                &raw const print_options,
                do_print,
                do_fixpoint,
                &raw const scope_flags,
            );
            let _outcome = rt::guard(outcome);
            total_nodes = total_nodes.wrapping_add((*outcome).nodes);
            total_parse_ms += (*outcome).parse_ms;
            if !(*outcome).parsed {
                failures = failures.wrapping_add(1);
                rt::printf(
                    c"FAIL %s: %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*outcome).message)
                    ),
                );
                break 'next;
            }
            if !(*outcome).fixpoint {
                failures = failures.wrapping_add(1);
                rt::printf(
                    c"FAIL %s: %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*outcome).message)
                    ),
                );
                break 'next;
            }
            if !quiet && !do_print {
                rt::printf(
                    c"OK   %s: %zu nodes\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), (*outcome).nodes),
                );
            }
            if stats {
                rt::printf(
                    c"     %s: parse %.2f ms, print %.2f ms, %.1f MB/s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                        (*outcome).parse_ms,
                        (*outcome).print_ms,
                        if (*outcome).parse_ms > 0.0 {
                            <basic_string<i8>>::__Cr_size_const_a6eef(source) as f64
                                / 1e6
                                / ((*outcome).parse_ms / 1000.0)
                        } else {
                            0.0f64
                        }
                    ),
                );
            }
        }
        __wrap_iter::<*mut pair_const_string_const_string>::__Cr_op_inc_0be8d(&raw mut begin_2);
    }
    if vector_pair_string_string::size(&raw const inputs) > 1 || stats {
        rt::printf(
            c"%zu inputs, %d failed, %llu nodes, parse %.1f ms total\n".as_ptr(),
            rt::va!(vector_pair_string_string::size(&raw const inputs), failures, total_nodes as u64, total_parse_ms),
        );
    }
    if failures == 0 { kExitOk } else { kExitFailure }
}

pub static kParseCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"parse".as_ptr(),
    summary: c"Parse JavaScript into FAST and check print round-trip".as_ptr(),
    usage: kUsage.p() as *const i8,
    run: Some(RunParse),
});
