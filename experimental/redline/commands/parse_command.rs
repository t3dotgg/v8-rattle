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
use crate::experimental::redline::fast::ast::count_nodes;
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser, compute_line_column};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::{RenameScope, ScopeAnalysis, rename_all_bindings};
use crate::experimental::redline::fast::tree::Tree;
use crate::imports::{fputc, fputs, fwrite, stderr, stdout};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::{add_str, eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorStringPairString;
use rt::{Place as _, Ptr, Text as _};

// "redline parse": parses JavaScript into FAST, optionally prints it back and
// checks that printing is a fixpoint (parse -> print -> parse -> print gives
// the same text). This is the smallest black-box test of the frontend.

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"parse".as_ptr()));

pub static USAGE: rt::Const<[i8; 914]> = rt::Const::new(rt::chars(b"usage: redline parse [flags] FILE...\n       redline parse [flags] --source=CODE\n\nParses JavaScript into the fuzzer's AST (FAST) and checks that\nprinting it is a fixpoint. Exit status is non-zero if any input\nfails to parse or to round-trip.\n\nflags:\n  --source=CODE      parse this snippet instead of files\n  --print            print the program as JavaScript\n  --compact          print everything on one line\n  --ids              annotate printed statements with node ids\n  --no-fixpoint      skip the print/reparse/print check\n  --no-natives       reject %Native() calls\n  --strict           parse as strict mode code\n  --scopes           dump the scope analysis (scopes, bindings, refs)\n  --rename[=all]     rename all variables (or also functions/classes)\n                     to fresh names before printing\n  --stats            print node count and timings per input\n  --quiet            only report failures\n"));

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

impl Outcome {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { parsed: false, fixpoint: true, nodes: 0, parse_ms: 0.0, print_ms: 0.0, message: string::new() }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }
}

