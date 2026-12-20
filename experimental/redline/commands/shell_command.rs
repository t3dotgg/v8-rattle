// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/shell_command.cc

use crate::experimental::redline::base::file_util::{ReadFileToString, WriteStringToFile};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::{InitializeV8, SyntaxChecker};
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::copies::lib::__algorithm::set_intersection::set_intersection_8470;
use crate::experimental::redline::core_::builder::{Builder, Builder_Slot};
use crate::experimental::redline::core_::component::{Component, FormatStatsTable};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::SelectorRegistry;
use crate::experimental::redline::engine::prelude::DefaultPrelude;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{
    Identifier, Node, fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_519ca, node_kind,
};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, MakeGenContext};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions, Reducer};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::ApplyMutation;
use crate::imports::{fflush, fputc, fputs, fwrite, getenv, isatty, stderr, stdin, stdout, strtol, strtoul, strtoull};
use crate::lib::__algorithm::set_difference::set_difference_99f2;
use crate::lib::__algorithm::set_union::set_union_fc96;
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_GeneratorSet, unique_ptr_MutatorSet, unique_ptr_ScriptRunner,
    unique_ptr_Tree,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Identifier_ptr_0287e, __Cr_vector_Scope_ptr_89828, __Cr_vector_Statement_ptr_35b77, vector_BigO,
    vector_Binding_ptr, vector_ExploreProbe, vector_JsType, vector_ProgramPtr, vector_Reducer_ptr,
    vector_const_Component_ptr, vector_string, vector_string_view, vector_u16, vector_unique_ptr_Generator,
    vector_unique_ptr_Mutator, vector_unique_ptr_Reducer, vector_vector_u16,
};
use crate::lib::ctype::isspace;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fgets;

// "redline shell": an interactive workbench for one program. Load a file,
// look at it in every representation FAST offers (JavaScript, node ids,
// AST tree, scopes), apply a named mutator / generator / reducer with a
// chosen seed, run the result in d8 and see its outcome and coverage,
// undo, save. Everything the fuzzer does to a program, one step at a time.
//
// Reads commands from stdin (interactive with a prompt on a terminal, or
// scripted through a pipe / here-document).

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"shell".as_ptr());

pub static kUsage: rt::Const<[i8; 746]> = rt::Const::new(rt::chars(b"usage: redline shell [--d8=PATH] [FILE.js]\n\nInteractive workbench for one program: inspect it in every FAST\nrepresentation, apply mutators / generators / reducers one at a time,\nrun the result in d8, undo, save. Commands are read from stdin, so the\nshell can also be scripted (`redline shell f.js <<< 'mutate Splice'`).\nType `help` inside the shell for the command list.\n\nflags:\n  --d8=PATH            enables run/reduce (or $REDLINE_D8)\n  --seed=S             first seed used by mutate/generate/random (1)\n  --no-auto-print      do not print the program after every change\n  --prelude=FILE|none  JS prepended at execution time (default: the\n                       mjsunit shim)\n  --v8-flags=\"...\"     flags for the in-process V8 syntax oracle\n\n"));

pub static kHelp: rt::Const<[i8; 2400]> = rt::Const::new(rt::chars(b"program\n  load FILE            parse FILE as the current program (history reset)\n  source CODE          parse CODE (rest of the line) as the program\n  new                  start from an empty program\n  save FILE            write the current program\n  partner FILE|self    donor program for Splice/Combine (default self)\nviews\n  print | p            the program as JavaScript (canonical printer)\n  ids                  ... with `// nN` node id comments per statement\n  compact              ... on one line\n  tree | t [ID]        the AST (kind #id and a source snippet), or the\n                       subtree of node ID\n  scopes               scope analysis: scopes, bindings, references\n  info                 node count, size, syntax verdict, lineage\n  diff                 what the last step changed (line diff)\n  check | c            ask the in-process V8 parser about validity\ncomponents\n  list [mutators|generators|reducers|strategies]\n  mutate | m NAME [SEED]      apply mutator NAME (seed: next in sequence)\n  generate | g NAME [SEED]    insert code of generator NAME at a random\n                              statement position\n  random | r [N]              N weighted-random mutations, like a worker\n  reduce NAMES|default|all [ORACLE]\n                              run reducer(s): one name, a comma list,\n                              `default` (the fuzzer's order) or `all`;\n                              ORACLE: edges (default,\n                              edges of the current program minus those\n                              of the previous one, if any), all-edges,\n                              output, fail, crash (needs --d8)\n  seed [N]                    show/set the next seed\n  rounds [N]                  sub-mutations per mutate (1)\nexecution (needs --d8)\n  run | x [verbose]    execute in d8: outcome, time, edges, new edges\n                       since the previous run; verbose: stdout/stderr\n  accept [N]           the Accept stage: N runs (10), deterministic and\n                       flaky edges, and whether the step from the\n                       previous program would be accepted\nhistory\n  undo | u             back to the previous program\n  reset                back to the loaded program\n  history | h          the steps so far\nmisc\n  stats                component statistics tables\n  auto on|off          print the program after every change (on)\n  help, quit\n"));

pub unsafe fn Split(ret: *mut vector_string, line: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _words = rt::guard(ret);
    let mut i: usize = 0;
    while i < <basic_string<i8>>::__Cr_size_const_a6eef(line) {
        while i < <basic_string<i8>>::__Cr_size_const_a6eef(line)
            && isspace(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(line, i) as u8 as i32) != 0
        {
            i = i.wrapping_add(1);
        }
        let start = i;
        while i < <basic_string<i8>>::__Cr_size_const_a6eef(line)
            && isspace(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(line, i) as u8 as i32) == 0
        {
            i = i.wrapping_add(1);
        }
        if i > start {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), line, start, i.wrapping_sub(start));
                vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
            }
        }
    }
    core::mem::forget(_words);
}

pub unsafe fn SplitComma(ret: *mut vector_string, text: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _parts = rt::guard(ret);
    let mut start: usize = 0;
    while start <= <basic_string<i8>>::__Cr_size_const_a6eef(text) {
        let mut comma = <basic_string<i8>>::find(text, b',' as i8, start);
        if comma == usize::MAX {
            comma = <basic_string<i8>>::__Cr_size_const_a6eef(text);
        }
        if comma > start {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                    t_1.p(),
                    text,
                    start,
                    comma.wrapping_sub(start),
                );
                vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
            }
        }
        start = comma.wrapping_add(1);
    }
    core::mem::forget(_parts);
}

pub unsafe fn Lines(ret: *mut vector_string, text: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < <basic_string<i8>>::__Cr_size_const_a6eef(text) {
        let mut nl = <basic_string<i8>>::find(text, b'\n' as i8, start);
        if nl == usize::MAX {
            nl = <basic_string<i8>>::__Cr_size_const_a6eef(text);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), text, start, nl.wrapping_sub(start));
            vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
        }
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

/// Minimal LCS line diff, enough to show what one step changed.
pub unsafe fn PrintLineDiff(before: *const basic_string<i8>, after: *const basic_string<i8>) {
    rt::local!(a, vector_string);
    Lines(a, before);
    let _a = rt::guard(a);
    rt::local!(b, vector_string);
    Lines(b, after);
    let _b = rt::guard(b);
    let kLimit: usize = 1500;
    if vector_string::size(a) > kLimit || vector_string::size(b) > kLimit {
        rt::printf(
            c"(programs too large for the diff view: %zu -> %zu lines)\n".as_ptr(),
            rt::va!(vector_string::size(a), vector_string::size(b)),
        );
        return;
    }
    let n = vector_string::size(a);
    let m = vector_string::size(b);
    rt::local!(lcs, vector_vector_u16);
    {
        let t_2: u16 = 0;
        rt::temp!(t_1, vector_u16);
        vector_vector_u16::__Cr_ctor_usize_T_13443(lcs, n.wrapping_add(1), {
            vector_u16::__Cr_ctor_usize_T_653eb(t_1.p(), m.wrapping_add(1), &raw const t_2);
            t_1.live()
        });
    }
    let _lcs = rt::guard(lcs);
    let mut i = n;
    while {
        let v_3 = i;
        i = v_3.wrapping_sub(1);
        v_3
    } > 0
    {
        let mut j = m;
        while {
            let v_4 = j;
            j = v_4.wrapping_sub(1);
            v_4
        } > 0
        {
            *vector_u16::op_index(vector_vector_u16::op_index(lcs, i), j) =
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    vector_string::op_index(a, i),
                    vector_string::op_index(b, j),
                ) {
                    (*vector_u16::op_index(vector_vector_u16::op_index(lcs, i.wrapping_add(1)), j.wrapping_add(1)))
                        .wrapping_add(1)
                } else {
                    (*vector_u16::op_index(vector_vector_u16::op_index(lcs, i.wrapping_add(1)), j))
                        .max(*vector_u16::op_index(vector_vector_u16::op_index(lcs, i), j.wrapping_add(1)))
                };
        }
    }
    let mut i: usize = 0;
    let mut j: usize = 0;
    let mut changes: i32 = 0;
    while i < n || j < m {
        if i < n
            && j < m
            && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                vector_string::op_index(a, i),
                vector_string::op_index(b, j),
            )
        {
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        } else if i < n
            && (j == m
                || *vector_u16::op_index(vector_vector_u16::op_index(lcs, i.wrapping_add(1)), j)
                    >= *vector_u16::op_index(vector_vector_u16::op_index(lcs, i), j.wrapping_add(1)))
        {
            rt::printf(
                c"- %s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(a, i))),
            );
            i = i.wrapping_add(1);
            changes = changes.wrapping_add(1);
        } else {
            rt::printf(
                c"+ %s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(b, j))),
            );
            j = j.wrapping_add(1);
            changes = changes.wrapping_add(1);
        }
    }
    if changes == 0 {
        rt::printf(c"(no textual change)\n".as_ptr(), rt::va!());
    }
}

