// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/shell_command.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::file_util::{read_file_to_string, write_string_to_file};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::commands::minimize_command::{ConstructCopy, ConstructMove};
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
use crate::experimental::redline::fast::ast::{Identifier, Node, NodeKind, for_each_child};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions, Reducer};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::{fflush, fputc, fputs, fwrite, getenv, isatty, stderr, stdin, stdout, strtol, strtoul, strtoull};
use crate::lib::algorithm::set_intersection;
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::ctype::isspace;
use crate::lib::functional::function_3;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{
    UniquePtrGeneratorSet, UniquePtrMutatorSet, UniquePtrScopeAnalysis, UniquePtrScriptRunner, UniquePtrTree,
    allocator, default_delete, eq_unique_ptr, eq_x_const, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, add_move, add_move_str, add_str, add_str_string, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorBinding, VectorComponent, VectorExploreProbe, VectorGeneratorUniquePtrAllocator, VectorIdentifier,
    VectorMutatorUniquePtrAllocator, VectorProgramPtr, VectorReducerPtrAllocator, VectorReducerUniquePtrAllocator,
    VectorScopePtrAllocator, VectorStatementPtrAllocator, VectorStringAllocator, VectorStringViewAllocator,
    VectorU16Allocator, VectorU16VectorAllocator, VectorU32Allocator, VectorWasmType,
};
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

pub unsafe fn split(ret: *mut VectorStringAllocator, line: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _words = rt::guard(ret);
    let mut i: usize = 0;
    while i < <basic_string<i8>>::size(line) {
        while i < <basic_string<i8>>::size(line) && isspace(*<basic_string<i8>>::index(line, i) as u8 as i32) != 0 {
            i += 1;
        }
        let start = i;
        while i < <basic_string<i8>>::size(line) && isspace(*<basic_string<i8>>::index(line, i) as u8 as i32) == 0 {
            i += 1;
        }
        if i > start {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), line, start, i.wrapping_sub(start));
                VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
            }
        }
    }
    core::mem::forget(_words);
}

pub unsafe fn split_comma(ret: *mut VectorStringAllocator, text: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _parts = rt::guard(ret);
    let mut start: usize = 0;
    while start <= <basic_string<i8>>::size(text) {
        let mut comma = <basic_string<i8>>::find_2(text, b',' as i8, start);
        if comma == usize::MAX {
            comma = <basic_string<i8>>::size(text);
        }
        if comma > start {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), text, start, comma.wrapping_sub(start));
                VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
            }
        }
        start = comma.wrapping_add(1);
    }
    core::mem::forget(_parts);
}

pub unsafe fn lines(ret: *mut VectorStringAllocator, text: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < <basic_string<i8>>::size(text) {
        let mut nl = <basic_string<i8>>::find_2(text, b'\n' as i8, start);
        if nl == usize::MAX {
            nl = <basic_string<i8>>::size(text);
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), text, start, nl.wrapping_sub(start));
            VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
        }
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

/// Minimal LCS line diff, enough to show what one step changed.
pub unsafe fn print_line_diff(before: *const basic_string<i8>, after: *const basic_string<i8>) {
    rt::object!(VectorStringAllocator, a = lines(before));
    rt::object!(VectorStringAllocator, b = lines(after));
    let limit: usize = 1500;
    if VectorStringAllocator::size(a) > limit || VectorStringAllocator::size(b) > limit {
        rt::printf(
            c"(programs too large for the diff view: %zu -> %zu lines)\n".as_ptr(),
            rt::va!(VectorStringAllocator::size(a), VectorStringAllocator::size(b)),
        );
        return;
    }
    let n = VectorStringAllocator::size(a);
    let m = VectorStringAllocator::size(b);
    rt::local!(lcs, VectorU16VectorAllocator);
    {
        let t: u16 = 0;
        rt::temp!(t_2, VectorU16Allocator);
        VectorU16VectorAllocator::construct_with_x_vector(lcs, n.wrapping_add(1), {
            VectorU16Allocator::construct_with_x(t_2.p(), m.wrapping_add(1), &raw const t);
            t_2.live()
        });
    }
    let _lcs = rt::guard(lcs);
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
            *VectorU16Allocator::index(VectorU16VectorAllocator::index(lcs, i), j) =
                if eq(VectorStringAllocator::index(a, i), VectorStringAllocator::index(b, j)) {
                    (*VectorU16Allocator::index(
                        VectorU16VectorAllocator::index(lcs, i.wrapping_add(1)),
                        j.wrapping_add(1),
                    ))
                    .wrapping_add(1)
                } else {
                    (*VectorU16Allocator::index(VectorU16VectorAllocator::index(lcs, i.wrapping_add(1)), j))
                        .max(*VectorU16Allocator::index(VectorU16VectorAllocator::index(lcs, i), j.wrapping_add(1)))
                };
        }
    }
    let mut i: usize = 0;
    let mut j: usize = 0;
    let mut changes: i32 = 0;
    while i < n || j < m {
        if i < n && j < m && eq(VectorStringAllocator::index(a, i), VectorStringAllocator::index(b, j)) {
            i += 1;
            j += 1;
        } else if i < n
            && (j == m
                || *VectorU16Allocator::index(VectorU16VectorAllocator::index(lcs, i + 1), j)
                    >= *VectorU16Allocator::index(VectorU16VectorAllocator::index(lcs, i), j.wrapping_add(1)))
        {
            rt::printf(c"- %s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index(a, i))));
            i += 1;
            changes = changes.wrapping_add(1);
        } else {
            rt::printf(c"+ %s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index(b, j))));
            j = j.wrapping_add(1);
            changes = changes.wrapping_add(1);
        }
    }
    if changes == 0 {
        rt::printf(c"(no textual change)\n".as_ptr(), rt::va!());
    }
}

pub unsafe fn snippet(ret: *mut basic_string<i8>, node: *const Node, limit: usize) {
    let mut options = PrintOptions::new();
    options.pretty = false;
    print(ret, node, &raw const options);
    let _text = rt::guard(ret);
    for c in rt::each(<basic_string<i8>>::begin(ret).__i, <basic_string<i8>>::end(ret).__i) {
        if *c as u8 == b'\n' {
            *c = b' ' as i8;
        }
    }
    if <basic_string<i8>>::size(ret) > limit {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::substr(t.p(), ret, 0, limit.wrapping_sub(3));
                    t.live()
                },
                c"...".as_ptr(),
            );
            <basic_string<i8>>::assign_move(ret, t_2.live());
        }
    }
    core::mem::forget(_text);
}

