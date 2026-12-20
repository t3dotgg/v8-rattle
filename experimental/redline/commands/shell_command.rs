// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/shell_command.cc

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
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Execution, Outcome};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{Identifier, Node, NodeKind, Statement, for_each_child};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::{Binding, Scope, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions, Reducer};
use crate::experimental::redline::mutators::explore::ExploreProbe;
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::{fflush, fputc, fputs, fwrite, getenv, isatty, stderr, stdin, stdout, strtol, strtoul, strtoull};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::algorithm::set_intersection;
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::ctype::isspace;
use crate::lib::functional::{NewMoveReduceClosure, function_3};
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{ProgramPtr, allocator, default_delete, eq_unique_ptr, eq_x_const, shared_ptr, unique_ptr};
use crate::lib::string::{add_copy, add_copy_copy_str, add_str_copy, add_str_string, eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithSeed;
use crate::lib::vector::{VectorGenerator, VectorMutator, VectorReducer, VectorU16Vector, vector};
use crate::lib::x86_64_linux_gnu::bits::stdio2::fgets;

// "redline shell": an interactive workbench for one program. Load a file,
// look at it in every representation FAST offers (JavaScript, node ids,
// AST tree, scopes), apply a named mutator / generator / reducer with a
// chosen seed, run the result in d8 and see its outcome and coverage,
// undo, save. Everything the fuzzer does to a program, one step at a time.
//
// Reads commands from stdin (interactive with a prompt on a terminal, or
// scripted through a pipe / here-document).

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"shell".as_ptr());

pub static USAGE: rt::Const<[i8; 746]> = rt::Const::new(rt::chars(b"usage: redline shell [--d8=PATH] [FILE.js]\n\nInteractive workbench for one program: inspect it in every FAST\nrepresentation, apply mutators / generators / reducers one at a time,\nrun the result in d8, undo, save. Commands are read from stdin, so the\nshell can also be scripted (`redline shell f.js <<< 'mutate Splice'`).\nType `help` inside the shell for the command list.\n\nflags:\n  --d8=PATH            enables run/reduce (or $REDLINE_D8)\n  --seed=S             first seed used by mutate/generate/random (1)\n  --no-auto-print      do not print the program after every change\n  --prelude=FILE|none  JS prepended at execution time (default: the\n                       mjsunit shim)\n  --v8-flags=\"...\"     flags for the in-process V8 syntax oracle\n\n"));

pub static HELP: rt::Const<[i8; 2400]> = rt::Const::new(rt::chars(b"program\n  load FILE            parse FILE as the current program (history reset)\n  source CODE          parse CODE (rest of the line) as the program\n  new                  start from an empty program\n  save FILE            write the current program\n  partner FILE|self    donor program for Splice/Combine (default self)\nviews\n  print | p            the program as JavaScript (canonical printer)\n  ids                  ... with `// nN` node id comments per statement\n  compact              ... on one line\n  tree | t [ID]        the AST (kind #id and a source snippet), or the\n                       subtree of node ID\n  scopes               scope analysis: scopes, bindings, references\n  info                 node count, size, syntax verdict, lineage\n  diff                 what the last step changed (line diff)\n  check | c            ask the in-process V8 parser about validity\ncomponents\n  list [mutators|generators|reducers|strategies]\n  mutate | m NAME [SEED]      apply mutator NAME (seed: next in sequence)\n  generate | g NAME [SEED]    insert code of generator NAME at a random\n                              statement position\n  random | r [N]              N weighted-random mutations, like a worker\n  reduce NAMES|default|all [ORACLE]\n                              run reducer(s): one name, a comma list,\n                              `default` (the fuzzer's order) or `all`;\n                              ORACLE: edges (default,\n                              edges of the current program minus those\n                              of the previous one, if any), all-edges,\n                              output, fail, crash (needs --d8)\n  seed [N]                    show/set the next seed\n  rounds [N]                  sub-mutations per mutate (1)\nexecution (needs --d8)\n  run | x [verbose]    execute in d8: outcome, time, edges, new edges\n                       since the previous run; verbose: stdout/stderr\n  accept [N]           the Accept stage: N runs (10), deterministic and\n                       flaky edges, and whether the step from the\n                       previous program would be accepted\nhistory\n  undo | u             back to the previous program\n  reset                back to the loaded program\n  history | h          the steps so far\nmisc\n  stats                component statistics tables\n  auto on|off          print the program after every change (on)\n  help, quit\n"));

pub unsafe fn split(ret: *mut vector<string, allocator<string>>, line: *const string) {
    *ret = vector::<string, allocator<string>>::new();
    let _words = rt::guard(ret);
    let mut i: usize = 0;
    while i < string::size(line) {
        while i < string::size(line) && isspace(*string::index(line, i) as u8 as i32) != 0 {
            i += 1;
        }
        let start = i;
        while i < string::size(line) && isspace(*string::index(line, i) as u8 as i32) == 0 {
            i += 1;
        }
        if i > start {
            {
                rt::temp!(t, string);
                string::substr(t.p(), line, start, i.wrapping_sub(start));
                vector::<string, allocator<string>>::push_back(ret, t.live());
            }
        }
    }
    core::mem::forget(_words);
}

pub unsafe fn split_comma(ret: *mut vector<string, allocator<string>>, text: *const string) {
    *ret = vector::<string, allocator<string>>::new();
    let _parts = rt::guard(ret);
    let mut start: usize = 0;
    while start <= string::size(text) {
        let mut comma = string::find_2(text, b',' as i8, start);
        if comma == usize::MAX {
            comma = string::size(text);
        }
        if comma > start {
            {
                rt::temp!(t, string);
                string::substr(t.p(), text, start, comma.wrapping_sub(start));
                vector::<string, allocator<string>>::push_back(ret, t.live());
            }
        }
        start = comma.wrapping_add(1);
    }
    core::mem::forget(_parts);
}

pub unsafe fn lines(ret: *mut vector<string, allocator<string>>, text: *const string) {
    *ret = vector::<string, allocator<string>>::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < string::size(text) {
        let mut nl = string::find_2(text, b'\n' as i8, start);
        if nl == usize::MAX {
            nl = string::size(text);
        }
        {
            rt::temp!(t, string);
            string::substr(t.p(), text, start, nl.wrapping_sub(start));
            vector::<string, allocator<string>>::push_back(ret, t.live());
        }
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

/// Minimal LCS line diff, enough to show what one step changed.
pub unsafe fn print_line_diff(before: *const string, after: *const string) {
    rt::object!(vector<string, allocator<string>>, a = lines(before));
    rt::object!(vector<string, allocator<string>>, b = lines(after));
    let limit: usize = 1500;
    if vector::<string, allocator<string>>::size(a) > limit || vector::<string, allocator<string>>::size(b) > limit {
        rt::printf(
            c"(programs too large for the diff view: %zu -> %zu lines)\n".as_ptr(),
            rt::va!(vector::<string, allocator<string>>::size(a), vector::<string, allocator<string>>::size(b)),
        );
        return;
    }
    let n = vector::<string, allocator<string>>::size(a);
    let m = vector::<string, allocator<string>>::size(b);
    rt::scoped!(
        VectorU16Vector,
        lcs = VectorU16Vector::with_n_and_x_vector(
            n.wrapping_add(1),
            &rt::scoped(vector::<u16, allocator<u16>>::with_n_and_x(m.wrapping_add(1), &0)).0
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
            *vector::<u16, allocator<u16>>::index_mut(VectorU16Vector::index_mut(&raw mut lcs, i), j) = if eq(
                vector::<string, allocator<string>>::index_mut(a, i),
                vector::<string, allocator<string>>::index_mut(b, j),
            ) {
                (*vector::<u16, allocator<u16>>::index_mut(
                    VectorU16Vector::index_mut(&raw mut lcs, i.wrapping_add(1)),
                    j.wrapping_add(1),
                ))
                .wrapping_add(1)
            } else {
                (*vector::<u16, allocator<u16>>::index_mut(
                    VectorU16Vector::index_mut(&raw mut lcs, i.wrapping_add(1)),
                    j,
                ))
                .max(*vector::<u16, allocator<u16>>::index_mut(
                    VectorU16Vector::index_mut(&raw mut lcs, i),
                    j.wrapping_add(1),
                ))
            };
        }
    }
    let mut i: usize = 0;
    let mut j: usize = 0;
    let mut changes: i32 = 0;
    while i < n || j < m {
        if i < n
            && j < m
            && eq(
                vector::<string, allocator<string>>::index_mut(a, i),
                vector::<string, allocator<string>>::index_mut(b, j),
            )
        {
            i += 1;
            j += 1;
        } else if i < n
            && (j == m
                || *vector::<u16, allocator<u16>>::index_mut(VectorU16Vector::index_mut(&raw mut lcs, i + 1), j)
                    >= *vector::<u16, allocator<u16>>::index_mut(
                        VectorU16Vector::index_mut(&raw mut lcs, i),
                        j.wrapping_add(1),
                    ))
        {
            rt::printf(
                c"- %s\n".as_ptr(),
                rt::va!(string::c_str(vector::<string, allocator<string>>::index_mut(a, i))),
            );
            i += 1;
            changes = changes.wrapping_add(1);
        } else {
            rt::printf(
                c"+ %s\n".as_ptr(),
                rt::va!(string::c_str(vector::<string, allocator<string>>::index_mut(b, j))),
            );
            j = j.wrapping_add(1);
            changes = changes.wrapping_add(1);
        }
    }
    if changes == 0 {
        rt::printf(c"(no textual change)\n".as_ptr(), rt::va!());
    }
}

pub unsafe fn snippet(ret: *mut string, node: *const Node, limit: usize) {
    let mut options = PrintOptions::new();
    options.pretty = false;
    print(ret, node, &raw const options);
    let _text = rt::guard(ret);
    for c in rt::each(string::begin_mut(ret).__i, string::end_mut(ret).__i) {
        if *c as u8 == b'\n' {
            *c = b' ' as i8;
        }
    }
    if string::size(ret) > limit {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                t_2.p(),
                {
                    string::substr(t.p(), ret, 0, limit.wrapping_sub(3));
                    t.live()
                },
                c"...".as_ptr(),
            );
            string::assign_move(ret, t_2.live());
        }
    }
    core::mem::forget(_text);
}