pub unsafe fn Snippet(ret: *mut basic_string<i8>, node: *const Node, limit: usize) {
    let mut options = PrintOptions::new();
    options.pretty = false;
    Print(ret, node, &raw const options);
    let _text = rt::guard(ret);
    for c in rt::each(<basic_string<i8>>::__Cr_begin_97e26(ret).__i_, <basic_string<i8>>::end(ret).__i_) {
        if *c as u8 == b'\n' {
            *c = b' ' as i8;
        }
    }
    if <basic_string<i8>>::__Cr_size_const_a6eef(ret) > limit {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), ret, 0, limit.wrapping_sub(3));
                    t_2.live()
                },
                c"...".as_ptr(),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
        }
    }
    core::mem::forget(_text);
}

pub unsafe fn DumpTree(node: *mut Node, mut depth: i32, mut count: *mut i32) {
    if node.is_null() {
        return;
    }
    *count = (*count).wrapping_add(1);
    rt::local!(detail, basic_string<i8>);
    <basic_string<i8>>::ctor(detail);
    let _detail = rt::guard(detail);
    match (*node).kind {
        node_kind::kIdentifier => {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(
                t_1.p(),
                (*Node::Cast::<Identifier>(node)).name,
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(detail, t_1.live());
        }
        node_kind::kNumericLiteral
        | node_kind::kStringLiteral
        | node_kind::kBooleanLiteral
        | node_kind::kNullLiteral
        | node_kind::kBigIntLiteral
        | node_kind::kRegExpLiteral => {
            rt::temp!(t_2, basic_string<i8>);
            Snippet(t_2.p(), node, 40);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(detail, t_2.live());
        }
        _ => {
            if depth > 0 && ((*node).IsStatement() || (*node).IsExpression()) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    Snippet(t_3.p(), node, 60);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(detail, t_3.live());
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
            if <basic_string<i8>>::__Cr_empty_const_672c8(detail) { rt::EMPTY.as_ptr() } else { c"  ".as_ptr() },
            <basic_string<i8>>::__Cr_c_str_const_e0295(detail)
        ),
    );
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_519ca(
        node,
        &mut DumpTree_Lambda { depth: &raw mut depth, count: &raw mut count },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpTree_Lambda {
    pub depth: *mut i32,
    pub count: *mut *mut i32,
}

impl DumpTree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        DumpTree(child, (*(*this).depth).wrapping_add(1), *(*this).count);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell {
    pub mutators_: unique_ptr_MutatorSet,
    pub generators_: unique_ptr_GeneratorSet,
    pub env_: *const Environment,
    pub minimizer_: Minimizer,
    pub checker_: SyntaxChecker,
    pub runner_: unique_ptr_ScriptRunner,
    pub prelude_: basic_string<i8>,
    pub seed_: usize,
    pub rounds_: i32,
    pub auto_print_: bool,
    pub interactive_: bool,
    pub current_: shared_ptr<Program, *const Program>,
    pub partner_: shared_ptr<Program, *const Program>,
    pub history_: vector_ProgramPtr,
    pub steps_: vector_string,
    pub last_edges_: vector_BigO,
}

impl rt::Destroy for Shell {
    #[inline(always)]
    unsafe fn destroy(this: *mut Shell) { Shell::dtor(this) }
}

impl Shell {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).last_edges_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).steps_);
        vector_ProgramPtr::__Cr_dtor_9a447(&raw mut (*this).history_);
        shared_ptr::<Program, *const Program>::dtor(&raw mut (*this).partner_);
        shared_ptr::<Program, *const Program>::dtor(&raw mut (*this).current_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).prelude_);
        unique_ptr_ScriptRunner::__Cr_dtor_372ab(&raw mut (*this).runner_);
        SyntaxChecker::dtor(&raw mut (*this).checker_);
        Minimizer::dtor(&raw mut (*this).minimizer_);
        unique_ptr_GeneratorSet::__Cr_dtor_eebc6(&raw mut (*this).generators_);
        unique_ptr_MutatorSet::__Cr_dtor_68074(&raw mut (*this).mutators_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        flags: *const Flags,
        mut runner: unique_ptr_ScriptRunner,
        prelude: *mut basic_string<i8>,
    ) {
        let _runner = rt::guard(&raw mut runner);
        (*this).mutators_ = MutatorSet::CreateDefault();
        (*this).generators_ = GeneratorSet::CreateDefault();
        (*this).env_ = Environment::Default_();
        Minimizer::ctor(&raw mut (*this).minimizer_, MinimizerOptions::new());
        SyntaxChecker::ctor(&raw mut (*this).checker_);
        (*this).runner_ = unique_ptr_ScriptRunner::new(&raw mut runner);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).prelude_, prelude);
        (*this).seed_ = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"seed".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            1,
        ) as usize;
        (*this).rounds_ = 1;
        (*this).auto_print_ = !Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"no-auto-print".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            false,
        ) && Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"auto-print".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            true,
        );
        (*this).interactive_ = false;
        (*this).current_ = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
        (*this).partner_ = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
        (*this).history_ = vector_ProgramPtr::new();
        (*this).steps_ = vector_string::new();
        (*this).last_edges_ = vector_BigO::new();
        (*this).interactive_ = isatty(0) != 0;
    }

    #[inline]
    pub unsafe fn Load(this: *mut Self, path: *const basic_string<i8>) -> bool {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor(source);
        let _source = rt::guard(source);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !ReadFileToString(path, source, error) {
            Self::Error(this, error);
            return false;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"load".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::SetSource(this, source, t_1.live(), path)
        }
    }

    #[inline]
    pub unsafe fn SetSource(
        this: *mut Self,
        source: *const basic_string<i8>,
        origin: *const basic_string<i8>,
        detail: *const basic_string<i8>,
    ) -> bool {
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        rt::local!(lineage, Lineage);
        Lineage::ctor(lineage);
        let _lineage = rt::guard(lineage);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).origin, origin);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, detail);
        let mut program: shared_ptr<Program, *const Program> = {
            rt::temp!(t_1, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            *t_2.p() = Program::Parse(
                <basic_string<i8>>::to_string_view(source),
                {
                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_1.p(), lineage);
                    t_1.live()
                },
                error,
            );
            shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_2.live())
        };
        let _program = rt::guard(&raw mut program);
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
            Self::Error(this, error);
            return false;
        }
        vector_ProgramPtr::__Cr_clear_ba729(&raw mut (*this).history_);
        vector_string::__Cr_clear_1091c(&raw mut (*this).steps_);
        shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(&raw mut (*this).current_, program);
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>((*this).partner_, std::ptr::null_mut::<rt::c_void>()) {
            shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(&raw mut (*this).partner_, program);
        }
        vector_BigO::__Cr_clear_b473f(&raw mut (*this).last_edges_);
        rt::printf(
            c"loaded %s: %zu nodes, %zu bytes\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(detail),
                Program::node_count(program.op_arrow()),
                <basic_string<i8>>::__Cr_size_const_a6eef(Program::source(program.op_arrow()))
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn Loop(this: *mut Self) -> i32 {
        rt::local!(line, basic_string<i8>);
        <basic_string<i8>>::ctor(line);
        let _line = rt::guard(line);
        rt::local!(buffer, [i8; 4096]);
        loop {
            if (*this).interactive_ {
                fputs(c"redline> ".as_ptr(), *stdout.p());
                fflush(*stdout.p());
            }
            if fgets(buffer as *mut i8, size_of::<[i8; 4096]>() as i32, *stdin.p()).is_null() {
                break;
            }
            <basic_string<i8>>::op_assign_i8_ptr(line, buffer as *const i8);
            while !<basic_string<i8>>::__Cr_empty_const_672c8(line)
                && (*<basic_string<i8>>::back(line) as u8 == b'\n' || *<basic_string<i8>>::back(line) == 13)
            {
                <basic_string<i8>>::pop_back(line);
            }
            if !(*this).interactive_ {
                rt::printf(c"redline> %s\n".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(line)));
            }
            if !Self::Execute(this, line) {
                break;
            }
            fflush(*stdout.p());
        }
        kExitOk
    }

    #[inline]
    pub unsafe fn Error(this: *mut Self, message: *const basic_string<i8>) {
        rt::printf(c"error: %s\n".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(message)));
    }

    #[inline]
    pub unsafe fn Require(this: *mut Self) -> bool {
        if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>((*this).current_, std::ptr::null_mut::<rt::c_void>()) {
            return true;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"no program loaded (load FILE, source CODE or new)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::Error(this, t_1.live());
        }
        false
    }

    #[inline]
    pub unsafe fn RequireTarget(this: *mut Self) -> bool {
        if !op_eq::<ScriptRunner, __Cr_default_delete_b7b17<ScriptRunner>>(
            (*this).runner_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return true;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"no target: start the shell with --d8=PATH (or $REDLINE_D8)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::Error(this, t_1.live());
        }
        false
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, mut next: shared_ptr<Program, *const Program>, step: *const basic_string<i8>) {
        let _next = rt::guard(&raw mut next);
        vector_ProgramPtr::__Cr_push_back_T_83bbd(&raw mut (*this).history_, &raw const (*this).current_);
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*this).steps_, step);
        shared_ptr::<Program, *const Program>::__Cr_op_assign_T_31d8b(&raw mut (*this).current_, &raw mut next);
    }

    #[inline]
    pub unsafe fn ShowProgram(this: *mut Self) {
        let options = PrintOptions::new();
        rt::local!(text, basic_string<i8>);
        Print(text, Tree::root(Program::tree((*this).current_.op_arrow())) as *const Node, &raw const options);
        let _text = rt::guard(text);
        fwrite(
            <basic_string<i8>>::__Cr_data_2ff9e(text) as *const rt::c_void,
            1,
            <basic_string<i8>>::__Cr_size_const_a6eef(text),
            *stdout.p(),
        );
        if <basic_string<i8>>::__Cr_empty_const_672c8(text) || *<basic_string<i8>>::back(text) as u8 != b'\n' {
            fputc(b'\n' as i32, *stdout.p());
        }
    }

    #[inline]
    pub unsafe fn AfterChange(this: *mut Self, step: *const basic_string<i8>) {
        rt::local!(message, basic_string<i8>);
        <basic_string<i8>>::ctor(message);
        let _message = rt::guard(message);
        let accepted = SyntaxChecker::Accepts(
            &raw mut (*this).checker_,
            <basic_string<i8>>::to_string_view(Program::source((*this).current_.op_arrow())),
            message,
        );
        rt::printf(
            c"=> %s: %zu nodes, V8 %s%s%s\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(step),
                Program::node_count((*this).current_.op_arrow()),
                if accepted { c"accepts".as_ptr() as *const [i8; 8] } else { c"REJECTS".as_ptr() as *const [i8; 8] }
                    as *const i8,
                if accepted { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                if accepted { rt::EMPTY.as_ptr() } else { <basic_string<i8>>::__Cr_c_str_const_e0295(message) }
            ),
        );
        if (*this).auto_print_ {
            if !vector_ProgramPtr::empty(&raw const (*this).history_) {
                PrintLineDiff(
                    Program::source((*vector_ProgramPtr::back(&raw mut (*this).history_)).op_arrow()),
                    Program::source((*this).current_.op_arrow()),
                );
            } else {
                Self::ShowProgram(this);
            }
        }
    }

    // --- commands ---------------------------------------------------------

    #[inline]
    pub unsafe fn Execute(this: *mut Self, line: *const basic_string<i8>) -> bool {
        rt::local!(words, vector_string);
        Split(words, line);
        let _words = rt::guard(words);
        if vector_string::empty(words) {
            return true;
        }
        let cmd = vector_string::op_index(words, 0) as *const basic_string<i8>;
        if *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(cmd, 0) as u8 == b'#' {
            return true;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"quit".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"exit".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"q".as_ptr())
        {
            return false;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"help".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"?".as_ptr())
        {
            fputs(kHelp.p() as *const i8, *stdout.p());
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"load".as_ptr()) {
            if vector_string::size(words) < 2 {
                return Self::Usage(this, c"load FILE".as_ptr());
            }
            Self::Load(this, vector_string::op_index(words, 1));
            if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>((*this).current_, std::ptr::null_mut::<rt::c_void>())
                && (*this).auto_print_
            {
                Self::ShowProgram(this);
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"source".as_ptr()) {
            let pos = <basic_string<i8>>::find_i8_ptr_usize_const(line, c"source".as_ptr(), 0);
            let mut code = rt::room!(basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                &raw mut code,
                line,
                pos.wrapping_add(6),
                usize::MAX,
            );
            let _code = rt::guard(&raw mut code);
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"source".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::SetSource(this, &raw const code, t_1.live(), {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"<source>".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
            }
            if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>((*this).current_, std::ptr::null_mut::<rt::c_void>())
                && (*this).auto_print_
            {
                Self::ShowProgram(this);
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"new".as_ptr()) {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                Self::SetSource(
                    this,
                    t_3.live(),
                    {
                        <basic_string<i8>>::ctor_0(t_4.p(), c"new".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"<empty>".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"save".as_ptr()) {
            if vector_string::size(words) < 2 {
                return Self::Usage(this, c"save FILE".as_ptr());
            }
            if !Self::Require(this) {
                return true;
            }
            rt::local!(error, basic_string<i8>);
            <basic_string<i8>>::ctor(error);
            let _error = rt::guard(error);
            if !WriteStringToFile(
                vector_string::op_index(words, 1),
                <basic_string<i8>>::to_string_view(Program::source((*this).current_.op_arrow())),
                error,
            ) {
                Self::Error(this, error);
            } else {
                rt::printf(
                    c"saved %s (%zu bytes)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(words, 1)),
                        <basic_string<i8>>::__Cr_size_const_a6eef(Program::source((*this).current_.op_arrow()))
                    ),
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"partner".as_ptr()) {
            if vector_string::size(words) < 2 {
                return Self::Usage(this, c"partner FILE|self".as_ptr());
            }
            if op_eq_i8_char_traits_i8_allocator_i8(vector_string::op_index(words, 1), c"self".as_ptr()) {
                shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(
                    &raw mut (*this).partner_,
                    (*this).current_,
                );
                rt::printf(c"partner: the program itself\n".as_ptr(), rt::va!());
            } else {
                rt::local!(source, basic_string<i8>);
                <basic_string<i8>>::ctor(source);
                let _source = rt::guard(source);
                rt::local!(error, basic_string<i8>);
                <basic_string<i8>>::ctor(error);
                let _error_2 = rt::guard(error);
                if !ReadFileToString(vector_string::op_index(words, 1), source, error) {
                    Self::Error(this, error);
                } else {
                    rt::local!(lineage, Lineage);
                    Lineage::ctor(lineage);
                    let _lineage = rt::guard(lineage);
                    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).origin, c"import".as_ptr());
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                        &raw mut (*lineage).detail,
                        vector_string::op_index(words, 1),
                    );
                    let mut p: shared_ptr<Program, *const Program> = {
                        rt::temp!(t_6, Lineage);
                        rt::temp!(t_7, shared_ptr<Program>);
                        *t_7.p() = Program::Parse(
                            <basic_string<i8>>::to_string_view(source),
                            {
                                Lineage::redline_ctor_Lineage_ref_fa2f5(t_6.p(), lineage);
                                t_6.live()
                            },
                            error,
                        );
                        shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_7.live())
                    };
                    let _p = rt::guard(&raw mut p);
                    if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(p, std::ptr::null_mut::<rt::c_void>()) {
                        Self::Error(this, error);
                    } else {
                        shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(&raw mut (*this).partner_, p);
                        rt::printf(
                            c"partner: %s (%zu nodes)\n".as_ptr(),
                            rt::va!(
                                <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(words, 1)),
                                Program::node_count(p.op_arrow())
                            ),
                        );
                    }
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"print".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"p".as_ptr())
        {
            if Self::Require(this) {
                Self::ShowProgram(this);
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"ids".as_ptr()) {
            if Self::Require(this) {
                let mut options = PrintOptions::new();
                options.node_ids = true;
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                            Print(
                                t_8.p(),
                                Tree::root(Program::tree((*this).current_.op_arrow())) as *const Node,
                                &raw const options,
                            );
                            t_8.live()
                        })),
                    );
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"compact".as_ptr()) {
            if Self::Require(this) {
                let mut options = PrintOptions::new();
                options.pretty = false;
                {
                    rt::temp!(t_9, basic_string<i8>);
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                            Print(
                                t_9.p(),
                                Tree::root(Program::tree((*this).current_.op_arrow())) as *const Node,
                                &raw const options,
                            );
                            t_9.live()
                        })),
                    );
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"tree".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"t".as_ptr())
        {
            if Self::Require(this) {
                Self::Tree(this, words);
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"scopes".as_ptr()) {
            if Self::Require(this) {
                let mut copy = Program::CopyTree((*this).current_.op_arrow());
                let _copy = rt::guard(&raw mut copy);
                let mut analysis = ScopeAnalysis::Analyze(copy.get());
                let _analysis = rt::guard(&raw mut analysis);
                {
                    rt::temp!(t_10, basic_string<i8>);
                    ScopeAnalysis::Dump(t_10.p(), analysis.op_arrow());
                    fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_10.live()), *stdout.p());
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"info".as_ptr()) {
            if Self::Require(this) {
                Self::Info(this);
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"diff".as_ptr()) {
            if Self::Require(this) {
                if vector_ProgramPtr::empty(&raw const (*this).history_) {
                    rt::printf(c"(no previous step)\n".as_ptr(), rt::va!());
                } else {
                    PrintLineDiff(
                        Program::source((*vector_ProgramPtr::back(&raw mut (*this).history_)).op_arrow()),
                        Program::source((*this).current_.op_arrow()),
                    );
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"check".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"c".as_ptr())
        {
            if Self::Require(this) {
                rt::local!(message, basic_string<i8>);
                <basic_string<i8>>::ctor(message);
                let _message = rt::guard(message);
                let sw = Stopwatch::new();
                let ok = SyntaxChecker::Accepts(
                    &raw mut (*this).checker_,
                    <basic_string<i8>>::to_string_view(Program::source((*this).current_.op_arrow())),
                    message,
                );
                rt::printf(
                    c"V8 %s (%.2f ms)%s%s\n".as_ptr(),
                    rt::va!(
                        if ok {
                            c"accepts the program".as_ptr() as *const [i8; 20]
                        } else {
                            c"REJECTS the program".as_ptr() as *const [i8; 20]
                        } as *const i8,
                        Stopwatch::ElapsedUs(&raw const sw) as f64 / 1000.0,
                        if ok { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                        <basic_string<i8>>::__Cr_c_str_const_e0295(message)
                    ),
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"list".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"ls".as_ptr())
        {
            {
                rt::temp!(t_11, basic_string<i8>);
                if vector_string::size(words) > 1 {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_11.p(), vector_string::op_index(words, 1));
                } else {
                    <basic_string<i8>>::ctor_0(t_11.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                }
                Self::List(this, t_11.live());
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"mutate".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"m".as_ptr())
        {
            if vector_string::size(words) < 2 {
                return Self::Usage(this, c"mutate NAME [SEED]".as_ptr());
            }
            if Self::Require(this) {
                Self::Mutate(
                    this,
                    vector_string::op_index(words, 1),
                    if vector_string::size(words) > 2 {
                        Self::ParseSeed(vector_string::op_index(words, 2))
                    } else {
                        Self::NextSeed(this)
                    },
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"generate".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"g".as_ptr())
        {
            if vector_string::size(words) < 2 {
                return Self::Usage(this, c"generate NAME [SEED]".as_ptr());
            }
            if Self::Require(this) {
                Self::Generate(
                    this,
                    vector_string::op_index(words, 1),
                    if vector_string::size(words) > 2 {
                        Self::ParseSeed(vector_string::op_index(words, 2))
                    } else {
                        Self::NextSeed(this)
                    },
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"random".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"r".as_ptr())
        {
            let n: i32 = if vector_string::size(words) > 1 {
                strtol(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(words, 1)),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32
            } else {
                1
            };
            if Self::Require(this) {
                let mut i: i32 = 0;
                while i < n.max(1) {
                    Self::RandomMutation(this, Self::NextSeed(this));
                    i = i.wrapping_add(1);
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"reduce".as_ptr()) {
            if vector_string::size(words) < 2 {
                return Self::Usage(
                    this,
                    c"reduce NAME[,NAME..]|default|all [edges|all-edges|output|fail|crash]".as_ptr(),
                );
            }
            if Self::Require(this) && Self::RequireTarget(this) {
                {
                    rt::temp!(t_12, basic_string<i8>);
                    Self::Reduce(this, vector_string::op_index(words, 1), {
                        if vector_string::size(words) > 2 {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_12.p(), vector_string::op_index(words, 2));
                        } else {
                            <basic_string<i8>>::ctor_0(t_12.p(), c"edges".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t_12.live()
                    });
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"accept".as_ptr()) {
            if Self::Require(this) && Self::RequireTarget(this) {
                let runs: i32 = if vector_string::size(words) > 1 {
                    strtol(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(words, 1)),
                        std::ptr::null_mut::<*mut i8>(),
                        10,
                    ) as i32
                } else {
                    10
                };
                Self::Accept(this, runs.max(2));
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"seed".as_ptr()) {
            if vector_string::size(words) > 1 {
                (*this).seed_ = Self::ParseSeed(vector_string::op_index(words, 1));
            }
            rt::printf(c"next seed: %llu\n".as_ptr(), rt::va!((*this).seed_ as u64));
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"rounds".as_ptr()) {
            if vector_string::size(words) > 1 {
                (*this).rounds_ = (strtol(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(words, 1)),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32)
                    .max(1);
            }
            rt::printf(c"rounds: %d\n".as_ptr(), rt::va!((*this).rounds_));
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"run".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"x".as_ptr())
        {
            if Self::Require(this) && Self::RequireTarget(this) {
                Self::Run(
                    this,
                    vector_string::size(words) > 1
                        && op_eq_i8_char_traits_i8_allocator_i8(vector_string::op_index(words, 1), c"verbose".as_ptr()),
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"undo".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"u".as_ptr())
        {
            if vector_ProgramPtr::empty(&raw const (*this).history_) {
                rt::printf(c"(nothing to undo)\n".as_ptr(), rt::va!());
            } else {
                shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(
                    &raw mut (*this).current_,
                    *vector_ProgramPtr::back(&raw mut (*this).history_),
                );
                vector_ProgramPtr::__Cr_pop_back_24bd9(&raw mut (*this).history_);
                rt::printf(
                    c"undid %s; %zu nodes\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::back(&raw mut (*this).steps_)),
                        Program::node_count((*this).current_.op_arrow())
                    ),
                );
                vector_string::__Cr_pop_back_d0901(&raw mut (*this).steps_);
                if (*this).auto_print_ {
                    Self::ShowProgram(this);
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"reset".as_ptr()) {
            if !vector_ProgramPtr::empty(&raw const (*this).history_) {
                shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(
                    &raw mut (*this).current_,
                    *vector_ProgramPtr::front(&raw mut (*this).history_),
                );
                vector_ProgramPtr::__Cr_clear_ba729(&raw mut (*this).history_);
                vector_string::__Cr_clear_1091c(&raw mut (*this).steps_);
            }
            if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>((*this).current_, std::ptr::null_mut::<rt::c_void>()) {
                rt::printf(
                    c"back to the loaded program (%zu nodes)\n".as_ptr(),
                    rt::va!(Program::node_count((*this).current_.op_arrow())),
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"history".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cmd, c"h".as_ptr())
        {
            let mut i: usize = 0;
            while i < vector_string::size(&raw const (*this).steps_) {
                rt::printf(
                    c"  %zu. %s  (%zu nodes)\n".as_ptr(),
                    rt::va!(
                        i.wrapping_add(1),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(&raw mut (*this).steps_, i)),
                        if i.wrapping_add(1) < vector_ProgramPtr::size(&raw const (*this).history_) {
                            Program::node_count(
                                (*vector_ProgramPtr::op_index(&raw mut (*this).history_, i.wrapping_add(1))).op_arrow(),
                            )
                        } else {
                            Program::node_count((*this).current_.op_arrow())
                        }
                    ),
                );
                i = i.wrapping_add(1);
            }
            if vector_string::empty(&raw const (*this).steps_) {
                rt::printf(c"  (no steps yet)\n".as_ptr(), rt::va!());
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"stats".as_ptr()) {
            {
                rt::temp!(t_14, vector_const_Component_ptr);
                rt::temp!(t_13, basic_string<i8>);
                FormatStatsTable(
                    t_13.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mutators".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    {
                        MutatorSet::Components(t_14.p(), (*this).mutators_.op_arrow());
                        t_14.live()
                    },
                );
                fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_13.live()), *stdout.p());
            }
            {
                rt::temp!(t_16, vector_const_Component_ptr);
                rt::temp!(t_15, basic_string<i8>);
                FormatStatsTable(
                    t_15.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"reducers".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    {
                        Minimizer::Components(t_16.p(), &raw const (*this).minimizer_);
                        t_16.live()
                    },
                );
                fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_15.live()), *stdout.p());
            }
            {
                rt::temp!(t_18, vector_const_Component_ptr);
                rt::temp!(t_17, basic_string<i8>);
                FormatStatsTable(
                    t_17.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"generators".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        GeneratorSet::Components(t_18.p(), (*this).generators_.op_arrow());
                        t_18.live()
                    },
                );
                fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_17.live()), *stdout.p());
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(cmd, c"auto".as_ptr()) {
            if vector_string::size(words) > 1 {
                (*this).auto_print_ =
                    !op_eq_i8_char_traits_i8_allocator_i8(vector_string::op_index(words, 1), c"off".as_ptr());
            }
            rt::printf(
                c"auto print: %s\n".as_ptr(),
                rt::va!(if (*this).auto_print_ { c"on".as_ptr() } else { c"off".as_ptr() }),
            );
        } else {
            {
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_19.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_20.p(), c"unknown command '".as_ptr(), cmd);
                        t_20.live()
                    },
                    c"' (try help)".as_ptr(),
                );
                Self::Error(this, t_19.live());
            }
        }
        true
    }

    #[inline]
    pub unsafe fn Usage(this: *mut Self, usage: *const i8) -> bool {
        rt::printf(c"usage: %s\n".as_ptr(), rt::va!(usage));
        true
    }

    #[inline]
    pub unsafe fn NextSeed(this: *mut Self) -> usize {
        let v_1 = (*this).seed_;
        (*this).seed_ = v_1.wrapping_add(1);
        v_1
    }

    #[inline]
    pub unsafe fn ParseSeed(word: *const basic_string<i8>) -> usize {
        strtoull(<basic_string<i8>>::__Cr_c_str_const_e0295(word), std::ptr::null_mut::<*mut i8>(), 10) as usize
    }

    #[inline]
    pub unsafe fn Tree(this: *mut Self, words: *const vector_string) {
        if vector_string::size(words) > 1 {
            let id = strtoul(
                <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(words, 1)),
                std::ptr::null_mut::<*mut i8>(),
                10,
            ) as u32;
            let node = Tree::FindNode(Program::tree((*this).current_.op_arrow()), id);
            if node.is_null() {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_2.p(),
                                c"no node #".as_ptr(),
                                vector_string::op_index_const(words, 1),
                            );
                            t_2.live()
                        },
                        c" (see `ids`)".as_ptr(),
                    );
                    Self::Error(this, t_1.live());
                }
                return;
            }
            let mut count: i32 = 0;
            DumpTree(node, 0, &raw mut count);
            rt::printf(c"(%d nodes in the subtree)\n".as_ptr(), rt::va!(count));
            return;
        }
        let mut count: i32 = 0;
        DumpTree(Tree::root(Program::tree((*this).current_.op_arrow())) as *mut Node, 0, &raw mut count);
        rt::printf(c"(%d nodes)\n".as_ptr(), rt::va!(count));
    }

    #[inline]
    pub unsafe fn Info(this: *mut Self) {
        rt::local!(message, basic_string<i8>);
        <basic_string<i8>>::ctor(message);
        let _message = rt::guard(message);
        let ok = SyntaxChecker::Accepts(
            &raw mut (*this).checker_,
            <basic_string<i8>>::to_string_view(Program::source((*this).current_.op_arrow())),
            message,
        );
        let l = Program::lineage((*this).current_.op_arrow());
        rt::printf(
            c"nodes: %zu   bytes: %zu   V8: %s%s%s\n".as_ptr(),
            rt::va!(
                Program::node_count((*this).current_.op_arrow()),
                <basic_string<i8>>::__Cr_size_const_a6eef(Program::source((*this).current_.op_arrow())),
                if ok { c"accepts".as_ptr() as *const [i8; 8] } else { c"REJECTS".as_ptr() as *const [i8; 8] }
                    as *const i8,
                if ok { rt::EMPTY.as_ptr() } else { c" - ".as_ptr() },
                if ok { rt::EMPTY.as_ptr() } else { <basic_string<i8>>::__Cr_c_str_const_e0295(message) }
            ),
        );
        rt::printf(
            c"origin: %s%s%s   generation: %d   steps: %zu\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*l).origin),
                if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*l).detail) {
                    rt::EMPTY.as_ptr()
                } else {
                    c" ".as_ptr()
                },
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*l).detail),
                (*l).generation,
                vector_string::size(&raw const (*this).steps_)
            ),
        );
        if !vector_BigO::empty(&raw const (*this).last_edges_) {
            rt::printf(c"last run: %zu edges\n".as_ptr(), rt::va!(vector_BigO::size(&raw const (*this).last_edges_)));
        }
        let mut copy = Program::CopyTree((*this).current_.op_arrow());
        let _copy = rt::guard(&raw mut copy);
        let mut analysis = ScopeAnalysis::Analyze(copy.get());
        let _analysis = rt::guard(&raw mut analysis);
        rt::printf(
            c"scopes: %zu   bindings: %zu   unresolved: %zu\n".as_ptr(),
            rt::va!(
                __Cr_vector_Scope_ptr_89828::size(ScopeAnalysis::scopes(analysis.op_arrow())),
                vector_Binding_ptr::size(ScopeAnalysis::bindings(analysis.op_arrow())),
                __Cr_vector_Identifier_ptr_0287e::size(ScopeAnalysis::unresolved(analysis.op_arrow()))
            ),
        );
    }

    #[inline]
    pub unsafe fn List(this: *mut Self, what: *const basic_string<i8>) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(what)
            || op_eq_i8_char_traits_i8_allocator_i8(what, c"mutators".as_ptr())
        {
            rt::printf(c"mutators:\n".as_ptr(), rt::va!());
            let range_1 = MutatorSet::all((*this).mutators_.op_arrow());
            for m in rt::each(
                vector_unique_ptr_Mutator::begin_const(range_1).__i_,
                vector_unique_ptr_Mutator::end_const(range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    rt::printf(
                        c"  %-14s w=%-4g %s%s\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(
                                (*m).op_arrow() as *const Component
                            )),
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
                                c" [uses partner]".as_ptr()
                            } else {
                                rt::EMPTY.as_ptr()
                            }
                        ),
                    );
                }
            }
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(what)
            || op_eq_i8_char_traits_i8_allocator_i8(what, c"generators".as_ptr())
        {
            rt::printf(c"generators:\n".as_ptr(), rt::va!());
            let range_2 = GeneratorSet::all((*this).generators_.op_arrow());
            for g in rt::each(
                vector_unique_ptr_Generator::begin_const(range_2).__i_,
                vector_unique_ptr_Generator::end_const(range_2).__i_,
            ) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::printf(
                        c"  %-18s w=%-4g %s\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(
                                (*g).op_arrow() as *const Component
                            )),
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
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(what)
            || op_eq_i8_char_traits_i8_allocator_i8(what, c"reducers".as_ptr())
        {
            rt::printf(c"reducers:\n".as_ptr(), rt::va!());
            let range_3 = Minimizer::reducers(&raw const (*this).minimizer_);
            for r in rt::each(
                vector_unique_ptr_Reducer::begin_const(range_3).__i_,
                vector_unique_ptr_Reducer::end_const(range_3).__i_,
            ) {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::printf(
                        c"  %-14s %s\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(
                                (*r).op_arrow() as *const Component
                            )),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                <basic_string<i8>>::ctor_string_view_0(
                                    t_5.p(),
                                    {
                                        let this_6 = (*r).op_arrow() as *const Reducer;
                                        Reducer::description(this_6)
                                    },
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_5.live()
                            })
                        ),
                    );
                }
            }
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(what)
            || op_eq_i8_char_traits_i8_allocator_i8(what, c"schedulers".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(what, c"strategies".as_ptr())
        {
            rt::printf(
                c"selection strategies (fuzz --config, \"selection\" block; fuzz --scheduler=NAME for seeds):\n"
                    .as_ptr(),
                rt::va!(),
            );
            {
                rt::temp!(t_7, basic_string<i8>);
                SelectorRegistry::<Program>::Help(
                    t_7.p(),
                    SelectorRegistry::<Program>::redline_Instance_c61e6(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"seeds / partners".as_ptr(),
                        __size_: 16,
                        _of: std::marker::PhantomData,
                    },
                );
                fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_7.live()), *stdout.p());
            }
            {
                rt::temp!(t_8, basic_string<i8>);
                SelectorRegistry::<Mutator>::Help(
                    t_8.p(),
                    SelectorRegistry::<Mutator>::redline_Instance_e0fbf(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mutators".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                );
                fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_8.live()), *stdout.p());
            }
            {
                rt::temp!(t_9, basic_string<i8>);
                SelectorRegistry::<Generator>::Help(
                    t_9.p(),
                    SelectorRegistry::<Generator>::redline_Instance_e18e8(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"generators".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                );
                fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_9.live()), *stdout.p());
            }
        }
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, name: *const basic_string<i8>, seed: usize) {
        let mutator = MutatorSet::Find((*this).mutators_.op_arrow(), <basic_string<i8>>::to_string_view(name));
        if mutator.is_null() {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"unknown mutator '".as_ptr(), name);
                        t_2.live()
                    },
                    c"' (list mutators)".as_ptr(),
                );
                Self::Error(this, t_1.live());
            }
            return;
        }
        let mut rng = Random::new(seed);
        rt::local!(detail, basic_string<i8>);
        <basic_string<i8>>::ctor(detail);
        let _detail = rt::guard(detail);
        let sw = Stopwatch::new();
        let mut tree = ApplyMutation(
            mutator,
            (*this).current_.op_deref(),
            &raw const (*this).partner_,
            &raw mut rng,
            (*this).env_,
            (*this).generators_.op_deref(),
            (*this).rounds_,
            detail,
            std::ptr::null_mut::<vector_ExploreProbe>(),
        );
        let _tree = rt::guard(&raw mut tree);
        let us = Stopwatch::ElapsedUs(&raw const sw);
        if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            rt::printf(
                c"%s (seed %llu): nothing to do on this program\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), seed as u64),
            );
            return;
        }
        rt::local!(lineage, Lineage);
        Lineage::redline_ctor_Lineage_ref_fa2f5(lineage, Program::lineage((*this).current_.op_arrow()));
        let _lineage = rt::guard(lineage);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).origin, name);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, detail);
        (*lineage).generation = (*lineage).generation.wrapping_add(1);
        {
            rt::temp!(t_3, Lineage);
            rt::temp!(t_5, shared_ptr<Program>);
            rt::temp!(t_4, basic_string<i8>);
            *t_5.p() = Program::FromTree(unique_ptr_Tree::new(&raw mut tree), {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_3.p(), lineage);
                t_3.live()
            });
            Self::Push(this, shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_5.live()), {
                StringPrintf(
                    t_4.p(),
                    c"%s seed=%llu: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                        seed as u64,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(detail)
                    ),
                );
                t_4.live()
            });
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            StringPrintf(
                t_6.p(),
                c"%s (seed %llu, %.2f ms): %s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                    seed as u64,
                    us as f64 / 1000.0,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(detail)
                ),
            );
            Self::AfterChange(this, t_6.live());
        }
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self, name: *const basic_string<i8>, seed: usize) {
        let generator = GeneratorSet::Find((*this).generators_.op_arrow(), <basic_string<i8>>::to_string_view(name));
        if generator.is_null() {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"unknown generator '".as_ptr(), name);
                        t_2.live()
                    },
                    c"' (list generators)".as_ptr(),
                );
                Self::Error(this, t_1.live());
            }
            return;
        }
        let mut rng = Random::new(seed);
        let mut tree = Program::CopyTree((*this).current_.op_arrow());
        let _tree = rt::guard(&raw mut tree);
        rt::local!(builder, Builder);
        Builder::ctor(builder, tree.get(), &raw mut rng);
        let _builder = rt::guard(builder);
        let mut out = __Cr_vector_Statement_ptr_35b77::new();
        let _out = rt::guard(&raw mut out);
        let mut slot = Builder_Slot::new();
        let mut generated = false;
        let mut attempt: i32 = 0;
        'outer: while attempt < 10 && !generated {
            'next: {
                slot = Builder::RandomInsertionSlot(builder);
                if !Builder_Slot::valid(&raw const slot) {
                    break 'outer;
                }
                rt::local!(ctx, GenContext);
                MakeGenContext(ctx, builder, &raw const slot, (*this).generators_.op_deref(), (*this).env_);
                let _ctx = rt::guard(ctx);
                if !Generator::Applicable(generator, ctx) {
                    break 'next;
                }
                (*ctx).out = &raw mut out;
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Component::stats(generator as *mut Component)).invocations.base,
                    0,
                );
                if FnGenerator::Generate(generator as *mut FnGenerator, ctx, &raw mut out)
                    && !__Cr_vector_Statement_ptr_35b77::empty(&raw const out)
                {
                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                        &raw mut (*Component::stats(generator as *mut Component)).produced.base,
                        0,
                    );
                    generated = true;
                } else {
                    __Cr_vector_Statement_ptr_35b77::__Cr_clear_b473f(&raw mut out);
                }
            }
            attempt = attempt.wrapping_add(1);
        }
        if !generated {
            rt::printf(
                c"%s (seed %llu): not applicable here\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), seed as u64),
            );
            return;
        }
        Builder::InsertAll(builder, &raw const slot, &raw const out);
        rt::local!(lineage, Lineage);
        Lineage::redline_ctor_Lineage_ref_fa2f5(lineage, Program::lineage((*this).current_.op_arrow()));
        let _lineage = rt::guard(lineage);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).origin, c"generate".as_ptr());
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, name);
        (*lineage).generation = (*lineage).generation.wrapping_add(1);
        {
            rt::temp!(t_3, Lineage);
            rt::temp!(t_5, shared_ptr<Program>);
            rt::temp!(t_4, basic_string<i8>);
            *t_5.p() = Program::FromTree(unique_ptr_Tree::new(&raw mut tree), {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_3.p(), lineage);
                t_3.live()
            });
            Self::Push(this, shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_5.live()), {
                StringPrintf(
                    t_4.p(),
                    c"generate %s seed=%llu".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), seed as u64),
                );
                t_4.live()
            });
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            StringPrintf(
                t_6.p(),
                c"%s (seed %llu): inserted %zu statement(s)".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                    seed as u64,
                    __Cr_vector_Statement_ptr_35b77::size(&raw const out)
                ),
            );
            Self::AfterChange(this, t_6.live());
        }
    }

    #[inline]
    pub unsafe fn RandomMutation(this: *mut Self, seed: usize) {
        let mut rng = Random::new(seed);
        let mutator = MutatorSet::Pick(
            (*this).mutators_.op_arrow(),
            &raw mut rng,
            !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>((*this).partner_, std::ptr::null_mut::<rt::c_void>()),
        );
        if mutator.is_null() {
            return;
        }
        Self::Mutate(this, Component::name(mutator as *const Component), seed);
    }

    #[inline]
    pub unsafe fn Exec(
        this: *mut Self,
        source: *const basic_string<i8>,
        execution: *mut Execution,
        mut timeout_us: usize,
    ) -> bool {
        let mut script = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).prelude_) {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut script, source);
            } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_1.p(),
                    &raw const (*this).prelude_,
                    c"\n".as_ptr(),
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(&raw mut script, t_1.live(), source);
            }
        }
        let _script = rt::guard(&raw mut script);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if timeout_us == 0 {
            timeout_us = (*ScriptRunner::options((*this).runner_.op_arrow())).timeout_us;
        }
        if !ScriptRunner::RunWithoutEvaluation(
            (*this).runner_.op_arrow(),
            <basic_string<i8>>::to_string_view(&raw const script),
            timeout_us,
            execution,
            error,
        ) {
            {
                rt::temp!(t_2, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"execution failed: ".as_ptr(), error);
                Self::Error(this, t_2.live());
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn OutcomeName(outcome: Outcome) -> *const i8 {
        match outcome {
            outcome::kSucceeded => return c"succeeded".as_ptr(),
            outcome::kFailed => return c"failed (uncaught exception)".as_ptr(),
            outcome::kCrashed => return c"CRASHED".as_ptr(),
            outcome::kTimedOut => return c"timed out".as_ptr(),
            _ => {}
        }
        c"?".as_ptr()
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, verbose: bool) {
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        if !Self::Exec(this, Program::source((*this).current_.op_arrow()), execution, 0) {
            return;
        }
        rt::local!(edges, vector_BigO);
        CoverageMap::CurrentEdges(edges, ScriptRunner::coverage((*this).runner_.op_arrow()));
        let _edges = rt::guard(edges);
        let mut gained = vector_BigO::new();
        let _gained = rt::guard(&raw mut gained);
        let mut lost = vector_BigO::new();
        let _lost = rt::guard(&raw mut lost);
        set_difference_99f2(
            vector_BigO::begin(edges),
            vector_BigO::end(edges),
            vector_BigO::begin(&raw mut (*this).last_edges_),
            vector_BigO::end(&raw mut (*this).last_edges_),
            back_inserter::<vector_BigO>(&raw mut gained),
        );
        set_difference_99f2(
            vector_BigO::begin(&raw mut (*this).last_edges_),
            vector_BigO::end(&raw mut (*this).last_edges_),
            vector_BigO::begin(edges),
            vector_BigO::end(edges),
            back_inserter::<vector_BigO>(&raw mut lost),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::printf(
                c"%s in %.2f ms, exit %d%s; %zu edges".as_ptr(),
                rt::va!(
                    Self::OutcomeName((*execution).outcome),
                    (*execution).exec_time_us as f64 / 1000.0,
                    (*execution).exit_code,
                    if (*execution).signal != 0 {
                        StringPrintf(t_1.p(), c", signal %d".as_ptr(), rt::va!((*execution).signal));
                        <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live())
                    } else {
                        rt::EMPTY.as_ptr()
                    },
                    vector_BigO::size(edges)
                ),
            );
        }
        if !vector_BigO::empty(&raw const (*this).last_edges_) {
            rt::printf(
                c" (+%zu new, -%zu gone since the previous run)".as_ptr(),
                rt::va!(vector_BigO::size(&raw const gained), vector_BigO::size(&raw const lost)),
            );
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        if verbose || (*execution).outcome != outcome::kSucceeded {
            rt::local!(out, vector_string);
            Lines(out, &raw const (*execution).stdout_output);
            let _out = rt::guard(out);
            rt::local!(err, vector_string);
            Lines(err, &raw const (*execution).stderr_output);
            let _err = rt::guard(err);
            let mut i: usize = 0;
            while i < vector_string::size(out) && i < 20 {
                rt::printf(
                    c"  stdout: %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(out, i))),
                );
                i = i.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < vector_string::size(err) && i < 20 {
                rt::printf(
                    c"  stderr: %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(err, i))),
                );
                i = i.wrapping_add(1);
            }
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*execution).fuzzout) {
                {
                    rt::temp!(t_2, vector_string);
                    rt::printf(
                        c"  fuzzout: %s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(
                            {
                                Lines(t_2.p(), &raw const (*execution).fuzzout);
                                t_2.live()
                            },
                            0
                        ))),
                    );
                }
            }
        }
        vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*this).last_edges_, edges);
    }

    /// The Accept stage alone: runs the program `runs` times and splits its
    /// edges into deterministic ones (set by every run) and flaky ones (set by
    /// some runs only). Relative to the previous program of the history, the
    /// deterministic edges it gained are what the fuzzer's default criterion
    /// (`new-edges`) would accept and keep through minimization.
    #[inline]
    pub unsafe fn Accept(this: *mut Self, runs: i32) {
        let mut all = vector_BigO::new();
        let _all = rt::guard(&raw mut all);
        let mut every = vector_BigO::new();
        let _every = rt::guard(&raw mut every);
        for i in 0..runs {
            rt::local!(execution, Execution);
            Execution::ctor(execution);
            let _execution = rt::guard(execution);
            if !Self::Exec(this, Program::source((*this).current_.op_arrow()), execution, 0) {
                return;
            }
            if !Execution::succeeded(execution) {
                rt::printf(
                    c"run %d: %s; only successful runs count as coverage\n".as_ptr(),
                    rt::va!(i.wrapping_add(1), Self::OutcomeName((*execution).outcome)),
                );
                return;
            }
            rt::local!(edges, vector_BigO);
            CoverageMap::CurrentEdges(edges, ScriptRunner::coverage((*this).runner_.op_arrow()));
            let _edges = rt::guard(edges);
            let mut merged = vector_BigO::new();
            let _merged = rt::guard(&raw mut merged);
            let mut common = vector_BigO::new();
            let _common = rt::guard(&raw mut common);
            set_union_fc96(
                vector_BigO::begin(&raw mut all),
                vector_BigO::end(&raw mut all),
                vector_BigO::begin(edges),
                vector_BigO::end(edges),
                back_inserter::<vector_BigO>(&raw mut merged),
            );
            vector_BigO::swap(&raw mut all, &raw mut merged);
            if i == 0 {
                vector_BigO::__Cr_op_assign_T_d372b(&raw mut every, edges);
            } else {
                set_intersection_8470(
                    vector_BigO::begin(&raw mut every),
                    vector_BigO::end(&raw mut every),
                    vector_BigO::begin(edges),
                    vector_BigO::end(edges),
                    back_inserter::<vector_BigO>(&raw mut common),
                );
                vector_BigO::swap(&raw mut every, &raw mut common);
            }
        }
        rt::printf(
            c"%d runs: %zu deterministic edges, %zu flaky\n".as_ptr(),
            rt::va!(
                runs,
                vector_BigO::size(&raw const every),
                vector_BigO::size(&raw const all).wrapping_sub(vector_BigO::size(&raw const every))
            ),
        );
        if vector_ProgramPtr::empty(&raw const (*this).history_) {
            rt::printf(c"(no previous program: load or mutate one to see what the step gained)\n".as_ptr(), rt::va!());
            return;
        }
        rt::local!(seen, vector_JsType);
        vector_JsType::__Cr_ctor_usize_T_653eb(
            seen,
            CoverageMap::num_edges(ScriptRunner::coverage((*this).runner_.op_arrow())).wrapping_add(1) as usize,
            &0,
        );
        let _seen = rt::guard(seen);
        for _ in 0..runs {
            rt::local!(run, Execution);
            Execution::ctor(run);
            let _run = rt::guard(run);
            if !Self::Exec(
                this,
                Program::source((*vector_ProgramPtr::back(&raw mut (*this).history_)).op_arrow()),
                run,
                0,
            ) {
                return;
            }
            {
                rt::local!(range_1, vector_BigO);
                CoverageMap::CurrentEdges(range_1, ScriptRunner::coverage((*this).runner_.op_arrow()));
                let _range_1 = rt::guard(range_1);
                for e in rt::values(vector_BigO::begin(range_1).__i_, vector_BigO::end(range_1).__i_) {
                    if (e as usize) < vector_JsType::size(seen) {
                        *vector_JsType::op_index(seen, e as usize) = 1;
                    }
                }
            }
        }
        let mut gained: usize = 0;
        for e in rt::values(vector_BigO::begin(&raw mut every).__i_, vector_BigO::end(&raw mut every).__i_) {
            gained = gained.wrapping_add(if e as usize >= vector_JsType::size(seen)
                || *vector_JsType::op_index(seen, e as usize) == 0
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
                if gained > 0 { c"accepted".as_ptr() as *const [i8; 9] } else { c"rejected".as_ptr() as *const [i8; 9] }
                    as *const i8
            ),
        );
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, which: *const basic_string<i8>, oracle_name: *const basic_string<i8>) {
        let mut reducers = vector_Reducer_ptr::new();
        let _reducers = rt::guard(&raw mut reducers);
        if op_eq_i8_char_traits_i8_allocator_i8(which, c"all".as_ptr()) {
            let range_1 = Minimizer::reducers(&raw const (*this).minimizer_);
            for r in rt::each(
                vector_unique_ptr_Reducer::begin_const(range_1).__i_,
                vector_unique_ptr_Reducer::end_const(range_1).__i_,
            ) {
                vector_Reducer_ptr::__Cr_push_back_T_780bf(&raw mut reducers, (*r).get());
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(which, c"default".as_ptr()) {
            let range_2 = Minimizer::DefaultOrder();
            for name in
                rt::values(vector_string_view::begin_const(range_2).__i_, vector_string_view::end_const(range_2).__i_)
            {
                vector_Reducer_ptr::__Cr_push_back_T_780bf(
                    &raw mut reducers,
                    Minimizer::Find(&raw const (*this).minimizer_, name),
                );
            }
        } else {
            {
                rt::local!(range_3, vector_string);
                SplitComma(range_3, which);
                let _range_3 = rt::guard(range_3);
                for name in rt::each(vector_string::begin(range_3).__i_, vector_string::end(range_3).__i_) {
                    let r = Minimizer::Find(&raw const (*this).minimizer_, <basic_string<i8>>::to_string_view(name));
                    if r.is_null() {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_1, basic_string<i8>);
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_1.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"unknown reducer '".as_ptr(), name);
                                    t_2.live()
                                },
                                c"' (list reducers)".as_ptr(),
                            );
                            Self::Error(this, t_1.live());
                        }
                        return;
                    }
                    vector_Reducer_ptr::__Cr_push_back_T_7444b(&raw mut reducers, r);
                }
            }
        }
        // Establish the property.
        rt::local!(first, Execution);
        Execution::ctor(first);
        let _first = rt::guard(first);
        if !Self::Exec(this, Program::source((*this).current_.op_arrow()), first, 0) {
            return;
        }
        let mut probe_timeout_us: usize = 5usize
            .wrapping_mul((*first).exec_time_us)
            .wrapping_add(20_000)
            .max(50_000)
            .min((*ScriptRunner::options((*this).runner_.op_arrow())).timeout_us);
        let mut edges = vector_BigO::new();
        let _edges = rt::guard(&raw mut edges);
        let mut oracle = <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_new_5d296();
        let _oracle = rt::guard(&raw mut oracle);
        if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"edges".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"all-edges".as_ptr())
        {
            if !Execution::succeeded(first) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"the program does not run successfully; use the output/fail/crash oracle".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Error(this, t_3.live());
                }
                return;
            }
            {
                rt::temp!(t_4, vector_BigO);
                CoverageMap::CurrentEdges(t_4.p(), ScriptRunner::coverage((*this).runner_.op_arrow()));
                vector_BigO::__Cr_op_assign_T_3184f(&raw mut edges, t_4.live());
            }
            // Settle over two re-runs.
            for _ in 0..2i32 {
                rt::local!(again, Execution);
                Execution::ctor(again);
                let _again = rt::guard(again);
                if !Self::Exec(this, Program::source((*this).current_.op_arrow()), again, 0)
                    || !Execution::succeeded(again)
                {
                    return;
                }
                rt::local!(missing, vector_BigO);
                CoverageMap::MissingEdges(
                    missing,
                    ScriptRunner::coverage((*this).runner_.op_arrow()),
                    &raw const edges,
                );
                let _missing = rt::guard(missing);
                let mut kept = vector_BigO::new();
                let _kept = rt::guard(&raw mut kept);
                set_difference_99f2(
                    vector_BigO::begin(&raw mut edges),
                    vector_BigO::end(&raw mut edges),
                    vector_BigO::begin(missing),
                    vector_BigO::end(missing),
                    back_inserter::<vector_BigO>(&raw mut kept),
                );
                vector_BigO::swap(&raw mut edges, &raw mut kept);
            }
            let settled = vector_BigO::size(&raw const edges);
            if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"edges".as_ptr())
                && !vector_ProgramPtr::empty(&raw const (*this).history_)
            {
                // Relative to the previous program of the history: the edges the
                // last step(s) gained, exactly what the fuzzer would preserve.
                rt::local!(seen, vector_JsType);
                vector_JsType::__Cr_ctor_usize_T_653eb(
                    seen,
                    CoverageMap::num_edges(ScriptRunner::coverage((*this).runner_.op_arrow())).wrapping_add(1) as usize,
                    &0,
                );
                let _seen = rt::guard(seen);
                for _ in 0..3i32 {
                    rt::local!(run, Execution);
                    Execution::ctor(run);
                    let _run = rt::guard(run);
                    if !Self::Exec(
                        this,
                        Program::source((*vector_ProgramPtr::back(&raw mut (*this).history_)).op_arrow()),
                        run,
                        0,
                    ) {
                        return;
                    }
                    {
                        rt::local!(range_4, vector_BigO);
                        CoverageMap::CurrentEdges(range_4, ScriptRunner::coverage((*this).runner_.op_arrow()));
                        let _range_4 = rt::guard(range_4);
                        for e in rt::values(vector_BigO::begin(range_4).__i_, vector_BigO::end(range_4).__i_) {
                            if (e as usize) < vector_JsType::size(seen) {
                                *vector_JsType::op_index(seen, e as usize) = 1;
                            }
                        }
                    }
                }
                let mut remaining = vector_BigO::new();
                let _remaining = rt::guard(&raw mut remaining);
                for e in rt::values(vector_BigO::begin(&raw mut edges).__i_, vector_BigO::end(&raw mut edges).__i_) {
                    if e as usize >= vector_JsType::size(seen) || *vector_JsType::op_index(seen, e as usize) == 0 {
                        vector_BigO::__Cr_push_back_T_7444b(&raw mut remaining, e);
                    }
                }
                vector_BigO::swap(&raw mut edges, &raw mut remaining);
                rt::printf(
                    c"preserving %zu edges: the %zu settled edges of the program minus those of the previous program\n"
                        .as_ptr(),
                    rt::va!(vector_BigO::size(&raw const edges), settled),
                );
                if vector_BigO::empty(&raw const edges) {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_5.p(),
                            c"the last step added no edges; nothing to preserve (try all-edges or output)".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::Error(this, t_5.live());
                    }
                    return;
                }
            } else {
                rt::printf(
                    c"preserving all %zu settled edges of the program\n".as_ptr(),
                    rt::va!(vector_BigO::size(&raw const edges)),
                );
            }
            <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_7ecbe(
                &raw mut oracle,
                &mut Shell_Reduce_Lambda_992 {
                    this_: this,
                    probe_timeout_us: &raw mut probe_timeout_us,
                    edges: &raw mut edges,
                },
            );
        } else if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"output".as_ptr()) {
            rt::local!(expected, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(expected, &raw const (*first).stdout_output);
            let _expected = rt::guard(expected);
            let outcome = (*first).outcome;
            rt::printf(
                c"preserving the outcome (%s) and %zu bytes of stdout\n".as_ptr(),
                rt::va!(Self::OutcomeName(outcome), <basic_string<i8>>::__Cr_size_const_a6eef(expected)),
            );
            {
                rt::temp!(t_6, Shell_Reduce_Lambda_1002);
                let v_7 = t_6.p();
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_7).expected, expected);
                (*v_7).outcome = outcome;
                (*v_7).this_ = this;
                (*v_7).probe_timeout_us = &raw mut probe_timeout_us;
                <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_bc97c(
                    &raw mut oracle,
                    t_6.live(),
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"fail".as_ptr()) {
            if (*first).outcome != outcome::kFailed {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_8.p(),
                        c"the program does not fail".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Error(this, t_8.live());
                }
                return;
            }
            rt::local!(signature, basic_string<i8>);
            Execution::ExceptionSignature(signature, first);
            let _signature = rt::guard(signature);
            rt::printf(
                c"preserving the failure `%s`\n".as_ptr(),
                rt::va!(if <basic_string<i8>>::__Cr_empty_const_672c8(signature) {
                    c"(no exception message captured)".as_ptr()
                } else {
                    <basic_string<i8>>::__Cr_c_str_const_e0295(signature)
                }),
            );
            {
                rt::temp!(t_9, Shell_Reduce_Lambda_1016);
                let v_10 = t_9.p();
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_10).signature, signature);
                (*v_10).this_ = this;
                (*v_10).probe_timeout_us = &raw mut probe_timeout_us;
                <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_eeb39(
                    &raw mut oracle,
                    t_9.live(),
                );
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"crash".as_ptr()) {
            if !Execution::crashed(first) {
                {
                    rt::temp!(t_11, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_11.p(),
                        c"the program does not crash".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Error(this, t_11.live());
                }
                return;
            }
            <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_864c3(
                &raw mut oracle,
                &mut Shell_Reduce_Lambda_1027 { this_: this, probe_timeout_us: &raw mut probe_timeout_us },
            );
        } else {
            {
                rt::temp!(t_13, basic_string<i8>);
                rt::temp!(t_12, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_12.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_13.p(), c"unknown oracle '".as_ptr(), oracle_name);
                        t_13.live()
                    },
                    c"' (edges, all-edges, output, fail, crash)".as_ptr(),
                );
                Self::Error(this, t_12.live());
            }
            return;
        }
        let mut work = Program::CopyTree((*this).current_.op_arrow());
        let _work = rt::guard(&raw mut work);
        let result = Minimizer::MinimizeWith(
            &raw const (*this).minimizer_,
            &raw const reducers,
            work.get(),
            &raw const oracle,
            &raw mut (*this).checker_,
        );
        if result.accepted == 0 {
            rt::printf(
                c"%s: nothing could be removed (%d tests, %.1f s)\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(which), result.tests, result.time_us as f64 / 1e6),
            );
            return;
        }
        rt::local!(lineage, Lineage);
        Lineage::redline_ctor_Lineage_ref_fa2f5(lineage, Program::lineage((*this).current_.op_arrow()));
        let _lineage = rt::guard(lineage);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).origin, c"reduce".as_ptr());
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, which);
        {
            rt::temp!(t_14, Lineage);
            rt::temp!(t_16, shared_ptr<Program>);
            rt::temp!(t_15, basic_string<i8>);
            *t_16.p() = Program::FromTree(unique_ptr_Tree::new(&raw mut work), {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_14.p(), lineage);
                t_14.live()
            });
            Self::Push(this, shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_16.live()), {
                StringPrintf(
                    t_15.p(),
                    c"reduce %s (%s oracle)".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(which),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(oracle_name)
                    ),
                );
                t_15.live()
            });
        }
        {
            rt::temp!(t_17, basic_string<i8>);
            StringPrintf(
                t_17.p(),
                c"%s: %zu -> %zu nodes, %d tests (%d accepted) in %.1f s%s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(which),
                    result.nodes_before,
                    result.nodes_after,
                    result.tests,
                    result.accepted,
                    result.time_us as f64 / 1e6,
                    if result.budget_exhausted { c" (budget exhausted)".as_ptr() } else { rt::EMPTY.as_ptr() }
                ),
            );
            Self::AfterChange(this, t_17.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_Reduce_Lambda_992 {
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
    pub edges: *mut vector_BigO,
}

impl Shell_Reduce_Lambda_992 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(e, Execution);
        Execution::ctor(e);
        let _e = rt::guard(e);
        Shell::Exec((*this).this_, candidate, e, *(*this).probe_timeout_us)
            && Execution::succeeded(e)
            && CoverageMap::AllEdgesSet(ScriptRunner::coverage((*(*this).this_).runner_.op_arrow()), (*this).edges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_Reduce_Lambda_1002 {
    pub expected: basic_string<i8>,
    pub outcome: Outcome,
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl rt::Destroy for Shell_Reduce_Lambda_1002 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Shell_Reduce_Lambda_1002) { Shell_Reduce_Lambda_1002::dtor(this) }
}

impl Shell_Reduce_Lambda_1002 {
    #[inline]
    pub unsafe fn local_ctor_Lambda_ref_494a0(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).expected, &raw const (*p1).expected);
        (*this).outcome = (*p1).outcome;
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_ref_abe1b(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).expected, &raw mut (*p1).expected);
        (*this).outcome = (*p1).outcome;
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(e, Execution);
        Execution::ctor(e);
        let _e = rt::guard(e);
        Shell::Exec((*this).this_, candidate, e, *(*this).probe_timeout_us)
            && (*e).outcome == (*this).outcome
            && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*e).stdout_output,
                &raw const (*this).expected,
            )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).expected); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_Reduce_Lambda_1016 {
    pub signature: basic_string<i8>,
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl rt::Destroy for Shell_Reduce_Lambda_1016 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Shell_Reduce_Lambda_1016) { Shell_Reduce_Lambda_1016::dtor(this) }
}

