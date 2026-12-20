// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/parse_command.cc

use crate::experimental::redline::base::file_util::read_file_to_string;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::fast::ast::{Node, count_nodes};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser, compute_line_column};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::{RenameScope, ScopeAnalysis, rename_all_bindings};
use crate::experimental::redline::fast::tree::Tree;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{UniquePtrScopeAnalysis, UniquePtrTree, allocator};
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{
    VectorBinding, VectorIdentifier, VectorScopePtrAllocator, VectorStringAllocator, VectorStringPairAllocatorString,
};

// "redline parse": parses JavaScript into FAST, optionally prints it back and
// checks that printing is a fixpoint (parse -> print -> parse -> print gives
// the same text). This is the smallest black-box test of the frontend.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"parse".as_ptr());

pub static USAGE: rt::Const<[i8; 914]> = rt::Const::new(rt::chars(b"usage: redline parse [flags] FILE...\n       redline parse [flags] --source=CODE\n\nParses JavaScript into the fuzzer's AST (FAST) and checks that\nprinting it is a fixpoint. Exit status is non-zero if any input\nfails to parse or to round-trip.\n\nflags:\n  --source=CODE      parse this snippet instead of files\n  --print            print the program as JavaScript\n  --compact          print everything on one line\n  --ids              annotate printed statements with node ids\n  --no-fixpoint      skip the print/reparse/print check\n  --no-natives       reject %Native() calls\n  --strict           parse as strict mode code\n  --scopes           dump the scope analysis (scopes, bindings, refs)\n  --rename[=all]     rename all variables (or also functions/classes)\n                     to fresh names before printing\n  --stats            print node count and timings per input\n  --quiet            only report failures\n"));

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

impl Outcome {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).parsed = false;
        (*this).fixpoint = true;
        (*this).nodes = 0;
        (*this).parse_ms = 0.0;
        (*this).print_ms = 0.0;
        <basic_string<i8>>::construct(&raw mut (*this).message);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).message); }
}

impl rt::Destroy for Outcome {
    #[inline(always)]
    unsafe fn destroy(this: *mut Outcome) { Outcome::destroy(this) }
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
    pub unsafe fn new() -> Self { Self { dump: false, rename: false, rename_scope: RenameScope::Variables } }
}

