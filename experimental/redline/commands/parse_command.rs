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
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Binding_ptr, vector_Identifier_ptr, vector_Scope_ptr,
};
use crate::experimental::redline::fast::ast::{CountNodes, Node};
use crate::experimental::redline::fast::parser::{ComputeLineColumn, ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::{RenameAllBindings, RenameScope, ScopeAnalysis, rename_scope};
use crate::experimental::redline::fast::tree::Tree;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::__iterator::wrap_iter::__wrap_iter_pair_string_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::{vector_pair_string_string, vector_string};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_pair_string_string_ptr_ref;
use crate::src::copies::lib::__utility::pair::{get_0_string_string, get_1_string_string};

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
    pub message: string,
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
        string::ctor(&raw mut (*this).message);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).message); }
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
    name: *const string,
    source: *const string,
    parse_options: *const ParseOptions,
    print_options: *const PrintOptions,
    do_print: bool,
    do_fixpoint: bool,
    scope_flags: *const ScopeFlags,
) {
    Outcome::ctor(ret);
    let _outcome = rt::guard(ret);
    let mut error = rt::room!(ParseError);
    ParseError::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    let mut stopwatch = Stopwatch::new();
    let mut tree = Parser::ParseScript(string::to_string_view(source), parse_options, &raw mut error);
    let _tree = rt::guard(&raw mut tree);
    (*ret).parse_ms = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
    if !tree.to_bool() {
        {
            rt::temp!(t_1, string);
            ParseError::ToString(t_1.p(), &raw const error);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message, t_1.live())
        };
        _outcome.forget();
        return;
    }
    (*ret).parsed = true;
    (*ret).nodes = CountNodes(Tree::root(tree.op_arrow()) as *const Node);
    if (*scope_flags).dump || (*scope_flags).rename {
        Stopwatch::Restart(&raw mut stopwatch);
        let mut analysis = ScopeAnalysis::Analyze(tree.get());
        let _analysis = rt::guard(&raw mut analysis);
        let scope_ms: f64 = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
        if (*scope_flags).dump {
            let mut dump = rt::room!(string);
            ScopeAnalysis::Dump(&raw mut dump, analysis.op_arrow());
            let _dump = rt::guard(&raw mut dump);
            fwrite(string::data(&raw mut dump) as *const rt::c_void, 1, string::size(&raw const dump), *stdout.p());
            rt::printf(
                c"%zu scopes, %zu bindings, %zu unresolved, %.2f ms\n".as_ptr(),
                rt::va!(
                    vector_Scope_ptr::size(ScopeAnalysis::scopes(analysis.op_arrow())),
                    vector_Binding_ptr::size(ScopeAnalysis::bindings(analysis.op_arrow())),
                    vector_Identifier_ptr::size(ScopeAnalysis::unresolved(analysis.op_arrow())),
                    scope_ms
                ),
            );
        }
        if (*scope_flags).rename {
            let renamed = RenameAllBindings(
                tree.get(),
                analysis.get(),
                string_view { __data_: c"v".as_ptr(), __size_: 1 },
                (*scope_flags).rename_scope,
            );
            Log(
                log_level::kVerbose,
                *kLog.p(),
                c"%s: renamed %zu bindings".as_ptr(),
                rt::va!(string::c_str(name), renamed),
            );
        }
    }
    if !do_print && !do_fixpoint {
        _outcome.forget();
        return;
    }
    Stopwatch::Restart(&raw mut stopwatch);
    let mut printed = rt::room!(string);
    Print(&raw mut printed, Tree::root(tree.op_arrow()) as *const Node, print_options);
    let _printed = rt::guard(&raw mut printed);
    (*ret).print_ms = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
    if do_print {
        fwrite(string::data(&raw mut printed) as *const rt::c_void, 1, string::size(&raw const printed), *stdout.p());
        if string::empty(&raw const printed) || *string::back(&raw mut printed) as u8 != b'\n' {
            fputc(b'\n' as i32, *stdout.p());
        }
    }
    if do_fixpoint {
        // Node id comments are not part of the language; reparse without them.
        let mut plain = *print_options;
        plain.node_ids = false;
        let mut first = rt::room!(string);
        if plain.node_ids == (*print_options).node_ids {
            string::__Cr_ctor_string_ref_366d5(&raw mut first, &raw const printed);
        } else {
            Print(&raw mut first, Tree::root(tree.op_arrow()) as *const Node, &raw const plain);
        }
        let _first = rt::guard(&raw mut first);
        let mut reparse_error = rt::room!(ParseError);
        ParseError::ctor(&raw mut reparse_error);
        let _reparse_error = rt::guard(&raw mut reparse_error);
        let mut second =
            Parser::ParseScript(string::to_string_view(&raw const first), parse_options, &raw mut reparse_error);
        let _second = rt::guard(&raw mut second);
        if !second.to_bool() {
            (*ret).fixpoint = false;
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"printed program does not reparse: ".as_ptr(), {
                    ParseError::ToString(t_3.p(), &raw const reparse_error);
                    t_3.live()
                });
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message, t_2.live())
            };
            _outcome.forget();
            return;
        }
        let mut again = rt::room!(string);
        Print(&raw mut again, Tree::root(second.op_arrow()) as *const Node, &raw const plain);
        let _again = rt::guard(&raw mut again);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const again, &raw const first) {
            (*ret).fixpoint = false;
            // Find the first differing line for the report.
            let mut pos: usize = 0;
            let limit: usize = string::size(&raw const first).min(string::size(&raw const again));
            while pos < limit && *string::op_index(&raw mut first, pos) == *string::op_index(&raw mut again, pos) {
                pos = pos.wrapping_add(1);
            }
            let mut line: i32 = 0;
            let mut column: i32 = 0;
            ComputeLineColumn(string::to_string_view(&raw const first), pos as i32, &raw mut line, &raw mut column);
            let mut line_start =
                string::rfind(&raw const first, b'\n' as i8, if pos == 0 { 0 } else { pos.wrapping_sub(1) });
            line_start = if line_start == usize::MAX { 0 } else { line_start.wrapping_add(1) };
            let line_end = string::find(&raw const first, b'\n' as i8, pos);
            let line_end2 = string::find(&raw const again, b'\n' as i8, pos);
            {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_4, string);
                StringPrintf(
                    t_4.p(),
                    c"print is not a fixpoint at %d:%d\n  first:  %s\n  second: %s".as_ptr(),
                    rt::va!(
                        line,
                        column,
                        string::c_str({
                            string::substr(t_5.p(), &raw const first, line_start, line_end.wrapping_sub(line_start));
                            t_5.live()
                        }),
                        string::c_str({
                            string::substr(t_6.p(), &raw const again, line_start, line_end2.wrapping_sub(line_start));
                            t_6.live()
                        })
                    ),
                );
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message, t_4.live())
            };
        }
        if CountNodes(Tree::root(second.op_arrow()) as *const Node) != (*ret).nodes && (*ret).fixpoint {
            Log(
                log_level::kVerbose,
                *kLog.p(),
                c"%s: node count changed on reparse: %zu -> %zu".as_ptr(),
                rt::va!(string::c_str(name), (*ret).nodes, CountNodes(Tree::root(second.op_arrow()) as *const Node)),
            );
        }
    }
    _outcome.forget();
}

