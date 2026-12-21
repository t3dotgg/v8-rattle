// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/shell_command.cc

use std::ptr;
use crate::experimental::redline::base::file_util::{read_file_to_string, write_string_to_file};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::copies::lib::algorithm::{set_difference, set_union};
use crate::experimental::redline::core_::builder::{Builder, BuilderSlot};
use crate::experimental::redline::core_::component::{Component, format_stats_table};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::SelectorRegistry;
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::exec::execution::{Execution, Outcome};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{Identifier, Node, NodeKind, Statement, for_each_child};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions, Reducer};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::{fflush, fputc, fputs, fwrite, getenv, isatty, stderr, stdin, stdout, strtol, strtoul, strtoull};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::set_intersection;
use crate::lib::ctype::isspace;
use crate::lib::functional::{NewMoveReduceClosure, function_2};
use crate::lib::iterator::back_inserter;
use crate::lib::memory::{ProgramPtr, allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, unique_ptr};
use crate::lib::string::{add_str_copy, add_string, add_string_copy, add_string_string_copy, eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorU16Vector, vector};
use crate::lib::x86_64_linux_gnu::bits::stdio2::fgets;
use rt::{Place as _, Ptr, Text as _};

// "redline shell": an interactive workbench for one program. Load a file,
// look at it in every representation FAST offers (JavaScript, node ids,
// AST tree, scopes), apply a named mutator / generator / reducer with a
// chosen seed, run the result in d8 and see its outcome and coverage,
// undo, save. Everything the fuzzer does to a program, one step at a time.
//
// Reads commands from stdin (interactive with a prompt on a terminal, or
// scripted through a pipe / here-document).

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"shell".as_ptr()));

pub static USAGE: rt::Const<[i8; 746]> = rt::Const::new(rt::chars(b"usage: redline shell [--d8=PATH] [FILE.js]\n\nInteractive workbench for one program: inspect it in every FAST\nrepresentation, apply mutators / generators / reducers one at a time,\nrun the result in d8, undo, save. Commands are read from stdin, so the\nshell can also be scripted (`redline shell f.js <<< 'mutate Splice'`).\nType `help` inside the shell for the command list.\n\nflags:\n  --d8=PATH            enables run/reduce (or $REDLINE_D8)\n  --seed=S             first seed used by mutate/generate/random (1)\n  --no-auto-print      do not print the program after every change\n  --prelude=FILE|none  JS prepended at execution time (default: the\n                       mjsunit shim)\n  --v8-flags=\"...\"     flags for the in-process V8 syntax oracle\n\n"));

pub static HELP: rt::Const<[i8; 2400]> = rt::Const::new(rt::chars(b"program\n  load FILE            parse FILE as the current program (history reset)\n  source CODE          parse CODE (rest of the line) as the program\n  new                  start from an empty program\n  save FILE            write the current program\n  partner FILE|self    donor program for Splice/Combine (default self)\nviews\n  print | p            the program as JavaScript (canonical printer)\n  ids                  ... with `// nN` node id comments per statement\n  compact              ... on one line\n  tree | t [ID]        the AST (kind #id and a source snippet), or the\n                       subtree of node ID\n  scopes               scope analysis: scopes, bindings, references\n  info                 node count, size, syntax verdict, lineage\n  diff                 what the last step changed (line diff)\n  check | c            ask the in-process V8 parser about validity\ncomponents\n  list [mutators|generators|reducers|strategies]\n  mutate | m NAME [SEED]      apply mutator NAME (seed: next in sequence)\n  generate | g NAME [SEED]    insert code of generator NAME at a random\n                              statement position\n  random | r [N]              N weighted-random mutations, like a worker\n  reduce NAMES|default|all [ORACLE]\n                              run reducer(s): one name, a comma list,\n                              `default` (the fuzzer's order) or `all`;\n                              ORACLE: edges (default,\n                              edges of the current program minus those\n                              of the previous one, if any), all-edges,\n                              output, fail, crash (needs --d8)\n  seed [N]                    show/set the next seed\n  rounds [N]                  sub-mutations per mutate (1)\nexecution (needs --d8)\n  run | x [verbose]    execute in d8: outcome, time, edges, new edges\n                       since the previous run; verbose: stdout/stderr\n  accept [N]           the Accept stage: N runs (10), deterministic and\n                       flaky edges, and whether the step from the\n                       previous program would be accepted\nhistory\n  undo | u             back to the previous program\n  reset                back to the loaded program\n  history | h          the steps so far\nmisc\n  stats                component statistics tables\n  auto on|off          print the program after every change (on)\n  help, quit\n"));

pub unsafe fn split(ret: Ptr<vector<string, allocator<string>>>, line: Ptr<string>) {
    *ret.m() = vector::new();
    let _words = rt::guard(ret);
    let mut i: usize = 0;
    while i < line.size() {
        while i < line.size() && isspace(*line.index(i) as u8 as i32) != 0 {
            i += 1;
        }
        let start = i;
        while i < line.size() && isspace(*line.index(i) as u8 as i32) == 0 {
            i += 1;
        }
        if i > start {
            rt::object!(string, t = line.substr(start, i.wrapping_sub(start)));
            ret.push_back(t);
        }
    }
    core::mem::forget(_words);
}

pub unsafe fn split_comma(ret: Ptr<vector<string, allocator<string>>>, text: Ptr<string>) {
    *ret.m() = vector::new();
    let _parts = rt::guard(ret);
    let mut start: usize = 0;
    while start <= text.size() {
        let mut comma = text.find_2(b',' as i8, start);
        if comma == usize::MAX {
            comma = text.size();
        }
        if comma > start {
            rt::object!(string, t = text.substr(start, comma.wrapping_sub(start)));
            ret.push_back(t);
        }
        start = comma.wrapping_add(1);
    }
    core::mem::forget(_parts);
}