impl Shell_Reduce_Lambda_1016 {
    #[inline]
    pub unsafe fn local_ctor_Lambda_ref_887df(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).signature, &raw const (*p1).signature);
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_ref_dafdb(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).signature, &raw mut (*p1).signature);
        (*this).this_ = (*p1).this_;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(e, Execution);
        Execution::ctor(e);
        let _e = rt::guard(e);
        {
            rt::temp!(t_1, basic_string<i8>);
            Shell::Exec((*this).this_, candidate, e, *(*this).probe_timeout_us)
                && (*e).outcome == outcome::kFailed
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    {
                        Execution::ExceptionSignature(t_1.p(), e);
                        t_1.live()
                    },
                    &raw const (*this).signature,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).signature); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shell_Reduce_Lambda_1027 {
    pub this_: *mut Shell,
    pub probe_timeout_us: *mut usize,
}

impl Shell_Reduce_Lambda_1027 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(e, Execution);
        Execution::ctor(e);
        let _e = rt::guard(e);
        Shell::Exec((*this).this_, candidate, e, *(*this).probe_timeout_us) && Execution::crashed(e)
    }
}

pub unsafe fn Run(flags: *const Flags) -> i32 {
    if vector_string::size(Flags::positional(flags)) > 1 {
        fputs(kUsage.p() as *const i8, *stderr.p());
        return kExitUsage;
    }
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        Flags::GetString(
            t_1.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v8-flags".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(
                    t_2.p(),
                    c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
        );
        !InitializeV8(t_1.live(), error)
    } {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitFailure;
    }
    rt::local!(prelude, basic_string<i8>);
    <basic_string<i8>>::ctor(prelude);
    let _prelude = rt::guard(prelude);
    rt::local!(prelude_flag, basic_string<i8>);
    {
        rt::temp!(t_3, basic_string<i8>);
        Flags::GetString(
            prelude_flag,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prelude".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
        );
    }
    let _prelude_flag = rt::guard(prelude_flag);
    if <basic_string<i8>>::__Cr_empty_const_672c8(prelude_flag) {
        {
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_4.p(), DefaultPrelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(prelude, t_4.live());
        }
    } else if !op_eq_i8_char_traits_i8_allocator_i8(prelude_flag, c"none".as_ptr())
        && !ReadFileToString(prelude_flag, prelude, error)
    {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitFailure;
    }
    let mut runner = unique_ptr_ScriptRunner::new_157();
    let _runner = rt::guard(&raw mut runner);
    if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> { __data_: c"d8".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || !getenv(c"REDLINE_D8".as_ptr()).is_null()
    {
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
        rt::printf(
            c"target: %s (%u edges)\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*target).executable),
                CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow()))
            ),
        );
    } else {
        rt::printf(c"no --d8: run/reduce are disabled\n".as_ptr(), rt::va!());
    }
    rt::local!(shell, Shell);
    {
        rt::temp!(t_5, basic_string<i8>);
        Shell::ctor(shell, flags, unique_ptr_ScriptRunner::new(&raw mut runner), {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_5.p(), prelude);
            t_5.live()
        });
    }
    let _shell = rt::guard(shell);
    if !vector_string::empty(Flags::positional(flags))
        && !Shell::Load(shell, vector_string::op_index_const(Flags::positional(flags), 0))
    {
        return kExitFailure;
    }
    if isatty(0) != 0 {
        rt::printf(c"type help for the commands\n".as_ptr(), rt::va!());
    }
    Shell::Loop(shell)
}

pub static kShellCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"shell".as_ptr(),
    summary: c"Interactive workbench: inspect, mutate, generate, reduce, run one program".as_ptr(),
    usage: kUsage.p() as *const i8,
    run: Some(Run),
});