pub unsafe fn process_one(
    ret: *mut Outcome,
    name: *const basic_string<i8>,
    source: *const basic_string<i8>,
    parse_options: *const ParseOptions,
    print_options: *const PrintOptions,
    do_print: bool,
    do_fixpoint: bool,
    scope_flags: *const ScopeFlags,
) {
    Outcome::construct(ret);
    let _outcome = rt::guard(ret);
    rt::object!(error = ParseError::construct());
    let mut stopwatch = Stopwatch::new();
    rt::scoped!(
        UniquePtrTree,
        tree = Parser::parse_script(<basic_string<i8>>::to_string_view(source), parse_options, error)
    );
    (*ret).parse_ms = Stopwatch::elapsed_us(&raw const stopwatch) as f64 / 1000.0;
    if !tree.to_bool() {
        {
            rt::temp!(t, basic_string<i8>);
            ParseError::to_string(t.p(), error);
            <basic_string<i8>>::assign_move(&raw mut (*ret).message, t.live());
        }
        core::mem::forget(_outcome);
        return;
    }
    (*ret).parsed = true;
    (*ret).nodes = count_nodes(Tree::root(tree.arrow()) as *const Node);
    if (*scope_flags).dump || (*scope_flags).rename {
        Stopwatch::restart(&raw mut stopwatch);
        rt::scoped!(UniquePtrScopeAnalysis, analysis = ScopeAnalysis::analyze(tree.get()));
        let scope_ms = Stopwatch::elapsed_us(&raw const stopwatch) as f64 / 1000.0;
        if (*scope_flags).dump {
            rt::object!(basic_string<i8>, dump = ScopeAnalysis::dump(analysis.arrow()));
            fwrite(
                <basic_string<i8>>::data_mut(dump) as *const rt::c_void,
                1,
                <basic_string<i8>>::size(dump),
                *stdout.p(),
            );
            rt::printf(
                c"%zu scopes, %zu bindings, %zu unresolved, %.2f ms\n".as_ptr(),
                rt::va!(
                    VectorScopePtrAllocator::size(ScopeAnalysis::scopes(analysis.arrow())),
                    VectorBinding::size(ScopeAnalysis::bindings(analysis.arrow())),
                    VectorIdentifier::size(ScopeAnalysis::unresolved(analysis.arrow())),
                    scope_ms
                ),
            );
        }
        if (*scope_flags).rename {
            let renamed = rename_all_bindings(
                tree.get(),
                analysis.get(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                (*scope_flags).rename_scope,
            );
            log(
                LogLevel::Verbose,
                *LOG.p(),
                c"%s: renamed %zu bindings".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(name), renamed),
            );
        }
    }
    if !do_print && !do_fixpoint {
        core::mem::forget(_outcome);
        return;
    }
    Stopwatch::restart(&raw mut stopwatch);
    rt::object!(basic_string<i8>, printed = print(Tree::root(tree.arrow()) as *const Node, print_options));
    (*ret).print_ms = Stopwatch::elapsed_us(&raw const stopwatch) as f64 / 1000.0;
    if do_print {
        fwrite(
            <basic_string<i8>>::data_mut(printed) as *const rt::c_void,
            1,
            <basic_string<i8>>::size(printed),
            *stdout.p(),
        );
        if <basic_string<i8>>::empty(printed) || *<basic_string<i8>>::back(printed) as u8 != b'\n' {
            fputc(b'\n' as i32, *stdout.p());
        }
    }
    if do_fixpoint {
        // Node id comments are not part of the language; reparse without them.
        let mut plain = *print_options;
        plain.node_ids = false;
        let mut first = rt::room!(basic_string<i8>);
        if plain.node_ids == (*print_options).node_ids {
            <basic_string<i8>>::construct_copy(&raw mut first, printed);
        } else {
            print(&raw mut first, Tree::root(tree.arrow()) as *const Node, &raw const plain);
        }
        let _first = rt::guard(&raw mut first);
        rt::object!(reparse_error = ParseError::construct());
        rt::scoped!(
            UniquePtrTree,
            second = Parser::parse_script(
                <basic_string<i8>>::to_string_view(&raw const first),
                parse_options,
                reparse_error
            )
        );
        if !second.to_bool() {
            (*ret).fixpoint = false;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"printed program does not reparse: ".as_ptr(), {
                    ParseError::to_string(t.p(), reparse_error);
                    t.live()
                });
                <basic_string<i8>>::assign_move(&raw mut (*ret).message, t_2.live());
            }
            core::mem::forget(_outcome);
            return;
        }
        rt::object!(basic_string<i8>, again = print(Tree::root(second.arrow()) as *const Node, &raw const plain));
        if !eq(again, &raw const first) {
            (*ret).fixpoint = false;
            // Find the first differing line for the report.
            let mut pos: usize = 0;
            let limit = <basic_string<i8>>::size(&raw const first).min(<basic_string<i8>>::size(again));
            while pos < limit
                && *<basic_string<i8>>::index_mut(&raw mut first, pos) == *<basic_string<i8>>::index_mut(again, pos)
            {
                pos += 1;
            }
            let mut line: i32 = 0;
            let mut column: i32 = 0;
            compute_line_column(
                <basic_string<i8>>::to_string_view(&raw const first),
                pos as i32,
                &raw mut line,
                &raw mut column,
            );
            let mut line_start =
                <basic_string<i8>>::rfind_2(&raw const first, b'\n' as i8, if pos == 0 { 0 } else { pos - 1 });
            line_start = if line_start == usize::MAX { 0 } else { line_start + 1 };
            let line_end = <basic_string<i8>>::find_2(&raw const first, b'\n' as i8, pos);
            let line_end2 = <basic_string<i8>>::find_2(again, b'\n' as i8, pos);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                string_printf(
                    t_3.p(),
                    c"print is not a fixpoint at %d:%d\n  first:  %s\n  second: %s".as_ptr(),
                    rt::va!(
                        line,
                        column,
                        <basic_string<i8>>::c_str({
                            <basic_string<i8>>::substr(
                                t.p(),
                                &raw const first,
                                line_start,
                                line_end.wrapping_sub(line_start),
                            );
                            t.live()
                        }),
                        <basic_string<i8>>::c_str({
                            <basic_string<i8>>::substr(t_2.p(), again, line_start, line_end2.wrapping_sub(line_start));
                            t_2.live()
                        })
                    ),
                );
                <basic_string<i8>>::assign_move(&raw mut (*ret).message, t_3.live());
            }
        }
        if count_nodes(Tree::root(second.arrow()) as *const Node) != (*ret).nodes && (*ret).fixpoint {
            // Not necessarily wrong (e.g. parentheses are not nodes) but worth
            // knowing about while the printer is young.
            log(
                LogLevel::Verbose,
                *LOG.p(),
                c"%s: node count changed on reparse: %zu -> %zu".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(name),
                    (*ret).nodes,
                    count_nodes(Tree::root(second.arrow()) as *const Node)
                ),
            );
        }
    }
    core::mem::forget(_outcome);
}