impl rt::Destroy for Outcome {
    #[inline(always)]
    unsafe fn destroy(this: *mut Outcome) { Outcome::destroy(&*this) }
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
    ret: Ptr<Outcome>,
    name: Ptr<string>,
    source: Ptr<string>,
    parse_options: Ptr<ParseOptions>,
    print_options: Ptr<PrintOptions>,
    do_print: bool,
    do_fixpoint: bool,
    scope_flags: Ptr<ScopeFlags>,
) {
    *ret.m() = Outcome::new();
    let _outcome = rt::guard(ret);
    rt::scoped!(ParseError, error = ParseError::new());
    let stopwatch = Stopwatch::new();
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(source.to_basic_string_view(), parse_options, error.p()));
    ret.m().parse_ms = stopwatch.elapsed_us() as f64 / 1000.0;
    if !tree.to_bool() {
        {
            rt::object!(string, t = error.to_string());
            ret.message.assign_move(t);
        }
        core::mem::forget(_outcome);
        return;
    }
    ret.m().parsed = true;
    ret.m().nodes = count_nodes(tree.root().cast());
    if scope_flags.dump || scope_flags.rename {
        stopwatch.restart();
        rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, analysis = ScopeAnalysis::analyze(tree.get()));
        let scope_ms = stopwatch.elapsed_us() as f64 / 1000.0;
        if scope_flags.dump {
            rt::object!(string, dump = analysis.dump());
            fwrite(dump.data_mut().raw() as *const rt::c_void, 1, dump.size(), (*stdout.p()).raw());
            rt::printf(
                c"%zu scopes, %zu bindings, %zu unresolved, %.2f ms\n".p(),
                rt::va!(analysis.scopes().size(), analysis.bindings().size(), analysis.unresolved().size(), scope_ms),
            );
        }
        if scope_flags.rename {
            let renamed =
                rename_all_bindings(tree.get(), analysis.get(), string_view::of(c"v"), scope_flags.rename_scope);
            log(LogLevel::Verbose, *LOG.p(), c"%s: renamed %zu bindings".p(), rt::va!(name.c_str(), renamed));
        }
    }
    if !do_print && !do_fixpoint {
        core::mem::forget(_outcome);
        return;
    }
    stopwatch.restart();
    rt::object!(string, printed = print(tree.root().cast(), print_options));
    ret.m().print_ms = stopwatch.elapsed_us() as f64 / 1000.0;
    if do_print {
        fwrite(printed.data_mut().raw() as *const rt::c_void, 1, printed.size(), (*stdout.p()).raw());
        if printed.empty() || *printed.back_mut() as u8 != b'\n' {
            fputc(b'\n' as i32, (*stdout.p()).raw());
        }
    }
    if do_fixpoint {
        // Node id comments are not part of the language; reparse without them.
        let mut plain = *print_options;
        plain.node_ids = false;
        let mut first = rt::room!(string);
        if plain.node_ids == print_options.node_ids {
            first = string::new_copy(printed);
        } else {
            print(first.p(), tree.root().cast(), plain.p());
        }
        let _first = rt::guard(first.p());
        rt::scoped!(ParseError, reparse_error = ParseError::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, second = Parser::parse_script(first.to_basic_string_view(), parse_options, reparse_error.p()));
        if !second.to_bool() {
            ret.m().fixpoint = false;
            {
                rt::object!(string, t = reparse_error.to_string());
                rt::object!(string, t_2 = add_str(c"printed program does not reparse: ".p(), t));
                ret.message.assign_move(t_2);
            }
            core::mem::forget(_outcome);
            return;
        }
        rt::object!(string, again = print(second.root().cast(), plain.p()));
        if !eq(again, first.p()) {
            ret.m().fixpoint = false;
            // Find the first differing line for the report.
            let mut pos: usize = 0;
            let limit = first.size().min(again.size());
            while pos < limit && *first.index_mut(pos) == *again.index_mut(pos) {
                pos += 1;
            }
            let mut line: i32 = 0;
            let mut column: i32 = 0;
            compute_line_column(first.to_basic_string_view(), pos as i32, line.p(), column.p());
            let mut line_start = first.rfind_2(b'\n' as i8, if pos == 0 { 0 } else { pos - 1 });
            line_start = if line_start == usize::MAX { 0 } else { line_start.wrapping_add(1) };
            let line_end = first.find_2(b'\n' as i8, pos);
            let line_end2 = again.find_2(b'\n' as i8, pos);
            let line_2 = line;
            let column_2 = column;
            rt::object!(string, t = first.substr(line_start, line_end.wrapping_sub(line_start)));
            let a = t.c_str();
            rt::object!(string, t_2 = again.substr(line_start, line_end2.wrapping_sub(line_start)));
            rt::object!(
                string,
                t_3 = string_printf(
                    c"print is not a fixpoint at %d:%d\n  first:  %s\n  second: %s".p(),
                    rt::va!(line_2, column_2, a, t_2.c_str())
                )
            );
            ret.message.assign_move(t_3);
        }
        if count_nodes(second.root().cast()) != ret.nodes && ret.fixpoint {
            // Not necessarily wrong (e.g. parentheses are not nodes) but worth
            // knowing about while the printer is young.
            log(
                LogLevel::Verbose,
                *LOG.p(),
                c"%s: node count changed on reparse: %zu -> %zu".p(),
                rt::va!(name.c_str(), ret.nodes, count_nodes(second.root().cast())),
            );
        }
    }
    core::mem::forget(_outcome);
}