pub unsafe fn lines(ret: Ptr<vector<string, allocator<string>>>, text: Ptr<string>) {
    *ret.m() = vector::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < text.size() {
        let mut nl = text.find_2(b'\n' as i8, start);
        if nl == usize::MAX {
            nl = text.size();
        }
        {
            rt::object!(string, t = text.substr(start, nl.wrapping_sub(start)));
            ret.push_back(t);
        }
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

/// Minimal LCS line diff, enough to show what one step changed.
pub unsafe fn print_line_diff(before: Ptr<string>, after: Ptr<string>) {
    rt::object!(vector<string, allocator<string>>, a = lines(before));
    rt::object!(vector<string, allocator<string>>, b = lines(after));
    let limit: usize = 1500;
    if a.size() > limit || b.size() > limit {
        rt::printf(c"(programs too large for the diff view: %zu -> %zu lines)\n".p(), rt::va!(a.size(), b.size()));
        return;
    }
    let n = a.size();
    let m = b.size();
    rt::scoped!(
        VectorU16Vector,
        lcs = VectorU16Vector::with_n_and_value_3(
            n.wrapping_add(1),
            Ptr::to(
                &mut rt::scoped(vector::<u16, allocator<u16>>::with_n_and_value_2(m.wrapping_add(1), Ptr::to(&mut 0)))
                    .0
            )
        )
    );
    let mut i = n;
    while {
        let v = i;
        i = v.wrapping_sub(1);
        v
    } > 0
    {
        let mut j = m;
        while {
            let v = j;
            j = v.wrapping_sub(1);
            v
        } > 0
        {
            *lcs.index_mut(i).index_mut(j).m() = if eq(a.index_mut(i), b.index_mut(j)) {
                (*lcs.index_mut(i.wrapping_add(1)).index_mut(j.wrapping_add(1))).wrapping_add(1)
            } else {
                (*lcs.index_mut(i.wrapping_add(1)).index_mut(j)).max(*lcs.index_mut(i).index_mut(j.wrapping_add(1)))
            };
        }
    }
    let mut i: usize = 0;
    let mut j: usize = 0;
    let mut changes: i32 = 0;
    while i < n || j < m {
        if i < n && j < m && eq(a.index_mut(i), b.index_mut(j)) {
            i += 1;
            j += 1;
        } else if i < n
            && (j == m || *lcs.index_mut(i + 1).index_mut(j) >= *lcs.index_mut(i).index_mut(j.wrapping_add(1)))
        {
            rt::printf(c"- %s\n".p(), rt::va!(a.index_mut(i).c_str()));
            i += 1;
            changes = changes.wrapping_add(1);
        } else {
            rt::printf(c"+ %s\n".p(), rt::va!(b.index_mut(j).c_str()));
            j = j.wrapping_add(1);
            changes = changes.wrapping_add(1);
        }
    }
    if changes == 0 {
        rt::printf(c"(no textual change)\n".p(), rt::va!());
    }
}

pub unsafe fn snippet(ret: Ptr<string>, node: Ptr<Node>, limit: usize) {
    let mut options = PrintOptions::new();
    options.pretty = false;
    print(ret, node, options.p());
    let _text = rt::guard(ret);
    for c in rt::each(ret.begin_mut().__i, ret.end_mut().__i) {
        if *c as u8 == b'\n' {
            *c.m() = b' ' as i8;
        }
    }
    if ret.size() > limit {
        rt::object!(string, t = ret.substr(0, limit.wrapping_sub(3)));
        rt::object!(string, t_2 = add_string(t, c"...".p()));
        ret.assign_move(t_2);
    }
    core::mem::forget(_text);
}

pub unsafe fn dump_tree(node: Ptr<Node>, depth: i32, count: Ptr<i32>) {
    if node.is_null() {
        return;
    }
    *count.m() = (*count).wrapping_add(1);
    rt::scoped!(string, detail = string::new());
    match node.kind {
        NodeKind::Identifier => {
            detail.assign_move(Ptr::to(
                &mut rt::scoped(string::with_string_view(
                    (*node).cast_mut::<Identifier>().name,
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
        }
        NodeKind::NumericLiteral
        | NodeKind::StringLiteral
        | NodeKind::BooleanLiteral
        | NodeKind::NullLiteral
        | NodeKind::BigIntLiteral
        | NodeKind::RegExpLiteral => {
            rt::object!(string, t = snippet(node, 40));
            detail.assign_move(t);
        }
        _ => {
            if depth > 0 && (node.is_statement() || node.is_expression()) {
                rt::object!(string, t = snippet(node, 60));
                detail.assign_move(t);
            }
        }
    }
    rt::printf(
        c"%*s%s #%u%s%s\n".p(),
        rt::va!(
            depth.wrapping_mul(2),
            Ptr::new(rt::EMPTY.as_ptr()),
            node.kind_name(),
            node.id,
            if detail.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c"  ".p() },
            detail.c_str()
        ),
    );
    for_each_child(node, move |child: Ptr<Node>| {
        dump_tree(child, depth.wrapping_add(1), count);
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell {
    pub mutators: unique_ptr<MutatorSet, default_delete<MutatorSet>>,
    pub generators: unique_ptr<GeneratorSet, default_delete<GeneratorSet>>,
    pub env: Ptr<Environment>,
    pub minimizer: Minimizer,
    pub checker: SyntaxChecker,
    pub runner: unique_ptr<ScriptRunner, default_delete<ScriptRunner>>,
    pub prelude: string,
    pub seed: usize,
    pub rounds: i32,
    pub auto_print: bool,
    pub interactive: bool,
    pub current: ProgramPtr,
    pub partner: ProgramPtr,
    pub history: vector<ProgramPtr, allocator<ProgramPtr>>,
    pub steps: vector<string, allocator<string>>,
    pub last_edges: vector<u32, allocator<u32>>,
}

impl Shell {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.last_edges.destroy();
        self.steps.destroy_2();
        self.history.destroy_2();
        self.partner.destroy();
        self.current.destroy();
        self.prelude.destroy();
        self.runner.destroy::<(), (), (), ()>();
        self.checker.destroy();
        self.minimizer.destroy();
        self.generators.destroy::<(), (), (), ()>();
        self.mutators.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        flags: Ptr<Flags>,
        mut runner: unique_ptr<ScriptRunner, default_delete<ScriptRunner>>,
        prelude: Ptr<string>,
    ) {
        let _runner = rt::guard(runner.p());
        self.m().mutators = MutatorSet::create_default();
        self.m().generators = GeneratorSet::create_default();
        self.m().env = Environment::default();
        self.minimizer.construct(MinimizerOptions::new());
        self.checker.construct();
        self.m().runner = unique_ptr::new_move(runner.p());
        self.m().prelude = string::new_move(prelude);
        self.m().seed = flags.get_int(string_view::of(c"seed"), 1) as usize;
        self.m().rounds = 1;
        self.m().auto_print = !flags.get_bool(string_view::of(c"no-auto-print"), false)
            && flags.get_bool(string_view::of(c"auto-print"), true);
        self.m().interactive = false;
        self.m().current = ProgramPtr::new();
        self.m().partner = ProgramPtr::new();
        self.m().history = vector::<ProgramPtr, allocator<ProgramPtr>>::new();
        self.m().steps = vector::<string, allocator<string>>::new();
        self.m().last_edges = vector::<u32, allocator<u32>>::new();
        self.m().interactive = isatty(0) != 0;
    }

    #[inline]
    pub unsafe fn load(&self, path: Ptr<string>) -> bool {
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(path, source.p(), error.p()) {
            self.error(error.p());
            return false;
        }
        self.set_source(
            source.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"load".p(), rt::zeroed!(allocator<i8>))).0),
            path,
        )
    }

    #[inline]
    pub unsafe fn set_source(&self, source: Ptr<string>, origin: Ptr<string>, detail: Ptr<string>) -> bool {
        rt::scoped!(string, error = string::new());
        rt::scoped!(Lineage, lineage = Lineage::new());
        lineage.origin.assign_str_str_2(origin);
        lineage.detail.assign_str_str_2(detail);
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
            self.error(error.p());
            return false;
        }
        self.history.clear_2();
        self.steps.clear_2();
        self.current.assign(program);
        if eq_value_ptrrtcvoid(self.partner, Ptr::null()) {
            self.partner.assign(program);
        }
        self.last_edges.clear();
        rt::printf(
            c"loaded %s: %zu nodes, %zu bytes\n".p(),
            rt::va!(detail.c_str(), program.arrow().node_count(), program.arrow().source().size()),
        );
        true
    }

    #[inline]
    pub unsafe fn loop_(&self) -> i32 {
        rt::scoped!(string, line = string::new());
        rt::local!(buffer, [i8; 4096]);
        loop {
            if self.interactive {
                fputs(c"redline> ".as_ptr(), (*stdout.p()).raw());
                fflush((*stdout.p()).raw());
            }
            if Ptr::new(fgets(buffer.raw() as *mut i8, rt::len(buffer) as i32, (*stdin.p()).raw())).is_null() {
                break;
            }
            line.assign_str_2(buffer.cast());
            while !line.empty() && (*line.back_mut() as u8 == b'\n' || *line.back_mut() == 13) {
                line.pop_back();
            }
            if !self.interactive {
                rt::printf(c"redline> %s\n".p(), rt::va!(line.c_str()));
            }
            if !self.execute(line.p()) {
                break;
            }
            fflush((*stdout.p()).raw());
        }
        EXIT_OK
    }

    #[inline]
    pub unsafe fn error(&self, message: Ptr<string>) { rt::printf(c"error: %s\n".p(), rt::va!(message.c_str())); }

    #[inline]
    pub unsafe fn require(&self) -> bool {
        if !eq_value_ptrrtcvoid(self.current, Ptr::null()) {
            return true;
        }
        self.error(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"no program loaded (load FILE, source CODE or new)".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        false
    }

    #[inline]
    pub unsafe fn require_target(&self) -> bool {
        if !eq_unique_ptr(self.runner, Ptr::null()) {
            return true;
        }
        self.error(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"no target: start the shell with --d8=PATH (or $REDLINE_D8)".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        false
    }

    #[inline]
    pub unsafe fn push(&self, mut next: ProgramPtr, step: Ptr<string>) {
        let _next = rt::guard(next.p());
        self.history.push_back_copy_7(self.current.p());
        self.steps.push_back_copy_3(step);
        self.current.assign_move(next.p());
    }

    #[inline]
    pub unsafe fn show_program(&self) {
        let options = PrintOptions::new();
        rt::object!(string, text = print(self.current.arrow().tree().root().cast(), options.p()));
        fwrite(text.data_mut().raw() as *const rt::c_void, 1, text.size(), (*stdout.p()).raw());
        if text.empty() || *text.back_mut() as u8 != b'\n' {
            fputc(b'\n' as i32, (*stdout.p()).raw());
        }
    }

    #[inline]
    pub unsafe fn after_change(&self, step: Ptr<string>) {
        rt::scoped!(string, message = string::new());
        let accepted = self.checker.accepts(self.current.arrow().source().to_basic_string_view(), message.p());
        rt::printf(
            c"=> %s: %zu nodes, V8 %s%s%s\n".p(),
            rt::va!(
                step.c_str(),
                self.current.arrow().node_count(),
                (if accepted { Ptr::new(rt::literal(b"accepts\0")) } else { Ptr::new(rt::literal(b"REJECTS\0")) })
                    .cast::<i8>(),
                if accepted { Ptr::new(rt::EMPTY.as_ptr()) } else { c": ".p() },
                if accepted { Ptr::new(rt::EMPTY.as_ptr()) } else { message.c_str() }
            ),
        );
        if self.auto_print {
            if !self.history.empty() {
                print_line_diff(self.history.back_mut().arrow().source(), self.current.arrow().source());
            } else {
                self.show_program();
            }
        }
    }

    // --- commands ---------------------------------------------------------

    #[inline]
    pub unsafe fn execute(&self, line: Ptr<string>) -> bool {
        rt::object!(vector<string, allocator<string>>, words = split(line));
        if words.empty() {
            return true;
        }
        let cmd = words.index_mut(0);
        if *cmd.index(0) as u8 == b'#' {
            return true;
        }
        if eq_str(cmd, c"quit".p()) || eq_str(cmd, c"exit".p()) || eq_str(cmd, c"q".p()) {
            return false;
        }
        if eq_str(cmd, c"help".p()) || eq_str(cmd, c"?".p()) {
            fputs(HELP.p().raw() as *const i8, (*stdout.p()).raw());
        } else if eq_str(cmd, c"load".p()) {
            if words.size() < 2 {
                return self.usage(c"load FILE".p());
            }
            self.load(words.index_mut(1));
            if !eq_value_ptrrtcvoid(self.current, Ptr::null()) && self.auto_print {
                self.show_program();
            }
        } else if eq_str(cmd, c"source".p()) {
            let pos = line.find_str(c"source".p(), 0);
            rt::object!(string, mut code = line.substr(pos.wrapping_add(6), usize::MAX));
            self.set_source(
                code.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"source".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"<source>".p(), rt::zeroed!(allocator<i8>))).0),
            );
            if !eq_value_ptrrtcvoid(self.current, Ptr::null()) && self.auto_print {
                self.show_program();
            }
        } else if eq_str(cmd, c"new".p()) {
            self.set_source(
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(&mut rt::scoped(string::with_value(c"new".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"<empty>".p(), rt::zeroed!(allocator<i8>))).0),
            );
        } else if eq_str(cmd, c"save".p()) {
            if words.size() < 2 {
                return self.usage(c"save FILE".p());
            }
            if !self.require() {
                return true;
            }
            rt::scoped!(string, error = string::new());
            if !write_string_to_file(
                words.index_mut(1),
                self.current.arrow().source().to_basic_string_view(),
                error.p(),
            ) {
                self.error(error.p());
            } else {
                rt::printf(
                    c"saved %s (%zu bytes)\n".p(),
                    rt::va!(words.index_mut(1).c_str(), self.current.arrow().source().size()),
                );
            }
        } else if eq_str(cmd, c"partner".p()) {
            if words.size() < 2 {
                return self.usage(c"partner FILE|self".p());
            }
            if eq_str(words.index_mut(1), c"self".p()) {
                self.partner.assign(self.current);
                rt::printf(c"partner: the program itself\n".p(), rt::va!());
            } else {
                rt::scoped!(string, source = string::new());
                rt::scoped!(string, error = string::new());
                if !read_file_to_string(words.index_mut(1), source.p(), error.p()) {
                    self.error(error.p());
                } else {
                    rt::scoped!(Lineage, lineage = Lineage::new());
                    lineage.origin.assign_str_2(c"import".p());
                    lineage.detail.assign_str_str_2(words.index_mut(1));
                    rt::scoped!(
                        ProgramPtr,
                        p = ProgramPtr::from_shared_ptr_2(Ptr::to(
                            &mut rt::scoped(Program::parse(
                                source.to_basic_string_view(),
                                Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
                                error.p()
                            ))
                            .0
                        ))
                    );
                    if eq_value_ptrrtcvoid(p, Ptr::null()) {
                        self.error(error.p());
                    } else {
                        self.partner.assign(p);
                        rt::printf(
                            c"partner: %s (%zu nodes)\n".p(),
                            rt::va!(words.index_mut(1).c_str(), p.arrow().node_count()),
                        );
                    }
                }
            }
        } else if eq_str(cmd, c"print".p()) || eq_str(cmd, c"p".p()) {
            if self.require() {
                self.show_program();
            }
        } else if eq_str(cmd, c"ids".p()) {
            if self.require() {
                let mut options = PrintOptions::new();
                options.node_ids = true;
                rt::object!(string, t = print(self.current.arrow().tree().root().cast(), options.p()));
                rt::printf(c"%s\n".p(), rt::va!(t.c_str()));
            }
        } else if eq_str(cmd, c"compact".p()) {
            if self.require() {
                let mut options = PrintOptions::new();
                options.pretty = false;
                rt::object!(string, t = print(self.current.arrow().tree().root().cast(), options.p()));
                rt::printf(c"%s\n".p(), rt::va!(t.c_str()));
            }
        } else if eq_str(cmd, c"tree".p()) || eq_str(cmd, c"t".p()) {
            if self.require() {
                self.tree(words);
            }
        } else if eq_str(cmd, c"scopes".p()) {
            if self.require() {
                rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, copy = self.current.arrow().copy_tree());
                rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, analysis = ScopeAnalysis::analyze(copy.get()));
                rt::object!(string, t = analysis.dump());
                fputs(t.c_str().raw(), (*stdout.p()).raw());
            }
        } else if eq_str(cmd, c"info".p()) {
            if self.require() {
                self.info();
            }
        } else if eq_str(cmd, c"diff".p()) {
            if self.require() {
                if self.history.empty() {
                    rt::printf(c"(no previous step)\n".p(), rt::va!());
                } else {
                    print_line_diff(self.history.back_mut().arrow().source(), self.current.arrow().source());
                }
            }
        } else if eq_str(cmd, c"check".p()) || eq_str(cmd, c"c".p()) {
            if self.require() {
                rt::scoped!(string, message = string::new());
                let sw = Stopwatch::new();
                let ok = self.checker.accepts(self.current.arrow().source().to_basic_string_view(), message.p());
                rt::printf(
                    c"V8 %s (%.2f ms)%s%s\n".p(),
                    rt::va!(
                        (if ok {
                            Ptr::new(rt::literal(b"accepts the program\0"))
                        } else {
                            Ptr::new(rt::literal(b"REJECTS the program\0"))
                        })
                        .cast::<i8>(),
                        sw.elapsed_us() as f64 / 1000.0,
                        if ok { Ptr::new(rt::EMPTY.as_ptr()) } else { c": ".p() },
                        message.c_str()
                    ),
                );
            }
        } else if eq_str(cmd, c"list".p()) || eq_str(cmd, c"ls".p()) {
            self.list(Ptr::to(
                &mut rt::scoped(if words.size() > 1 {
                    string::new_copy(words.index_mut(1))
                } else {
                    string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
                })
                .0,
            ));
        } else if eq_str(cmd, c"mutate".p()) || eq_str(cmd, c"m".p()) {
            if words.size() < 2 {
                return self.usage(c"mutate NAME [SEED]".p());
            }
            if self.require() {
                self.mutate(
                    words.index_mut(1),
                    if words.size() > 2 { Self::parse_seed(words.index_mut(2)) } else { self.next_seed() },
                );
            }
        } else if eq_str(cmd, c"generate".p()) || eq_str(cmd, c"g".p()) {
            if words.size() < 2 {
                return self.usage(c"generate NAME [SEED]".p());
            }
            if self.require() {
                self.generate(
                    words.index_mut(1),
                    if words.size() > 2 { Self::parse_seed(words.index_mut(2)) } else { self.next_seed() },
                );
            }
        } else if eq_str(cmd, c"random".p()) || eq_str(cmd, c"r".p()) {
            let n: i32 =
                if words.size() > 1 { strtol(words.index_mut(1).c_str().raw(), ptr::null_mut(), 10) as i32 } else { 1 };
            if self.require() {
                let mut i: i32 = 0;
                while i < n.max(1) {
                    self.random_mutation(self.next_seed());
                    i += 1;
                }
            }
        } else if eq_str(cmd, c"reduce".p()) {
            if words.size() < 2 {
                return self.usage(c"reduce NAME[,NAME..]|default|all [edges|all-edges|output|fail|crash]".p());
            }
            if self.require() && self.require_target() {
                self.reduce(
                    words.index_mut(1),
                    Ptr::to(
                        &mut rt::scoped(if words.size() > 2 {
                            string::new_copy(words.index_mut(2))
                        } else {
                            string::with_value(c"edges".p(), rt::zeroed!(allocator<i8>))
                        })
                        .0,
                    ),
                );
            }
        } else if eq_str(cmd, c"accept".p()) {
            if self.require() && self.require_target() {
                let runs: i32 = if words.size() > 1 {
                    strtol(words.index_mut(1).c_str().raw(), ptr::null_mut(), 10) as i32
                } else {
                    10
                };
                self.accept(runs.max(2));
            }
        } else if eq_str(cmd, c"seed".p()) {
            if words.size() > 1 {
                self.m().seed = Self::parse_seed(words.index_mut(1));
            }
            rt::printf(c"next seed: %llu\n".p(), rt::va!(self.seed as u64));
        } else if eq_str(cmd, c"rounds".p()) {
            if words.size() > 1 {
                self.m().rounds = (strtol(words.index_mut(1).c_str().raw(), ptr::null_mut(), 10) as i32).max(1);
            }
            rt::printf(c"rounds: %d\n".p(), rt::va!(self.rounds));
        } else if eq_str(cmd, c"run".p()) || eq_str(cmd, c"x".p()) {
            if self.require() && self.require_target() {
                self.run(words.size() > 1 && eq_str(words.index_mut(1), c"verbose".p()));
            }
        } else if eq_str(cmd, c"undo".p()) || eq_str(cmd, c"u".p()) {
            if self.history.empty() {
                rt::printf(c"(nothing to undo)\n".p(), rt::va!());
            } else {
                self.current.assign(*self.history.back_mut());
                self.history.pop_back_2();
                rt::printf(
                    c"undid %s; %zu nodes\n".p(),
                    rt::va!(self.steps.back_mut().c_str(), self.current.arrow().node_count()),
                );
                self.steps.pop_back_2();
                if self.auto_print {
                    self.show_program();
                }
            }
        } else if eq_str(cmd, c"reset".p()) {
            if !self.history.empty() {
                self.current.assign(*self.history.front_mut());
                self.history.clear_2();
                self.steps.clear_2();
            }
            if !eq_value_ptrrtcvoid(self.current, Ptr::null()) {
                rt::printf(c"back to the loaded program (%zu nodes)\n".p(), rt::va!(self.current.arrow().node_count()));
            }
        } else if eq_str(cmd, c"history".p()) || eq_str(cmd, c"h".p()) {
            let mut i: usize = 0;
            while i < self.steps.size() {
                rt::printf(
                    c"  %zu. %s  (%zu nodes)\n".p(),
                    rt::va!(
                        i + 1,
                        self.steps.index_mut(i).c_str(),
                        if i + 1 < self.history.size() {
                            self.history.index_mut(i + 1).arrow().node_count()
                        } else {
                            self.current.arrow().node_count()
                        }
                    ),
                );
                i += 1;
            }
            if self.steps.empty() {
                rt::printf(c"  (no steps yet)\n".p(), rt::va!());
            }
        } else if eq_str(cmd, c"stats".p()) {
            {
                let a = string_view::of(c"mutators");
                rt::object!(vector<Ptr<Component>, allocator<Ptr<Component>>>, t = self.mutators.components());
                rt::object!(string, t_2 = format_stats_table(a, t));
                fputs(t_2.c_str().raw(), (*stdout.p()).raw());
            }
            {
                let a = string_view::of(c"reducers");
                rt::object!(vector<Ptr<Component>, allocator<Ptr<Component>>>, t = self.minimizer.components());
                rt::object!(string, t_2 = format_stats_table(a, t));
                fputs(t_2.c_str().raw(), (*stdout.p()).raw());
            }
            let a = string_view::of(c"generators");
            rt::object!(vector<Ptr<Component>, allocator<Ptr<Component>>>, t = self.generators.components());
            rt::object!(string, t_2 = format_stats_table(a, t));
            fputs(t_2.c_str().raw(), (*stdout.p()).raw());
        } else if eq_str(cmd, c"auto".p()) {
            if words.size() > 1 {
                self.m().auto_print = !eq_str(words.index_mut(1), c"off".p());
            }
            rt::printf(c"auto print: %s\n".p(), rt::va!(if self.auto_print { c"on".p() } else { c"off".p() }));
        } else {
            rt::object!(string, t = add_str_copy(c"unknown command '".p(), cmd));
            rt::object!(string, t_2 = add_string(t, c"' (try help)".p()));
            self.error(t_2);
        }
        true
    }

    #[inline]
    pub unsafe fn usage(&self, usage: Ptr<i8>) -> bool {
        rt::printf(c"usage: %s\n".p(), rt::va!(usage));
        true
    }

    #[inline]
    pub unsafe fn next_seed(&self) -> usize {
        let v = self.seed;
        self.m().seed = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn parse_seed(word: Ptr<string>) -> usize { strtoull(word.c_str().raw(), ptr::null_mut(), 10) as usize }

    #[inline]
    pub unsafe fn tree(&self, words: Ptr<vector<string, allocator<string>>>) {
        if words.size() > 1 {
            let id = strtoul(words.index(1).c_str().raw(), ptr::null_mut(), 10) as u32;
            let node = self.current.arrow().tree().find_node(id);
            if node.is_null() {
                {
                    rt::object!(string, t = add_str_copy(c"no node #".p(), words.index(1)));
                    rt::object!(string, t_2 = add_string(t, c" (see `ids`)".p()));
                    self.error(t_2);
                }
                return;
            }
            let mut count: i32 = 0;
            dump_tree(node, 0, count.p());
            rt::printf(c"(%d nodes in the subtree)\n".p(), rt::va!(count));
            return;
        }
        let mut count: i32 = 0;
        dump_tree(self.current.arrow().tree().root().cast(), 0, count.p());
        rt::printf(c"(%d nodes)\n".p(), rt::va!(count));
    }

    #[inline]
    pub unsafe fn info(&self) {
        rt::scoped!(string, message = string::new());
        let ok = self.checker.accepts(self.current.arrow().source().to_basic_string_view(), message.p());
        let l = self.current.arrow().lineage();
        rt::printf(
            c"nodes: %zu   bytes: %zu   V8: %s%s%s\n".p(),
            rt::va!(
                self.current.arrow().node_count(),
                self.current.arrow().source().size(),
                (if ok { Ptr::new(rt::literal(b"accepts\0")) } else { Ptr::new(rt::literal(b"REJECTS\0")) })
                    .cast::<i8>(),
                if ok { Ptr::new(rt::EMPTY.as_ptr()) } else { c" - ".p() },
                if ok { Ptr::new(rt::EMPTY.as_ptr()) } else { message.c_str() }
            ),
        );
        rt::printf(
            c"origin: %s%s%s   generation: %d   steps: %zu\n".p(),
            rt::va!(
                l.origin.c_str(),
                if l.detail.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c" ".p() },
                l.detail.c_str(),
                l.generation,
                self.steps.size()
            ),
        );
        if !self.last_edges.empty() {
            rt::printf(c"last run: %zu edges\n".p(), rt::va!(self.last_edges.size()));
        }
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, copy = self.current.arrow().copy_tree());
        rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, analysis = ScopeAnalysis::analyze(copy.get()));
        rt::printf(
            c"scopes: %zu   bindings: %zu   unresolved: %zu\n".p(),
            rt::va!(analysis.scopes().size(), analysis.bindings().size(), analysis.unresolved().size()),
        );
    }

    #[inline]
    pub unsafe fn list(&self, what: Ptr<string>) {
        if what.empty() || eq_str(what, c"mutators".p()) {
            rt::printf(c"mutators:\n".p(), rt::va!());
            let range = self.mutators.all();
            for m in rt::each(range.begin().__i, range.end().__i) {
                rt::printf(
                    c"  %-14s w=%-4g %s%s\n".p(),
                    rt::va!(
                        m.name().c_str(),
                        m.weight(),
                        rt::scoped(string::with_string_view(m.description(), rt::zeroed!(allocator<i8>))).0.c_str(),
                        if m.needs_partner() { c" [uses partner]".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }
                    ),
                );
            }
        }
        if what.empty() || eq_str(what, c"generators".p()) {
            rt::printf(c"generators:\n".p(), rt::va!());
            let range = self.generators.all();
            for g in rt::each(range.begin().__i, range.end().__i) {
                rt::printf(
                    c"  %-18s w=%-4g %s\n".p(),
                    rt::va!(
                        g.name().c_str(),
                        g.weight(),
                        rt::scoped(string::with_string_view(g.description(), rt::zeroed!(allocator<i8>))).0.c_str()
                    ),
                );
            }
        }
        if what.empty() || eq_str(what, c"reducers".p()) {
            rt::printf(c"reducers:\n".p(), rt::va!());
            let range = self.minimizer.reducers();
            for r in rt::each(range.begin().__i, range.end().__i) {
                rt::printf(
                    c"  %-14s %s\n".p(),
                    rt::va!(
                        r.name().c_str(),
                        rt::scoped(string::with_string_view(r.description(), rt::zeroed!(allocator<i8>))).0.c_str()
                    ),
                );
            }
        }
        if what.empty() || eq_str(what, c"schedulers".p()) || eq_str(what, c"strategies".p()) {
            rt::printf(
                c"selection strategies (fuzz --config, \"selection\" block; fuzz --scheduler=NAME for seeds):\n".p(),
                rt::va!(),
            );
            {
                rt::object!(
                    string,
                    t = SelectorRegistry::<Program>::instance().help(string_view::of(c"seeds / partners"))
                );
                fputs(t.c_str().raw(), (*stdout.p()).raw());
            }
            {
                rt::object!(string, t = SelectorRegistry::<Mutator>::instance().help(string_view::of(c"mutators")));
                fputs(t.c_str().raw(), (*stdout.p()).raw());
            }
            rt::object!(string, t = SelectorRegistry::<Generator>::instance().help(string_view::of(c"generators")));
            fputs(t.c_str().raw(), (*stdout.p()).raw());
        }
    }

    #[inline]
    pub unsafe fn mutate(&self, name: Ptr<string>, seed: usize) {
        let mutator = self.mutators.find(name.to_basic_string_view());
        if mutator.is_null() {
            {
                rt::object!(string, t = add_str_copy(c"unknown mutator '".p(), name));
                rt::object!(string, t_2 = add_string(t, c"' (list mutators)".p()));
                self.error(t_2);
            }
            return;
        }
        let mut rng = Random::new(seed);
        rt::scoped!(string, detail = string::new());
        let sw = Stopwatch::new();
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(mutator, self.current.deref(), self.partner.p(), rng.p(), self.env, self.generators.deref(), self.rounds, detail.p(), Ptr::null()));
        let us = sw.elapsed_us();
        if eq_unique_ptr(tree, Ptr::null()) {
            rt::printf(c"%s (seed %llu): nothing to do on this program\n".p(), rt::va!(name.c_str(), seed as u64));
            return;
        }
        rt::scoped!(Lineage, lineage = Lineage::new_copy(self.current.arrow().lineage()));
        lineage.origin.assign_str_str_2(name);
        lineage.detail.assign_str_str_2(detail.p());
        lineage.generation = lineage.generation.wrapping_add(1);
        {
            let a = unique_ptr::new_move(tree.p());
            rt::scoped!(Lineage, t = Lineage::new_copy(lineage.p()));
            rt::scoped!(ProgramPtr, t_2 = Program::from_tree(a, t.p()));
            let a_2 = ProgramPtr::from_shared_ptr_2(t_2.p());
            rt::object!(
                string,
                t_3 = string_printf(c"%s seed=%llu: %s".p(), rt::va!(name.c_str(), seed as u64, detail.c_str()))
            );
            self.push(a_2, t_3);
        }
        rt::object!(
            string,
            t = string_printf(
                c"%s (seed %llu, %.2f ms): %s".p(),
                rt::va!(name.c_str(), seed as u64, us as f64 / 1000.0, detail.c_str())
            )
        );
        self.after_change(t);
    }

    #[inline]
    pub unsafe fn generate(&self, name: Ptr<string>, seed: usize) {
        let generator = self.generators.find(name.to_basic_string_view());
        if generator.is_null() {
            {
                rt::object!(string, t = add_str_copy(c"unknown generator '".p(), name));
                rt::object!(string, t_2 = add_string(t, c"' (list generators)".p()));
                self.error(t_2);
            }
            return;
        }
        let mut rng = Random::new(seed);
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = self.current.arrow().copy_tree());
        rt::object!(builder = Builder::construct(tree.get(), rng.p()));
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            out = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        let mut slot = BuilderSlot::new();
        let mut generated = false;
        let mut attempt: i32 = 0;
        'outer: while attempt < 10 && !generated {
            'next: {
                slot = builder.random_insertion_slot();
                if !slot.valid() {
                    break 'outer;
                }
                rt::object!(GenContext, ctx = make_gen_context(builder, slot.p(), self.generators.deref(), self.env));
                if !generator.applicable(ctx) {
                    break 'next;
                }
                ctx.m().out = out.p();
                generator.stats_mut().invocations.post_inc(0);
                if generator.cast::<FnGenerator>().generate(ctx, out.p()) && !out.empty() {
                    generator.stats_mut().produced.post_inc(0);
                    generated = true;
                } else {
                    out.clear();
                }
            }
            attempt += 1;
        }
        if !generated {
            rt::printf(c"%s (seed %llu): not applicable here\n".p(), rt::va!(name.c_str(), seed as u64));
            return;
        }
        builder.insert_all(slot.p(), out.p());
        rt::scoped!(Lineage, lineage = Lineage::new_copy(self.current.arrow().lineage()));
        lineage.origin.assign_str_2(c"generate".p());
        lineage.detail.assign_str_str_2(name);
        lineage.generation = lineage.generation.wrapping_add(1);
        {
            let a = unique_ptr::new_move(tree.p());
            rt::scoped!(Lineage, t = Lineage::new_copy(lineage.p()));
            rt::scoped!(ProgramPtr, t_2 = Program::from_tree(a, t.p()));
            let a_2 = ProgramPtr::from_shared_ptr_2(t_2.p());
            rt::object!(string, t_3 = string_printf(c"generate %s seed=%llu".p(), rt::va!(name.c_str(), seed as u64)));
            self.push(a_2, t_3);
        }
        rt::object!(
            string,
            t = string_printf(
                c"%s (seed %llu): inserted %zu statement(s)".p(),
                rt::va!(name.c_str(), seed as u64, out.size())
            )
        );
        self.after_change(t);
    }

    #[inline]
    pub unsafe fn random_mutation(&self, seed: usize) {
        let mut rng = Random::new(seed);
        let mutator = self.mutators.pick(rng.p(), !eq_value_ptrrtcvoid(self.partner, Ptr::null()));
        if mutator.is_null() {
            return;
        }
        self.mutate(mutator.name(), seed);
    }

    #[inline]
    pub unsafe fn exec_(&self, source: Ptr<string>, execution: Ptr<Execution>, mut timeout_us: usize) -> bool {
        let mut script = rt::room!(string);
        if self.prelude.empty() {
            script = string::new_copy(source);
        } else {
            rt::object!(string, t = add_string_copy(self.prelude.p(), c"\n".p()));
            add_string_string_copy(script.p(), t, source);
        }
        let _script = rt::guard(script.p());
        rt::scoped!(string, error = string::new());
        if timeout_us == 0 {
            timeout_us = self.runner.options().timeout_us;
        }
        if !self.runner.run_without_evaluation(script.to_basic_string_view(), timeout_us, execution, error.p()) {
            {
                rt::object!(string, t = add_str_copy(c"execution failed: ".p(), error.p()));
                self.error(t);
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn outcome_name(outcome: Outcome) -> Ptr<i8> {
        match outcome {
            Outcome::Succeeded => c"succeeded".p(),
            Outcome::Failed => c"failed (uncaught exception)".p(),
            Outcome::Crashed => c"CRASHED".p(),
            Outcome::TimedOut => c"timed out".p(),
        }
    }

    #[inline]
    pub unsafe fn run(&self, verbose: bool) {
        rt::scoped!(Execution, execution = Execution::new());
        if !self.exec_(self.current.arrow().source(), execution.p(), 0) {
            return;
        }
        rt::object!(vector<u32, allocator<u32>>, edges = self.runner.coverage().current_edges());
        rt::scoped!(vector<u32, allocator<u32>>, gained = vector::<u32, allocator<u32>>::new());
        rt::scoped!(vector<u32, allocator<u32>>, lost = vector::<u32, allocator<u32>>::new());
        set_difference(
            edges.begin_mut(),
            edges.end_mut(),
            self.last_edges.begin_mut(),
            self.last_edges.end_mut(),
            back_inserter(gained.p()),
        );
        set_difference(
            self.last_edges.begin_mut(),
            self.last_edges.end_mut(),
            edges.begin_mut(),
            edges.end_mut(),
            back_inserter(lost.p()),
        );
        {
            rt::temp!(t, string);
            rt::printf(
                c"%s in %.2f ms, exit %d%s; %zu edges".p(),
                rt::va!(
                    Self::outcome_name(execution.outcome),
                    execution.exec_time_us as f64 / 1000.0,
                    execution.exit_code,
                    if execution.signal != 0 {
                        string_printf(t.p(), c", signal %d".p(), rt::va!(execution.signal));
                        t.live().c_str()
                    } else {
                        Ptr::new(rt::EMPTY.as_ptr())
                    },
                    edges.size()
                ),
            );
        }
        if !self.last_edges.empty() {
            rt::printf(c" (+%zu new, -%zu gone since the previous run)".p(), rt::va!(gained.size(), lost.size()));
        }
        rt::printf(c"\n".p(), rt::va!());
        if verbose || !matches!(execution.outcome, Outcome::Succeeded) {
            rt::object!(vector<string, allocator<string>>, out = lines(execution.stdout_output.p()));
            rt::object!(vector<string, allocator<string>>, err = lines(execution.stderr_output.p()));
            let mut i: usize = 0;
            while i < out.size() && i < 20 {
                rt::printf(c"  stdout: %s\n".p(), rt::va!(out.index_mut(i).c_str()));
                i += 1;
            }
            let mut i: usize = 0;
            while i < err.size() && i < 20 {
                rt::printf(c"  stderr: %s\n".p(), rt::va!(err.index_mut(i).c_str()));
                i += 1;
            }
            if !execution.fuzzout.empty() {
                rt::object!(vector<string, allocator<string>>, t = lines(execution.fuzzout.p()));
                rt::printf(c"  fuzzout: %s\n".p(), rt::va!(t.index_mut(0).c_str()));
            }
        }
        self.last_edges.assign_move(edges);
    }

    /// The Accept stage alone: runs the program `runs` times and splits its
    /// edges into deterministic ones (set by every run) and flaky ones (set by
    /// some runs only). Relative to the previous program of the history, the
    /// deterministic edges it gained are what the fuzzer's default criterion
    /// (`new-edges`) would accept and keep through minimization.
    #[inline]
    pub unsafe fn accept(&self, runs: i32) {
        rt::scoped!(vector<u32, allocator<u32>>, all = vector::<u32, allocator<u32>>::new());
        rt::scoped!(vector<u32, allocator<u32>>, every = vector::<u32, allocator<u32>>::new());
        for i in 0..runs {
            rt::scoped!(Execution, execution = Execution::new());
            if !self.exec_(self.current.arrow().source(), execution.p(), 0) {
                return;
            }
            if !execution.succeeded() {
                rt::printf(
                    c"run %d: %s; only successful runs count as coverage\n".p(),
                    rt::va!(i + 1, Self::outcome_name(execution.outcome)),
                );
                return;
            }
            rt::object!(vector<u32, allocator<u32>>, edges = self.runner.coverage().current_edges());
            rt::scoped!(vector<u32, allocator<u32>>, merged = vector::<u32, allocator<u32>>::new());
            rt::scoped!(vector<u32, allocator<u32>>, common = vector::<u32, allocator<u32>>::new());
            set_union(all.begin_mut(), all.end_mut(), edges.begin_mut(), edges.end_mut(), back_inserter(merged.p()));
            all.swap(merged.p());
            if i == 0 {
                every.assign_value(edges);
            } else {
                set_intersection(
                    every.begin_mut(),
                    every.end_mut(),
                    edges.begin_mut(),
                    edges.end_mut(),
                    back_inserter(common.p()),
                );
                every.swap(common.p());
            }
        }
        rt::printf(
            c"%d runs: %zu deterministic edges, %zu flaky\n".p(),
            rt::va!(runs, every.size(), all.size().wrapping_sub(every.size())),
        );
        if self.history.empty() {
            rt::printf(c"(no previous program: load or mutate one to see what the step gained)\n".p(), rt::va!());
            return;
        }
        rt::scoped!(vector<u8, allocator<u8>>, seen = vector::<u8, allocator<u8>>::with_n_and_value_2(self.runner.coverage().num_edges().wrapping_add(1) as usize, Ptr::to(&mut 0)));
        for _ in 0..runs {
            rt::scoped!(Execution, run = Execution::new());
            if !self.exec_(self.history.back_mut().arrow().source(), run.p(), 0) {
                return;
            }
            rt::object!(vector<u32, allocator<u32>>, range = self.runner.coverage().current_edges());
            for e in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                if (e as usize) < seen.size() {
                    *seen.index_mut(e as usize).m() = 1;
                }
            }
        }
        let mut gained: usize = 0;
        for e in rt::values(every.begin_mut().__i, every.end_mut().__i) {
            gained = gained.wrapping_add(if e as usize >= seen.size() || *seen.index_mut(e as usize) == 0 {
                1i32
            } else {
                0i32
            } as usize);
        }
        rt::printf(
            c"vs the previous program: %zu deterministic edges gained -> %s by `new-edges`\n".p(),
            rt::va!(
                gained,
                (if gained > 0 { Ptr::new(rt::literal(b"accepted\0")) } else { Ptr::new(rt::literal(b"rejected\0")) })
                    .cast::<i8>()
            ),
        );
    }

    #[inline]
    pub unsafe fn reduce(&self, which: Ptr<string>, oracle_name: Ptr<string>) {
        rt::scoped!(
            vector<Ptr<Reducer>, allocator<Ptr<Reducer>>>,
            reducers = vector::<Ptr<Reducer>, allocator<Ptr<Reducer>>>::new()
        );
        if eq_str(which, c"all".p()) {
            let range = self.minimizer.reducers();
            for r in rt::each(range.begin().__i, range.end().__i) {
                reducers.push_back_move(r.get());
            }
        } else if eq_str(which, c"default".p()) {
            let range = Minimizer::default_order();
            for name in rt::values(range.begin().__i, range.end().__i) {
                reducers.push_back_move(self.minimizer.find(name));
            }
        } else {
            rt::object!(vector<string, allocator<string>>, range = split_comma(which));
            for name in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                let r = self.minimizer.find(name.to_basic_string_view());
                if r.is_null() {
                    {
                        rt::object!(string, t = add_str_copy(c"unknown reducer '".p(), name));
                        rt::object!(string, t_2 = add_string(t, c"' (list reducers)".p()));
                        self.error(t_2);
                    }
                    return;
                }
                reducers.push_back_copy(r);
            }
        }
        // Establish the property.
        rt::scoped!(Execution, first = Execution::new());
        if !self.exec_(self.current.arrow().source(), first.p(), 0) {
            return;
        }
        let mut probe_timeout_us: usize = 5usize
            .wrapping_mul(first.exec_time_us)
            .wrapping_add(20_000)
            .max(50_000)
            .min(self.runner.options().timeout_us);
        rt::scoped!(vector<u32, allocator<u32>>, edges = vector::<u32, allocator<u32>>::new());
        rt::scoped!(function_2<*const string>, oracle = <function_2<*const string>>::new());
        if eq_str(oracle_name, c"edges".p()) || eq_str(oracle_name, c"all-edges".p()) {
            if !first.succeeded() {
                self.error(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"the program does not run successfully; use the output/fail/crash oracle".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ));
                return;
            }
            {
                rt::object!(vector<u32, allocator<u32>>, t = self.runner.coverage().current_edges());
                edges.assign_move(t);
            }
            // Settle over two re-runs.
            for _ in 0..2i32 {
                rt::scoped!(Execution, again = Execution::new());
                if !self.exec_(self.current.arrow().source(), again.p(), 0) || !again.succeeded() {
                    return;
                }
                rt::object!(vector<u32, allocator<u32>>, missing = self.runner.coverage().missing_edges(edges.p()));
                rt::scoped!(vector<u32, allocator<u32>>, kept = vector::<u32, allocator<u32>>::new());
                set_difference(
                    edges.begin_mut(),
                    edges.end_mut(),
                    missing.begin_mut(),
                    missing.end_mut(),
                    back_inserter(kept.p()),
                );
                edges.swap(kept.p());
            }
            let settled = edges.size();
            if eq_str(oracle_name, c"edges".p()) && !self.history.empty() {
                // Relative to the previous program of the history: the edges the
                // last step(s) gained, exactly what the fuzzer would preserve.
                rt::scoped!(vector<u8, allocator<u8>>, seen = vector::<u8, allocator<u8>>::with_n_and_value_2(self.runner.coverage().num_edges().wrapping_add(1) as usize, Ptr::to(&mut 0)));
                for _ in 0..3i32 {
                    rt::scoped!(Execution, run = Execution::new());
                    if !self.exec_(self.history.back_mut().arrow().source(), run.p(), 0) {
                        return;
                    }
                    rt::object!(vector<u32, allocator<u32>>, range = self.runner.coverage().current_edges());
                    for e in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                        if (e as usize) < seen.size() {
                            *seen.index_mut(e as usize).m() = 1;
                        }
                    }
                }
                rt::scoped!(vector<u32, allocator<u32>>, remaining = vector::<u32, allocator<u32>>::new());
                for e in rt::values(edges.begin_mut().__i, edges.end_mut().__i) {
                    if e as usize >= seen.size() || *seen.index_mut(e as usize) == 0 {
                        remaining.push_back_copy(e);
                    }
                }
                edges.swap(remaining.p());
                rt::printf(
                    c"preserving %zu edges: the %zu settled edges of the program minus those of the previous program\n"
                        .p(),
                    rt::va!(edges.size(), settled),
                );
                if edges.empty() {
                    self.error(Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"the last step added no edges; nothing to preserve (try all-edges or output)".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ));
                    return;
                }
            } else {
                rt::printf(c"preserving all %zu settled edges of the program\n".p(), rt::va!(edges.size()));
            }
            oracle.assign_move_(Ptr::to(&mut ShellReduceClosure_3 {
                this_: self.p(),
                probe_timeout_us: probe_timeout_us.p(),
                edges: edges.p(),
            }));
        } else if eq_str(oracle_name, c"output".p()) {
            rt::scoped!(string, expected = string::new_copy(first.stdout_output.p()));
            let outcome = first.outcome;
            rt::printf(
                c"preserving the outcome (%s) and %zu bytes of stdout\n".p(),
                rt::va!(Self::outcome_name(outcome), expected.size()),
            );
            oracle.assign_move__2(Ptr::to(
                &mut rt::scoped(ShellReduceClosure {
                    expected: string::new_copy(expected.p()),
                    outcome,
                    this_: self.p(),
                    probe_timeout_us: probe_timeout_us.p(),
                })
                .0,
            ));
        } else if eq_str(oracle_name, c"fail".p()) {
            if !matches!(first.outcome, Outcome::Failed) {
                self.error(Ptr::to(
                    &mut rt::scoped(string::with_value(c"the program does not fail".p(), rt::zeroed!(allocator<i8>))).0,
                ));
                return;
            }
            rt::object!(string, signature = first.exception_signature());
            rt::printf(
                c"preserving the failure `%s`\n".p(),
                rt::va!(if signature.empty() { c"(no exception message captured)".p() } else { signature.c_str() }),
            );
            oracle.assign_move__2(Ptr::to(
                &mut rt::scoped(ShellReduceClosure_2 {
                    signature: string::new_copy(signature),
                    this_: self.p(),
                    probe_timeout_us: probe_timeout_us.p(),
                })
                .0,
            ));
        } else if eq_str(oracle_name, c"crash".p()) {
            if !first.crashed() {
                self.error(Ptr::to(
                    &mut rt::scoped(string::with_value(c"the program does not crash".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ));
                return;
            }
            oracle.assign_move_(Ptr::to(&mut ShellReduceClosure_4 {
                this_: self.p(),
                probe_timeout_us: probe_timeout_us.p(),
            }));
        } else {
            {
                rt::object!(string, t = add_str_copy(c"unknown oracle '".p(), oracle_name));
                rt::object!(string, t_2 = add_string(t, c"' (edges, all-edges, output, fail, crash)".p()));
                self.error(t_2);
            }
            return;
        }
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, work = self.current.arrow().copy_tree());
        let result = self.minimizer.minimize_with(reducers.p(), work.get(), oracle.p(), self.checker.p());
        if result.accepted == 0 {
            rt::printf(
                c"%s: nothing could be removed (%d tests, %.1f s)\n".p(),
                rt::va!(which.c_str(), result.tests, result.time_us as f64 / 1e6),
            );
            return;
        }
        rt::scoped!(Lineage, lineage = Lineage::new_copy(self.current.arrow().lineage()));
        lineage.origin.assign_str_2(c"reduce".p());
        lineage.detail.assign_str_str_2(which);
        {
            let a = unique_ptr::new_move(work.p());
            rt::scoped!(Lineage, t = Lineage::new_copy(lineage.p()));
            rt::scoped!(ProgramPtr, t_2 = Program::from_tree(a, t.p()));
            let a_2 = ProgramPtr::from_shared_ptr_2(t_2.p());
            rt::object!(
                string,
                t_3 = string_printf(c"reduce %s (%s oracle)".p(), rt::va!(which.c_str(), oracle_name.c_str()))
            );
            self.push(a_2, t_3);
        }
        rt::object!(
            string,
            t = string_printf(
                c"%s: %zu -> %zu nodes, %d tests (%d accepted) in %.1f s%s".p(),
                rt::va!(
                    which.c_str(),
                    result.nodes_before,
                    result.nodes_after,
                    result.tests,
                    result.accepted,
                    result.time_us as f64 / 1e6,
                    if result.budget_exhausted { c" (budget exhausted)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }
                )
            )
        );
        self.after_change(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure_3 {
    pub this_: Ptr<Shell>,
    pub probe_timeout_us: Ptr<usize>,
    pub edges: Ptr<vector<u32, allocator<u32>>>,
}

impl ShellReduceClosure_3 {
    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        self.this_.exec_(candidate, e.p(), *self.probe_timeout_us)
            && e.succeeded()
            && self.this_.runner.coverage().all_edges_set(self.edges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure {
    pub expected: string,
    pub outcome: Outcome,
    pub this_: Ptr<Shell>,
    pub probe_timeout_us: Ptr<usize>,
}

impl ShellReduceClosure {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            expected: string::new_copy(other.expected.p()),
            outcome: other.outcome,
            this_: other.this_,
            probe_timeout_us: other.probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            expected: string::new_move(other.expected.p()),
            outcome: other.outcome,
            this_: other.this_,
            probe_timeout_us: other.probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        self.this_.exec_(candidate, e.p(), *self.probe_timeout_us)
            && e.outcome == self.outcome
            && eq(e.stdout_output.p(), self.expected.p())
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.expected.destroy(); }
}

impl rt::Destroy for ShellReduceClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellReduceClosure) { ShellReduceClosure::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure_2 {
    pub signature: string,
    pub this_: Ptr<Shell>,
    pub probe_timeout_us: Ptr<usize>,
}

impl ShellReduceClosure_2 {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            signature: string::new_copy(other.signature.p()),
            this_: other.this_,
            probe_timeout_us: other.probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            signature: string::new_move(other.signature.p()),
            this_: other.this_,
            probe_timeout_us: other.probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        self.this_.exec_(candidate, e.p(), *self.probe_timeout_us) && matches!(e.outcome, Outcome::Failed) && {
            rt::object!(string, t = e.exception_signature());
            eq(t, self.signature.p())
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.signature.destroy(); }
}

impl rt::Destroy for ShellReduceClosure_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellReduceClosure_2) { ShellReduceClosure_2::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure_4 {
    pub this_: Ptr<Shell>,
    pub probe_timeout_us: Ptr<usize>,
}

impl ShellReduceClosure_4 {
    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        self.this_.exec_(candidate, e.p(), *self.probe_timeout_us) && e.crashed()
    }
}

impl rt::Destroy for Shell {
    #[inline(always)]
    unsafe fn destroy(this: *mut Shell) { Shell::destroy(&*this) }
}

rt::forward!(ShellReduceClosure as NewWithZone<Ptr<ShellReduceClosure>, false, (), (), (), false>: new(other: Ptr<ShellReduceClosure>) -> Self = Self::new_copy);
rt::forward!(ShellReduceClosure as NewMoveReduceClosure: new_move(other: Ptr<ShellReduceClosure>) -> Self = Self::new_move);
rt::forward!(ShellReduceClosure_2 as NewWithZone<Ptr<ShellReduceClosure_2>, false, (), (), (), false>: new(other: Ptr<ShellReduceClosure_2>) -> Self = Self::new_copy);
rt::forward!(ShellReduceClosure_2 as NewMoveReduceClosure: new_move(other: Ptr<ShellReduceClosure_2>) -> Self = Self::new_move);

pub unsafe fn run(flags: Ptr<Flags>) -> i32 {
    if flags.positional().size() > 1 {
        fputs(USAGE.p().raw() as *const i8, (*stderr.p()).raw());
        return EXIT_USAGE;
    }
    rt::scoped!(string, error = string::new());
    if {
        let a = string_view::of(c"v8-flags");
        rt::scoped!(
            string,
            t = string::with_value(
                c"--allow-natives-syntax --js-staging --js-decorators".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        !initialize_v8(t_2, error.p())
    } {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    rt::scoped!(string, prelude = string::new());
    rt::object!(
        string,
        prelude_flag = flags.get_string(
            string_view::of(c"prelude"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    if prelude_flag.empty() {
        prelude.assign_move(Ptr::to(
            &mut rt::scoped(string::with_string_view(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        ));
    } else if !eq_str(prelude_flag, c"none".p()) && !read_file_to_string(prelude_flag, prelude.p(), error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::new());
    if flags.has(string_view::of(c"d8")) || !Ptr::new(getenv(c"REDLINE_D8".as_ptr())).is_null() {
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
        rt::printf(c"target: %s (%u edges)\n".p(), rt::va!(target.executable.c_str(), runner.coverage().num_edges()));
    } else {
        rt::printf(c"no --d8: run/reduce are disabled\n".p(), rt::va!());
    }
    rt::object!(
        shell = Shell::construct(
            flags,
            unique_ptr::new_move(runner.p()),
            Ptr::to(&mut rt::scoped(string::new_move(prelude.p())).0)
        )
    );
    if !flags.positional().empty() && !shell.load(flags.positional().index(0)) {
        return EXIT_FAILURE;
    }
    if isatty(0) != 0 {
        rt::printf(c"type help for the commands\n".p(), rt::va!());
    }
    shell.loop_()
}

pub unsafe fn run_plain(p0: *const Flags) -> i32 { run(Ptr::new(p0)) }

pub static SHELL_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: Ptr::new(c"shell".as_ptr()),
    summary: Ptr::new(c"Interactive workbench: inspect, mutate, generate, reduce, run one program".as_ptr()),
    usage: USAGE.p().cast(),
    run: Some(run_plain),
});