pub unsafe fn run_parse(flags: *const Flags) -> i32 {
    let mut parse_options = ParseOptions::new();
    parse_options.allow_natives_syntax = !Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"no-natives".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        false,
    );
    parse_options.strict = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"strict".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        false,
    );
    let mut print_options = PrintOptions::new();
    print_options.pretty = !Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"compact".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        false,
    );
    print_options.node_ids = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"ids".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        false,
    );
    let mut do_print = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"print".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        false,
    ) || print_options.node_ids;
    let do_fixpoint = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fixpoint".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        true,
    );
    let stats = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"stats".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        false,
    );
    let quiet = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"quiet".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        false,
    );
    let mut scope_flags = ScopeFlags::new();
    scope_flags.dump = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"scopes".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        false,
    );
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"rename".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        scope_flags.rename = true;
        rt::local!(which, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            Flags::get_string(
                which,
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rename".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
        let _which = rt::guard(which);
        scope_flags.rename_scope =
            if eq_str(which, c"all".as_ptr()) { RenameScope::All } else { RenameScope::Variables };
        do_print = do_print || !scope_flags.dump;
    }
    rt::local!(inline_source, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            inline_source,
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
    }
    let _inline_source = rt::guard(inline_source);
    rt::scoped!(VectorStringPairAllocatorString, inputs = VectorStringPairAllocatorString::new());
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"source".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        VectorStringPairAllocatorString::emplace_back::<
            *const [i8; 9],
            *mut basic_string<i8>,
            *const [i8; 9],
            *mut basic_string<i8>,
        >(&raw mut inputs, rt::literal(b"<source>\0"), inline_source);
    }
    let range = Flags::positional(flags);
    for path in rt::each(VectorStringAllocator::begin_const(range).__i, VectorStringAllocator::end_const(range).__i) {
        rt::object!(basic_string<i8>, contents = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !read_file_to_string(path, contents, error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return EXIT_FAILURE;
        }
        VectorStringPairAllocatorString::emplace_back::<
            *const basic_string<i8>,
            *mut basic_string<i8>,
            *const basic_string<i8>,
            basic_string<i8>,
        >(&raw mut inputs, path, contents);
    }
    if VectorStringPairAllocatorString::empty(&raw const inputs) {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    let mut failures: i32 = 0;
    let mut total_nodes: usize = 0;
    let mut total_parse_ms: f64 = 0.0;
    let mut begin = VectorStringPairAllocatorString::begin(&raw mut inputs);
    let end = VectorStringPairAllocatorString::end(&raw mut inputs);
    while !eq_wrap_iter::<PairStringBasicStringConstStringBasicStringConst>(begin, end) {
        'next: {
            let parts = begin.deref() as *const PairStringBasicStringConstStringBasicStringConst;
            let name = &raw const (*parts).first;
            let source = &raw const (*parts).second;
            rt::object!(
                Outcome,
                outcome = process_one(
                    name,
                    source,
                    &raw const parse_options,
                    &raw const print_options,
                    do_print,
                    do_fixpoint,
                    &raw const scope_flags
                )
            );
            total_nodes = total_nodes.wrapping_add((*outcome).nodes);
            total_parse_ms += (*outcome).parse_ms;
            if !(*outcome).parsed {
                failures = failures.wrapping_add(1);
                rt::printf(
                    c"FAIL %s: %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), <basic_string<i8>>::c_str(&raw const (*outcome).message)),
                );
                break 'next;
            }
            if !(*outcome).fixpoint {
                failures = failures.wrapping_add(1);
                rt::printf(
                    c"FAIL %s: %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), <basic_string<i8>>::c_str(&raw const (*outcome).message)),
                );
                break 'next;
            }
            if !quiet && !do_print {
                rt::printf(
                    c"OK   %s: %zu nodes\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), (*outcome).nodes),
                );
            }
            if stats {
                rt::printf(
                    c"     %s: parse %.2f ms, print %.2f ms, %.1f MB/s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(name),
                        (*outcome).parse_ms,
                        (*outcome).print_ms,
                        if (*outcome).parse_ms > 0.0 {
                            <basic_string<i8>>::size(source) as f64 / 1e6 / ((*outcome).parse_ms / 1000.0)
                        } else {
                            0.0f64
                        }
                    ),
                );
            }
        }
        __wrap_iter::<*mut PairStringBasicStringConstStringBasicStringConst>::inc_2(&raw mut begin);
    }
    if VectorStringPairAllocatorString::size(&raw const inputs) > 1 || stats {
        rt::printf(
            c"%zu inputs, %d failed, %llu nodes, parse %.1f ms total\n".as_ptr(),
            rt::va!(
                VectorStringPairAllocatorString::size(&raw const inputs),
                failures,
                total_nodes as u64,
                total_parse_ms
            ),
        );
    }
    if failures == 0 { EXIT_OK } else { EXIT_FAILURE }
}

pub static PARSE_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"parse".as_ptr(),
    summary: c"Parse JavaScript into FAST and check print round-trip".as_ptr(),
    usage: USAGE.p() as *const i8,
    run: Some(run_parse),
});