pub unsafe fn run_parse(flags: Ptr<Flags>) -> i32 {
    let mut parse_options = ParseOptions::new();
    parse_options.allow_natives_syntax = !flags.get_bool(string_view::of(c"no-natives"), false);
    parse_options.strict = flags.get_bool(string_view::of(c"strict"), false);
    let mut print_options = PrintOptions::new();
    print_options.pretty = !flags.get_bool(string_view::of(c"compact"), false);
    print_options.node_ids = flags.get_bool(string_view::of(c"ids"), false);
    let mut do_print = flags.get_bool(string_view::of(c"print"), false) || print_options.node_ids;
    let do_fixpoint = flags.get_bool(string_view::of(c"fixpoint"), true);
    let stats = flags.get_bool(string_view::of(c"stats"), false);
    let quiet = flags.get_bool(string_view::of(c"quiet"), false);
    let mut scope_flags = ScopeFlags::new();
    scope_flags.dump = flags.get_bool(string_view::of(c"scopes"), false);
    if flags.has(string_view::of(c"rename")) {
        scope_flags.rename = true;
        rt::object!(
            string,
            which = flags.get_string(
                string_view::of(c"rename"),
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0
                )
            )
        );
        scope_flags.rename_scope = if eq_str(which, c"all".p()) { RenameScope::All } else { RenameScope::Variables };
        do_print = do_print || !scope_flags.dump;
    }
    rt::object!(
        string,
        inline_source = flags.get_string(
            string_view::of(c"source"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    rt::scoped!(VectorStringPairString, inputs = VectorStringPairString::new());
    if flags.has(string_view::of(c"source")) {
        inputs.emplace_back_with_2_args::<Ptr<[i8; 9]>, Ptr<string>, Ptr<[i8; 9]>, _>(
            Ptr::new(rt::literal(b"<source>\0")),
            inline_source,
        );
    }
    let range = flags.positional();
    for path in rt::each(range.begin().__i, range.end().__i) {
        rt::scoped!(string, contents = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(path, contents.p(), error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return EXIT_FAILURE;
        }
        inputs.emplace_back_with_2_args::<Ptr<string>, string, _, _>(path, contents.p());
    }
    if inputs.empty() {
        fputs(USAGE.p().raw() as *const i8, (*stderr.p()).raw());
        return EXIT_USAGE;
    }
    let mut failures: i32 = 0;
    let mut total_nodes: usize = 0;
    let mut total_parse_ms: f64 = 0.0;
    let begin = inputs.begin_mut();
    let end = inputs.end_mut();
    while !eq_wrap_iter(begin, end) {
        'next: {
            let parts = begin.deref();
            let name = parts.first.p();
            let source = parts.second.p();
            rt::object!(
                Outcome,
                outcome = process_one(
                    name,
                    source,
                    parse_options.p(),
                    print_options.p(),
                    do_print,
                    do_fixpoint,
                    scope_flags.p()
                )
            );
            total_nodes = total_nodes.wrapping_add(outcome.nodes);
            total_parse_ms += outcome.parse_ms;
            if !outcome.parsed {
                failures = failures.wrapping_add(1);
                rt::printf(c"FAIL %s: %s\n".p(), rt::va!(name.c_str(), outcome.message.c_str()));
                break 'next;
            }
            if !outcome.fixpoint {
                failures = failures.wrapping_add(1);
                rt::printf(c"FAIL %s: %s\n".p(), rt::va!(name.c_str(), outcome.message.c_str()));
                break 'next;
            }
            if !quiet && !do_print {
                rt::printf(c"OK   %s: %zu nodes\n".p(), rt::va!(name.c_str(), outcome.nodes));
            }
            if stats {
                rt::printf(
                    c"     %s: parse %.2f ms, print %.2f ms, %.1f MB/s\n".p(),
                    rt::va!(
                        name.c_str(),
                        outcome.parse_ms,
                        outcome.print_ms,
                        if outcome.parse_ms > 0.0 {
                            source.size() as f64 / 1e6 / (outcome.parse_ms / 1000.0)
                        } else {
                            0.0f64
                        }
                    ),
                );
            }
        }
        begin.inc();
    }
    if inputs.size() > 1 || stats {
        rt::printf(
            c"%zu inputs, %d failed, %llu nodes, parse %.1f ms total\n".p(),
            rt::va!(inputs.size(), failures, total_nodes as u64, total_parse_ms),
        );
    }
    if failures == 0 { EXIT_OK } else { EXIT_FAILURE }
}

pub unsafe fn run_parse_plain(p0: *const Flags) -> i32 { run_parse(Ptr::new(p0)) }

pub static PARSE_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: Ptr::new(c"parse".as_ptr()),
    summary: Ptr::new(c"Parse JavaScript into FAST and check print round-trip".as_ptr()),
    usage: USAGE.p().cast(),
    run: Some(run_parse_plain),
});