pub unsafe fn dump_tree(node: *mut Node, mut depth: i32, mut count: *mut i32) {
    if node.is_null() {
        return;
    }
    *count = (*count).wrapping_add(1);
    rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
    match (*node).kind {
        NodeKind::Identifier => {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(
                t.p(),
                (*Node::cast::<Identifier>(node)).name,
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::assign_move(detail, t.live());
        }
        NodeKind::NumericLiteral
        | NodeKind::StringLiteral
        | NodeKind::BooleanLiteral
        | NodeKind::NullLiteral
        | NodeKind::BigIntLiteral
        | NodeKind::RegExpLiteral => {
            rt::temp!(t, basic_string<i8>);
            snippet(t.p(), node, 40);
            <basic_string<i8>>::assign_move(detail, t.live());
        }
        _ => {
            if depth > 0 && ((*node).is_statement() || (*node).is_expression()) {
                {
                    rt::temp!(t, basic_string<i8>);
                    snippet(t.p(), node, 60);
                    <basic_string<i8>>::assign_move(detail, t.live());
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
            if <basic_string<i8>>::empty(detail) { rt::EMPTY.as_ptr() } else { c"  ".as_ptr() },
            <basic_string<i8>>::c_str(detail)
        ),
    );
    for_each_child::<DumpTreeClosure>(node, &mut DumpTreeClosure { depth: &raw mut depth, count: &raw mut count });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpTreeClosure {
    pub depth: *mut i32,
    pub count: *mut *mut i32,
}

impl DumpTreeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        dump_tree(child, (*(*this).depth).wrapping_add(1), *(*this).count);
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, child: *mut Node);
}

impl Call for DumpTreeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { DumpTreeClosure::call(this, child) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell {
    pub mutators: UniquePtrMutatorSet,
    pub generators: UniquePtrGeneratorSet,
    pub env: *const Environment,
    pub minimizer: Minimizer,
    pub checker: SyntaxChecker,
    pub runner: UniquePtrScriptRunner,
    pub prelude: basic_string<i8>,
    pub seed: usize,
    pub rounds: i32,
    pub auto_print: bool,
    pub interactive: bool,
    pub current: shared_ptr<Program, *const Program>,
    pub partner: shared_ptr<Program, *const Program>,
    pub history: VectorProgramPtr,
    pub steps: VectorStringAllocator,
    pub last_edges: VectorU32Allocator,
}

impl Shell {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorU32Allocator::destroy(&raw mut (*this).last_edges);
        VectorStringAllocator::destroy_2(&raw mut (*this).steps);
        VectorProgramPtr::destroy_2(&raw mut (*this).history);
        shared_ptr::<Program, *const Program>::destroy(&raw mut (*this).partner);
        shared_ptr::<Program, *const Program>::destroy(&raw mut (*this).current);
        <basic_string<i8>>::destroy(&raw mut (*this).prelude);
        UniquePtrScriptRunner::destroy_2::<()>(&raw mut (*this).runner);
        SyntaxChecker::destroy(&raw mut (*this).checker);
        Minimizer::destroy(&raw mut (*this).minimizer);
        UniquePtrGeneratorSet::destroy_2::<()>(&raw mut (*this).generators);
        UniquePtrMutatorSet::destroy_2::<()>(&raw mut (*this).mutators);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        flags: *const Flags,
        mut runner: UniquePtrScriptRunner,
        prelude: *mut basic_string<i8>,
    ) {
        let _runner = rt::guard(&raw mut runner);
        (*this).mutators = MutatorSet::create_default();
        (*this).generators = GeneratorSet::create_default();
        (*this).env = Environment::default();
        Minimizer::construct(&raw mut (*this).minimizer, MinimizerOptions::new());
        SyntaxChecker::construct(&raw mut (*this).checker);
        (*this).runner = UniquePtrScriptRunner::new_move(&raw mut runner);
        <basic_string<i8>>::construct_move(&raw mut (*this).prelude, prelude);
        (*this).seed = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"seed".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            1,
        ) as usize;
        (*this).rounds = 1;
        (*this).auto_print = !Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"no-auto-print".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            false,
        ) && Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"auto-print".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            true,
        );
        (*this).interactive = false;
        (*this).current = shared_ptr::<Program, *const Program>::new_2();
        (*this).partner = shared_ptr::<Program, *const Program>::new_2();
        (*this).history = VectorProgramPtr::new();
        (*this).steps = VectorStringAllocator::new();
        (*this).last_edges = VectorU32Allocator::new();
        (*this).interactive = isatty(0) != 0;
    }

    #[inline]
    pub unsafe fn load(this: *mut Self, path: *const basic_string<i8>) -> bool {
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !read_file_to_string(path, source, error) {
            Self::error(this, error);
            return false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::set_source(this, source, t.live(), path)
        }
    }

    #[inline]
    pub unsafe fn set_source(
        this: *mut Self,
        source: *const basic_string<i8>,
        origin: *const basic_string<i8>,
        detail: *const basic_string<i8>,
    ) -> bool {
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        rt::object!(lineage = Lineage::construct());
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).origin, origin);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, detail);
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
            Self::error(this, error);
            return false;
        }
        VectorProgramPtr::clear_2(&raw mut (*this).history);
        VectorStringAllocator::clear_2(&raw mut (*this).steps);
        shared_ptr::<Program, *const Program>::assign(&raw mut (*this).current, program);
        if eq_x_const::<Program>((*this).partner, std::ptr::null_mut::<rt::c_void>()) {
            shared_ptr::<Program, *const Program>::assign(&raw mut (*this).partner, program);
        }
        VectorU32Allocator::clear(&raw mut (*this).last_edges);
        rt::printf(
            c"loaded %s: %zu nodes, %zu bytes\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(detail),
                Program::node_count(program.arrow()),
                <basic_string<i8>>::size(Program::source(program.arrow()))
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn loop_(this: *mut Self) -> i32 {
        rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
        rt::local!(buffer, [i8; 4096]);
        loop {
            if (*this).interactive {
                fputs(c"redline> ".as_ptr(), *stdout.p());
                fflush(*stdout.p());
            }
            if fgets(buffer as *mut i8, size_of::<[i8; 4096]>() as i32, *stdin.p()).is_null() {
                break;
            }
            <basic_string<i8>>::assign_str_2(line, buffer as *const i8);
            while !<basic_string<i8>>::empty(line)
                && (*<basic_string<i8>>::back(line) as u8 == b'\n' || *<basic_string<i8>>::back(line) == 13)
            {
                <basic_string<i8>>::pop_back(line);
            }
            if !(*this).interactive {
                rt::printf(c"redline> %s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(line)));
            }
            if !Self::execute(this, line) {
                break;
            }
            fflush(*stdout.p());
        }
        EXIT_OK
    }

    #[inline]
    pub unsafe fn error(this: *mut Self, message: *const basic_string<i8>) {
        rt::printf(c"error: %s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(message)));
    }

    #[inline]
    pub unsafe fn require(this: *mut Self) -> bool {
        if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) {
            return true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"no program loaded (load FILE, source CODE or new)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::error(this, t.live());
        }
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
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"no target: start the shell with --d8=PATH (or $REDLINE_D8)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::error(this, t.live());
        }
        false
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, mut next: shared_ptr<Program, *const Program>, step: *const basic_string<i8>) {
        let _next = rt::guard(&raw mut next);
        VectorProgramPtr::push_back_7(&raw mut (*this).history, &raw const (*this).current);
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*this).steps, step);
        shared_ptr::<Program, *const Program>::assign_move(&raw mut (*this).current, &raw mut next);
    }

    #[inline]
    pub unsafe fn show_program(this: *mut Self) {
        let options = PrintOptions::new();
        rt::object!(
            basic_string<i8>,
            text = print(Tree::root(Program::tree((*this).current.arrow())) as *const Node, &raw const options)
        );
        fwrite(<basic_string<i8>>::data_mut(text) as *const rt::c_void, 1, <basic_string<i8>>::size(text), *stdout.p());
        if <basic_string<i8>>::empty(text) || *<basic_string<i8>>::back(text) as u8 != b'\n' {
            fputc(b'\n' as i32, *stdout.p());
        }
    }

    #[inline]
    pub unsafe fn after_change(this: *mut Self, step: *const basic_string<i8>) {
        rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
        let accepted = SyntaxChecker::accepts(
            &raw mut (*this).checker,
            <basic_string<i8>>::to_string_view(Program::source((*this).current.arrow())),
            message,
        );
        rt::printf(
            c"=> %s: %zu nodes, V8 %s%s%s\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(step),
                Program::node_count((*this).current.arrow()),
                if accepted { rt::literal(b"accepts\0") } else { rt::literal(b"REJECTS\0") } as *const i8,
                if accepted { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                if accepted { rt::EMPTY.as_ptr() } else { <basic_string<i8>>::c_str(message) }
            ),
        );
        if (*this).auto_print {
            if !VectorProgramPtr::empty(&raw const (*this).history) {
                print_line_diff(
                    Program::source((*VectorProgramPtr::back(&raw mut (*this).history)).arrow()),
                    Program::source((*this).current.arrow()),
                );
            } else {
                Self::show_program(this);
            }
        }
    }

    // --- commands ---------------------------------------------------------

    #[inline]
    pub unsafe fn execute(this: *mut Self, line: *const basic_string<i8>) -> bool {
        rt::object!(VectorStringAllocator, words = split(line));
        if VectorStringAllocator::empty(words) {
            return true;
        }
        let cmd = VectorStringAllocator::index(words, 0) as *const basic_string<i8>;
        if *<basic_string<i8>>::index(cmd, 0) as u8 == b'#' {
            return true;
        }
        if eq_str(cmd, c"quit".as_ptr()) || eq_str(cmd, c"exit".as_ptr()) || eq_str(cmd, c"q".as_ptr()) {
            return false;
        }
        if eq_str(cmd, c"help".as_ptr()) || eq_str(cmd, c"?".as_ptr()) {
            fputs(HELP.p() as *const i8, *stdout.p());
        } else if eq_str(cmd, c"load".as_ptr()) {
            if VectorStringAllocator::size(words) < 2 {
                return Self::usage(this, c"load FILE".as_ptr());
            }
            Self::load(this, VectorStringAllocator::index(words, 1));
            if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) && (*this).auto_print {
                Self::show_program(this);
            }
        } else if eq_str(cmd, c"source".as_ptr()) {
            let pos = <basic_string<i8>>::find_str(line, c"source".as_ptr(), 0);
            let mut code = rt::room!(basic_string<i8>);
            <basic_string<i8>>::substr(&raw mut code, line, pos.wrapping_add(6), usize::MAX);
            let _code = rt::guard(&raw mut code);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"source".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::set_source(this, &raw const code, t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"<source>".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
            }
            if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) && (*this).auto_print {
                Self::show_program(this);
            }
        } else if eq_str(cmd, c"new".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                Self::set_source(
                    this,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"new".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"<empty>".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                );
            }
        } else if eq_str(cmd, c"save".as_ptr()) {
            if VectorStringAllocator::size(words) < 2 {
                return Self::usage(this, c"save FILE".as_ptr());
            }
            if !Self::require(this) {
                return true;
            }
            rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
            if !write_string_to_file(
                VectorStringAllocator::index(words, 1),
                <basic_string<i8>>::to_string_view(Program::source((*this).current.arrow())),
                error,
            ) {
                Self::error(this, error);
            } else {
                rt::printf(
                    c"saved %s (%zu bytes)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(VectorStringAllocator::index(words, 1)),
                        <basic_string<i8>>::size(Program::source((*this).current.arrow()))
                    ),
                );
            }
        } else if eq_str(cmd, c"partner".as_ptr()) {
            if VectorStringAllocator::size(words) < 2 {
                return Self::usage(this, c"partner FILE|self".as_ptr());
            }
            if eq_str(VectorStringAllocator::index(words, 1), c"self".as_ptr()) {
                shared_ptr::<Program, *const Program>::assign(&raw mut (*this).partner, (*this).current);
                rt::printf(c"partner: the program itself\n".as_ptr(), rt::va!());
            } else {
                rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
                rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
                if !read_file_to_string(VectorStringAllocator::index(words, 1), source, error) {
                    Self::error(this, error);
                } else {
                    rt::object!(lineage = Lineage::construct());
                    <basic_string<i8>>::assign_str_2(&raw mut (*lineage).origin, c"import".as_ptr());
                    <basic_string<i8>>::assign_str_str_2(
                        &raw mut (*lineage).detail,
                        VectorStringAllocator::index(words, 1),
                    );
                    rt::scoped!(shared_ptr<Program, *const Program>, p = {
                        rt::temp!(t, Lineage);
                        rt::temp!(t_2, shared_ptr<Program>);
                        *t_2.p() = Program::parse(<basic_string<i8>>::to_string_view(source), {
                            Lineage::construct_copy(t.p(), lineage);
                            t.live()
                        }, error);
                        shared_ptr::<Program, *const Program>::from_shared_ptr_move(t_2.live())
                    });
                    if eq_x_const::<Program>(p, std::ptr::null_mut::<rt::c_void>()) {
                        Self::error(this, error);
                    } else {
                        shared_ptr::<Program, *const Program>::assign(&raw mut (*this).partner, p);
                        rt::printf(
                            c"partner: %s (%zu nodes)\n".as_ptr(),
                            rt::va!(
                                <basic_string<i8>>::c_str(VectorStringAllocator::index(words, 1)),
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
                    rt::temp!(t, basic_string<i8>);
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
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
                    rt::temp!(t, basic_string<i8>);
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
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
                rt::scoped!(UniquePtrTree, copy = Program::copy_tree((*this).current.arrow()));
                rt::scoped!(UniquePtrScopeAnalysis, analysis = ScopeAnalysis::analyze(copy.get()));
                {
                    rt::temp!(t, basic_string<i8>);
                    ScopeAnalysis::dump(t.p(), analysis.arrow());
                    fputs(<basic_string<i8>>::c_str(t.live()), *stdout.p());
                }
            }
        } else if eq_str(cmd, c"info".as_ptr()) {
            if Self::require(this) {
                Self::info(this);
            }
        } else if eq_str(cmd, c"diff".as_ptr()) {
            if Self::require(this) {
                if VectorProgramPtr::empty(&raw const (*this).history) {
                    rt::printf(c"(no previous step)\n".as_ptr(), rt::va!());
                } else {
                    print_line_diff(
                        Program::source((*VectorProgramPtr::back(&raw mut (*this).history)).arrow()),
                        Program::source((*this).current.arrow()),
                    );
                }
            }
        } else if eq_str(cmd, c"check".as_ptr()) || eq_str(cmd, c"c".as_ptr()) {
            if Self::require(this) {
                rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
                let sw = Stopwatch::new();
                let ok = SyntaxChecker::accepts(
                    &raw mut (*this).checker,
                    <basic_string<i8>>::to_string_view(Program::source((*this).current.arrow())),
                    message,
                );
                rt::printf(
                    c"V8 %s (%.2f ms)%s%s\n".as_ptr(),
                    rt::va!(
                        if ok { rt::literal(b"accepts the program\0") } else { rt::literal(b"REJECTS the program\0") }
                            as *const i8,
                        Stopwatch::elapsed_us(&raw const sw) as f64 / 1000.0,
                        if ok { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                        <basic_string<i8>>::c_str(message)
                    ),
                );
            }
        } else if eq_str(cmd, c"list".as_ptr()) || eq_str(cmd, c"ls".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                if VectorStringAllocator::size(words) > 1 {
                    <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::index(words, 1));
                } else {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                }
                Self::list(this, t.live());
            }
        } else if eq_str(cmd, c"mutate".as_ptr()) || eq_str(cmd, c"m".as_ptr()) {
            if VectorStringAllocator::size(words) < 2 {
                return Self::usage(this, c"mutate NAME [SEED]".as_ptr());
            }
            if Self::require(this) {
                Self::mutate(
                    this,
                    VectorStringAllocator::index(words, 1),
                    if VectorStringAllocator::size(words) > 2 {
                        Self::parse_seed(VectorStringAllocator::index(words, 2))
                    } else {
                        Self::next_seed(this)
                    },
                );
            }
        } else if eq_str(cmd, c"generate".as_ptr()) || eq_str(cmd, c"g".as_ptr()) {
            if VectorStringAllocator::size(words) < 2 {
                return Self::usage(this, c"generate NAME [SEED]".as_ptr());
            }
            if Self::require(this) {
                Self::generate(
                    this,
                    VectorStringAllocator::index(words, 1),
                    if VectorStringAllocator::size(words) > 2 {
                        Self::parse_seed(VectorStringAllocator::index(words, 2))
                    } else {
                        Self::next_seed(this)
                    },
                );
            }
        } else if eq_str(cmd, c"random".as_ptr()) || eq_str(cmd, c"r".as_ptr()) {
            let n: i32 = if VectorStringAllocator::size(words) > 1 {
                strtol(
                    <basic_string<i8>>::c_str(VectorStringAllocator::index(words, 1)),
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
            if VectorStringAllocator::size(words) < 2 {
                return Self::usage(
                    this,
                    c"reduce NAME[,NAME..]|default|all [edges|all-edges|output|fail|crash]".as_ptr(),
                );
            }
            if Self::require(this) && Self::require_target(this) {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::reduce(this, VectorStringAllocator::index(words, 1), {
                        if VectorStringAllocator::size(words) > 2 {
                            <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::index(words, 2));
                        } else {
                            <basic_string<i8>>::construct_with_s(t.p(), c"edges".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t.live()
                    });
                }
            }
        } else if eq_str(cmd, c"accept".as_ptr()) {
            if Self::require(this) && Self::require_target(this) {
                let runs: i32 = if VectorStringAllocator::size(words) > 1 {
                    strtol(
                        <basic_string<i8>>::c_str(VectorStringAllocator::index(words, 1)),
                        std::ptr::null_mut::<*mut i8>(),
                        10,
                    ) as i32
                } else {
                    10
                };
                Self::accept(this, runs.max(2));
            }
        } else if eq_str(cmd, c"seed".as_ptr()) {
            if VectorStringAllocator::size(words) > 1 {
                (*this).seed = Self::parse_seed(VectorStringAllocator::index(words, 1));
            }
            rt::printf(c"next seed: %llu\n".as_ptr(), rt::va!((*this).seed as u64));
        } else if eq_str(cmd, c"rounds".as_ptr()) {
            if VectorStringAllocator::size(words) > 1 {
                (*this).rounds = (strtol(
                    <basic_string<i8>>::c_str(VectorStringAllocator::index(words, 1)),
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
                    VectorStringAllocator::size(words) > 1
                        && eq_str(VectorStringAllocator::index(words, 1), c"verbose".as_ptr()),
                );
            }
        } else if eq_str(cmd, c"undo".as_ptr()) || eq_str(cmd, c"u".as_ptr()) {
            if VectorProgramPtr::empty(&raw const (*this).history) {
                rt::printf(c"(nothing to undo)\n".as_ptr(), rt::va!());
            } else {
                shared_ptr::<Program, *const Program>::assign(
                    &raw mut (*this).current,
                    *VectorProgramPtr::back(&raw mut (*this).history),
                );
                VectorProgramPtr::pop_back_2(&raw mut (*this).history);
                rt::printf(
                    c"undid %s; %zu nodes\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(VectorStringAllocator::back(&raw mut (*this).steps)),
                        Program::node_count((*this).current.arrow())
                    ),
                );
                VectorStringAllocator::pop_back_2(&raw mut (*this).steps);
                if (*this).auto_print {
                    Self::show_program(this);
                }
            }
        } else if eq_str(cmd, c"reset".as_ptr()) {
            if !VectorProgramPtr::empty(&raw const (*this).history) {
                shared_ptr::<Program, *const Program>::assign(
                    &raw mut (*this).current,
                    *VectorProgramPtr::front(&raw mut (*this).history),
                );
                VectorProgramPtr::clear_2(&raw mut (*this).history);
                VectorStringAllocator::clear_2(&raw mut (*this).steps);
            }
            if !eq_x_const::<Program>((*this).current, std::ptr::null_mut::<rt::c_void>()) {
                rt::printf(
                    c"back to the loaded program (%zu nodes)\n".as_ptr(),
                    rt::va!(Program::node_count((*this).current.arrow())),
                );
            }
        } else if eq_str(cmd, c"history".as_ptr()) || eq_str(cmd, c"h".as_ptr()) {
            let mut i: usize = 0;
            while i < VectorStringAllocator::size(&raw const (*this).steps) {
                rt::printf(
                    c"  %zu. %s  (%zu nodes)\n".as_ptr(),
                    rt::va!(
                        i + 1,
                        <basic_string<i8>>::c_str(VectorStringAllocator::index(&raw mut (*this).steps, i)),
                        if i + 1 < VectorProgramPtr::size(&raw const (*this).history) {
                            Program::node_count((*VectorProgramPtr::index(&raw mut (*this).history, i + 1)).arrow())
                        } else {
                            Program::node_count((*this).current.arrow())
                        }
                    ),
                );
                i += 1;
            }
            if VectorStringAllocator::empty(&raw const (*this).steps) {
                rt::printf(c"  (no steps yet)\n".as_ptr(), rt::va!());
            }
        } else if eq_str(cmd, c"stats".as_ptr()) {
            {
                rt::temp!(t, VectorComponent);
                rt::temp!(t_2, basic_string<i8>);
                format_stats_table(
                    t_2.p(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mutators".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    {
                        MutatorSet::components(t.p(), (*this).mutators.arrow());
                        t.live()
                    },
                );
                fputs(<basic_string<i8>>::c_str(t_2.live()), *stdout.p());
            }
            {
                rt::temp!(t, VectorComponent);
                rt::temp!(t_2, basic_string<i8>);
                format_stats_table(
                    t_2.p(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reducers".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    {
                        Minimizer::components(t.p(), &raw const (*this).minimizer);
                        t.live()
                    },
                );
                fputs(<basic_string<i8>>::c_str(t_2.live()), *stdout.p());
            }
            {
                rt::temp!(t, VectorComponent);
                rt::temp!(t_2, basic_string<i8>);
                format_stats_table(
                    t_2.p(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"generators".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        GeneratorSet::components(t.p(), (*this).generators.arrow());
                        t.live()
                    },
                );
                fputs(<basic_string<i8>>::c_str(t_2.live()), *stdout.p());
            }
        } else if eq_str(cmd, c"auto".as_ptr()) {
            if VectorStringAllocator::size(words) > 1 {
                (*this).auto_print = !eq_str(VectorStringAllocator::index(words, 1), c"off".as_ptr());
            }
            rt::printf(
                c"auto print: %s\n".as_ptr(),
                rt::va!(if (*this).auto_print { c"on".as_ptr() } else { c"off".as_ptr() }),
            );
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"unknown command '".as_ptr(), cmd);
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
    pub unsafe fn parse_seed(word: *const basic_string<i8>) -> usize {
        strtoull(<basic_string<i8>>::c_str(word), std::ptr::null_mut::<*mut i8>(), 10) as usize
    }

    #[inline]
    pub unsafe fn tree(this: *mut Self, words: *const VectorStringAllocator) {
        if VectorStringAllocator::size(words) > 1 {
            let id = strtoul(
                <basic_string<i8>>::c_str(VectorStringAllocator::index_const(words, 1)),
                std::ptr::null_mut::<*mut i8>(),
                10,
            ) as u32;
            let node = Tree::find_node(Program::tree((*this).current.arrow()), id);
            if node.is_null() {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"no node #".as_ptr(), VectorStringAllocator::index_const(words, 1));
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
        rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
        let ok = SyntaxChecker::accepts(
            &raw mut (*this).checker,
            <basic_string<i8>>::to_string_view(Program::source((*this).current.arrow())),
            message,
        );
        let l = Program::lineage((*this).current.arrow());
        rt::printf(
            c"nodes: %zu   bytes: %zu   V8: %s%s%s\n".as_ptr(),
            rt::va!(
                Program::node_count((*this).current.arrow()),
                <basic_string<i8>>::size(Program::source((*this).current.arrow())),
                if ok { rt::literal(b"accepts\0") } else { rt::literal(b"REJECTS\0") } as *const i8,
                if ok { rt::EMPTY.as_ptr() } else { c" - ".as_ptr() },
                if ok { rt::EMPTY.as_ptr() } else { <basic_string<i8>>::c_str(message) }
            ),
        );
        rt::printf(
            c"origin: %s%s%s   generation: %d   steps: %zu\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(&raw const (*l).origin),
                if <basic_string<i8>>::empty(&raw const (*l).detail) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
                <basic_string<i8>>::c_str(&raw const (*l).detail),
                (*l).generation,
                VectorStringAllocator::size(&raw const (*this).steps)
            ),
        );
        if !VectorU32Allocator::empty(&raw const (*this).last_edges) {
            rt::printf(
                c"last run: %zu edges\n".as_ptr(),
                rt::va!(VectorU32Allocator::size(&raw const (*this).last_edges)),
            );
        }
        rt::scoped!(UniquePtrTree, copy = Program::copy_tree((*this).current.arrow()));
        rt::scoped!(UniquePtrScopeAnalysis, analysis = ScopeAnalysis::analyze(copy.get()));
        rt::printf(
            c"scopes: %zu   bindings: %zu   unresolved: %zu\n".as_ptr(),
            rt::va!(
                VectorScopePtrAllocator::size(ScopeAnalysis::scopes(analysis.arrow())),
                VectorBinding::size(ScopeAnalysis::bindings(analysis.arrow())),
                VectorIdentifier::size(ScopeAnalysis::unresolved(analysis.arrow()))
            ),
        );
    }

    #[inline]
    pub unsafe fn list(this: *mut Self, what: *const basic_string<i8>) {
        if <basic_string<i8>>::empty(what) || eq_str(what, c"mutators".as_ptr()) {
            rt::printf(c"mutators:\n".as_ptr(), rt::va!());
            let range = MutatorSet::all((*this).mutators.arrow());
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
                                c" [uses partner]".as_ptr()
                            } else {
                                rt::EMPTY.as_ptr()
                            }
                        ),
                    );
                }
            }
        }
        if <basic_string<i8>>::empty(what) || eq_str(what, c"generators".as_ptr()) {
            rt::printf(c"generators:\n".as_ptr(), rt::va!());
            let range = GeneratorSet::all((*this).generators.arrow());
            for g in rt::each(
                VectorGeneratorUniquePtrAllocator::begin_const(range).__i,
                VectorGeneratorUniquePtrAllocator::end_const(range).__i,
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
        }
        if <basic_string<i8>>::empty(what) || eq_str(what, c"reducers".as_ptr()) {
            rt::printf(c"reducers:\n".as_ptr(), rt::va!());
            let range = Minimizer::reducers(&raw const (*this).minimizer);
            for r in rt::each(
                VectorReducerUniquePtrAllocator::begin_const(range).__i,
                VectorReducerUniquePtrAllocator::end_const(range).__i,
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::printf(
                        c"  %-14s %s\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str(Component::name((*r).arrow() as *const Component)),
                            <basic_string<i8>>::c_str({
                                <basic_string<i8>>::construct_with_t(
                                    t.p(),
                                    {
                                        let object = (*r).arrow() as *const Reducer;
                                        Reducer::description(object)
                                    },
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            })
                        ),
                    );
                }
            }
        }
        if <basic_string<i8>>::empty(what)
            || eq_str(what, c"schedulers".as_ptr())
            || eq_str(what, c"strategies".as_ptr())
        {
            rt::printf(
                c"selection strategies (fuzz --config, \"selection\" block; fuzz --scheduler=NAME for seeds):\n"
                    .as_ptr(),
                rt::va!(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                SelectorRegistry::<Program>::help(
                    t.p(),
                    SelectorRegistry::<Program>::instance(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"seeds / partners".as_ptr(),
                        __size: 16,
                        _of: std::marker::PhantomData,
                    },
                );
                fputs(<basic_string<i8>>::c_str(t.live()), *stdout.p());
            }
            {
                rt::temp!(t, basic_string<i8>);
                SelectorRegistry::<Mutator>::help(
                    t.p(),
                    SelectorRegistry::<Mutator>::instance(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mutators".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                );
                fputs(<basic_string<i8>>::c_str(t.live()), *stdout.p());
            }
            {
                rt::temp!(t, basic_string<i8>);
                SelectorRegistry::<Generator>::help(
                    t.p(),
                    SelectorRegistry::<Generator>::instance(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"generators".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                );
                fputs(<basic_string<i8>>::c_str(t.live()), *stdout.p());
            }
        }
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, name: *const basic_string<i8>, seed: usize) {
        let mutator = MutatorSet::find((*this).mutators.arrow(), <basic_string<i8>>::to_string_view(name));
        if mutator.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"unknown mutator '".as_ptr(), name);
                        t.live()
                    },
                    c"' (list mutators)".as_ptr(),
                );
                Self::error(this, t_2.live());
            }
            return;
        }
        let mut rng = Random::new(seed);
        rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
        let sw = Stopwatch::new();
        rt::scoped!(
            UniquePtrTree,
            tree = apply_mutation(
                mutator,
                (*this).current.deref(),
                &raw const (*this).partner,
                &raw mut rng,
                (*this).env,
                (*this).generators.deref(),
                (*this).rounds,
                detail,
                std::ptr::null_mut::<VectorExploreProbe>()
            )
        );
        let us = Stopwatch::elapsed_us(&raw const sw);
        if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            rt::printf(
                c"%s (seed %llu): nothing to do on this program\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(name), seed as u64),
            );
            return;
        }
        rt::object!(lineage = Lineage::construct_copy(Program::lineage((*this).current.arrow())));
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).origin, name);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, detail);
        (*lineage).generation = (*lineage).generation.wrapping_add(1);
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            rt::temp!(t_3, basic_string<i8>);
            *t_2.p() = Program::from_tree(UniquePtrTree::new_move(&raw mut tree), {
                Lineage::construct_copy(t.p(), lineage);
                t.live()
            });
            Self::push(this, shared_ptr::<Program, *const Program>::from_shared_ptr_move(t_2.live()), {
                string_printf(
                    t_3.p(),
                    c"%s seed=%llu: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), seed as u64, <basic_string<i8>>::c_str(detail)),
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"%s (seed %llu, %.2f ms): %s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(name),
                    seed as u64,
                    us as f64 / 1000.0,
                    <basic_string<i8>>::c_str(detail)
                ),
            );
            Self::after_change(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, name: *const basic_string<i8>, seed: usize) {
        let generator = GeneratorSet::find((*this).generators.arrow(), <basic_string<i8>>::to_string_view(name));
        if generator.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"unknown generator '".as_ptr(), name);
                        t.live()
                    },
                    c"' (list generators)".as_ptr(),
                );
                Self::error(this, t_2.live());
            }
            return;
        }
        let mut rng = Random::new(seed);
        rt::scoped!(UniquePtrTree, tree = Program::copy_tree((*this).current.arrow()));
        rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
        rt::scoped!(VectorStatementPtrAllocator, out = VectorStatementPtrAllocator::new());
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
                    &raw mut (*Component::stats(generator as *mut Component)).invocations.base,
                    0,
                );
                if FnGenerator::generate(generator as *mut FnGenerator, ctx, &raw mut out)
                    && !VectorStatementPtrAllocator::empty(&raw const out)
                {
                    AtomicBaseTrue::<usize>::post_inc(
                        &raw mut (*Component::stats(generator as *mut Component)).produced.base,
                        0,
                    );
                    generated = true;
                } else {
                    VectorStatementPtrAllocator::clear(&raw mut out);
                }
            }
            attempt += 1;
        }
        if !generated {
            rt::printf(
                c"%s (seed %llu): not applicable here\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(name), seed as u64),
            );
            return;
        }
        Builder::insert_all(builder, &raw const slot, &raw const out);
        rt::object!(lineage = Lineage::construct_copy(Program::lineage((*this).current.arrow())));
        <basic_string<i8>>::assign_str_2(&raw mut (*lineage).origin, c"generate".as_ptr());
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, name);
        (*lineage).generation = (*lineage).generation.wrapping_add(1);
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            rt::temp!(t_3, basic_string<i8>);
            *t_2.p() = Program::from_tree(UniquePtrTree::new_move(&raw mut tree), {
                Lineage::construct_copy(t.p(), lineage);
                t.live()
            });
            Self::push(this, shared_ptr::<Program, *const Program>::from_shared_ptr_move(t_2.live()), {
                string_printf(
                    t_3.p(),
                    c"generate %s seed=%llu".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), seed as u64),
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"%s (seed %llu): inserted %zu statement(s)".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(name),
                    seed as u64,
                    VectorStatementPtrAllocator::size(&raw const out)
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
        source: *const basic_string<i8>,
        execution: *mut Execution,
        mut timeout_us: usize,
    ) -> bool {
        let mut script = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            if <basic_string<i8>>::empty(&raw const (*this).prelude) {
                <basic_string<i8>>::construct_copy(&raw mut script, source);
            } else {
                add_str_string(t.p(), &raw const (*this).prelude, c"\n".as_ptr());
                add_move(&raw mut script, t.live(), source);
            }
        }
        let _script = rt::guard(&raw mut script);
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if timeout_us == 0 {
            timeout_us = (*ScriptRunner::options((*this).runner.arrow())).timeout_us;
        }
        if !ScriptRunner::run_without_evaluation(
            (*this).runner.arrow(),
            <basic_string<i8>>::to_string_view(&raw const script),
            timeout_us,
            execution,
            error,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"execution failed: ".as_ptr(), error);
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
        rt::object!(execution = Execution::construct());
        if !Self::exec_(this, Program::source((*this).current.arrow()), execution, 0) {
            return;
        }
        rt::object!(
            VectorU32Allocator,
            edges = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow()))
        );
        rt::scoped!(VectorU32Allocator, gained = VectorU32Allocator::new());
        rt::scoped!(VectorU32Allocator, lost = VectorU32Allocator::new());
        set_difference(
            VectorU32Allocator::begin(edges),
            VectorU32Allocator::end(edges),
            VectorU32Allocator::begin(&raw mut (*this).last_edges),
            VectorU32Allocator::end(&raw mut (*this).last_edges),
            back_inserter::<VectorU32Allocator>(&raw mut gained),
        );
        set_difference(
            VectorU32Allocator::begin(&raw mut (*this).last_edges),
            VectorU32Allocator::end(&raw mut (*this).last_edges),
            VectorU32Allocator::begin(edges),
            VectorU32Allocator::end(edges),
            back_inserter::<VectorU32Allocator>(&raw mut lost),
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::printf(
                c"%s in %.2f ms, exit %d%s; %zu edges".as_ptr(),
                rt::va!(
                    Self::outcome_name((*execution).outcome),
                    (*execution).exec_time_us as f64 / 1000.0,
                    (*execution).exit_code,
                    if (*execution).signal != 0 {
                        string_printf(t.p(), c", signal %d".as_ptr(), rt::va!((*execution).signal));
                        <basic_string<i8>>::c_str(t.live())
                    } else {
                        rt::EMPTY.as_ptr()
                    },
                    VectorU32Allocator::size(edges)
                ),
            );
        }
        if !VectorU32Allocator::empty(&raw const (*this).last_edges) {
            rt::printf(
                c" (+%zu new, -%zu gone since the previous run)".as_ptr(),
                rt::va!(VectorU32Allocator::size(&raw const gained), VectorU32Allocator::size(&raw const lost)),
            );
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        if verbose || !matches!((*execution).outcome, Outcome::Succeeded) {
            rt::object!(VectorStringAllocator, out = lines(&raw const (*execution).stdout_output));
            rt::object!(VectorStringAllocator, err = lines(&raw const (*execution).stderr_output));
            let mut i: usize = 0;
            while i < VectorStringAllocator::size(out) && i < 20 {
                rt::printf(
                    c"  stdout: %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index(out, i))),
                );
                i += 1;
            }
            let mut i: usize = 0;
            while i < VectorStringAllocator::size(err) && i < 20 {
                rt::printf(
                    c"  stderr: %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index(err, i))),
                );
                i += 1;
            }
            if !<basic_string<i8>>::empty(&raw const (*execution).fuzzout) {
                {
                    rt::temp!(t, VectorStringAllocator);
                    rt::printf(
                        c"  fuzzout: %s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index(
                            {
                                lines(t.p(), &raw const (*execution).fuzzout);
                                t.live()
                            },
                            0
                        ))),
                    );
                }
            }
        }
        VectorU32Allocator::assign_move(&raw mut (*this).last_edges, edges);
    }

    /// The Accept stage alone: runs the program `runs` times and splits its
    /// edges into deterministic ones (set by every run) and flaky ones (set by
    /// some runs only). Relative to the previous program of the history, the
    /// deterministic edges it gained are what the fuzzer's default criterion
    /// (`new-edges`) would accept and keep through minimization.
    #[inline]
    pub unsafe fn accept(this: *mut Self, runs: i32) {
        rt::scoped!(VectorU32Allocator, all = VectorU32Allocator::new());
        rt::scoped!(VectorU32Allocator, every = VectorU32Allocator::new());
        for i in 0..runs {
            rt::object!(execution = Execution::construct());
            if !Self::exec_(this, Program::source((*this).current.arrow()), execution, 0) {
                return;
            }
            if !Execution::succeeded(execution) {
                rt::printf(
                    c"run %d: %s; only successful runs count as coverage\n".as_ptr(),
                    rt::va!(i + 1, Self::outcome_name((*execution).outcome)),
                );
                return;
            }
            rt::object!(
                VectorU32Allocator,
                edges = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow()))
            );
            rt::scoped!(VectorU32Allocator, merged = VectorU32Allocator::new());
            rt::scoped!(VectorU32Allocator, common = VectorU32Allocator::new());
            set_union(
                VectorU32Allocator::begin(&raw mut all),
                VectorU32Allocator::end(&raw mut all),
                VectorU32Allocator::begin(edges),
                VectorU32Allocator::end(edges),
                back_inserter::<VectorU32Allocator>(&raw mut merged),
            );
            VectorU32Allocator::swap(&raw mut all, &raw mut merged);
            if i == 0 {
                VectorU32Allocator::assign_x(&raw mut every, edges);
            } else {
                set_intersection::<__wrap_iter<*mut u32>, u32>(
                    VectorU32Allocator::begin(&raw mut every),
                    VectorU32Allocator::end(&raw mut every),
                    VectorU32Allocator::begin(edges),
                    VectorU32Allocator::end(edges),
                    back_inserter::<VectorU32Allocator>(&raw mut common),
                );
                VectorU32Allocator::swap(&raw mut every, &raw mut common);
            }
        }
        rt::printf(
            c"%d runs: %zu deterministic edges, %zu flaky\n".as_ptr(),
            rt::va!(
                runs,
                VectorU32Allocator::size(&raw const every),
                VectorU32Allocator::size(&raw const all).wrapping_sub(VectorU32Allocator::size(&raw const every))
            ),
        );
        if VectorProgramPtr::empty(&raw const (*this).history) {
            rt::printf(c"(no previous program: load or mutate one to see what the step gained)\n".as_ptr(), rt::va!());
            return;
        }
        rt::object!(
            seen = VectorWasmType::construct_with_x_2(
                CoverageMap::num_edges(ScriptRunner::coverage((*this).runner.arrow())).wrapping_add(1) as usize,
                &0
            )
        );
        for _ in 0..runs {
            rt::object!(run = Execution::construct());
            if !Self::exec_(this, Program::source((*VectorProgramPtr::back(&raw mut (*this).history)).arrow()), run, 0)
            {
                return;
            }
            {
                rt::object!(
                    VectorU32Allocator,
                    range = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow()))
                );
                for e in rt::values(VectorU32Allocator::begin(range).__i, VectorU32Allocator::end(range).__i) {
                    if (e as usize) < VectorWasmType::size(seen) {
                        *VectorWasmType::index(seen, e as usize) = 1;
                    }
                }
            }
        }
        let mut gained: usize = 0;
        for e in rt::values(VectorU32Allocator::begin(&raw mut every).__i, VectorU32Allocator::end(&raw mut every).__i)
        {
            gained = gained.wrapping_add(if e as usize >= VectorWasmType::size(seen)
                || *VectorWasmType::index(seen, e as usize) == 0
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
    pub unsafe fn reduce(this: *mut Self, which: *const basic_string<i8>, oracle_name: *const basic_string<i8>) {
        rt::scoped!(VectorReducerPtrAllocator, reducers = VectorReducerPtrAllocator::new());
        if eq_str(which, c"all".as_ptr()) {
            let range = Minimizer::reducers(&raw const (*this).minimizer);
            for r in rt::each(
                VectorReducerUniquePtrAllocator::begin_const(range).__i,
                VectorReducerUniquePtrAllocator::end_const(range).__i,
            ) {
                VectorReducerPtrAllocator::push_back_move_move(&raw mut reducers, (*r).get());
            }
        } else if eq_str(which, c"default".as_ptr()) {
            let range = Minimizer::default_order();
            for name in rt::values(
                VectorStringViewAllocator::begin_const(range).__i,
                VectorStringViewAllocator::end_const(range).__i,
            ) {
                VectorReducerPtrAllocator::push_back_move_move(
                    &raw mut reducers,
                    Minimizer::find(&raw const (*this).minimizer, name),
                );
            }
        } else {
            {
                rt::object!(VectorStringAllocator, range = split_comma(which));
                for name in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                    let r = Minimizer::find(&raw const (*this).minimizer, <basic_string<i8>>::to_string_view(name));
                    if r.is_null() {
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"unknown reducer '".as_ptr(), name);
                                    t.live()
                                },
                                c"' (list reducers)".as_ptr(),
                            );
                            Self::error(this, t_2.live());
                        }
                        return;
                    }
                    VectorReducerPtrAllocator::push_back(&raw mut reducers, r);
                }
            }
        }
        // Establish the property.
        rt::object!(first = Execution::construct());
        if !Self::exec_(this, Program::source((*this).current.arrow()), first, 0) {
            return;
        }
        let mut probe_timeout_us: usize = 5usize
            .wrapping_mul((*first).exec_time_us)
            .wrapping_add(20_000)
            .max(50_000)
            .min((*ScriptRunner::options((*this).runner.arrow())).timeout_us);
        rt::scoped!(VectorU32Allocator, edges = VectorU32Allocator::new());
        rt::scoped!(function_3<*const basic_string<i8>>, oracle = <function_3<*const basic_string<i8>>>::new());
        if eq_str(oracle_name, c"edges".as_ptr()) || eq_str(oracle_name, c"all-edges".as_ptr()) {
            if !Execution::succeeded(first) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"the program does not run successfully; use the output/fail/crash oracle".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::error(this, t.live());
                }
                return;
            }
            {
                rt::temp!(t, VectorU32Allocator);
                CoverageMap::current_edges(t.p(), ScriptRunner::coverage((*this).runner.arrow()));
                VectorU32Allocator::assign_move(&raw mut edges, t.live());
            }
            // Settle over two re-runs.
            for _ in 0..2i32 {
                rt::object!(again = Execution::construct());
                if !Self::exec_(this, Program::source((*this).current.arrow()), again, 0)
                    || !Execution::succeeded(again)
                {
                    return;
                }
                rt::object!(
                    VectorU32Allocator,
                    missing =
                        CoverageMap::missing_edges(ScriptRunner::coverage((*this).runner.arrow()), &raw const edges)
                );
                rt::scoped!(VectorU32Allocator, kept = VectorU32Allocator::new());
                set_difference(
                    VectorU32Allocator::begin(&raw mut edges),
                    VectorU32Allocator::end(&raw mut edges),
                    VectorU32Allocator::begin(missing),
                    VectorU32Allocator::end(missing),
                    back_inserter::<VectorU32Allocator>(&raw mut kept),
                );
                VectorU32Allocator::swap(&raw mut edges, &raw mut kept);
            }
            let settled = VectorU32Allocator::size(&raw const edges);
            if eq_str(oracle_name, c"edges".as_ptr()) && !VectorProgramPtr::empty(&raw const (*this).history) {
                // Relative to the previous program of the history: the edges the
                // last step(s) gained, exactly what the fuzzer would preserve.
                rt::object!(
                    seen = VectorWasmType::construct_with_x_2(
                        CoverageMap::num_edges(ScriptRunner::coverage((*this).runner.arrow())).wrapping_add(1) as usize,
                        &0
                    )
                );
                for _ in 0..3i32 {
                    rt::object!(run = Execution::construct());
                    if !Self::exec_(
                        this,
                        Program::source((*VectorProgramPtr::back(&raw mut (*this).history)).arrow()),
                        run,
                        0,
                    ) {
                        return;
                    }
                    {
                        rt::object!(
                            VectorU32Allocator,
                            range = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow()))
                        );
                        for e in rt::values(VectorU32Allocator::begin(range).__i, VectorU32Allocator::end(range).__i) {
                            if (e as usize) < VectorWasmType::size(seen) {
                                *VectorWasmType::index(seen, e as usize) = 1;
                            }
                        }
                    }
                }
                rt::scoped!(VectorU32Allocator, remaining = VectorU32Allocator::new());
                for e in rt::values(
                    VectorU32Allocator::begin(&raw mut edges).__i,
                    VectorU32Allocator::end(&raw mut edges).__i,
                ) {
                    if e as usize >= VectorWasmType::size(seen) || *VectorWasmType::index(seen, e as usize) == 0 {
                        VectorU32Allocator::push_back(&raw mut remaining, e);
                    }
                }
                VectorU32Allocator::swap(&raw mut edges, &raw mut remaining);
                rt::printf(
                    c"preserving %zu edges: the %zu settled edges of the program minus those of the previous program\n"
                        .as_ptr(),
                    rt::va!(VectorU32Allocator::size(&raw const edges), settled),
                );
                if VectorU32Allocator::empty(&raw const edges) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"the last step added no edges; nothing to preserve (try all-edges or output)".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::error(this, t.live());
                    }
                    return;
                }
            } else {
                rt::printf(
                    c"preserving all %zu settled edges of the program\n".as_ptr(),
                    rt::va!(VectorU32Allocator::size(&raw const edges)),
                );
            }
            <function_3<*const basic_string<i8>>>::assign_move_::<ShellReduceClosure_3>(
                &raw mut oracle,
                &mut ShellReduceClosure_3 {
                    this_: this,
                    probe_timeout_us: &raw mut probe_timeout_us,
                    edges: &raw mut edges,
                },
            );
        } else if eq_str(oracle_name, c"output".as_ptr()) {
            rt::object!(
                basic_string<i8>,
                expected = <basic_string<i8>>::construct_copy(&raw const (*first).stdout_output)
            );
            let outcome = (*first).outcome;
            rt::printf(
                c"preserving the outcome (%s) and %zu bytes of stdout\n".as_ptr(),
                rt::va!(Self::outcome_name(outcome), <basic_string<i8>>::size(expected)),
            );
            {
                rt::temp!(t, ShellReduceClosure);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).expected, expected);
                (*v).outcome = outcome;
                (*v).this_ = this;
                (*v).probe_timeout_us = &raw mut probe_timeout_us;
                <function_3<*const basic_string<i8>>>::assign_move__2::<ShellReduceClosure>(&raw mut oracle, t.live());
            }
        } else if eq_str(oracle_name, c"fail".as_ptr()) {
            if !matches!((*first).outcome, Outcome::Failed) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"the program does not fail".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::error(this, t.live());
                }
                return;
            }
            rt::object!(basic_string<i8>, signature = Execution::exception_signature(first));
            rt::printf(
                c"preserving the failure `%s`\n".as_ptr(),
                rt::va!(if <basic_string<i8>>::empty(signature) {
                    c"(no exception message captured)".as_ptr()
                } else {
                    <basic_string<i8>>::c_str(signature)
                }),
            );
            {
                rt::temp!(t, ShellReduceClosure_2);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).signature, signature);
                (*v).this_ = this;
                (*v).probe_timeout_us = &raw mut probe_timeout_us;
                <function_3<*const basic_string<i8>>>::assign_move__2::<ShellReduceClosure_2>(
                    &raw mut oracle,
                    t.live(),
                );
            }
        } else if eq_str(oracle_name, c"crash".as_ptr()) {
            if !Execution::crashed(first) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"the program does not crash".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::error(this, t.live());
                }
                return;
            }
            <function_3<*const basic_string<i8>>>::assign_move_::<ShellReduceClosure_4>(
                &raw mut oracle,
                &mut ShellReduceClosure_4 { this_: this, probe_timeout_us: &raw mut probe_timeout_us },
            );
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"unknown oracle '".as_ptr(), oracle_name);
                        t.live()
                    },
                    c"' (edges, all-edges, output, fail, crash)".as_ptr(),
                );
                Self::error(this, t_2.live());
            }
            return;
        }
        rt::scoped!(UniquePtrTree, work = Program::copy_tree((*this).current.arrow()));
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
                rt::va!(<basic_string<i8>>::c_str(which), result.tests, result.time_us as f64 / 1e6),
            );
            return;
        }
        rt::object!(lineage = Lineage::construct_copy(Program::lineage((*this).current.arrow())));
        <basic_string<i8>>::assign_str_2(&raw mut (*lineage).origin, c"reduce".as_ptr());
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, which);
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            rt::temp!(t_3, basic_string<i8>);
            *t_2.p() = Program::from_tree(UniquePtrTree::new_move(&raw mut work), {
                Lineage::construct_copy(t.p(), lineage);
                t.live()
            });
            Self::push(this, shared_ptr::<Program, *const Program>::from_shared_ptr_move(t_2.live()), {
                string_printf(
                    t_3.p(),
                    c"reduce %s (%s oracle)".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(which), <basic_string<i8>>::c_str(oracle_name)),
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"%s: %zu -> %zu nodes, %d tests (%d accepted) in %.1f s%s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(which),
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
    pub edges: *mut VectorU32Allocator,
}

impl ShellReduceClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(e = Execution::construct());
        Shell::exec_((*this).this_, candidate, e, *(*this).probe_timeout_us)
            && Execution::succeeded(e)
            && CoverageMap::all_edges_set(ScriptRunner::coverage((*(*this).this_).runner.arrow()), (*this).edges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure {
    pub expected: basic_string<i8>,
    pub outcome: Outcome,
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl ShellReduceClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).expected, &raw const (*p1).expected);
        (*this).outcome = (*p1).outcome;
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).expected, &raw mut (*p1).expected);
        (*this).outcome = (*p1).outcome;
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(e = Execution::construct());
        Shell::exec_((*this).this_, candidate, e, *(*this).probe_timeout_us)
            && (*e).outcome == (*this).outcome
            && eq(&raw const (*e).stdout_output, &raw const (*this).expected)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).expected); }
}