pub unsafe fn dump_tree(node: *mut Node, depth: i32, count: *mut i32) {
    if node.is_null() {
        return;
    }
    *count = (*count).wrapping_add(1);
    rt::scoped!(string, detail = string::new());
    match (*node).kind {
        NodeKind::Identifier => {
            string::assign_move(
                &raw mut detail,
                &mut rt::scoped(string::with_t((*Node::cast_mut::<Identifier>(node)).name, rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
        NodeKind::NumericLiteral
        | NodeKind::StringLiteral
        | NodeKind::BooleanLiteral
        | NodeKind::NullLiteral
        | NodeKind::BigIntLiteral
        | NodeKind::RegExpLiteral => {
            rt::temp!(t, string);
            snippet(t.p(), node, 40);
            string::assign_move(&raw mut detail, t.live());
        }
        _ => {
            if depth > 0 && ((*node).is_statement() || (*node).is_expression()) {
                {
                    rt::temp!(t, string);
                    snippet(t.p(), node, 60);
                    string::assign_move(&raw mut detail, t.live());
                }
            }
        }
    }
    rt::printf(
        c"%*s%s #%u%s%s\n".as_ptr(),
        rt::va!(
            depth.wrapping_mul(2),
            rt::EMPTY.as_ptr(),
            (*node).kind_name(),
            (*node).id,
            if string::empty(&raw const detail) { rt::EMPTY.as_ptr() } else { c"  ".as_ptr() },
            string::c_str(&raw const detail)
        ),
    );
    for_each_child(node, move |child: *mut Node| {
        dump_tree(child, depth.wrapping_add(1), count);
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell {
    pub mutators: unique_ptr<MutatorSet, default_delete<MutatorSet>>,
    pub generators: unique_ptr<GeneratorSet, default_delete<GeneratorSet>>,
    pub env: *const Environment,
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
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).last_edges);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).steps);
        vector::<ProgramPtr, allocator<ProgramPtr>>::destroy_2(&raw mut (*this).history);
        ProgramPtr::destroy(&raw mut (*this).partner);
        ProgramPtr::destroy(&raw mut (*this).current);
        string::destroy(&raw mut (*this).prelude);
        unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::destroy_2::<()>(&raw mut (*this).runner);
        SyntaxChecker::destroy(&raw mut (*this).checker);
        Minimizer::destroy(&raw mut (*this).minimizer);
        unique_ptr::<GeneratorSet, default_delete<GeneratorSet>>::destroy_2::<()>(&raw mut (*this).generators);
        unique_ptr::<MutatorSet, default_delete<MutatorSet>>::destroy_2::<()>(&raw mut (*this).mutators);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        flags: *const Flags,
        mut runner: unique_ptr<ScriptRunner, default_delete<ScriptRunner>>,
        prelude: *mut string,
    ) {
        let _runner = rt::guard(&raw mut runner);
        (*this).mutators = MutatorSet::create_default();
        (*this).generators = GeneratorSet::create_default();
        (*this).env = Environment::default();
        Minimizer::construct(&raw mut (*this).minimizer, MinimizerOptions::new());
        SyntaxChecker::construct(&raw mut (*this).checker);
        (*this).runner = unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::new_move(&raw mut runner);
        (*this).prelude = string::new_move(prelude);
        (*this).seed = Flags::get_int(flags, string_view::of(c"seed"), 1) as usize;
        (*this).rounds = 1;
        (*this).auto_print = !Flags::get_bool(flags, string_view::of(c"no-auto-print"), false)
            && Flags::get_bool(flags, string_view::of(c"auto-print"), true);
        (*this).interactive = false;
        (*this).current = ProgramPtr::new();
        (*this).partner = ProgramPtr::new();
        (*this).history = vector::<ProgramPtr, allocator<ProgramPtr>>::new();
        (*this).steps = vector::<string, allocator<string>>::new();
        (*this).last_edges = vector::<u32, allocator<u32>>::new();
        (*this).interactive = isatty(0) != 0;
    }

    #[inline]
    pub unsafe fn load(this: *mut Self, path: *const string) -> bool {
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(path, &raw mut source, &raw mut error) {
            Self::error(this, &raw const error);
            return false;
        }
        Self::set_source(
            this,
            &raw const source,
            &rt::scoped(string::with_s(c"load".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            path,
        )
    }

    #[inline]
    pub unsafe fn set_source(
        this: *mut Self,
        source: *const string,
        origin: *const string,
        detail: *const string,
    ) -> bool {
        rt::scoped!(string, error = string::new());
        rt::scoped!(Lineage, lineage = Lineage::new());
        string::assign_str_str_2(&raw mut lineage.origin, origin);
        string::assign_str_str_2(&raw mut lineage.detail, detail);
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
            Self::error(this, &raw const error);
            return false;
        }
        vector::<ProgramPtr, allocator<ProgramPtr>>::clear_2(&raw mut (*this).history);
        vector::<string, allocator<string>>::clear_2(&raw mut (*this).steps);
        ProgramPtr::assign(&raw mut (*this).current, program);
        if eq_x_const::<Program>((*this).partner, std::ptr::null_mut::<rt::c_void>()) {
            ProgramPtr::assign(&raw mut (*this).partner, program);
        }
        vector::<u32, allocator<u32>>::clear(&raw mut (*this).last_edges);
        rt::printf(
            c"loaded %s: %zu nodes, %zu bytes\n".as_ptr(),
            rt::va!(
                string::c_str(detail),
                Program::node_count(program.arrow()),
                string::size(Program::source(program.arrow()))
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn loop_(this: *mut Self) -> i32 {
        rt::scoped!(string, line = string::new());
        rt::local!(buffer, [i8; 4096]);
        loop {
            if (*this).interactive {
                fputs(c"redline> ".as_ptr(), *stdout.p());
                fflush(*stdout.p());
            }
            if fgets(buffer as *mut i8, rt::len(buffer) as i32, *stdin.p()).is_null() {
                break;
            }
            string::assign_str_2(&raw mut line, buffer as *const i8);
            while !string::empty(&raw const line)
                && (*string::back_mut(&raw mut line) as u8 == b'\n' || *string::back_mut(&raw mut line) == 13)
            {
                string::pop_back(&raw mut line);
            }
            if !(*this).interactive {
                rt::printf(c"redline> %s\n".as_ptr(), rt::va!(string::c_str(&raw const line)));
            }
            if !Self::execute(this, &raw const line) {
                break;
            }
            fflush(*stdout.p());
        }
        EXIT_OK
    }

    #[inline]
    pub unsafe fn error(this: *mut Self, message: *const string) {
        rt::printf(c"error: %s\n".as_ptr(), rt::va!(string::c_str(message)));
    }

    #[inline]
    pub unsafe fn require(this: *mut Self) -> bool {
        if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) {
            return true;
        }
        Self::error(
            this,
            &rt::scoped(string::with_s(
                c"no program loaded (load FILE, source CODE or new)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        false
    }

    #[inline]
    pub unsafe fn require_target(this: *mut Self) -> bool {
        if !eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(
            (*this).runner,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return true;
        }
        Self::error(
            this,
            &rt::scoped(string::with_s(
                c"no target: start the shell with --d8=PATH (or $REDLINE_D8)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        false
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, mut next: ProgramPtr, step: *const string) {
        let _next = rt::guard(&raw mut next);
        vector::<ProgramPtr, allocator<ProgramPtr>>::push_back_copy_8(
            &raw mut (*this).history,
            &raw const (*this).current,
        );
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut (*this).steps, step);
        ProgramPtr::assign_move(&raw mut (*this).current, &raw mut next);
    }

    #[inline]
    pub unsafe fn show_program(this: *mut Self) {
        let options = PrintOptions::new();
        rt::object!(
            string,
            text = print(Tree::root(Program::tree((*this).current.arrow())) as *const Node, &raw const options)
        );
        fwrite(string::data_mut(text) as *const rt::c_void, 1, string::size(text), *stdout.p());
        if string::empty(text) || *string::back_mut(text) as u8 != b'\n' {
            fputc(b'\n' as i32, *stdout.p());
        }
    }

    #[inline]
    pub unsafe fn after_change(this: *mut Self, step: *const string) {
        rt::scoped!(string, message = string::new());
        let accepted = SyntaxChecker::accepts(
            &raw mut (*this).checker,
            string::to_string_view(Program::source((*this).current.arrow())),
            &raw mut message,
        );
        rt::printf(
            c"=> %s: %zu nodes, V8 %s%s%s\n".as_ptr(),
            rt::va!(
                string::c_str(step),
                Program::node_count((*this).current.arrow()),
                if accepted { rt::literal(b"accepts\0") } else { rt::literal(b"REJECTS\0") } as *const i8,
                if accepted { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                if accepted { rt::EMPTY.as_ptr() } else { string::c_str(&raw const message) }
            ),
        );
        if (*this).auto_print {
            if !vector::<ProgramPtr, allocator<ProgramPtr>>::empty(&raw const (*this).history) {
                print_line_diff(
                    Program::source(
                        (*vector::<ProgramPtr, allocator<ProgramPtr>>::back_mut(&raw mut (*this).history)).arrow(),
                    ),
                    Program::source((*this).current.arrow()),
                );
            } else {
                Self::show_program(this);
            }
        }
    }

    // --- commands ---------------------------------------------------------

    #[inline]
    pub unsafe fn execute(this: *mut Self, line: *const string) -> bool {
        rt::object!(vector<string, allocator<string>>, words = split(line));
        if vector::<string, allocator<string>>::empty(words) {
            return true;
        }
        let cmd = vector::<string, allocator<string>>::index_mut(words, 0) as *const string;
        if *string::index(cmd, 0) as u8 == b'#' {
            return true;
        }
        if eq_str(cmd, c"quit".as_ptr()) || eq_str(cmd, c"exit".as_ptr()) || eq_str(cmd, c"q".as_ptr()) {
            return false;
        }
        if eq_str(cmd, c"help".as_ptr()) || eq_str(cmd, c"?".as_ptr()) {
            fputs(HELP.p() as *const i8, *stdout.p());
        } else if eq_str(cmd, c"load".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) < 2 {
                return Self::usage(this, c"load FILE".as_ptr());
            }
            Self::load(this, vector::<string, allocator<string>>::index_mut(words, 1));
            if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) && (*this).auto_print {
                Self::show_program(this);
            }
        } else if eq_str(cmd, c"source".as_ptr()) {
            let pos = string::find_str(line, c"source".as_ptr(), 0);
            let mut code = rt::room!(string);
            string::substr(&raw mut code, line, pos.wrapping_add(6), usize::MAX);
            let _code = rt::guard(&raw mut code);
            Self::set_source(
                this,
                &raw const code,
                &rt::scoped(string::with_s(c"source".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &rt::scoped(string::with_s(c"<source>".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) && (*this).auto_print {
                Self::show_program(this);
            }
        } else if eq_str(cmd, c"new".as_ptr()) {
            Self::set_source(
                this,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &rt::scoped(string::with_s(c"new".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &rt::scoped(string::with_s(c"<empty>".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        } else if eq_str(cmd, c"save".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) < 2 {
                return Self::usage(this, c"save FILE".as_ptr());
            }
            if !Self::require(this) {
                return true;
            }
            rt::scoped!(string, error = string::new());
            if !write_string_to_file(
                vector::<string, allocator<string>>::index_mut(words, 1),
                string::to_string_view(Program::source((*this).current.arrow())),
                &raw mut error,
            ) {
                Self::error(this, &raw const error);
            } else {
                rt::printf(
                    c"saved %s (%zu bytes)\n".as_ptr(),
                    rt::va!(
                        string::c_str(vector::<string, allocator<string>>::index_mut(words, 1)),
                        string::size(Program::source((*this).current.arrow()))
                    ),
                );
            }
        } else if eq_str(cmd, c"partner".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) < 2 {
                return Self::usage(this, c"partner FILE|self".as_ptr());
            }
            if eq_str(vector::<string, allocator<string>>::index_mut(words, 1), c"self".as_ptr()) {
                ProgramPtr::assign(&raw mut (*this).partner, (*this).current);
                rt::printf(c"partner: the program itself\n".as_ptr(), rt::va!());
            } else {
                rt::scoped!(string, source = string::new());
                rt::scoped!(string, error = string::new());
                if !read_file_to_string(
                    vector::<string, allocator<string>>::index_mut(words, 1),
                    &raw mut source,
                    &raw mut error,
                ) {
                    Self::error(this, &raw const error);
                } else {
                    rt::scoped!(Lineage, lineage = Lineage::new());
                    string::assign_str_2(&raw mut lineage.origin, c"import".as_ptr());
                    string::assign_str_str_2(
                        &raw mut lineage.detail,
                        vector::<string, allocator<string>>::index_mut(words, 1),
                    );
                    rt::scoped!(
                        ProgramPtr,
                        p = ProgramPtr::from_shared_ptr(
                            &mut rt::scoped(Program::parse(
                                string::to_string_view(&raw const source),
                                &mut rt::scoped(Lineage::new_copy(&raw const lineage)).0,
                                &raw mut error
                            ))
                            .0
                        )
                    );
                    if eq_x_const::<Program>(p, std::ptr::null_mut::<rt::c_void>()) {
                        Self::error(this, &raw const error);
                    } else {
                        ProgramPtr::assign(&raw mut (*this).partner, p);
                        rt::printf(
                            c"partner: %s (%zu nodes)\n".as_ptr(),
                            rt::va!(
                                string::c_str(vector::<string, allocator<string>>::index_mut(words, 1)),
                                Program::node_count(p.arrow())
                            ),
                        );
                    }
                }
            }
        } else if eq_str(cmd, c"print".as_ptr()) || eq_str(cmd, c"p".as_ptr()) {
            if Self::require(this) {
                Self::show_program(this);
            }
        } else if eq_str(cmd, c"ids".as_ptr()) {
            if Self::require(this) {
                let mut options = PrintOptions::new();
                options.node_ids = true;
                {
                    rt::temp!(t, string);
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(string::c_str({
                            print(
                                t.p(),
                                Tree::root(Program::tree((*this).current.arrow())) as *const Node,
                                &raw const options,
                            );
                            t.live()
                        })),
                    );
                }
            }
        } else if eq_str(cmd, c"compact".as_ptr()) {
            if Self::require(this) {
                let mut options = PrintOptions::new();
                options.pretty = false;
                {
                    rt::temp!(t, string);
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(string::c_str({
                            print(
                                t.p(),
                                Tree::root(Program::tree((*this).current.arrow())) as *const Node,
                                &raw const options,
                            );
                            t.live()
                        })),
                    );
                }
            }
        } else if eq_str(cmd, c"tree".as_ptr()) || eq_str(cmd, c"t".as_ptr()) {
            if Self::require(this) {
                Self::tree(this, words);
            }
        } else if eq_str(cmd, c"scopes".as_ptr()) {
            if Self::require(this) {
                rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, copy = Program::copy_tree((*this).current.arrow()));
                rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, analysis = ScopeAnalysis::analyze(copy.get()));
                {
                    rt::temp!(t, string);
                    ScopeAnalysis::dump(t.p(), analysis.arrow());
                    fputs(string::c_str(t.live()), *stdout.p());
                }
            }
        } else if eq_str(cmd, c"info".as_ptr()) {
            if Self::require(this) {
                Self::info(this);
            }
        } else if eq_str(cmd, c"diff".as_ptr()) {
            if Self::require(this) {
                if vector::<ProgramPtr, allocator<ProgramPtr>>::empty(&raw const (*this).history) {
                    rt::printf(c"(no previous step)\n".as_ptr(), rt::va!());
                } else {
                    print_line_diff(
                        Program::source(
                            (*vector::<ProgramPtr, allocator<ProgramPtr>>::back_mut(&raw mut (*this).history)).arrow(),
                        ),
                        Program::source((*this).current.arrow()),
                    );
                }
            }
        } else if eq_str(cmd, c"check".as_ptr()) || eq_str(cmd, c"c".as_ptr()) {
            if Self::require(this) {
                rt::scoped!(string, message = string::new());
                let sw = Stopwatch::new();
                let ok = SyntaxChecker::accepts(
                    &raw mut (*this).checker,
                    string::to_string_view(Program::source((*this).current.arrow())),
                    &raw mut message,
                );
                rt::printf(
                    c"V8 %s (%.2f ms)%s%s\n".as_ptr(),
                    rt::va!(
                        if ok { rt::literal(b"accepts the program\0") } else { rt::literal(b"REJECTS the program\0") }
                            as *const i8,
                        Stopwatch::elapsed_us(&raw const sw) as f64 / 1000.0,
                        if ok { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                        string::c_str(&raw const message)
                    ),
                );
            }
        } else if eq_str(cmd, c"list".as_ptr()) || eq_str(cmd, c"ls".as_ptr()) {
            Self::list(
                this,
                &rt::scoped(if vector::<string, allocator<string>>::size(words) > 1 {
                    string::new_copy(vector::<string, allocator<string>>::index_mut(words, 1))
                } else {
                    string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
                })
                .0,
            );
        } else if eq_str(cmd, c"mutate".as_ptr()) || eq_str(cmd, c"m".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) < 2 {
                return Self::usage(this, c"mutate NAME [SEED]".as_ptr());
            }
            if Self::require(this) {
                Self::mutate(
                    this,
                    vector::<string, allocator<string>>::index_mut(words, 1),
                    if vector::<string, allocator<string>>::size(words) > 2 {
                        Self::parse_seed(vector::<string, allocator<string>>::index_mut(words, 2))
                    } else {
                        Self::next_seed(this)
                    },
                );
            }
        } else if eq_str(cmd, c"generate".as_ptr()) || eq_str(cmd, c"g".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) < 2 {
                return Self::usage(this, c"generate NAME [SEED]".as_ptr());
            }
            if Self::require(this) {
                Self::generate(
                    this,
                    vector::<string, allocator<string>>::index_mut(words, 1),
                    if vector::<string, allocator<string>>::size(words) > 2 {
                        Self::parse_seed(vector::<string, allocator<string>>::index_mut(words, 2))
                    } else {
                        Self::next_seed(this)
                    },
                );
            }
        } else if eq_str(cmd, c"random".as_ptr()) || eq_str(cmd, c"r".as_ptr()) {
            let n: i32 = if vector::<string, allocator<string>>::size(words) > 1 {
                strtol(
                    string::c_str(vector::<string, allocator<string>>::index_mut(words, 1)),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32
            } else {
                1
            };
            if Self::require(this) {
                let mut i: i32 = 0;
                while i < n.max(1) {
                    Self::random_mutation(this, Self::next_seed(this));
                    i += 1;
                }
            }
        } else if eq_str(cmd, c"reduce".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) < 2 {
                return Self::usage(
                    this,
                    c"reduce NAME[,NAME..]|default|all [edges|all-edges|output|fail|crash]".as_ptr(),
                );
            }
            if Self::require(this) && Self::require_target(this) {
                Self::reduce(
                    this,
                    vector::<string, allocator<string>>::index_mut(words, 1),
                    &rt::scoped(if vector::<string, allocator<string>>::size(words) > 2 {
                        string::new_copy(vector::<string, allocator<string>>::index_mut(words, 2))
                    } else {
                        string::with_s(c"edges".as_ptr(), rt::zeroed!(allocator<i8>))
                    })
                    .0,
                );
            }
        } else if eq_str(cmd, c"accept".as_ptr()) {
            if Self::require(this) && Self::require_target(this) {
                let runs: i32 = if vector::<string, allocator<string>>::size(words) > 1 {
                    strtol(
                        string::c_str(vector::<string, allocator<string>>::index_mut(words, 1)),
                        std::ptr::null_mut::<*mut i8>(),
                        10,
                    ) as i32
                } else {
                    10
                };
                Self::accept(this, runs.max(2));
            }
        } else if eq_str(cmd, c"seed".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) > 1 {
                (*this).seed = Self::parse_seed(vector::<string, allocator<string>>::index_mut(words, 1));
            }
            rt::printf(c"next seed: %llu\n".as_ptr(), rt::va!((*this).seed as u64));
        } else if eq_str(cmd, c"rounds".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) > 1 {
                (*this).rounds = (strtol(
                    string::c_str(vector::<string, allocator<string>>::index_mut(words, 1)),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32)
                    .max(1);
            }
            rt::printf(c"rounds: %d\n".as_ptr(), rt::va!((*this).rounds));
        } else if eq_str(cmd, c"run".as_ptr()) || eq_str(cmd, c"x".as_ptr()) {
            if Self::require(this) && Self::require_target(this) {
                Self::run(
                    this,
                    vector::<string, allocator<string>>::size(words) > 1
                        && eq_str(vector::<string, allocator<string>>::index_mut(words, 1), c"verbose".as_ptr()),
                );
            }
        } else if eq_str(cmd, c"undo".as_ptr()) || eq_str(cmd, c"u".as_ptr()) {
            if vector::<ProgramPtr, allocator<ProgramPtr>>::empty(&raw const (*this).history) {
                rt::printf(c"(nothing to undo)\n".as_ptr(), rt::va!());
            } else {
                ProgramPtr::assign(
                    &raw mut (*this).current,
                    *vector::<ProgramPtr, allocator<ProgramPtr>>::back_mut(&raw mut (*this).history),
                );
                vector::<ProgramPtr, allocator<ProgramPtr>>::pop_back_2(&raw mut (*this).history);
                rt::printf(
                    c"undid %s; %zu nodes\n".as_ptr(),
                    rt::va!(
                        string::c_str(vector::<string, allocator<string>>::back_mut(&raw mut (*this).steps)),
                        Program::node_count((*this).current.arrow())
                    ),
                );
                vector::<string, allocator<string>>::pop_back_2(&raw mut (*this).steps);
                if (*this).auto_print {
                    Self::show_program(this);
                }
            }
        } else if eq_str(cmd, c"reset".as_ptr()) {
            if !vector::<ProgramPtr, allocator<ProgramPtr>>::empty(&raw const (*this).history) {
                ProgramPtr::assign(
                    &raw mut (*this).current,
                    *vector::<ProgramPtr, allocator<ProgramPtr>>::front_mut(&raw mut (*this).history),
                );
                vector::<ProgramPtr, allocator<ProgramPtr>>::clear_2(&raw mut (*this).history);
                vector::<string, allocator<string>>::clear_2(&raw mut (*this).steps);
            }
            if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) {
                rt::printf(
                    c"back to the loaded program (%zu nodes)\n".as_ptr(),
                    rt::va!(Program::node_count((*this).current.arrow())),
                );
            }
        } else if eq_str(cmd, c"history".as_ptr()) || eq_str(cmd, c"h".as_ptr()) {
            let mut i: usize = 0;
            while i < vector::<string, allocator<string>>::size(&raw const (*this).steps) {
                rt::printf(
                    c"  %zu. %s  (%zu nodes)\n".as_ptr(),
                    rt::va!(
                        i + 1,
                        string::c_str(vector::<string, allocator<string>>::index_mut(&raw mut (*this).steps, i)),
                        if i + 1 < vector::<ProgramPtr, allocator<ProgramPtr>>::size(&raw const (*this).history) {
                            Program::node_count(
                                (*vector::<ProgramPtr, allocator<ProgramPtr>>::index_mut(
                                    &raw mut (*this).history,
                                    i + 1,
                                ))
                                .arrow(),
                            )
                        } else {
                            Program::node_count((*this).current.arrow())
                        }
                    ),
                );
                i += 1;
            }
            if vector::<string, allocator<string>>::empty(&raw const (*this).steps) {
                rt::printf(c"  (no steps yet)\n".as_ptr(), rt::va!());
            }
        } else if eq_str(cmd, c"stats".as_ptr()) {
            {
                rt::temp!(t, vector<*const Component, allocator<*const Component>>);
                rt::temp!(t_2, string);
                format_stats_table(t_2.p(), string_view::of(c"mutators"), {
                    MutatorSet::components(t.p(), (*this).mutators.arrow());
                    t.live()
                });
                fputs(string::c_str(t_2.live()), *stdout.p());
            }
            {
                rt::temp!(t, vector<*const Component, allocator<*const Component>>);
                rt::temp!(t_2, string);
                format_stats_table(t_2.p(), string_view::of(c"reducers"), {
                    Minimizer::components(t.p(), &raw const (*this).minimizer);
                    t.live()
                });
                fputs(string::c_str(t_2.live()), *stdout.p());
            }
            {
                rt::temp!(t, vector<*const Component, allocator<*const Component>>);
                rt::temp!(t_2, string);
                format_stats_table(t_2.p(), string_view::of(c"generators"), {
                    GeneratorSet::components(t.p(), (*this).generators.arrow());
                    t.live()
                });
                fputs(string::c_str(t_2.live()), *stdout.p());
            }
        } else if eq_str(cmd, c"auto".as_ptr()) {
            if vector::<string, allocator<string>>::size(words) > 1 {
                (*this).auto_print = !eq_str(vector::<string, allocator<string>>::index_mut(words, 1), c"off".as_ptr());
            }
            rt::printf(
                c"auto print: %s\n".as_ptr(),
                rt::va!(if (*this).auto_print { c"on".as_ptr() } else { c"off".as_ptr() }),
            );
        } else {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"unknown command '".as_ptr(), cmd);
                        t.live()
                    },
                    c"' (try help)".as_ptr(),
                );
                Self::error(this, t_2.live());
            }
        }
        true
    }

    #[inline]
    pub unsafe fn usage(this: *mut Self, usage: *const i8) -> bool {
        rt::printf(c"usage: %s\n".as_ptr(), rt::va!(usage));
        true
    }

    #[inline]
    pub unsafe fn next_seed(this: *mut Self) -> usize {
        let v = (*this).seed;
        (*this).seed = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn parse_seed(word: *const string) -> usize {
        strtoull(string::c_str(word), std::ptr::null_mut::<*mut i8>(), 10) as usize
    }

    #[inline]
    pub unsafe fn tree(this: *mut Self, words: *const vector<string, allocator<string>>) {
        if vector::<string, allocator<string>>::size(words) > 1 {
            let id = strtoul(
                string::c_str(vector::<string, allocator<string>>::index(words, 1)),
                std::ptr::null_mut::<*mut i8>(),
                10,
            ) as u32;
            let node = Tree::find_node(Program::tree((*this).current.arrow()), id);
            if node.is_null() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(
                                t.p(),
                                c"no node #".as_ptr(),
                                vector::<string, allocator<string>>::index(words, 1),
                            );
                            t.live()
                        },
                        c" (see `ids`)".as_ptr(),
                    );
                    Self::error(this, t_2.live());
                }
                return;
            }
            let mut count: i32 = 0;
            dump_tree(node, 0, &raw mut count);
            rt::printf(c"(%d nodes in the subtree)\n".as_ptr(), rt::va!(count));
            return;
        }
        let mut count: i32 = 0;
        dump_tree(Tree::root(Program::tree((*this).current.arrow())) as *mut Node, 0, &raw mut count);
        rt::printf(c"(%d nodes)\n".as_ptr(), rt::va!(count));
    }

    #[inline]
    pub unsafe fn info(this: *mut Self) {
        rt::scoped!(string, message = string::new());
        let ok = SyntaxChecker::accepts(
            &raw mut (*this).checker,
            string::to_string_view(Program::source((*this).current.arrow())),
            &raw mut message,
        );
        let l = Program::lineage((*this).current.arrow());
        rt::printf(
            c"nodes: %zu   bytes: %zu   V8: %s%s%s\n".as_ptr(),
            rt::va!(
                Program::node_count((*this).current.arrow()),
                string::size(Program::source((*this).current.arrow())),
                if ok { rt::literal(b"accepts\0") } else { rt::literal(b"REJECTS\0") } as *const i8,
                if ok { rt::EMPTY.as_ptr() } else { c" - ".as_ptr() },
                if ok { rt::EMPTY.as_ptr() } else { string::c_str(&raw const message) }
            ),
        );
        rt::printf(
            c"origin: %s%s%s   generation: %d   steps: %zu\n".as_ptr(),
            rt::va!(
                string::c_str(&raw const (*l).origin),
                if string::empty(&raw const (*l).detail) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
                string::c_str(&raw const (*l).detail),
                (*l).generation,
                vector::<string, allocator<string>>::size(&raw const (*this).steps)
            ),
        );
        if !vector::<u32, allocator<u32>>::empty(&raw const (*this).last_edges) {
            rt::printf(
                c"last run: %zu edges\n".as_ptr(),
                rt::va!(vector::<u32, allocator<u32>>::size(&raw const (*this).last_edges)),
            );
        }
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, copy = Program::copy_tree((*this).current.arrow()));
        rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, analysis = ScopeAnalysis::analyze(copy.get()));
        rt::printf(
            c"scopes: %zu   bindings: %zu   unresolved: %zu\n".as_ptr(),
            rt::va!(
                vector::<*mut Scope, allocator<*mut Scope>>::size(ScopeAnalysis::scopes(analysis.arrow())),
                vector::<*mut Binding, allocator<*mut Binding>>::size(ScopeAnalysis::bindings(analysis.arrow())),
                vector::<*mut Identifier, allocator<*mut Identifier>>::size(ScopeAnalysis::unresolved(
                    analysis.arrow()
                ))
            ),
        );
    }

    #[inline]
    pub unsafe fn list(this: *mut Self, what: *const string) {
        if string::empty(what) || eq_str(what, c"mutators".as_ptr()) {
            rt::printf(c"mutators:\n".as_ptr(), rt::va!());
            let range = MutatorSet::all((*this).mutators.arrow());
            for m in rt::each(VectorMutator::begin(range).__i, VectorMutator::end(range).__i) {
                rt::printf(
                    c"  %-14s w=%-4g %s%s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name((*m).arrow() as *const Component)),
                        Mutator::weight((*m).arrow()),
                        string::c_str(
                            &rt::scoped(string::with_t(Mutator::description((*m).arrow()), rt::zeroed!(allocator<i8>)))
                                .0
                        ),
                        if Mutator::needs_partner((*m).arrow()) {
                            c" [uses partner]".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }
                    ),
                );
            }
        }
        if string::empty(what) || eq_str(what, c"generators".as_ptr()) {
            rt::printf(c"generators:\n".as_ptr(), rt::va!());
            let range = GeneratorSet::all((*this).generators.arrow());
            for g in rt::each(VectorGenerator::begin(range).__i, VectorGenerator::end(range).__i) {
                rt::printf(
                    c"  %-18s w=%-4g %s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name((*g).arrow() as *const Component)),
                        Generator::weight((*g).arrow()),
                        string::c_str(
                            &rt::scoped(string::with_t(
                                Generator::description((*g).arrow()),
                                rt::zeroed!(allocator<i8>)
                            ))
                            .0
                        )
                    ),
                );
            }
        }
        if string::empty(what) || eq_str(what, c"reducers".as_ptr()) {
            rt::printf(c"reducers:\n".as_ptr(), rt::va!());
            let range = Minimizer::reducers(&raw const (*this).minimizer);
            for r in rt::each(VectorReducer::begin(range).__i, VectorReducer::end(range).__i) {
                rt::printf(
                    c"  %-14s %s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name((*r).arrow() as *const Component)),
                        string::c_str(
                            &rt::scoped(string::with_t(Reducer::description((*r).arrow()), rt::zeroed!(allocator<i8>)))
                                .0
                        )
                    ),
                );
            }
        }
        if string::empty(what) || eq_str(what, c"schedulers".as_ptr()) || eq_str(what, c"strategies".as_ptr()) {
            rt::printf(
                c"selection strategies (fuzz --config, \"selection\" block; fuzz --scheduler=NAME for seeds):\n"
                    .as_ptr(),
                rt::va!(),
            );
            {
                rt::temp!(t, string);
                SelectorRegistry::<Program>::help(
                    t.p(),
                    SelectorRegistry::<Program>::instance(),
                    string_view::of(c"seeds / partners"),
                );
                fputs(string::c_str(t.live()), *stdout.p());
            }
            {
                rt::temp!(t, string);
                SelectorRegistry::<Mutator>::help(
                    t.p(),
                    SelectorRegistry::<Mutator>::instance(),
                    string_view::of(c"mutators"),
                );
                fputs(string::c_str(t.live()), *stdout.p());
            }
            {
                rt::temp!(t, string);
                SelectorRegistry::<Generator>::help(
                    t.p(),
                    SelectorRegistry::<Generator>::instance(),
                    string_view::of(c"generators"),
                );
                fputs(string::c_str(t.live()), *stdout.p());
            }
        }
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, name: *const string, seed: usize) {
        let mutator = MutatorSet::find((*this).mutators.arrow(), string::to_string_view(name));
        if mutator.is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"unknown mutator '".as_ptr(), name);
                        t.live()
                    },
                    c"' (list mutators)".as_ptr(),
                );
                Self::error(this, t_2.live());
            }
            return;
        }
        let mut rng = Random::new(seed);
        rt::scoped!(string, detail = string::new());
        let sw = Stopwatch::new();
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(mutator, (*this).current.deref(), &raw const (*this).partner, &raw mut rng, (*this).env, (*this).generators.deref(), (*this).rounds, &raw mut detail, std::ptr::null_mut::<vector<ExploreProbe, allocator<ExploreProbe>>>()));
        let us = Stopwatch::elapsed_us(&raw const sw);
        if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            rt::printf(
                c"%s (seed %llu): nothing to do on this program\n".as_ptr(),
                rt::va!(string::c_str(name), seed as u64),
            );
            return;
        }
        rt::scoped!(Lineage, lineage = Lineage::new_copy(Program::lineage((*this).current.arrow())));
        string::assign_str_str_2(&raw mut lineage.origin, name);
        string::assign_str_str_2(&raw mut lineage.detail, &raw const detail);
        lineage.generation = lineage.generation.wrapping_add(1);
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            rt::temp!(t_3, string);
            *t_2.p() = Program::from_tree(unique_ptr::<Tree, default_delete<Tree>>::new_move(&raw mut tree), {
                *t.p() = Lineage::new_copy(&raw const lineage);
                t.live()
            });
            Self::push(this, ProgramPtr::from_shared_ptr(t_2.live()), {
                string_printf(
                    t_3.p(),
                    c"%s seed=%llu: %s".as_ptr(),
                    rt::va!(string::c_str(name), seed as u64, string::c_str(&raw const detail)),
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"%s (seed %llu, %.2f ms): %s".as_ptr(),
                rt::va!(string::c_str(name), seed as u64, us as f64 / 1000.0, string::c_str(&raw const detail)),
            );
            Self::after_change(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, name: *const string, seed: usize) {
        let generator = GeneratorSet::find((*this).generators.arrow(), string::to_string_view(name));
        if generator.is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"unknown generator '".as_ptr(), name);
                        t.live()
                    },
                    c"' (list generators)".as_ptr(),
                );
                Self::error(this, t_2.live());
            }
            return;
        }
        let mut rng = Random::new(seed);
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Program::copy_tree((*this).current.arrow()));
        rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            out = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        let mut slot = BuilderSlot::new();
        let mut generated = false;
        let mut attempt: i32 = 0;
        'outer: while attempt < 10 && !generated {
            'next: {
                slot = Builder::random_insertion_slot(builder);
                if !BuilderSlot::valid(&raw const slot) {
                    break 'outer;
                }
                rt::object!(
                    GenContext,
                    ctx = make_gen_context(builder, &raw const slot, (*this).generators.deref(), (*this).env)
                );
                if !Generator::applicable(generator, ctx) {
                    break 'next;
                }
                (*ctx).out = &raw mut out;
                AtomicBaseTrue::<usize>::post_inc(
                    &raw mut (*Component::stats_mut(generator as *mut Component)).invocations.base,
                    0,
                );
                if FnGenerator::generate(generator as *mut FnGenerator, ctx, &raw mut out)
                    && !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const out)
                {
                    AtomicBaseTrue::<usize>::post_inc(
                        &raw mut (*Component::stats_mut(generator as *mut Component)).produced.base,
                        0,
                    );
                    generated = true;
                } else {
                    vector::<*mut Statement, allocator<*mut Statement>>::clear(&raw mut out);
                }
            }
            attempt += 1;
        }
        if !generated {
            rt::printf(c"%s (seed %llu): not applicable here\n".as_ptr(), rt::va!(string::c_str(name), seed as u64));
            return;
        }
        Builder::insert_all(builder, &raw const slot, &raw const out);
        rt::scoped!(Lineage, lineage = Lineage::new_copy(Program::lineage((*this).current.arrow())));
        string::assign_str_2(&raw mut lineage.origin, c"generate".as_ptr());
        string::assign_str_str_2(&raw mut lineage.detail, name);
        lineage.generation = lineage.generation.wrapping_add(1);
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            rt::temp!(t_3, string);
            *t_2.p() = Program::from_tree(unique_ptr::<Tree, default_delete<Tree>>::new_move(&raw mut tree), {
                *t.p() = Lineage::new_copy(&raw const lineage);
                t.live()
            });
            Self::push(this, ProgramPtr::from_shared_ptr(t_2.live()), {
                string_printf(t_3.p(), c"generate %s seed=%llu".as_ptr(), rt::va!(string::c_str(name), seed as u64));
                t_3.live()
            });
        }
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"%s (seed %llu): inserted %zu statement(s)".as_ptr(),
                rt::va!(
                    string::c_str(name),
                    seed as u64,
                    vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const out)
                ),
            );
            Self::after_change(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn random_mutation(this: *mut Self, seed: usize) {
        let mut rng = Random::new(seed);
        let mutator = MutatorSet::pick(
            (*this).mutators.arrow(),
            &raw mut rng,
            !eq_x_const::<Program>((*this).partner, std::ptr::null_mut::<rt::c_void>()),
        );
        if mutator.is_null() {
            return;
        }
        Self::mutate(this, Component::name(mutator as *const Component), seed);
    }

    #[inline]
    pub unsafe fn exec_(
        this: *mut Self,
        source: *const string,
        execution: *mut Execution,
        mut timeout_us: usize,
    ) -> bool {
        let mut script = rt::room!(string);
        {
            rt::temp!(t, string);
            if string::empty(&raw const (*this).prelude) {
                script = string::new_copy(source);
            } else {
                add_copy_copy_str(t.p(), &raw const (*this).prelude, c"\n".as_ptr());
                add_copy(&raw mut script, t.live(), source);
            }
        }
        let _script = rt::guard(&raw mut script);
        rt::scoped!(string, error = string::new());
        if timeout_us == 0 {
            timeout_us = (*ScriptRunner::options((*this).runner.arrow())).timeout_us;
        }
        if !ScriptRunner::run_without_evaluation(
            (*this).runner.arrow(),
            string::to_string_view(&raw const script),
            timeout_us,
            execution,
            &raw mut error,
        ) {
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), c"execution failed: ".as_ptr(), &raw const error);
                Self::error(this, t.live());
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn outcome_name(outcome: Outcome) -> *const i8 {
        match outcome {
            Outcome::Succeeded => c"succeeded".as_ptr(),
            Outcome::Failed => c"failed (uncaught exception)".as_ptr(),
            Outcome::Crashed => c"CRASHED".as_ptr(),
            Outcome::TimedOut => c"timed out".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, verbose: bool) {
        rt::scoped!(Execution, execution = Execution::new());
        if !Self::exec_(this, Program::source((*this).current.arrow()), &raw mut execution, 0) {
            return;
        }
        rt::object!(vector<u32, allocator<u32>>, edges = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow())));
        rt::scoped!(vector<u32, allocator<u32>>, gained = vector::<u32, allocator<u32>>::new());
        rt::scoped!(vector<u32, allocator<u32>>, lost = vector::<u32, allocator<u32>>::new());
        set_difference(
            vector::<u32, allocator<u32>>::begin_mut(edges),
            vector::<u32, allocator<u32>>::end_mut(edges),
            vector::<u32, allocator<u32>>::begin_mut(&raw mut (*this).last_edges),
            vector::<u32, allocator<u32>>::end_mut(&raw mut (*this).last_edges),
            back_inserter::<vector<u32, allocator<u32>>>(&raw mut gained),
        );
        set_difference(
            vector::<u32, allocator<u32>>::begin_mut(&raw mut (*this).last_edges),
            vector::<u32, allocator<u32>>::end_mut(&raw mut (*this).last_edges),
            vector::<u32, allocator<u32>>::begin_mut(edges),
            vector::<u32, allocator<u32>>::end_mut(edges),
            back_inserter::<vector<u32, allocator<u32>>>(&raw mut lost),
        );
        {
            rt::temp!(t, string);
            rt::printf(
                c"%s in %.2f ms, exit %d%s; %zu edges".as_ptr(),
                rt::va!(
                    Self::outcome_name(execution.outcome),
                    execution.exec_time_us as f64 / 1000.0,
                    execution.exit_code,
                    if execution.signal != 0 {
                        string_printf(t.p(), c", signal %d".as_ptr(), rt::va!(execution.signal));
                        string::c_str(t.live())
                    } else {
                        rt::EMPTY.as_ptr()
                    },
                    vector::<u32, allocator<u32>>::size(edges)
                ),
            );
        }
        if !vector::<u32, allocator<u32>>::empty(&raw const (*this).last_edges) {
            rt::printf(
                c" (+%zu new, -%zu gone since the previous run)".as_ptr(),
                rt::va!(
                    vector::<u32, allocator<u32>>::size(&raw const gained),
                    vector::<u32, allocator<u32>>::size(&raw const lost)
                ),
            );
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        if verbose || !matches!(execution.outcome, Outcome::Succeeded) {
            rt::object!(vector<string, allocator<string>>, out = lines(&raw const execution.stdout_output));
            rt::object!(vector<string, allocator<string>>, err = lines(&raw const execution.stderr_output));
            let mut i: usize = 0;
            while i < vector::<string, allocator<string>>::size(out) && i < 20 {
                rt::printf(
                    c"  stdout: %s\n".as_ptr(),
                    rt::va!(string::c_str(vector::<string, allocator<string>>::index_mut(out, i))),
                );
                i += 1;
            }
            let mut i: usize = 0;
            while i < vector::<string, allocator<string>>::size(err) && i < 20 {
                rt::printf(
                    c"  stderr: %s\n".as_ptr(),
                    rt::va!(string::c_str(vector::<string, allocator<string>>::index_mut(err, i))),
                );
                i += 1;
            }
            if !string::empty(&raw const execution.fuzzout) {
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    rt::printf(
                        c"  fuzzout: %s\n".as_ptr(),
                        rt::va!(string::c_str(vector::<string, allocator<string>>::index_mut(
                            {
                                lines(t.p(), &raw const execution.fuzzout);
                                t.live()
                            },
                            0
                        ))),
                    );
                }
            }
        }
        vector::<u32, allocator<u32>>::assign_move(&raw mut (*this).last_edges, edges);
    }

    /// The Accept stage alone: runs the program `runs` times and splits its
    /// edges into deterministic ones (set by every run) and flaky ones (set by
    /// some runs only). Relative to the previous program of the history, the
    /// deterministic edges it gained are what the fuzzer's default criterion
    /// (`new-edges`) would accept and keep through minimization.
    #[inline]
    pub unsafe fn accept(this: *mut Self, runs: i32) {
        rt::scoped!(vector<u32, allocator<u32>>, all = vector::<u32, allocator<u32>>::new());
        rt::scoped!(vector<u32, allocator<u32>>, every = vector::<u32, allocator<u32>>::new());
        for i in 0..runs {
            rt::scoped!(Execution, execution = Execution::new());
            if !Self::exec_(this, Program::source((*this).current.arrow()), &raw mut execution, 0) {
                return;
            }
            if !Execution::succeeded(&raw const execution) {
                rt::printf(
                    c"run %d: %s; only successful runs count as coverage\n".as_ptr(),
                    rt::va!(i + 1, Self::outcome_name(execution.outcome)),
                );
                return;
            }
            rt::object!(vector<u32, allocator<u32>>, edges = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow())));
            rt::scoped!(vector<u32, allocator<u32>>, merged = vector::<u32, allocator<u32>>::new());
            rt::scoped!(vector<u32, allocator<u32>>, common = vector::<u32, allocator<u32>>::new());
            set_union(
                vector::<u32, allocator<u32>>::begin_mut(&raw mut all),
                vector::<u32, allocator<u32>>::end_mut(&raw mut all),
                vector::<u32, allocator<u32>>::begin_mut(edges),
                vector::<u32, allocator<u32>>::end_mut(edges),
                back_inserter::<vector<u32, allocator<u32>>>(&raw mut merged),
            );
            vector::<u32, allocator<u32>>::swap(&raw mut all, &raw mut merged);
            if i == 0 {
                vector::<u32, allocator<u32>>::assign_x(&raw mut every, edges);
            } else {
                set_intersection::<__wrap_iter<*mut u32>, u32>(
                    vector::<u32, allocator<u32>>::begin_mut(&raw mut every),
                    vector::<u32, allocator<u32>>::end_mut(&raw mut every),
                    vector::<u32, allocator<u32>>::begin_mut(edges),
                    vector::<u32, allocator<u32>>::end_mut(edges),
                    back_inserter::<vector<u32, allocator<u32>>>(&raw mut common),
                );
                vector::<u32, allocator<u32>>::swap(&raw mut every, &raw mut common);
            }
        }
        rt::printf(
            c"%d runs: %zu deterministic edges, %zu flaky\n".as_ptr(),
            rt::va!(
                runs,
                vector::<u32, allocator<u32>>::size(&raw const every),
                vector::<u32, allocator<u32>>::size(&raw const all)
                    .wrapping_sub(vector::<u32, allocator<u32>>::size(&raw const every))
            ),
        );
        if vector::<ProgramPtr, allocator<ProgramPtr>>::empty(&raw const (*this).history) {
            rt::printf(c"(no previous program: load or mutate one to see what the step gained)\n".as_ptr(), rt::va!());
            return;
        }
        rt::scoped!(vector<u8, allocator<u8>>, seen = vector::<u8, allocator<u8>>::with_n_and_x_2(CoverageMap::num_edges(ScriptRunner::coverage((*this).runner.arrow())).wrapping_add(1) as usize, &0));
        for _ in 0..runs {
            rt::scoped!(Execution, run = Execution::new());
            if !Self::exec_(
                this,
                Program::source(
                    (*vector::<ProgramPtr, allocator<ProgramPtr>>::back_mut(&raw mut (*this).history)).arrow(),
                ),
                &raw mut run,
                0,
            ) {
                return;
            }
            {
                rt::object!(vector<u32, allocator<u32>>, range = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow())));
                for e in rt::values(
                    vector::<u32, allocator<u32>>::begin_mut(range).__i,
                    vector::<u32, allocator<u32>>::end_mut(range).__i,
                ) {
                    if (e as usize) < vector::<u8, allocator<u8>>::size(&raw const seen) {
                        *vector::<u8, allocator<u8>>::index_mut(&raw mut seen, e as usize) = 1;
                    }
                }
            }
        }
        let mut gained: usize = 0;
        for e in rt::values(
            vector::<u32, allocator<u32>>::begin_mut(&raw mut every).__i,
            vector::<u32, allocator<u32>>::end_mut(&raw mut every).__i,
        ) {
            gained = gained.wrapping_add(if e as usize >= vector::<u8, allocator<u8>>::size(&raw const seen)
                || *vector::<u8, allocator<u8>>::index_mut(&raw mut seen, e as usize) == 0
            {
                1i32
            } else {
                0i32
            } as usize);
        }
        rt::printf(
            c"vs the previous program: %zu deterministic edges gained -> %s by `new-edges`\n".as_ptr(),
            rt::va!(
                gained,
                if gained > 0 { rt::literal(b"accepted\0") } else { rt::literal(b"rejected\0") } as *const i8
            ),
        );
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, which: *const string, oracle_name: *const string) {
        rt::scoped!(
            vector<*mut Reducer, allocator<*mut Reducer>>,
            reducers = vector::<*mut Reducer, allocator<*mut Reducer>>::new()
        );
        if eq_str(which, c"all".as_ptr()) {
            let range = Minimizer::reducers(&raw const (*this).minimizer);
            for r in rt::each(VectorReducer::begin(range).__i, VectorReducer::end(range).__i) {
                vector::<*mut Reducer, allocator<*mut Reducer>>::push_back_move(&raw mut reducers, (*r).get());
            }
        } else if eq_str(which, c"default".as_ptr()) {
            let range = Minimizer::default_order();
            for name in rt::values(
                vector::<string_view, allocator<string_view>>::begin(range).__i,
                vector::<string_view, allocator<string_view>>::end(range).__i,
            ) {
                vector::<*mut Reducer, allocator<*mut Reducer>>::push_back_move(
                    &raw mut reducers,
                    Minimizer::find(&raw const (*this).minimizer, name),
                );
            }
        } else {
            {
                rt::object!(vector<string, allocator<string>>, range = split_comma(which));
                for name in rt::each(
                    vector::<string, allocator<string>>::begin_mut(range).__i,
                    vector::<string, allocator<string>>::end_mut(range).__i,
                ) {
                    let r = Minimizer::find(&raw const (*this).minimizer, string::to_string_view(name));
                    if r.is_null() {
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, string);
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"unknown reducer '".as_ptr(), name);
                                    t.live()
                                },
                                c"' (list reducers)".as_ptr(),
                            );
                            Self::error(this, t_2.live());
                        }
                        return;
                    }
                    vector::<*mut Reducer, allocator<*mut Reducer>>::push_back_copy(&raw mut reducers, r);
                }
            }
        }
        // Establish the property.
        rt::scoped!(Execution, first = Execution::new());
        if !Self::exec_(this, Program::source((*this).current.arrow()), &raw mut first, 0) {
            return;
        }
        let mut probe_timeout_us: usize = 5usize
            .wrapping_mul(first.exec_time_us)
            .wrapping_add(20_000)
            .max(50_000)
            .min((*ScriptRunner::options((*this).runner.arrow())).timeout_us);
        rt::scoped!(vector<u32, allocator<u32>>, edges = vector::<u32, allocator<u32>>::new());
        rt::scoped!(function_3<*const string>, oracle = <function_3<*const string>>::new());
        if eq_str(oracle_name, c"edges".as_ptr()) || eq_str(oracle_name, c"all-edges".as_ptr()) {
            if !Execution::succeeded(&raw const first) {
                Self::error(
                    this,
                    &rt::scoped(string::with_s(
                        c"the program does not run successfully; use the output/fail/crash oracle".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                CoverageMap::current_edges(t.p(), ScriptRunner::coverage((*this).runner.arrow()));
                vector::<u32, allocator<u32>>::assign_move(&raw mut edges, t.live());
            }
            // Settle over two re-runs.
            for _ in 0..2i32 {
                rt::scoped!(Execution, again = Execution::new());
                if !Self::exec_(this, Program::source((*this).current.arrow()), &raw mut again, 0)
                    || !Execution::succeeded(&raw const again)
                {
                    return;
                }
                rt::object!(vector<u32, allocator<u32>>, missing = CoverageMap::missing_edges(ScriptRunner::coverage((*this).runner.arrow()), &raw const edges));
                rt::scoped!(vector<u32, allocator<u32>>, kept = vector::<u32, allocator<u32>>::new());
                set_difference(
                    vector::<u32, allocator<u32>>::begin_mut(&raw mut edges),
                    vector::<u32, allocator<u32>>::end_mut(&raw mut edges),
                    vector::<u32, allocator<u32>>::begin_mut(missing),
                    vector::<u32, allocator<u32>>::end_mut(missing),
                    back_inserter::<vector<u32, allocator<u32>>>(&raw mut kept),
                );
                vector::<u32, allocator<u32>>::swap(&raw mut edges, &raw mut kept);
            }
            let settled = vector::<u32, allocator<u32>>::size(&raw const edges);
            if eq_str(oracle_name, c"edges".as_ptr())
                && !vector::<ProgramPtr, allocator<ProgramPtr>>::empty(&raw const (*this).history)
            {
                // Relative to the previous program of the history: the edges the
                // last step(s) gained, exactly what the fuzzer would preserve.
                rt::scoped!(vector<u8, allocator<u8>>, seen = vector::<u8, allocator<u8>>::with_n_and_x_2(CoverageMap::num_edges(ScriptRunner::coverage((*this).runner.arrow())).wrapping_add(1) as usize, &0));
                for _ in 0..3i32 {
                    rt::scoped!(Execution, run = Execution::new());
                    if !Self::exec_(
                        this,
                        Program::source(
                            (*vector::<ProgramPtr, allocator<ProgramPtr>>::back_mut(&raw mut (*this).history)).arrow(),
                        ),
                        &raw mut run,
                        0,
                    ) {
                        return;
                    }
                    {
                        rt::object!(vector<u32, allocator<u32>>, range = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow())));
                        for e in rt::values(
                            vector::<u32, allocator<u32>>::begin_mut(range).__i,
                            vector::<u32, allocator<u32>>::end_mut(range).__i,
                        ) {
                            if (e as usize) < vector::<u8, allocator<u8>>::size(&raw const seen) {
                                *vector::<u8, allocator<u8>>::index_mut(&raw mut seen, e as usize) = 1;
                            }
                        }
                    }
                }
                rt::scoped!(vector<u32, allocator<u32>>, remaining = vector::<u32, allocator<u32>>::new());
                for e in rt::values(
                    vector::<u32, allocator<u32>>::begin_mut(&raw mut edges).__i,
                    vector::<u32, allocator<u32>>::end_mut(&raw mut edges).__i,
                ) {
                    if e as usize >= vector::<u8, allocator<u8>>::size(&raw const seen)
                        || *vector::<u8, allocator<u8>>::index_mut(&raw mut seen, e as usize) == 0
                    {
                        vector::<u32, allocator<u32>>::push_back_copy(&raw mut remaining, e);
                    }
                }
                vector::<u32, allocator<u32>>::swap(&raw mut edges, &raw mut remaining);
                rt::printf(
                    c"preserving %zu edges: the %zu settled edges of the program minus those of the previous program\n"
                        .as_ptr(),
                    rt::va!(vector::<u32, allocator<u32>>::size(&raw const edges), settled),
                );
                if vector::<u32, allocator<u32>>::empty(&raw const edges) {
                    Self::error(
                        this,
                        &rt::scoped(string::with_s(
                            c"the last step added no edges; nothing to preserve (try all-edges or output)".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
            } else {
                rt::printf(
                    c"preserving all %zu settled edges of the program\n".as_ptr(),
                    rt::va!(vector::<u32, allocator<u32>>::size(&raw const edges)),
                );
            }
            <function_3<*const string>>::assign_move_::<ShellReduceClosure_3>(
                &raw mut oracle,
                &mut ShellReduceClosure_3 {
                    this_: this,
                    probe_timeout_us: &raw mut probe_timeout_us,
                    edges: &raw mut edges,
                },
            );
        } else if eq_str(oracle_name, c"output".as_ptr()) {
            rt::scoped!(string, expected = string::new_copy(&raw const first.stdout_output));
            let outcome = first.outcome;
            rt::printf(
                c"preserving the outcome (%s) and %zu bytes of stdout\n".as_ptr(),
                rt::va!(Self::outcome_name(outcome), string::size(&raw const expected)),
            );
            <function_3<*const string>>::assign_move__2::<ShellReduceClosure>(
                &raw mut oracle,
                &mut rt::scoped(ShellReduceClosure {
                    expected: string::new_copy(&raw const expected),
                    outcome,
                    this_: this,
                    probe_timeout_us: &raw mut probe_timeout_us,
                })
                .0,
            );
        } else if eq_str(oracle_name, c"fail".as_ptr()) {
            if !matches!(first.outcome, Outcome::Failed) {
                Self::error(
                    this,
                    &rt::scoped(string::with_s(c"the program does not fail".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                return;
            }
            rt::object!(string, signature = Execution::exception_signature(&raw const first));
            rt::printf(
                c"preserving the failure `%s`\n".as_ptr(),
                rt::va!(if string::empty(signature) {
                    c"(no exception message captured)".as_ptr()
                } else {
                    string::c_str(signature)
                }),
            );
            <function_3<*const string>>::assign_move__2::<ShellReduceClosure_2>(
                &raw mut oracle,
                &mut rt::scoped(ShellReduceClosure_2 {
                    signature: string::new_copy(signature),
                    this_: this,
                    probe_timeout_us: &raw mut probe_timeout_us,
                })
                .0,
            );
        } else if eq_str(oracle_name, c"crash".as_ptr()) {
            if !Execution::crashed(&raw const first) {
                Self::error(
                    this,
                    &rt::scoped(string::with_s(c"the program does not crash".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                return;
            }
            <function_3<*const string>>::assign_move_::<ShellReduceClosure_4>(
                &raw mut oracle,
                &mut ShellReduceClosure_4 { this_: this, probe_timeout_us: &raw mut probe_timeout_us },
            );
        } else {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"unknown oracle '".as_ptr(), oracle_name);
                        t.live()
                    },
                    c"' (edges, all-edges, output, fail, crash)".as_ptr(),
                );
                Self::error(this, t_2.live());
            }
            return;
        }
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, work = Program::copy_tree((*this).current.arrow()));
        let result = Minimizer::minimize_with(
            &raw const (*this).minimizer,
            &raw const reducers,
            work.get(),
            &raw const oracle,
            &raw mut (*this).checker,
        );
        if result.accepted == 0 {
            rt::printf(
                c"%s: nothing could be removed (%d tests, %.1f s)\n".as_ptr(),
                rt::va!(string::c_str(which), result.tests, result.time_us as f64 / 1e6),
            );
            return;
        }
        rt::scoped!(Lineage, lineage = Lineage::new_copy(Program::lineage((*this).current.arrow())));
        string::assign_str_2(&raw mut lineage.origin, c"reduce".as_ptr());
        string::assign_str_str_2(&raw mut lineage.detail, which);
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            rt::temp!(t_3, string);
            *t_2.p() = Program::from_tree(unique_ptr::<Tree, default_delete<Tree>>::new_move(&raw mut work), {
                *t.p() = Lineage::new_copy(&raw const lineage);
                t.live()
            });
            Self::push(this, ProgramPtr::from_shared_ptr(t_2.live()), {
                string_printf(
                    t_3.p(),
                    c"reduce %s (%s oracle)".as_ptr(),
                    rt::va!(string::c_str(which), string::c_str(oracle_name)),
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"%s: %zu -> %zu nodes, %d tests (%d accepted) in %.1f s%s".as_ptr(),
                rt::va!(
                    string::c_str(which),
                    result.nodes_before,
                    result.nodes_after,
                    result.tests,
                    result.accepted,
                    result.time_us as f64 / 1e6,
                    if result.budget_exhausted { c" (budget exhausted)".as_ptr() } else { rt::EMPTY.as_ptr() }
                ),
            );
            Self::after_change(this, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure_3 {
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
    pub edges: *mut vector<u32, allocator<u32>>,
}

impl ShellReduceClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        Shell::exec_((*this).this_, candidate, &raw mut e, *(*this).probe_timeout_us)
            && Execution::succeeded(&raw const e)
            && CoverageMap::all_edges_set(ScriptRunner::coverage((*(*this).this_).runner.arrow()), (*this).edges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure {
    pub expected: string,
    pub outcome: Outcome,
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl ShellReduceClosure {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            expected: string::new_copy(&raw const (*other).expected),
            outcome: (*other).outcome,
            this_: (*other).this_,
            probe_timeout_us: (*other).probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            expected: string::new_move(&raw mut (*other).expected),
            outcome: (*other).outcome,
            this_: (*other).this_,
            probe_timeout_us: (*other).probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        Shell::exec_((*this).this_, candidate, &raw mut e, *(*this).probe_timeout_us)
            && e.outcome == (*this).outcome
            && eq(&raw const e.stdout_output, &raw const (*this).expected)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).expected); }
}

impl rt::Destroy for ShellReduceClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellReduceClosure) { ShellReduceClosure::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure_2 {
    pub signature: string,
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl ShellReduceClosure_2 {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            signature: string::new_copy(&raw const (*other).signature),
            this_: (*other).this_,
            probe_timeout_us: (*other).probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            signature: string::new_move(&raw mut (*other).signature),
            this_: (*other).this_,
            probe_timeout_us: (*other).probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        {
            rt::temp!(t, string);
            Shell::exec_((*this).this_, candidate, &raw mut e, *(*this).probe_timeout_us)
                && matches!(e.outcome, Outcome::Failed)
                && eq(
                    {
                        Execution::exception_signature(t.p(), &raw const e);
                        t.live()
                    },
                    &raw const (*this).signature,
                )
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).signature); }
}

impl rt::Destroy for ShellReduceClosure_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellReduceClosure_2) { ShellReduceClosure_2::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure_4 {
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl ShellReduceClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, e = Execution::new());
        Shell::exec_((*this).this_, candidate, &raw mut e, *(*this).probe_timeout_us)
            && Execution::crashed(&raw const e)
    }
}

impl rt::Destroy for Shell {
    #[inline(always)]
    unsafe fn destroy(this: *mut Shell) { Shell::destroy(this) }
}

rt::forward!(ShellReduceClosure_3 as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);
rt::forward!(ShellReduceClosure as NewWithZone<*const ShellReduceClosure, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ShellReduceClosure as NewMoveReduceClosure: new_move(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ShellReduceClosure as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);
rt::forward!(ShellReduceClosure as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(ShellReduceClosure_2 as NewWithZone<*const ShellReduceClosure_2, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ShellReduceClosure_2 as NewMoveReduceClosure: new_move(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ShellReduceClosure_2 as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);
rt::forward!(ShellReduceClosure_2 as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(ShellReduceClosure_4 as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);

pub unsafe fn run(flags: *const Flags) -> i32 {
    if vector::<string, allocator<string>>::size(Flags::positional(flags)) > 1 {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    rt::scoped!(string, error = string::new());
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Flags::get_string(t_2.p(), flags, string_view::of(c"v8-flags"), {
            *t.p() = string::with_s(
                c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        });
        !initialize_v8(t_2.live(), &raw mut error)
    } {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    rt::scoped!(string, prelude = string::new());
    rt::object!(
        string,
        prelude_flag = Flags::get_string(
            flags,
            string_view::of(c"prelude"),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if string::empty(prelude_flag) {
        string::assign_move(
            &raw mut prelude,
            &mut rt::scoped(string::with_t(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        );
    } else if !eq_str(prelude_flag, c"none".as_ptr())
        && !read_file_to_string(prelude_flag, &raw mut prelude, &raw mut error)
    {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::new());
    if Flags::has(flags, string_view::of(c"d8")) || !getenv(c"REDLINE_D8".as_ptr()).is_null() {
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
        rt::printf(
            c"target: %s (%u edges)\n".as_ptr(),
            rt::va!(
                string::c_str(&raw const (*target).executable),
                CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow()))
            ),
        );
    } else {
        rt::printf(c"no --d8: run/reduce are disabled\n".as_ptr(), rt::va!());
    }
    rt::object!(
        shell = Shell::construct(
            flags,
            unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::new_move(&raw mut runner),
            &mut rt::scoped(string::new_move(&raw mut prelude)).0
        )
    );
    if !vector::<string, allocator<string>>::empty(Flags::positional(flags))
        && !Shell::load(shell, vector::<string, allocator<string>>::index(Flags::positional(flags), 0))
    {
        return EXIT_FAILURE;
    }
    if isatty(0) != 0 {
        rt::printf(c"type help for the commands\n".as_ptr(), rt::va!());
    }
    Shell::loop_(shell)
}

pub static SHELL_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"shell".as_ptr(),
    summary: c"Interactive workbench: inspect, mutate, generate, reduce, run one program".as_ptr(),
    usage: USAGE.p() as *const i8,
    run: Some(run),
});