pub unsafe fn RunParse(flags: *const Flags) -> i32 {
    let mut parse_options = ParseOptions::new();
    parse_options.allow_natives_syntax =
        !Flags::GetBool(flags, string_view { __data_: c"no-natives".as_ptr(), __size_: 10 }, false);
    parse_options.strict = Flags::GetBool(flags, string_view { __data_: c"strict".as_ptr(), __size_: 6 }, false);
    let mut print_options = PrintOptions::new();
    print_options.pretty = !Flags::GetBool(flags, string_view { __data_: c"compact".as_ptr(), __size_: 7 }, false);
    print_options.node_ids = Flags::GetBool(flags, string_view { __data_: c"ids".as_ptr(), __size_: 3 }, false);
    let mut do_print: bool =
        Flags::GetBool(flags, string_view { __data_: c"print".as_ptr(), __size_: 5 }, false) || print_options.node_ids;
    let do_fixpoint = Flags::GetBool(flags, string_view { __data_: c"fixpoint".as_ptr(), __size_: 8 }, true);
    let stats = Flags::GetBool(flags, string_view { __data_: c"stats".as_ptr(), __size_: 5 }, false);
    let quiet = Flags::GetBool(flags, string_view { __data_: c"quiet".as_ptr(), __size_: 5 }, false);
    let mut scope_flags = ScopeFlags::new();
    scope_flags.dump = Flags::GetBool(flags, string_view { __data_: c"scopes".as_ptr(), __size_: 6 }, false);
    if Flags::Has(flags, string_view { __data_: c"rename".as_ptr(), __size_: 6 }) {
        scope_flags.rename = true;
        let mut which = rt::room!(string);
        {
            rt::temp!(t_1, string);
            Flags::GetString(&raw mut which, flags, string_view { __data_: c"rename".as_ptr(), __size_: 6 }, {
                string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        let _which = rt::guard(&raw mut which);
        scope_flags.rename_scope = if op_eq_i8_char_traits_i8_allocator_i8(&raw const which, c"all".as_ptr()) {
            rename_scope::kAll
        } else {
            rename_scope::kVariables
        };
        do_print = do_print || !scope_flags.dump;
    }
    let mut inline_source = rt::room!(string);
    {
        rt::temp!(t_2, string);
        Flags::GetString(&raw mut inline_source, flags, string_view { __data_: c"source".as_ptr(), __size_: 6 }, {
            string::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            t_2.live()
        });
    }
    let _inline_source = rt::guard(&raw mut inline_source);
    let mut inputs = vector_pair_string_string::new();
    let _inputs = rt::guard(&raw mut inputs);
    if Flags::Has(flags, string_view { __data_: c"source".as_ptr(), __size_: 6 }) {
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_string_ref_i8_array_ref_string_ref_1084_e1ee8(
            &raw mut inputs,
            c"<source>".as_ptr() as *const [i8; 9],
            &raw mut inline_source,
        );
    }
    let range_1: *const vector_string = Flags::positional(flags);
    for path in
        rt::each(vector_string::__Cr_begin_const_912fb(range_1).__i_, vector_string::__Cr_end_const_a4519(range_1).__i_)
    {
        let mut contents = rt::room!(string);
        string::ctor(&raw mut contents);
        let _contents = rt::guard(&raw mut contents);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error = rt::guard(&raw mut error);
        if !ReadFileToString(path, &raw mut contents, &raw mut error) {
            Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
            return kExitFailure;
        }
        vector_pair_string_string::emplace_back_string_ref_string(&raw mut inputs, path, &raw mut contents);
    }
    if vector_pair_string_string::__Cr_empty_const_7a811(&raw const inputs) {
        fputs(kUsage.p() as *const i8, *stderr.p());
        return kExitUsage;
    }
    let mut failures: i32 = 0;
    let mut total_nodes: usize = 0;
    let mut total_parse_ms: f64 = 0.0;
    let mut begin_2 = vector_pair_string_string::__Cr_begin_5f106(&raw mut inputs);
    let end_2 = vector_pair_string_string::__Cr_end_7b29e(&raw mut inputs);
    while !op_eq___wrap_iter_pair_string_string_ptr_ref(begin_2, end_2) {
        'next: {
            let parts: *const pair_string_string = begin_2.op_deref();
            let name: *const string = get_0_string_string(parts);
            let source: *const string = get_1_string_string(parts);
            let mut outcome = rt::room!(Outcome);
            ProcessOne(
                &raw mut outcome,
                name,
                source,
                &raw const parse_options,
                &raw const print_options,
                do_print,
                do_fixpoint,
                &raw const scope_flags,
            );
            let _outcome = rt::guard(&raw mut outcome);
            total_nodes = total_nodes.wrapping_add(outcome.nodes);
            total_parse_ms += outcome.parse_ms;
            if !outcome.parsed {
                failures = failures.wrapping_add(1);
                rt::printf(
                    c"FAIL %s: %s\n".as_ptr(),
                    rt::va!(string::c_str(name), string::c_str(&raw const outcome.message)),
                );
                break 'next;
            }
            if !outcome.fixpoint {
                failures = failures.wrapping_add(1);
                rt::printf(
                    c"FAIL %s: %s\n".as_ptr(),
                    rt::va!(string::c_str(name), string::c_str(&raw const outcome.message)),
                );
                break 'next;
            }
            if !quiet && !do_print {
                rt::printf(c"OK   %s: %zu nodes\n".as_ptr(), rt::va!(string::c_str(name), outcome.nodes));
            }
            if stats {
                rt::printf(
                    c"     %s: parse %.2f ms, print %.2f ms, %.1f MB/s\n".as_ptr(),
                    rt::va!(
                        string::c_str(name),
                        outcome.parse_ms,
                        outcome.print_ms,
                        if outcome.parse_ms > 0.0 {
                            string::size(source) as f64 / 1e6 / (outcome.parse_ms / 1000.0)
                        } else {
                            0.0f64
                        }
                    ),
                );
            }
        }
        __wrap_iter_pair_string_string_ptr::op_inc(&raw mut begin_2);
    }
    if vector_pair_string_string::__Cr_size_const_14178(&raw const inputs) > 1 || stats {
        rt::printf(
            c"%zu inputs, %d failed, %llu nodes, parse %.1f ms total\n".as_ptr(),
            rt::va!(
                vector_pair_string_string::__Cr_size_const_14178(&raw const inputs),
                failures,
                total_nodes as u64,
                total_parse_ms
            ),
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