impl rt::Destroy for ShellReduceClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShellReduceClosure) { ShellReduceClosure::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShellReduceClosure_2 {
    pub signature: basic_string<i8>,
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl ShellReduceClosure_2 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).signature, &raw const (*p1).signature);
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).signature, &raw mut (*p1).signature);
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(e = Execution::construct());
        {
            rt::temp!(t, basic_string<i8>);
            Shell::exec_((*this).this_, candidate, e, *(*this).probe_timeout_us)
                && matches!((*e).outcome, Outcome::Failed)
                && eq(
                    {
                        Execution::exception_signature(t.p(), e);
                        t.live()
                    },
                    &raw const (*this).signature,
                )
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).signature); }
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
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(e = Execution::construct());
        Shell::exec_((*this).this_, candidate, e, *(*this).probe_timeout_us) && Execution::crashed(e)
    }
}

impl rt::Destroy for Shell {
    #[inline(always)]
    unsafe fn destroy(this: *mut Shell) { Shell::destroy(this) }
}

impl minimize_command::Call<*const basic_string<i8>, bool, 0, (), 0> for ShellReduceClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        ShellReduceClosure_3::call(this, candidate)
    }
}

impl ConstructCopy for ShellReduceClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ShellReduceClosure::construct_copy(this, p1) }
}

impl ConstructMove for ShellReduceClosure {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { ShellReduceClosure::construct_move(this, p1) }
}

impl minimize_command::Call<*const basic_string<i8>, bool, 0, (), 0> for ShellReduceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        ShellReduceClosure::call(this, candidate)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ShellReduceClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ShellReduceClosure::destroy(this) }
}

impl ConstructCopy for ShellReduceClosure_2 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ShellReduceClosure_2::construct_copy(this, p1) }
}

impl ConstructMove for ShellReduceClosure_2 {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { ShellReduceClosure_2::construct_move(this, p1) }
}

impl minimize_command::Call<*const basic_string<i8>, bool, 0, (), 0> for ShellReduceClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        ShellReduceClosure_2::call(this, candidate)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ShellReduceClosure_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ShellReduceClosure_2::destroy(this) }
}

impl minimize_command::Call<*const basic_string<i8>, bool, 0, (), 0> for ShellReduceClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        ShellReduceClosure_4::call(this, candidate)
    }
}

pub unsafe fn run(flags: *const Flags) -> i32 {
    if VectorStringAllocator::size(Flags::positional(flags)) > 1 {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if {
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
        !initialize_v8(t_2.live(), error)
    } {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    rt::object!(basic_string<i8>, prelude = <basic_string<i8>>::construct());
    rt::local!(prelude_flag, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            prelude_flag,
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
    let _prelude_flag = rt::guard(prelude_flag);
    if <basic_string<i8>>::empty(prelude_flag) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), default_prelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::assign_move(prelude, t.live());
        }
    } else if !eq_str(prelude_flag, c"none".as_ptr()) && !read_file_to_string(prelude_flag, prelude, error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    rt::scoped!(UniquePtrScriptRunner, runner = UniquePtrScriptRunner::new());
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"d8".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || !getenv(c"REDLINE_D8".as_ptr()).is_null()
    {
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
        rt::printf(
            c"target: %s (%u edges)\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(&raw const (*target).executable),
                CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow()))
            ),
        );
    } else {
        rt::printf(c"no --d8: run/reduce are disabled\n".as_ptr(), rt::va!());
    }
    rt::local!(shell, Shell);
    {
        rt::temp!(t, basic_string<i8>);
        Shell::construct(shell, flags, UniquePtrScriptRunner::new_move(&raw mut runner), {
            <basic_string<i8>>::construct_move(t.p(), prelude);
            t.live()
        });
    }
    let _shell = rt::guard(shell);
    if !VectorStringAllocator::empty(Flags::positional(flags))
        && !Shell::load(shell, VectorStringAllocator::index_const(Flags::positional(flags), 0))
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
