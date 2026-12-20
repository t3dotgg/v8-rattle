// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_selection.cc

use crate::experimental::redline::base::file_util::{
    base_name, list_files, make_directories, read_file_to_string, redline_data_dir, write_string_to_file,
};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{json_pretty, json_quote};
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::commands::selftest_checker::Checker;
use crate::experimental::redline::copies::lib::algorithm::any_of_ungenerated_kind;
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelector, AdaptiveSelectorSettings, Weight};
use crate::experimental::redline::core_::builder::{Builder, BuilderSlot, JsType};
use crate::experimental::redline::core_::component::{Component, ComponentStats};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{SelectionConfig, Selector, SelectorRegistry};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry};
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::engine::amplifier::{
    AmplifyStrategy, create_amplify_strategy, stress_runs_for, wrap_in_try,
};
use crate::experimental::redline::engine::config::{FuzzConfig, FuzzConfigDetail};
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::engine::stages::{CaptureRule, CaptureTrigger, Stage};
use crate::experimental::redline::fast::ast;
use crate::experimental::redline::fast::ast::{
    ExpressionStatement, NUM_NODE_KINDS, Node, NodeKind, Statement, TryStatement, node_kind_name, walk,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
use crate::experimental::redline::mutators::explore::ExploreProbe;
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::abort;
use crate::lib::algorithm::count;
use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::lib::bit_reference::__bit_reference;
use crate::lib::functional::{function_2, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin_const, end_const, eq_wrap_iter};
use crate::lib::memory::{
    ProgramPtr, UniquePtrProgram, allocator, default_delete, eq_unique_ptr, eq_x, eq_x_const, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{Call, CallWithSeed};
use crate::lib::vector::{VectorStringPairF64, VectorStringPairJsonValue, vector};
use crate::src::copies::lib::vector::VectorBool;
use crate::third_party::libc__::src::src::string::to_string_f64;

/// The fixed seed and sizes of the traces. Changing any of them invalidates
/// the golden files (regenerate with --write-golden and explain why).
pub const SEED: usize = 20261011;

pub const MUTATOR_PICKS: i32 = 2000;

pub const GENERATOR_PICKS: i32 = 2000;

pub const CODE_GEN_MUTATIONS: i32 = 1000;

pub const CORPUS_PROGRAMS: i32 = 50;

pub const CORPUS_PICKS: i32 = 1000;

/// A program with a few variables of different types, so that every
/// generator finds something to work with.
pub static PROGRAM: rt::Const<*const i8> = rt::Const::new(c"let n = 42;\nlet s = \"text\";\nlet a = [1, 2, 3];\nlet o = {x: 1, y: \"two\"};\nfunction f(p, q) {\n    let t = p + q;\n    for (let i = 0; i < 3; i++) {\n        t += a[i];\n    }\n    return t;\n}\nlet r = f(n, 7);\nclass C {\n    constructor(v) { this.v = v; }\n    get value() { return this.v; }\n}\nlet c = new C(r);\n".as_ptr());

pub unsafe fn parse_or_die(source: *const string, origin: *const string) -> shared_ptr<Program> {
    rt::scoped!(Lineage, lineage = Lineage::new());
    string::assign_str_str_2(&raw mut lineage.origin, origin);
    rt::scoped!(string, error = string::new());
    let mut program = Program::parse(
        string::to_string_view(source),
        &mut rt::scoped(Lineage::new_copy(&raw const lineage)).0,
        &raw mut error,
    );
    let _program = rt::guard(&raw mut program);
    if eq_x::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
        redline_error!(
            c"selftest".as_ptr(),
            c"selection check program does not parse: %s".as_ptr(),
            string::c_str(&raw const error)
        );
        abort();
    }
    core::mem::forget(_program);
    program
}

// --- the four traces ------------------------------------------------------

/// Which mutator is applied: MutatorSet::pick with and without a partner.
pub unsafe fn trace_mutator_picks(ret: *mut string, mutators: *const MutatorSet) {
    let mut rng = Random::new(SEED);
    *ret = string::new();
    let _trace = rt::guard(ret);
    for i in 0..MUTATOR_PICKS {
        let has_partner = i % 3 != 0;
        let m = MutatorSet::pick(mutators, &raw mut rng, has_partner);
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"%d\t%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if has_partner { 1i32 } else { 0i32 },
                    if !m.is_null() { string::c_str(Component::name(m as *const Component)) } else { c"-".as_ptr() }
                ),
            );
            string::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which generator is chosen for a random insertion slot of the fixed
/// program: GeneratorSet::pick.
pub unsafe fn trace_generator_picks(ret: *mut string, generators: *const GeneratorSet, env: *const Environment) {
    let mut rng = Random::new(SEED);
    rt::scoped!(
        ProgramPtr,
        program = ProgramPtr::from_shared_ptr(
            &mut rt::scoped(parse_or_die(
                &rt::scoped(string::with_s(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0,
                &rt::scoped(string::with_s(c"selftest".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ))
            .0
        )
    );
    *ret = string::new();
    let _trace = rt::guard(ret);
    for i in 0..GENERATOR_PICKS {
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Program::copy_tree(program.arrow()));
        rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
        let slot = Builder::random_insertion_slot(builder);
        if !BuilderSlot::valid(&raw const slot) {
            {
                rt::temp!(t, string);
                string_printf(t.p(), c"%d\t(no slot)\n".as_ptr(), rt::va!(i));
                string::add_assign(ret, t.live());
            }
            continue;
        }
        rt::object!(GenContext, ctx = make_gen_context(builder, &raw const slot, generators, env));
        let g = GeneratorSet::pick(generators, ctx);
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !g.is_null() { string::c_str(Component::name(g as *const Component)) } else { c"-".as_ptr() }
                ),
            );
            string::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which generators CodeGen inserts, through the whole mutator (its own
/// generator filter and slot choice included): the `detail` of each mutation.
pub unsafe fn trace_code_gen(
    ret: *mut string,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let codegen = MutatorSet::find(mutators, string_view::of(c"CodeGen"));
    if codegen.is_null() {
        *ret = string::with_s(c"(no CodeGen mutator)\n".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let mut rng = Random::new(SEED);
    rt::scoped!(
        ProgramPtr,
        program = ProgramPtr::from_shared_ptr(
            &mut rt::scoped(parse_or_die(
                &rt::scoped(string::with_s(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0,
                &rt::scoped(string::with_s(c"selftest".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ))
            .0
        )
    );
    *ret = string::new();
    let _trace = rt::guard(ret);
    for i in 0..CODE_GEN_MUTATIONS {
        rt::scoped!(string, detail = string::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(codegen, program.deref(), &rt::scoped(ProgramPtr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0, &raw mut rng, env, generators, /* rounds= */ 1, &raw mut detail, std::ptr::null_mut::<vector<ExploreProbe, allocator<ExploreProbe>>>()));
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                        string::c_str(&raw const detail)
                    } else {
                        c"noop".as_ptr()
                    }
                ),
            );
            string::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which corpus program a scheduler picks next and which partner it offers,
/// with the feedback a fuzzing session would give (every 7th mutation
/// "interesting").
pub unsafe fn trace_scheduler(ret: *mut string, name: *const string) {
    rt::scoped!(string, error = string::new());
    let registry = SelectorRegistry::<Program>::instance();
    rt::scoped!(
        UniquePtrProgram,
        seeds = SelectorRegistry::<Program>::create(
            registry,
            &rt::scoped(SelectionConfig { strategy: string::new_copy(name), params: JsonValue::new() }).0,
            &raw mut error
        )
    );
    if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(seeds, std::ptr::null_mut::<rt::c_void>())
    {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"(".as_ptr(), &raw const error);
            add_str_string(ret, t.live(), c")\n".as_ptr());
        }
        return;
    }
    rt::scoped!(
        UniquePtrProgram,
        partners = SelectorRegistry::<Program>::create(
            registry,
            &rt::scoped(SelectionConfig {
                strategy: string::with_s(c"uniform-partner".as_ptr(), rt::zeroed!(allocator<i8>)),
                params: JsonValue::new()
            })
            .0,
            &raw mut error
        )
    );
    if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(
        partners,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"(".as_ptr(), &raw const error);
            add_str_string(ret, t.live(), c")\n".as_ptr());
        }
        return;
    }
    rt::object!(
        corpus = Corpus::construct(
            UniquePtrProgram::new_move(&raw mut seeds),
            UniquePtrProgram::new_move(&raw mut partners)
        )
    );
    for i in 0..CORPUS_PROGRAMS {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, ProgramPtr);
            string_printf(t.p(), c"let v%d = %d;\n".as_ptr(), rt::va!(i, i));
            *t_3.p() = Corpus::add(
                corpus,
                parse_or_die(t.live(), {
                    *t_2.p() = string::with_s(c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
            );
            t_3.live();
        }
    }
    let mut rng = Random::new(SEED);
    *ret = string::new();
    let _trace = rt::guard(ret);
    for i in 0..CORPUS_PICKS {
        rt::scoped!(ProgramPtr, parent = Corpus::pick(corpus, &raw mut rng));
        if eq_x_const::<Program>(parent, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, string);
                string_printf(t.p(), c"%d\t-\t-\n".as_ptr(), rt::va!(i));
                string::add_assign(ret, t.live());
            }
            continue;
        }
        rt::scoped!(ProgramPtr, partner = Corpus::pick_partner(corpus, parent.deref(), &raw mut rng));
        Corpus::on_result(corpus, parent.deref(), i % 7 == 0);
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"%d\t%u\t%u\n".as_ptr(),
                rt::va!(
                    i,
                    (*parent.arrow()).id,
                    if !eq_x_const::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                        (*partner.arrow()).id
                    } else {
                        0u32
                    }
                ),
            );
            string::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_trace);
}

// --- component outputs
// --------------------------------------------------------
//
// The output of every generator and every mutator for a fixed seed: pins
// the numbers inside them (the tunables), not only which one is picked. One
// line per output: name, index, FNV-1a hash of the program, a glimpse.

pub const OUTPUTS_PER_COMPONENT: i32 = 5;

pub unsafe fn glimpse(ret: *mut string, source: *const string) {
    *ret = string::new();
    let _out = rt::guard(ret);
    for c in rt::values(string::begin(source).__i, string::end(source).__i) {
        if string::size(ret) >= 70 {
            break;
        }
        string::add_assign_i8(ret, if c as u8 == b'\n' || c == 9 { b' ' as i8 } else { c });
    }
    core::mem::forget(_out);
}

/// Sample `i` of generator `g`: inserts its code at a random place of a copy
/// of `program`. Returns the tree and the generated statements in `*out`, or
/// nullptr if the generator produced nothing.
pub unsafe fn generate_sample(
    g: *mut Generator,
    i: i32,
    program: *const Program,
    generators: *const GeneratorSet,
    env: *const Environment,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> unique_ptr<Tree, default_delete<Tree>> {
    let mut rng = Random::new(
        SEED.wrapping_add((i as usize).wrapping_mul(7919))
            .wrapping_add(Program::hash_source(string::to_string_view(Component::name(g as *const Component)))),
    );
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Program::copy_tree(program));
    rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
    for _ in 0..10i32 {
        let slot = Builder::random_insertion_slot(builder);
        if !BuilderSlot::valid(&raw const slot) {
            break;
        }
        rt::object!(GenContext, ctx = make_gen_context(builder, &raw const slot, generators, env));
        if !Generator::applicable(g, ctx) {
            continue;
        }
        (*ctx).out = out;
        if FnGenerator::generate(g as *mut FnGenerator, ctx, out)
            && !vector::<*mut Statement, allocator<*mut Statement>>::empty(out)
        {
            Builder::insert_all(builder, &raw const slot, out);
            return unique_ptr::new_move(&raw mut tree);
        }
        break;
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn trace_generator_outputs(ret: *mut string, generators: *const GeneratorSet, env: *const Environment) {
    rt::scoped!(
        shared_ptr<Program>,
        program = parse_or_die(
            &rt::scoped(string::with_s(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"selftest".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    *ret = string::new();
    let _trace = rt::guard(ret);
    let range = GeneratorSet::candidates(generators);
    for g in rt::values(
        vector::<*mut Generator, allocator<*mut Generator>>::begin(range).__i,
        vector::<*mut Generator, allocator<*mut Generator>>::end(range).__i,
    ) {
        for i in 0..OUTPUTS_PER_COMPONENT {
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                out = vector::<*mut Statement, allocator<*mut Statement>>::new()
            );
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = generate_sample(g, i, program.deref(), generators, env, &raw mut out));
            let mut result = rt::room!(string);
            if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                print(&raw mut result, Tree::root(tree.arrow()) as *const Node, &PrintOptions::new());
            } else {
                result = string::with_s(c"noop".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string_printf(
                    t_2.p(),
                    c"%s\t%d\t%016llx\t%s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name(g as *const Component)),
                        i,
                        Program::hash_source(string::to_string_view(&raw const result)) as u64,
                        string::c_str({
                            glimpse(t.p(), &raw const result);
                            t.live()
                        })
                    ),
                );
                string::add_assign(ret, t_2.live());
            }
        }
    }
    core::mem::forget(_trace);
}

pub unsafe fn trace_mutator_outputs(
    ret: *mut string,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    rt::scoped!(
        shared_ptr<Program>,
        program = parse_or_die(
            &rt::scoped(string::with_s(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"selftest".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    rt::scoped!(
        shared_ptr<Program>,
        partner = parse_or_die(
            &rt::scoped(string::with_s(
                c"function g(x) { return x * 2; }\nlet q = [g(1), g(2)];\nlet m = new Map([[1, 'a']]);\n".as_ptr(),
                rt::zeroed!(allocator<i8>)
            ))
            .0,
            &rt::scoped(string::with_s(c"selftest".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    *ret = string::new();
    let _trace = rt::guard(ret);
    let range = MutatorSet::candidates(mutators);
    for m in rt::values(
        vector::<*mut Mutator, allocator<*mut Mutator>>::begin(range).__i,
        vector::<*mut Mutator, allocator<*mut Mutator>>::end(range).__i,
    ) {
        for i in 0..OUTPUTS_PER_COMPONENT {
            let mut rng = Random::new(
                (SEED + i as usize * 7919)
                    .wrapping_add(Program::hash_source(string::to_string_view(Component::name(m as *const Component)))),
            );
            rt::scoped!(string, detail = string::new());
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(m, program.deref(), &rt::scoped(ProgramPtr::from_shared_ptr_copy(partner)).0, &raw mut rng, env, generators, /* rounds= */ 1, &raw mut detail, std::ptr::null_mut::<vector<ExploreProbe, allocator<ExploreProbe>>>()));
            let mut result = rt::room!(string);
            if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                print(&raw mut result, Tree::root(tree.arrow()) as *const Node, &PrintOptions::new());
            } else {
                result = string::with_s(c"noop".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string_printf(
                    t_2.p(),
                    c"%s\t%d\t%016llx\t%s\t%s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name(m as *const Component)),
                        i,
                        Program::hash_source(string::to_string_view(&raw const result)) as u64,
                        string::c_str(&raw const detail),
                        string::c_str({
                            glimpse(t.p(), &raw const result);
                            t.live()
                        })
                    ),
                );
                string::add_assign(ret, t_2.live());
            }
        }
    }
    core::mem::forget(_trace);
}

// --- golden comparison ------------------------------------------------------

/// Returns the first line that differs, formatted for a FAIL message.
pub unsafe fn first_difference(ret: *mut string, expected: *const string, actual: *const string) {
    let mut line: usize = 1;
    let mut i: usize = 0;
    while i < string::size(expected)
        && i < string::size(actual)
        && *string::index(expected, i) == *string::index(actual, i)
    {
        if *string::index(expected, i) as u8 == b'\n' {
            line = line.wrapping_add(1);
        }
        i += 1;
    }
    let line_at = |ret: *mut string, s: *const string, pos: usize| {
        let mut start = string::rfind_2(s, b'\n' as i8, if pos == 0 { 0 } else { pos - 1 });
        start = if start == usize::MAX { 0 } else { start + 1 };
        let end = string::find_2(s, b'\n' as i8, pos);
        string::substr(ret, s, start, (if end == usize::MAX { string::size(s) } else { end }).wrapping_sub(start));
    };
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        string_printf(
            ret,
            c"first difference at line %zu: golden '%s', now '%s'".as_ptr(),
            rt::va!(
                line,
                string::c_str({
                    line_at(t.p(), expected, i);
                    t.live()
                }),
                string::c_str({
                    line_at(t_2.p(), actual, i);
                    t_2.live()
                })
            ),
        );
    }
}

/// Removes the spaces and tabs at the end of each line. Gerrit marks trailing
/// whitespace, so the golden files must not have it.
pub unsafe fn strip_trailing_whitespace(ret: *mut string, text: *const string) {
    *ret = string::new();
    let _out = rt::guard(ret);
    string::reserve(ret, string::size(text));
    let mut start: usize = 0;
    while start < string::size(text) {
        let newline = string::find_2(text, b'\n' as i8, start);
        let end: usize = if newline == usize::MAX { string::size(text) } else { newline };
        let mut last = end;
        while last > start && (*string::index(text, last - 1) as u8 == b' ' || *string::index(text, last - 1) == 9) {
            last -= 1;
        }
        string::append_with_pos(ret, text, start, last.wrapping_sub(start));
        if newline == usize::MAX {
            break;
        }
        string::add_assign_i8(ret, b'\n' as i8);
        start = newline + 1;
    }
    core::mem::forget(_out);
}

pub unsafe fn compare_or_write(
    checker: *mut Checker,
    check_name: *const string,
    path: *const string,
    raw_trace: *const string,
    write_golden: bool,
) {
    rt::object!(string, trace = strip_trailing_whitespace(raw_trace));
    rt::scoped!(string, error = string::new());
    if write_golden {
        let ok = write_string_to_file(path, string::to_string_view(trace), &raw mut error);
        {
            rt::temp!(t, string);
            Checker::check(checker, string::c_str(check_name), ok, {
                if ok {
                    add_str_copy(t.p(), c"written: ".as_ptr(), path);
                } else {
                    *t.p() = string::new_copy(&raw const error);
                }
                t.live()
            });
        }
        return;
    }
    rt::scoped!(string, golden = string::new());
    if !read_file_to_string(path, &raw mut golden, &raw mut error) {
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            Checker::check(checker, string::c_str(check_name), false, {
                add_str_string(
                    t_2.p(),
                    {
                        add_copy(
                            t_3.p(),
                            {
                                add_str_string(
                                    t_4.p(),
                                    {
                                        add_str_copy(t.p(), c"cannot read ".as_ptr(), path);
                                        t.live()
                                    },
                                    c" (".as_ptr(),
                                );
                                t_4.live()
                            },
                            &raw const error,
                        );
                        t_3.live()
                    },
                    c"); --write-golden creates it".as_ptr(),
                );
                t_2.live()
            });
        }
        return;
    }
    if eq(&raw const golden, trace) {
        let lines = count::<__wrap_iter<*const i8>, *const i8>(string::begin(trace), string::end(trace), &(b'\n' as i8))
            as usize;
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Checker::check(checker, string::c_str(check_name), true, {
                string_printf(
                    t_2.p(),
                    c"%zu picks identical to %s".as_ptr(),
                    rt::va!(
                        lines,
                        string::c_str({
                            base_name(t.p(), path);
                            t.live()
                        })
                    ),
                );
                t_2.live()
            });
        }
        return;
    }
    {
        rt::temp!(t, string);
        Checker::check(checker, string::c_str(check_name), false, {
            first_difference(t.p(), &raw const golden, trace);
            t.live()
        });
    }
}

/// Parses a JSON `selection` block the way FuzzConfig::Load does and runs the
/// startup validation. Returns the error message ("" when accepted).
pub unsafe fn selection_error(ret: *mut string, selection_json: *const string) {
    let mut text = rt::room!(string);
    {
        rt::temp!(t, string);
        add_str_copy(t.p(), c"{\"selection\": ".as_ptr(), selection_json);
        add_str_string(&raw mut text, t.live(), c"}".as_ptr());
    }
    let _text = rt::guard(&raw mut text);
    rt::scoped!(JsonValue, json = JsonValue::new());
    rt::scoped!(string, error = string::new());
    if !JsonValue::parse(string::to_string_view(&raw const text), &raw mut json, &raw mut error) {
        add_str_copy(ret, c"test bug, invalid JSON: ".as_ptr(), &raw const error);
        return;
    }
    rt::object!(config = FuzzConfig::construct());
    // The JSON part of the real loader, then the startup validation that
    // Load() runs last.
    if !FuzzConfig::load_json_for_test(&raw const json, config, &raw mut error) {
        *ret = string::new_move(&raw mut error);
        return;
    }
    *ret = if FuzzConfig::validate_selection(&raw const (*config).selection, &raw mut error) {
        string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
    } else {
        string::new_copy(&raw const error)
    };
}

pub unsafe fn check_config_errors(checker: *mut Checker) {
    for c in rt::each_in(CHECK_CONFIG_ERRORS_CASES.p()) {
        rt::object!(
            string,
            error = selection_error(&rt::scoped(string::with_s((*c).json, rt::zeroed!(allocator<i8>))).0)
        );
        let ok: bool = if (*c).accepted {
            string::empty(error)
        } else {
            !string::empty(error) && string::find_str(error, (*c).expect, 0) != usize::MAX
        };
        Checker::check(
            checker,
            (*c).name,
            ok,
            &rt::scoped(if string::empty(error) {
                string::with_s(c"accepted".as_ptr(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(error)
            })
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckConfigErrorsCase {
    pub name: *const i8,
    pub json: *const i8,
    pub accepted: bool,
    /// substring of the error message
    pub expect: *const i8,
}

pub static CHECK_CONFIG_ERRORS_CASES: rt::Const<[CheckConfigErrorsCase; 9]> = rt::Const::new([CheckConfigErrorsCase { name: c"selection: default block is accepted".as_ptr(), json: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckConfigErrorsCase { name: c"selection: all built-in strategies with parameters are accepted".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"recency\", \"params\": {\"recent_share\": 0.3}},\n             \"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 2}},\n             \"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n             \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckConfigErrorsCase { name: c"selection: unknown strategy is an error".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"ml-magic\"}}".as_ptr(), accepted: false, expect: c"unknown selection strategy 'ml-magic'".as_ptr() }, CheckConfigErrorsCase { name: c"selection: unknown parameter is an error".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"tournament\", \"params\": {\"sizes\": 3}}}".as_ptr(), accepted: false, expect: c"unknown parameter 'sizes'".as_ptr() }, CheckConfigErrorsCase { name: c"selection: wrong parameter type is an error".as_ptr(), json: c"{\"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": \"four\"}}}".as_ptr(), accepted: false, expect: c"must be a number".as_ptr() }, CheckConfigErrorsCase { name: c"selection: unknown mutator in weights is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splicer\": 4}}}}".as_ptr(), accepted: false, expect: c"unknown mutator in weights: Splicer".as_ptr() }, CheckConfigErrorsCase { name: c"selection: unknown generator in weights is an error".as_ptr(), json: c"{\"generators\": {\"params\": {\"weights\": {\"JitOptimise\": 1}}}}".as_ptr(), accepted: false, expect: c"unknown generator in weights: JitOptimise".as_ptr() }, CheckConfigErrorsCase { name: c"selection: a parameter the strategy does not take is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"tries\": 1}}}".as_ptr(), accepted: false, expect: c"unknown parameter 'tries'".as_ptr() }, CheckConfigErrorsCase { name: c"selection: a weight that is not a number is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": \"many\"}}}}".as_ptr(), accepted: false, expect: c"weight of 'Splice' must be a non-negative number".as_ptr() }]);

/// The "stages" block: parameters land in the right fields, the block wins
/// over the flat keys, and mistakes are reported.
pub unsafe fn check_stage_config(checker: *mut Checker) {
    let load = |ret: *mut string, text: *const string, config: *mut FuzzConfig| {
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::scoped!(string, error = string::new());
        if !JsonValue::parse(string::to_string_view(text), &raw mut json, &raw mut error) {
            add_str_copy(ret, c"test bug, invalid JSON: ".as_ptr(), &raw const error);
            return;
        }
        *ret = if FuzzConfig::load_json_for_test(&raw const json, config, &raw mut error) {
            string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
        } else {
            string::new_copy(&raw const error)
        };
    };
    {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(&raw mut error, &rt::scoped(string::with_s(c"{\"consecutive_mutations\": 9,\n                \"stages\": {\"prefix\": {\"min_values\": 3, \"extra_values\": 1, \"from_scratch\": false},\n                           \"mutate\": {\"consecutive\": 2, \"rounds\": 1, \"scratch_codegen\": 2, \"log\": \"events\",\n                                      \"capture\": {\"on\": \"timeout,invalid\", \"mutators\": [\"Input\"], \"max\": 3}},\n                           \"check\": {\"min_reruns\": 2, \"max_reruns\": 8, \"capture\": {\"on\": [\"flaky\"]}},\n                           \"minimize\": {\"enabled\": false, \"max_tests\": 12},\n                           \"publish\": {\"save_corpus\": false, \"stats\": false}}}".as_ptr(), rt::zeroed!(allocator<i8>))).0, config);
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t, [string; 1]);
            rt::temp!(t_2, vector<string, allocator<string>>);
            string::empty(&raw const error)
                && (*config).prefix_min_values == 3
                && (*config).prefix_extra_values == 1
                && !(*config).prefix_from_scratch
                && (*config).consecutive_mutations == 2
                && (*config).mutation_rounds == 1
                && (*config).scratch_codegen_links == 2
                && (*FuzzConfig::stage_mut(config, Stage::Mutate)).events
                && vector::<CaptureTrigger, allocator<CaptureTrigger>>::size(
                    &raw const (*FuzzConfig::stage_mut(config, Stage::Mutate)).capture.on,
                ) == 2
                && crate::src::copies::lib::vector::eq(
                    &raw const (*FuzzConfig::stage_mut(config, Stage::Mutate)).capture.mutators,
                    {
                        *t.p() = [string::with_s(c"Input".as_ptr(), rt::zeroed!(allocator<i8>))];
                        *t_2.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                            initializer_list::<string>::of(t.live()),
                        );
                        t_2.live()
                    },
                )
                && (*FuzzConfig::stage_mut(config, Stage::Mutate)).capture.max == 3
                && (*config).min_reruns == 2
                && (*config).max_reruns == 8
                && CaptureRule::matches(
                    &raw const (*FuzzConfig::stage_mut(config, Stage::Check)).capture,
                    CaptureTrigger::Flaky,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                )
                && !(*config).minimize
                && (*config).minimizer.max_tests == 12
                && !(*config).save_corpus
                && !(*FuzzConfig::stage_mut(config, Stage::Publish)).stats
        };
        Checker::check(
            checker,
            c"stages: block sets the stage parameters and wins over flat keys".as_ptr(),
            ok,
            &rt::scoped(if string::empty(&raw const error) {
                string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(&raw const error)
            })
            .0,
        );
        // The block round-trips through to_json (what the start event records).
        rt::scoped!(JsonValue, again = JsonValue::new());
        rt::scoped!(string, parse_error = string::new());
        let round_trip: bool = {
            rt::temp!(t, string);
            FuzzConfig::to_json(t.p(), config, FuzzConfigDetail::Compact);
            JsonValue::parse(string::to_string_view(t.live()), &raw mut again, &raw mut parse_error)
                && JsonValue::get_int(
                    JsonValue::get(
                        JsonValue::get(&raw const again, string_view::of(c"stages")),
                        string_view::of(c"mutate"),
                    ),
                    string_view::of(c"consecutive"),
                    0,
                ) == 2
                && JsonValue::get_int(
                    JsonValue::get(
                        JsonValue::get(&raw const again, string_view::of(c"stages")),
                        string_view::of(c"mutate"),
                    ),
                    string_view::of(c"scratch_codegen"),
                    0,
                ) == 2
                && !JsonValue::get_bool(
                    JsonValue::get(
                        JsonValue::get(&raw const again, string_view::of(c"stages")),
                        string_view::of(c"prefix"),
                    ),
                    string_view::of(c"from_scratch"),
                    true,
                )
                && JsonValue::is_array(JsonValue::get(
                    JsonValue::get(
                        JsonValue::get(
                            JsonValue::get(&raw const again, string_view::of(c"stages")),
                            string_view::of(c"mutate"),
                        ),
                        string_view::of(c"capture"),
                    ),
                    string_view::of(c"on"),
                ))
                && !JsonValue::get_bool(
                    JsonValue::get(
                        JsonValue::get(&raw const again, string_view::of(c"stages")),
                        string_view::of(c"minimize"),
                    ),
                    string_view::of(c"enabled"),
                    true,
                )
        };
        Checker::check(
            checker,
            c"stages: block round-trips through the recorded configuration".as_ptr(),
            round_trip,
            &raw const parse_error,
        );
    }
    for c in rt::each_in(CHECK_STAGE_CONFIG_CASES.p()) {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(&raw mut error, &rt::scoped(string::with_s((*c).json, rt::zeroed!(allocator<i8>))).0, config);
        let _error = rt::guard(&raw mut error);
        Checker::check(
            checker,
            (*c).name,
            !string::empty(&raw const error) && string::find_str(&raw const error, (*c).expect, 0) != usize::MAX,
            &raw const error,
        );
    }
    // The flag form of a capture rule.
    {
        let mut stage = Stage::Pick;
        rt::scoped!(CaptureRule, rule = CaptureRule::new());
        rt::scoped!(string, error = string::new());
        let mut ok = CaptureRule::from_flag(
            string_view::of(c"mutate:timeout,crash:Splice,Combine:7"),
            &raw mut stage,
            &raw mut rule,
            &raw mut error,
        ) && matches!(stage, Stage::Mutate)
            && vector::<CaptureTrigger, allocator<CaptureTrigger>>::size(&raw const rule.on) == 2
            && vector::<string, allocator<string>>::size(&raw const rule.mutators) == 2
            && rule.max == 7
            && CaptureRule::matches(&raw const rule, CaptureTrigger::Crash, string_view::of(c"Combine"))
            && !CaptureRule::matches(&raw const rule, CaptureTrigger::Crash, string_view::of(c"Input"));
        Checker::check(checker, c"stages: --capture rule parses".as_ptr(), ok, &raw const error);
        ok =
            !CaptureRule::from_flag(string_view::of(c"publish:timeout"), &raw mut stage, &raw mut rule, &raw mut error)
                && string::find_str(&raw const error, c"does not apply".as_ptr(), 0) != usize::MAX;
        Checker::check(
            checker,
            c"stages: --capture with an inapplicable trigger is an error".as_ptr(),
            ok,
            &raw const error,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStageConfigCase {
    pub name: *const i8,
    pub json: *const i8,
    pub expect: *const i8,
}

pub static CHECK_STAGE_CONFIG_CASES: rt::Const<[CheckStageConfigCase; 6]> = rt::Const::new([
    CheckStageConfigCase {
        name: c"stages: unknown stage is an error".as_ptr(),
        json: c"{\"stages\": {\"mutat\": {}}}".as_ptr(),
        expect: c"unknown stage \"mutat\"".as_ptr(),
    },
    CheckStageConfigCase {
        name: c"stages: unknown key is an error".as_ptr(),
        json: c"{\"stages\": {\"mutate\": {\"consecutiv\": 3}}}".as_ptr(),
        expect: c"unknown key \"consecutiv\" in stages.mutate".as_ptr(),
    },
    CheckStageConfigCase {
        name: c"stages: trigger that does not apply is an error".as_ptr(),
        json: c"{\"stages\": {\"check\": {\"capture\": {\"on\": [\"interesting\"]}}}}".as_ptr(),
        expect: c"does not apply to the check stage".as_ptr(),
    },
    CheckStageConfigCase {
        name: c"stages: bad log value is an error".as_ptr(),
        json: c"{\"stages\": {\"minimize\": {\"log\": \"verbose\"}}}".as_ptr(),
        expect: c"log must be \"events\" or \"off\"".as_ptr(),
    },
    CheckStageConfigCase {
        name: c"stages: capture.mutators outside mutate is an error".as_ptr(),
        json: c"{\"stages\": {\"pick\": {\"capture\": {\"mutators\": [\"Splice\"]}}}}".as_ptr(),
        expect: c"only applies to the mutate stage".as_ptr(),
    },
    CheckStageConfigCase {
        name: c"stages: unknown trigger is an error".as_ptr(),
        json: c"{\"stages\": {\"mutate\": {\"capture\": {\"on\": [\"slow\"]}}}}".as_ptr(),
        expect: c"unknown capture trigger 'slow'".as_ptr(),
    },
]);

/// Tunables (core/tunable.h): set from the config, validated, reported.
/// A component for the adaptive selector tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeComponent {
    pub label: string,
    pub base: f64,
    pub counters: ComponentStats,
}

impl FakeComponent {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).label = string::new();
        (*this).base = 1.0;
        (*this).counters = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).label); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).label }

    #[inline]
    pub unsafe fn weight(this: *const Self) -> f64 { (*this).base }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut ComponentStats { &raw mut (*this).counters }
}

impl rt::Destroy for FakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeComponent) { FakeComponent::destroy(this) }
}

rt::forward!(FakeComponent as Weight: weight(this: *const Self) -> f64 = Self::weight);

pub unsafe fn check_adaptive_window(checker: *mut Checker) {
    let mut settings = AdaptiveSelectorSettings::<FakeComponent>::new();
    settings.prior_executions = 1e01;
    rt::object!(
        selector = AdaptiveSelector::<FakeComponent>::construct(
            &mut rt::scoped(string::with_s(c"component".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &mut rt::scoped(VectorStringPairF64::new()).0,
            &raw const settings
        )
    );
    let mut now_us: usize = 0;
    {
        rt::temp!(t, function_2<usize>);
        function_2::<usize>::construct::<CheckAdaptiveWindowClosure>(
            t.p(),
            CheckAdaptiveWindowClosure { now_us: &raw mut now_us },
        );
        AdaptiveSelector::<FakeComponent>::set_clock_for_testing(selector, t.live());
    }
    rt::object!(cheap = FakeComponent::construct());
    string::assign_str_2(&raw mut (*cheap).label, c"Cheap".as_ptr());
    rt::object!(costly = FakeComponent::construct());
    string::assign_str_2(&raw mut (*costly).label, c"Costly".as_ptr());
    rt::scoped!(string, error = string::new());
    let initialized = AdaptiveSelector::<FakeComponent>::initialize(
        selector,
        &rt::scoped(vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::from_initializer_list(
            initializer_list::of(&[cheap, costly]),
        ))
        .0,
        &raw mut error,
    );
    // Same new edges; Costly spent 10 times more executions for them.
    atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*cheap).counters.new_edges, 100);
    atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*cheap).counters.spent, 1000);
    atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*costly).counters.new_edges, 100);
    atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*costly).counters.spent, 10000);
    let mut rng = Random::new(1);
    now_us = 1000000;
    {
        rt::temp!(t, vector<*mut FakeComponent, allocator<*mut FakeComponent>>);
        rt::temp!(t_2, function_3<*const FakeComponent>);
        *t.p() = vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::from_initializer_list(
            initializer_list::of(&[cheap, costly]),
        );
        AdaptiveSelector::<FakeComponent>::pick(selector, t.live(), &raw mut rng, {
            <function_3<*const FakeComponent>>::construct_2::<CheckAdaptiveWindowClosure_2>(
                t_2.p(),
                CheckAdaptiveWindowClosure_2 { _empty: 0 },
            );
            t_2.live()
        });
    }
    Checker::check(
        checker,
        c"adaptive: no weight update before window_sec".as_ptr(),
        initialized
            && AdaptiveSelector::<FakeComponent>::weight_of(selector, cheap)
                == AdaptiveSelector::<FakeComponent>::weight_of(selector, costly),
        &raw const error,
    );
    now_us = 601000000;
    {
        rt::temp!(t, vector<*mut FakeComponent, allocator<*mut FakeComponent>>);
        rt::temp!(t_2, function_3<*const FakeComponent>);
        *t.p() = vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::from_initializer_list(
            initializer_list::of(&[cheap, costly]),
        );
        AdaptiveSelector::<FakeComponent>::pick(selector, t.live(), &raw mut rng, {
            <function_3<*const FakeComponent>>::construct_2::<CheckAdaptiveWindowClosure_3>(
                t_2.p(),
                CheckAdaptiveWindowClosure_3 { _empty: 0 },
            );
            t_2.live()
        });
    }
    {
        rt::temp!(t, string);
        Checker::check(
            checker,
            c"adaptive: the time window updates the weights, and new edges per spent execution favour the cheap one"
                .as_ptr(),
            AdaptiveSelector::<FakeComponent>::weight_of(selector, cheap)
                > AdaptiveSelector::<FakeComponent>::weight_of(selector, costly),
            {
                string_printf(
                    t.p(),
                    c"Cheap %.2f, Costly %.2f".as_ptr(),
                    rt::va!(
                        AdaptiveSelector::<FakeComponent>::weight_of(selector, cheap),
                        AdaptiveSelector::<FakeComponent>::weight_of(selector, costly)
                    ),
                );
                t.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAdaptiveWindowClosure {
    pub now_us: *mut usize,
}

impl CheckAdaptiveWindowClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { *(*this).now_us }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAdaptiveWindowClosure_2 {
    pub _empty: u8,
}

impl CheckAdaptiveWindowClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAdaptiveWindowClosure_3 {
    pub _empty: u8,
}

impl CheckAdaptiveWindowClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { true }
}

rt::forward!(CheckAdaptiveWindowClosure as Call<usize, 0, (), ()>: call(this: *const Self) -> usize = Self::call);
rt::forward!(CheckAdaptiveWindowClosure_2 as CallWithSeed<*const FakeComponent, bool, 0, 0>: call(this: *const Self, p1: *const FakeComponent) -> bool = Self::call);
rt::forward!(CheckAdaptiveWindowClosure_3 as CallWithSeed<*const FakeComponent, bool, 0, 0>: call(this: *const Self, p1: *const FakeComponent) -> bool = Self::call);

pub unsafe fn check_amplify_config(checker: *mut Checker) {
    for c in rt::each_in(CHECK_AMPLIFY_CONFIG_CASES.p()) {
        rt::scoped!(JsonValue, params = JsonValue::new());
        rt::scoped!(string, error = string::new());
        JsonValue::parse(string_view::from_s((*c).params), &raw mut params, &raw mut error);
        let built = !eq_unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>(
            rt::scoped(create_amplify_strategy(string_view::from_s((*c).strategy), &raw const params, &raw mut error))
                .0,
            std::ptr::null_mut::<rt::c_void>(),
        );
        let ok: bool = if (*c).accepted {
            built
        } else {
            !built && string::find_str(&raw const error, (*c).expect, 0) != usize::MAX
        };
        Checker::check(
            checker,
            (*c).name,
            ok,
            &rt::scoped(if built {
                string::with_s(c"accepted".as_ptr(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(&raw const error)
            })
            .0,
        );
    }
    {
        rt::temp!(t, string);
        Checker::check(
            checker,
            c"amplify: --stress-runs follows the run time within [2, max_loops]".as_ptr(),
            stress_runs_for(215000, 1e01, 100) == 46
                && stress_runs_for(100, 1e01, 100) == 100
                && stress_runs_for(60000000, 1e01, 100) == 2,
            {
                string_printf(
                    t.p(),
                    c"%d, %d, %d".as_ptr(),
                    rt::va!(
                        stress_runs_for(215000, 1e01, 100),
                        stress_runs_for(100, 1e01, 100),
                        stress_runs_for(60000000, 1e01, 100)
                    ),
                );
                t.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAmplifyConfigCase {
    pub name: *const i8,
    pub strategy: *const i8,
    pub params: *const i8,
    pub accepted: bool,
    /// substring of the error message
    pub expect: *const i8,
}

pub static CHECK_AMPLIFY_CONFIG_CASES: rt::Const<[CheckAmplifyConfigCase; 7]> = rt::Const::new([CheckAmplifyConfigCase { name: c"amplify: the default strategy is accepted".as_ptr(), strategy: c"flags".as_ptr(), params: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfigCase { name: c"amplify: none is accepted".as_ptr(), strategy: c"none".as_ptr(), params: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfigCase { name: c"amplify: rules are accepted".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"rules\": [{\"frames\": [\"Heap::\"], \"args\": \"--stress-compaction\"}], \"processes\": 3, \"min_hits\": 2}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfigCase { name: c"amplify: unknown strategy is an error".as_ptr(), strategy: c"magic".as_ptr(), params: c"{}".as_ptr(), accepted: false, expect: c"unknown amplify strategy".as_ptr() }, CheckAmplifyConfigCase { name: c"amplify: unknown param is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"retries\": 3}".as_ptr(), accepted: false, expect: c"unknown amplify param".as_ptr() }, CheckAmplifyConfigCase { name: c"amplify: min_hits above processes is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"processes\": 3, \"min_hits\": 4}".as_ptr(), accepted: false, expect: c"min_hits <= processes".as_ptr() }, CheckAmplifyConfigCase { name: c"amplify: a rule without args is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"rules\": [{\"frames\": [\"Heap::\"]}]}".as_ptr(), accepted: false, expect: c"needs \"frames\"".as_ptr() }]);

/// wrap_in_try on a real script (Redline's own prelude): the result parses, and
/// everything except a leading directive prologue is in one try statement.
pub unsafe fn check_wrap_in_try(checker: *mut Checker) {
    rt::object!(
        string,
        wrapped = wrap_in_try(&rt::scoped(string::with_t(default_prelude(), rt::zeroed!(allocator<i8>))).0)
    );
    rt::scoped!(ParseError, error = ParseError::new());
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = if string::empty(wrapped) { unique_ptr::<Tree, default_delete<Tree>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()) } else { Parser::parse_script(string::to_string_view(wrapped), &ParseOptions::new(), &raw mut error) });
    let mut statements: usize = 0;
    let mut last_is_try = false;
    if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>())
        && !Tree::root(tree.arrow()).is_null()
    {
        let range = &raw mut (*Tree::root(tree.arrow())).body;
        let mut begin = vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(range);
        let end = vector::<*mut Statement, allocator<*mut Statement>>::end_mut(range);
        while !eq_wrap_iter::<*mut Statement>(begin, end) {
            let s = *begin.deref() as *const Statement;
            let e = Node::as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(s as *const Node);
            if e.is_null() || !(*e).is_directive {
                statements = statements.wrapping_add(1);
            }
            __wrap_iter::<*mut *mut Statement>::inc(&raw mut begin);
        }
        last_is_try =
            !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const (*Tree::root(tree.arrow())).body)
                && !Node::as_mut::<TryStatement, { TryStatement::KIND as u8 }>(*vector::<
                    *mut Statement,
                    allocator<*mut Statement>,
                >::back_mut(
                    &raw mut (*Tree::root(tree.arrow())).body,
                ) as *mut Node)
                .is_null();
    }
    {
        rt::temp!(t, string);
        Checker::check(
            checker,
            c"amplify: WrapInTry puts the program into one try statement that parses".as_ptr(),
            statements == 1 && last_is_try,
            {
                if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                    add_str_copy(t.p(), c"does not parse: ".as_ptr(), &raw const error.message);
                } else {
                    string_printf(t.p(), c"%zu top-level statements".as_ptr(), rt::va!(statements));
                }
                t.live()
            },
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        Checker::check(
            checker,
            c"amplify: WrapInTry of an empty program is empty".as_ptr(),
            string::empty({
                wrap_in_try(t_2.p(), {
                    *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            }),
            {
                *t_3.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
        );
    }
}

pub unsafe fn check_tunables(checker: *mut Checker) {
    let registry = TunableRegistry::instance();
    TunableRegistry::reset(registry);
    rt::object!(vector<*const Tunable, allocator<*const Tunable>>, all = TunableRegistry::all(registry));
    {
        rt::temp!(t, string);
        Checker::check(
            checker,
            c"tunables: the registry is populated".as_ptr(),
            !vector::<*const Tunable, allocator<*const Tunable>>::empty(all),
            {
                string_printf(
                    t.p(),
                    c"%zu tunables declared".as_ptr(),
                    rt::va!(vector::<*const Tunable, allocator<*const Tunable>>::size(all)),
                );
                t.live()
            },
        );
    }
    if vector::<*const Tunable, allocator<*const Tunable>>::empty(all) {
        return;
    }
    let t = *vector::<*const Tunable, allocator<*const Tunable>>::front_mut(all);
    rt::scoped!(string, error = string::new());
    // A value inside the range is accepted and visible; the recorded
    // configuration lists it as non-default.
    let inside: f64 =
        if Tunable::min(t) == Tunable::max(t) { Tunable::min(t) } else { (Tunable::min(t) + Tunable::max(t)) / 2.0 };
    let mut ok = TunableRegistry::set(registry, Tunable::name(t), inside, &raw mut error) && Tunable::call(t) == inside;
    Checker::check(
        checker,
        c"tunables: a value in range is set".as_ptr(),
        ok,
        &rt::scoped(if string::empty(&raw const error) {
            string::with_t(Tunable::name(t), rt::zeroed!(allocator<i8>))
        } else {
            string::new_copy(&raw const error)
        })
        .0,
    );
    rt::object!(string, json = TunableRegistry::non_defaults_json(registry));
    {
        rt::temp!(t_2, string);
        Checker::check(
            checker,
            c"tunables: changed values appear in the recorded configuration".as_ptr(),
            inside == Tunable::default_value(t)
                || string::find(
                    json,
                    {
                        *t_2.p() = string::with_t(Tunable::name(t), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                ) != usize::MAX,
            json,
        );
    }
    TunableRegistry::reset(registry);
    Checker::check(
        checker,
        c"tunables: Reset restores the default".as_ptr(),
        Tunable::call(t) == Tunable::default_value(t),
        &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    ok = !TunableRegistry::set(registry, Tunable::name(t), Tunable::max(t) + 1.0, &raw mut error)
        && string::find_str(&raw const error, c"outside its range".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: a value outside the range is an error".as_ptr(), ok, &raw const error);
    ok = !TunableRegistry::set(registry, string_view::of(c"generators.NoSuchThing.chance"), 0.5, &raw mut error)
        && string::find_str(&raw const error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: an unknown name is an error".as_ptr(), ok, &raw const error);
    {
        rt::temp!(t_2, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_3, string);
        add(
            t_3.p(),
            {
                add_str_string(
                    t_4.p(),
                    {
                        *t_2.p() = string::with_t(Tunable::name(t), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    c"=".as_ptr(),
                );
                t_4.live()
            },
            {
                to_string_f64(t_5.p(), inside);
                t_5.live()
            },
        );
        ok = TunableRegistry::set_from_list(registry, string::to_string_view(t_3.live()), &raw mut error)
            && Tunable::call(t) == inside;
    }
    Checker::check(checker, c"tunables: --tunable=name=value parses".as_ptr(), ok, &raw const error);
    TunableRegistry::reset(registry);
    ok = !TunableRegistry::set_from_list(registry, string_view::of(c"nonsense"), &raw mut error)
        && string::find_str(&raw const error, c"NAME=VALUE".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: a malformed --tunable is an error".as_ptr(), ok, &raw const error);
    // Through the config loader.
    rt::scoped!(JsonValue, cfg = JsonValue::new());
    rt::object!(config = FuzzConfig::construct());
    rt::scoped!(string, parse = string::new());
    JsonValue::parse(
        string_view::of(c"{\"tunables\": {\"generators.NoSuchThing.chance\": 1}}"),
        &raw mut cfg,
        &raw mut parse,
    );
    ok = !FuzzConfig::load_json_for_test(&raw const cfg, config, &raw mut error)
        && string::find_str(&raw const error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: unknown name in the config file is an error".as_ptr(), ok, &raw const error);
    TunableRegistry::reset(registry);
}

/// The engine options that used to be constants, inline --config JSON, and
/// the full configuration dump: complete, loadable, identical after a round
/// trip.
pub unsafe fn check_config_dump(checker: *mut Checker) {
    TunableRegistry::reset(TunableRegistry::instance());
    rt::scoped!(string, error = string::new());
    // The engine knobs land in their fields.
    {
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::object!(config = FuzzConfig::construct());
        JsonValue::parse(string_view::of(c"{\"introspect_timeout_ms\": 5000, \"crash_reruns_stop_after\": 1,\n                \"stages\": {\"minimize\": {\"probe_timeout_factor\": 2, \"probe_timeout_extra_ms\": 10,\n                                        \"probe_timeout_min_ms\": 30, \"verify_attempts\": 5}}}"), &raw mut json, &raw mut error);
        let mut ok = FuzzConfig::load_json_for_test(&raw const json, config, &raw mut error)
            && (*config).introspect_timeout_ms == 5e03
            && (*config).crash_reruns_stop_after == 1
            && (*config).probe_timeout_factor == 2.0
            && (*config).probe_timeout_extra_ms == 1e01
            && (*config).probe_timeout_min_ms == 3e01
            && (*config).verify_attempts == 5;
        Checker::check(checker, c"config: engine options are read from the JSON".as_ptr(), ok, &raw const error);
    }
    // Inline JSON on the command line goes through the same reader.
    {
        let mut argv: [*const i8; 3] = [
            c"redline".as_ptr(),
            c"fuzz".as_ptr(),
            c"--config={\"stages\": {\"minimize\": {\"verify_attempts\": 7}}}".as_ptr(),
        ];
        rt::object!(flags = Flags::parse(3, &raw mut argv as *const *const i8, 2));
        rt::object!(config = FuzzConfig::construct());
        let mut ok =
            FuzzConfig::load(flags, config, &raw mut error, /* for_run= */ false) && (*config).verify_attempts == 7;
        Checker::check(checker, c"config: --config accepts inline JSON".as_ptr(), ok, &raw const error);
        let mut bad: [*const i8; 3] =
            [c"redline".as_ptr(), c"fuzz".as_ptr(), c"--config={\"stages\": nonsense}".as_ptr()];
        {
            rt::temp!(t, Flags);
            Flags::parse(t.p(), 3, &raw mut bad as *const *const i8, 2);
            Flags::assign_move(flags, t.live());
        }
        ok = !FuzzConfig::load(flags, config, &raw mut error, /* for_run= */ false)
            && string::find_str(&raw const error, c"--config:".as_ptr(), 0) != usize::MAX;
        Checker::check(
            checker,
            c"config: malformed inline JSON is an error naming --config".as_ptr(),
            ok,
            &raw const error,
        );
    }
    // The full dump: every tunable and every weight, and it round-trips.
    {
        string::clear(&raw mut error);
        rt::object!(config = FuzzConfig::construct());
        rt::object!(string, dump = FuzzConfig::to_json(config, FuzzConfigDetail::Full));
        rt::scoped!(JsonValue, json = JsonValue::new());
        let mut ok = JsonValue::parse(string::to_string_view(dump), &raw mut json, &raw mut error);
        let tunables: usize = if ok {
            VectorStringPairJsonValue::size(JsonValue::as_object(JsonValue::get(
                &raw const json,
                string_view::of(c"tunables"),
            )))
        } else {
            0
        };
        let weights: usize = if ok {
            VectorStringPairJsonValue::size(JsonValue::as_object(JsonValue::get(
                JsonValue::get(
                    JsonValue::get(
                        JsonValue::get(&raw const json, string_view::of(c"selection")),
                        string_view::of(c"mutators"),
                    ),
                    string_view::of(c"params"),
                ),
                string_view::of(c"weights"),
            )))
        } else {
            0
        };
        {
            rt::temp!(t, unique_ptr<MutatorSet, default_delete<MutatorSet>>);
            ok = ok
                && tunables == TunableRegistry::size(TunableRegistry::instance())
                && weights
                    == vector::<*mut Mutator, allocator<*mut Mutator>>::size(MutatorSet::candidates(
                        (*{
                            *t.p() = MutatorSet::create_default();
                            t.live()
                        })
                        .arrow(),
                    ))
                && JsonValue::has(&raw const json, string_view::of(c"introspect_timeout_ms"))
                && JsonValue::has(
                    JsonValue::get(
                        JsonValue::get(&raw const json, string_view::of(c"stages")),
                        string_view::of(c"minimize"),
                    ),
                    string_view::of(c"verify_attempts"),
                );
        }
        {
            rt::temp!(t, string);
            Checker::check(
                checker,
                c"config: the full dump lists every tunable and every mutator weight".as_ptr(),
                ok,
                {
                    string_printf(t.p(), c"%zu tunables, %zu weights".as_ptr(), rt::va!(tunables, weights));
                    t.live()
                },
            );
        }
        rt::object!(again = FuzzConfig::construct());
        {
            rt::temp!(t, string);
            ok = FuzzConfig::load_json_for_test(&raw const json, again, &raw mut error)
                && eq(
                    {
                        FuzzConfig::to_json(t.p(), again, FuzzConfigDetail::Full);
                        t.live()
                    },
                    dump,
                );
        }
        Checker::check(
            checker,
            c"config: the full dump loads back to an identical configuration".as_ptr(),
            ok,
            &raw const error,
        );
        // The compact form only lists what differs from the defaults.
        rt::scoped!(JsonValue, compact = JsonValue::new());
        {
            rt::temp!(t, string);
            FuzzConfig::to_json(t.p(), config, FuzzConfigDetail::Compact);
            ok = JsonValue::parse(string::to_string_view(t.live()), &raw mut compact, &raw mut error)
                && VectorStringPairJsonValue::empty(JsonValue::as_object(JsonValue::get(
                    &raw const compact,
                    string_view::of(c"tunables"),
                )));
        }
        Checker::check(
            checker,
            c"config: the compact form lists no tunable when all are at their default".as_ptr(),
            ok,
            &raw const error,
        );
        // The pretty form is the same JSON.
        rt::scoped!(JsonValue, pretty = JsonValue::new());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            json_pretty(t.p(), string::to_string_view(dump), 2);
            ok = JsonValue::parse(string::to_string_view(t.live()), &raw mut pretty, &raw mut error)
                && eq(
                    {
                        JsonValue::to_string(t_2.p(), &raw const pretty);
                        t_2.live()
                    },
                    {
                        JsonValue::to_string(t_3.p(), &raw const json);
                        t_3.live()
                    },
                );
        }
        Checker::check(checker, c"json: the pretty form parses to the same value".as_ptr(), ok, &raw const error);
    }
    {
        // Event logs must stay valid UTF-8: UTF-8 is kept, other bytes
        // (a lone surrogate from a string literal) become U+FFFD.
        rt::object!(string, quoted = json_quote(string_view::of(c"aé€😀|\xed\xa0\x80|\xff|\xc3")));
        rt::scoped!(
            string,
            expect =
                string::with_s(c"\"aé€😀|\\ufffd\\ufffd\\ufffd|\\ufffd|\\ufffd\"".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        Checker::check(
            checker,
            c"json: strings are quoted as valid UTF-8".as_ptr(),
            eq(quoted, &raw const expect),
            quoted,
        );
    }
    TunableRegistry::reset(TunableRegistry::instance());
}

/// A --config flag with the two d8 keys, for the checks of the d8 flags.
pub static D8_ARGS_CONFIG: rt::Const<*const i8> =
    rt::Const::new(c"--config={\"d8_args\": [\"--file-a\"], \"d8_extra_args\": [\"--extra-a\"]}".as_ptr());

/// Loads the configuration of `redline fuzz ARGS` and returns its d8 flags,
/// with a space between two flags. If the configuration is not correct, it
/// returns the error.
pub unsafe fn loaded_d8_args(ret: *mut string, args: initializer_list<string>) {
    rt::scoped!(
        vector<*const i8, allocator<*const i8>>,
        argv = vector::<*const i8, allocator<*const i8>>::from_initializer_list(initializer_list::<*const i8>::of(&[
            c"redline".as_ptr(),
            c"fuzz".as_ptr()
        ]))
    );
    for arg in rt::each(args.begin(), args.end()) {
        vector::<*const i8, allocator<*const i8>>::push_back_move(&raw mut argv, string::c_str(arg));
    }
    rt::object!(
        flags = Flags::parse(
            vector::<*const i8, allocator<*const i8>>::size(&raw const argv) as i32,
            vector::<*const i8, allocator<*const i8>>::data_mut(&raw mut argv),
            2
        )
    );
    rt::object!(config = FuzzConfig::construct());
    rt::scoped!(string, error = string::new());
    if !FuzzConfig::load(flags, config, &raw mut error, /* for_run= */ false) {
        add_str_copy(ret, c"error: ".as_ptr(), &raw const error);
        return;
    }
    *ret = string::new();
    let _joined = rt::guard(ret);
    for arg in rt::each(
        vector::<string, allocator<string>>::begin_mut(&raw mut (*config).target.args).__i,
        vector::<string, allocator<string>>::end_mut(&raw mut (*config).target.args).__i,
    ) {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), if string::empty(ret) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() }, arg);
            string::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_joined);
}

/// The flag --d8-args replaces the d8_args key of the configuration. The
/// d8_extra_args key of the configuration stays after the flags of --d8-args.
pub unsafe fn check_d8_arg_layers(checker: *mut Checker) {
    rt::object!(
        string,
        got = loaded_d8_args(initializer_list::<string>::of(
            &rt::scoped([
                string::with_s(*D8_ARGS_CONFIG.p(), rt::zeroed!(allocator<i8>)),
                string::with_s(c"--d8-args=--base-a --base-b".as_ptr(), rt::zeroed!(allocator<i8>)),
                string::with_s(c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator<i8>))
            ])
            .0
        ))
    );
    Checker::check(
        checker,
        c"config: --d8-args keeps the d8_extra_args of --config".as_ptr(),
        eq_str(got, c"--base-a --base-b --extra-a --extra-b".as_ptr()),
        got,
    );
    TunableRegistry::reset(TunableRegistry::instance());
}

/// The "init" and "accept" blocks and stages.minimize.reducers: values land
/// in their fields, mistakes are reported.
pub unsafe fn check_strategy_blocks(checker: *mut Checker) {
    let load = |ret: *mut string, text: *const string, config: *mut FuzzConfig| {
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::scoped!(string, error = string::new());
        if !JsonValue::parse(string::to_string_view(text), &raw mut json, &raw mut error) {
            add_str_copy(ret, c"test bug, invalid JSON: ".as_ptr(), &raw const error);
            return;
        }
        if !FuzzConfig::load_json_for_test(&raw const json, config, &raw mut error) {
            *ret = string::new_move(&raw mut error);
            return;
        }
        *ret = if FuzzConfig::validate_reducers(&raw const (*config).minimizer_reducers, &raw mut error) {
            string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
        } else {
            string::new_copy(&raw const error)
        };
    };
    {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(&raw mut error, &rt::scoped(string::with_s(c"{\"init\": {\"strategy\": \"import\", \"params\": {\"paths\": [\"a.js\", \"dir\"], \"root\": \"/r\", \"keep\": \"all\"}},\n                \"accept\": {\"strategy\": \"new-edges\"},\n                \"stages\": {\"minimize\": {\"reducers\": [\"truncate\", \"statements\"]}}}".as_ptr(), rt::zeroed!(allocator<i8>))).0, config);
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t, [string; 2]);
            rt::temp!(t_2, vector<string, allocator<string>>);
            rt::temp!(t_3, [string; 2]);
            rt::temp!(t_4, vector<string, allocator<string>>);
            string::empty(&raw const error)
                && crate::src::copies::lib::vector::eq(&raw const (*config).imports, {
                    *t.p() = [
                        string::with_s(c"a.js".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"dir".as_ptr(), rt::zeroed!(allocator<i8>)),
                    ];
                    *t_2.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(t.live()),
                    );
                    t_2.live()
                })
                && eq_str(&raw const (*config).import_root, c"/r".as_ptr())
                && (*config).import_all
                && crate::src::copies::lib::vector::eq(&raw const (*config).minimizer_reducers, {
                    *t_3.p() = [
                        string::with_s(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"statements".as_ptr(), rt::zeroed!(allocator<i8>)),
                    ];
                    *t_4.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(t_3.live()),
                    );
                    t_4.live()
                })
        };
        Checker::check(checker, c"init, accept, reducers: the blocks set their fields".as_ptr(), ok, &raw const error);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            load(
                t_2.p(),
                {
                    *t.p() = string::with_s(
                        c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"programs\": 5}}}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                config,
            );
            string::assign_move(&raw mut error, t_2.live());
        }
        ok = string::empty(&raw const error)
            && vector::<string, allocator<string>>::empty(&raw const (*config).imports)
            && (*config).initial_programs == 5;
        Checker::check(
            checker,
            c"init: generate clears the imports and sets the program count".as_ptr(),
            ok,
            &raw const error,
        );
    }
    for c in rt::each_in(CHECK_STRATEGY_BLOCKS_CASES.p()) {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(&raw mut error, &rt::scoped(string::with_s((*c).json, rt::zeroed!(allocator<i8>))).0, config);
        let _error = rt::guard(&raw mut error);
        Checker::check(
            checker,
            (*c).name,
            !string::empty(&raw const error) && string::find_str(&raw const error, (*c).expect, 0) != usize::MAX,
            &raw const error,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStrategyBlocksCase {
    pub name: *const i8,
    pub json: *const i8,
    pub expect: *const i8,
}

pub static CHECK_STRATEGY_BLOCKS_CASES: rt::Const<[CheckStrategyBlocksCase; 5]> = rt::Const::new([
    CheckStrategyBlocksCase {
        name: c"init: unknown strategy is an error".as_ptr(),
        json: c"{\"init\": {\"strategy\": \"resume\"}}".as_ptr(),
        expect: c"unknown init strategy".as_ptr(),
    },
    CheckStrategyBlocksCase {
        name: c"init: unknown parameter is an error".as_ptr(),
        json: c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"paths\": []}}}".as_ptr(),
        expect: c"unknown parameter \"paths\"".as_ptr(),
    },
    CheckStrategyBlocksCase {
        name: c"init: bad keep value is an error".as_ptr(),
        json: c"{\"init\": {\"strategy\": \"import\", \"params\": {\"keep\": \"some\"}}}".as_ptr(),
        expect: c"keep must be".as_ptr(),
    },
    CheckStrategyBlocksCase {
        name: c"accept: unknown criterion is an error".as_ptr(),
        json: c"{\"accept\": {\"strategy\": \"rarity\"}}".as_ptr(),
        expect: c"unknown accept strategy".as_ptr(),
    },
    CheckStrategyBlocksCase {
        name: c"minimize: unknown reducer is an error".as_ptr(),
        json: c"{\"stages\": {\"minimize\": {\"reducers\": [\"statements\", \"shrink\"]}}}".as_ptr(),
        expect: c"unknown reducer \"shrink\"".as_ptr(),
    },
]);

// --- FAST node kinds --------------------------------------------------------

/// Samples per generator for the node-kind check. Fixed seeds: the result
/// only changes when a generator changes.
pub const KIND_SAMPLES: i32 = 40;

/// The node kinds that no generator produces, with the reason. A kind that
/// a generator starts to produce must leave this list (the check says so).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UngeneratedKind {
    pub kind: *const i8,
    pub reason: *const i8,
}

pub static UNGENERATED_KINDS: rt::Const<[UngeneratedKind; 4]> = rt::Const::new([
    UngeneratedKind {
        kind: c"Program".as_ptr(),
        reason: c"the root of every tree, never inside generated code".as_ptr(),
    },
    UngeneratedKind { kind: c"EmptyStatement".as_ptr(), reason: c"`;` has no behaviour to test".as_ptr() },
    UngeneratedKind {
        kind: c"DebuggerStatement".as_ptr(),
        reason: c"`debugger;` does nothing without an attached debugger, and d8 runs without one".as_ptr(),
    },
    UngeneratedKind {
        kind: c"ImportExpression".as_ptr(),
        reason: c"import() loads module files, and a fuzzed program is one script without modules".as_ptr(),
    },
]);

/// Which node kinds appear in the code of any generator.
pub unsafe fn generated_kinds(ret: *mut VectorBool) {
    rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
    let env = Environment::default();
    rt::scoped!(
        shared_ptr<Program>,
        program = parse_or_die(
            &rt::scoped(string::with_s(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"selftest".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    VectorBool::construct_with_x(ret, NUM_NODE_KINDS as usize, &false);
    let _seen = rt::guard(ret);
    let range = GeneratorSet::candidates(generators.arrow());
    for g in rt::values(
        vector::<*mut Generator, allocator<*mut Generator>>::begin(range).__i,
        vector::<*mut Generator, allocator<*mut Generator>>::end(range).__i,
    ) {
        for i in 0..KIND_SAMPLES {
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                out = vector::<*mut Statement, allocator<*mut Statement>>::new()
            );
            // The statements live in the tree's arena: keep the tree.
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = generate_sample(g, i, program.deref(), generators.deref(), env, &raw mut out));
            if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                continue;
            }
            for statement in rt::values(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut out).__i,
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut out).__i,
            ) {
                walk(statement as *mut Node, move |node: *mut Node| -> bool {
                    __bit_reference::<VectorBool>::assign(&mut VectorBool::index_mut(ret, (*node).kind as usize), true);
                    true
                });
            }
        }
    }
    core::mem::forget(_seen);
}

pub unsafe fn check_edge_cases(checker: *mut Checker) {
    // Lexer & Parser edge cases: invalid UTF-8, invalid numeric literals,
    // `for (await using of ...)` disambiguation, and deep expression chains.
    {
        let opts = ParseOptions::new();
        rt::scoped!(ParseError, err = ParseError::new());
        let rejected_overlong: bool = {
            rt::temp!(t, unique_ptr<Tree, default_delete<Tree>>);
            rt::temp!(t_2, unique_ptr<Tree, default_delete<Tree>>);
            *t.p() = Parser::parse_script(string_view::of(c"let \xc0\xaf = 1;"), &raw const opts, &raw mut err);
            eq_unique_ptr::<Tree, default_delete<Tree>>(*t.live(), std::ptr::null_mut::<rt::c_void>())
                && eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_2.p() = Parser::parse_script(
                            string_view::of(c"let \xf4\x90\x80\x80 = 1;"),
                            &raw const opts,
                            &raw mut err,
                        );
                        t_2.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
        };
        Checker::check(
            checker,
            c"lexer: overlong and out-of-range UTF-8 sequences are rejected".as_ptr(),
            rejected_overlong,
            &raw const err.message,
        );
        let bad_numbers: [*const i8; 7] = [
            c"let x = 0_1;".as_ptr(),
            c"let x = 07_7;".as_ptr(),
            c"let x = 0x1g;".as_ptr(),
            c"let x = 0b12;".as_ptr(),
            c"let x = 0o78;".as_ptr(),
            c"let x = 1n2;".as_ptr(),
            c"let x = 08a;".as_ptr(),
        ];
        let mut all_bad_rejected = true;
        for src in rt::values_in(&raw const bad_numbers) {
            if !eq_unique_ptr::<Tree, default_delete<Tree>>(
                rt::scoped(Parser::parse_script(string_view::from_s(src), &raw const opts, &raw mut err)).0,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                all_bad_rejected = false;
                break;
            }
        }
        Checker::check(
            checker,
            c"lexer: invalid numeric separators and trailing identifier chars are rejected".as_ptr(),
            all_bad_rejected,
            &raw const err.message,
        );
        let for_await_using_ok: bool = {
            rt::temp!(t, unique_ptr<Tree, default_delete<Tree>>);
            rt::temp!(t_2, unique_ptr<Tree, default_delete<Tree>>);
            rt::temp!(t_3, unique_ptr<Tree, default_delete<Tree>>);
            rt::temp!(t_4, unique_ptr<Tree, default_delete<Tree>>);
            *t.p() = Parser::parse_script(
                string_view::of(c"async function f(x) { for await (using of x) {} }"),
                &raw const opts,
                &raw mut err,
            );
            !eq_unique_ptr::<Tree, default_delete<Tree>>(*t.live(), std::ptr::null_mut::<rt::c_void>())
                && !eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_2.p() = Parser::parse_script(
                            string_view::of(c"async function f(x) { for (await using y of x) {} }"),
                            &raw const opts,
                            &raw mut err,
                        );
                        t_2.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_3.p() = Parser::parse_script(
                            string_view::of(c"async function f(x) { for (await using of of x) {} }"),
                            &raw const opts,
                            &raw mut err,
                        );
                        t_3.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_4.p() = Parser::parse_script(
                            string_view::of(c"for (using \\u006ff of []) {}"),
                            &raw const opts,
                            &raw mut err,
                        );
                        t_4.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
        };
        Checker::check(
            checker,
            c"parser: for-await with 'using' identifier vs declaration".as_ptr(),
            for_await_using_ok,
            &raw const err.message,
        );
        rt::scoped!(string, deep = string::with_s(c"let x = 0".as_ptr(), rt::zeroed!(allocator<i8>)));
        for _ in 0..1300i32 {
            string::add_assign_2(&raw mut deep, c" + 1".as_ptr());
        }
        string::add_assign_2(&raw mut deep, c";".as_ptr());
        let deep_rejected: bool = {
            rt::temp!(t, unique_ptr<Tree, default_delete<Tree>>);
            *t.p() = Parser::parse_script(string::to_string_view(&raw const deep), &raw const opts, &raw mut err);
            eq_unique_ptr::<Tree, default_delete<Tree>>(*t.live(), std::ptr::null_mut::<rt::c_void>())
                && string::find_str(&raw const err.message, c"nesting".as_ptr(), 0) != usize::MAX
        };
        Checker::check(
            checker,
            c"parser: excessive binary expression nesting is rejected".as_ptr(),
            deep_rejected,
            &raw const err.message,
        );
    }
    // JSON and Random edge cases.
    {
        rt::scoped!(JsonValue, val = JsonValue::new());
        rt::scoped!(string, err = string::new());
        let surrogate_not_swallowed =
            JsonValue::parse(string_view::of(c"\"\\uD800\\u0041\""), &raw mut val, &raw mut err)
                && string::size(JsonValue::as_string(&raw const val)) == 4
                && *string::back(JsonValue::as_string(&raw const val)) as u8 == b'A';
        rt::scoped!(JsonValue, pos_huge = JsonValue::new());
        rt::scoped!(JsonValue, neg_huge = JsonValue::new());
        let clamp_ok = JsonValue::parse(string_view::of(c"1e100"), &raw mut pos_huge, &raw mut err)
            && JsonValue::as_int(&raw const pos_huge) == isize::MAX
            && JsonValue::parse(string_view::of(c"-1e100"), &raw mut neg_huge, &raw mut err)
            && JsonValue::as_int(&raw const neg_huge) == isize::MIN;
        Checker::check(
            checker,
            c"json: non-surrogate \\u after high surrogate and out-of-range as_int()".as_ptr(),
            surrogate_not_swallowed && clamp_ok,
            &raw const err,
        );
        let mut rng = Random::new(42);
        Random::range(&raw mut rng, -isize::MAX - 1, isize::MAX);
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::<f64>::of(&[1.0, 0.0])));
        let mut weighted_ok = true;
        for _ in 0..32i32 {
            if Random::weighted(&raw mut rng, &raw const weights) != 0 {
                weighted_ok = false;
            }
        }
        Checker::check(
            checker,
            c"random: full int64 Range and trailing zero weight in Weighted".as_ptr(),
            weighted_ok,
            &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    // CodeGen recursion cap under adversarial tunable settings.
    {
        let reg = TunableRegistry::instance();
        rt::scoped!(string, err = string::new());
        let set_ok = TunableRegistry::set(reg, string_view::of(c"codegen.argument.reuse_chance"), 0.0, &raw mut err)
            && TunableRegistry::set(reg, string_view::of(c"codegen.value.variable_chance"), 0.0, &raw mut err)
            && TunableRegistry::set(reg, string_view::of(c"codegen.argument.optional_stop_chance"), 0.0, &raw mut err)
            && TunableRegistry::set(reg, string_view::of(c"codegen.expression.max_depth"), 16.0, &raw mut err)
            && TunableRegistry::set(reg, string_view::of(c"codegen.argument.max_depth"), 16.0, &raw mut err)
            && TunableRegistry::set(reg, string_view::of(c"codegen.max_expr_depth"), 10.0, &raw mut err);
        rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
        let env = Environment::default();
        let mut rng = Random::new(12345);
        let mut depth_ok = set_ok;
        let mut i: i32 = 0;
        while i < 300 && depth_ok {
            {
                rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = make_unique::<Tree, unique_ptr<Tree, default_delete<Tree>>>(Tree::new()));
                Tree::set_root(tree.arrow(), Tree::make_2::<ast::Program>(tree.arrow(), -1, -1));
                rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
                rt::object!(ctx = GenContext::construct(builder, generators.deref(), env));
                let mut cg = CodeGen::new(ctx);
                let e1 = CodeGen::expression(&raw mut cg, 0);
                let e2 = CodeGen::builtin_call(&raw mut cg);
                let e3 = CodeGen::construct(&raw mut cg, JsType::Unknown);
                if (*ctx).expr_depth != 0 || e1.is_null() || e2.is_null() || e3.is_null() {
                    depth_ok = false;
                    break;
                }
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut (*Tree::root(tree.arrow())).body,
                    CodeGen::stmt(&raw mut cg, e1),
                );
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut (*Tree::root(tree.arrow())).body,
                    CodeGen::stmt(&raw mut cg, e2),
                );
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut (*Tree::root(tree.arrow())).body,
                    CodeGen::stmt(&raw mut cg, e3),
                );
                rt::scoped!(ParseError, parse_err = ParseError::new());
                if {
                    let mut t = rt::room!(PrintOptions);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, unique_ptr<Tree, default_delete<Tree>>);
                    print(t_2.p(), Tree::root(tree.arrow()) as *const Node, {
                        t = PrintOptions::new();
                        &raw const t
                    });
                    *t_3.p() = Parser::parse_script(
                        string::to_string_view(t_2.live()),
                        &ParseOptions::new(),
                        &raw mut parse_err,
                    );
                    eq_unique_ptr::<Tree, default_delete<Tree>>(*t_3.live(), std::ptr::null_mut::<rt::c_void>())
                } {
                    string::assign_str_str_2(&raw mut err, &raw const parse_err.message);
                    depth_ok = false;
                }
            }
            i += 1;
        }
        TunableRegistry::reset(reg);
        Checker::check(
            checker,
            c"codegen: expression recursion depth stays bounded".as_ptr(),
            depth_ok,
            &raw const err,
        );
    }
}

/// Offline checks (no target needed) of the four selection points: which
/// corpus program is mutated next, which partner Splice/Combine get, which
/// mutator is applied, and which generators CodeGen inserts.
///
/// Every check drives the real selection code with a fixed seed and writes
/// what was picked, one line per pick, into a text trace. The trace is
/// compared with the file of the same name in `testdata_dir/selection/`.
/// Those golden files were recorded before the selection code was moved
/// behind the strategy interface, so a passing check proves that the default
/// strategies pick exactly what the old code picked, draw for draw.
///
/// With `write_golden` the traces are written instead of compared (only for
/// deliberate behaviour changes; say so in the CL description).
pub unsafe fn run_selection_checks(checker: *mut Checker, testdata_dir: *const string, write_golden: bool) {
    // Defaults everywhere before the traces are compared.
    TunableRegistry::reset(TunableRegistry::instance());
    check_config_errors(checker);
    check_stage_config(checker);
    check_strategy_blocks(checker);
    let mut dir = rt::room!(string);
    add_copy_copy_str(&raw mut dir, testdata_dir, c"/selection".as_ptr());
    let _dir = rt::guard(&raw mut dir);
    rt::scoped!(string, error = string::new());
    if write_golden && !make_directories(&raw const dir, &raw mut error) {
        Checker::check(checker, c"selection: create golden directory".as_ptr(), false, &raw const error);
        return;
    }
    rt::scoped!(unique_ptr<MutatorSet, default_delete<MutatorSet>>, mutators = MutatorSet::create_default());
    rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
    let env = Environment::default();
    {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        *t.p() =
            string::with_s(c"selection: mutator picks match the golden trace".as_ptr(), rt::zeroed!(allocator<i8>));
        compare_or_write(
            checker,
            t.live(),
            {
                add_copy_copy_str(t_3.p(), &raw const dir, c"/mutators.trace".as_ptr());
                t_3.live()
            },
            {
                trace_mutator_picks(t_2.p(), mutators.deref());
                t_2.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        *t.p() =
            string::with_s(c"selection: generator picks match the golden trace".as_ptr(), rt::zeroed!(allocator<i8>));
        compare_or_write(
            checker,
            t.live(),
            {
                add_copy_copy_str(t_2.p(), &raw const dir, c"/generators.trace".as_ptr());
                t_2.live()
            },
            {
                trace_generator_picks(t_3.p(), generators.deref(), env);
                t_3.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        *t.p() = string::with_s(
            c"selection: CodeGen insertions match the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_copy_copy_str(t_2.p(), &raw const dir, c"/codegen.trace".as_ptr());
                t_2.live()
            },
            {
                trace_code_gen(t_3.p(), mutators.deref(), generators.deref(), env);
                t_3.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        *t.p() = string::with_s(
            c"components: every generator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_copy_copy_str(t_2.p(), &raw const dir, c"/generator_outputs.trace".as_ptr());
                t_2.live()
            },
            {
                trace_generator_outputs(t_3.p(), generators.deref(), env);
                t_3.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        *t.p() = string::with_s(
            c"components: every mutator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_copy_copy_str(t_2.p(), &raw const dir, c"/mutator_outputs.trace".as_ptr());
                t_2.live()
            },
            {
                trace_mutator_outputs(t_3.p(), mutators.deref(), generators.deref(), env);
                t_3.live()
            },
            write_golden,
        );
    }
    {
        let mut t = rt::room!([*const i8; 4]);
        *(&raw mut t as *mut *const i8) = c"uniform".as_ptr();
        *(&raw mut t as *mut *const i8).add(1) = c"recency".as_ptr();
        *(&raw mut t as *mut *const i8).add(2) = c"tournament".as_ptr();
        *(&raw mut t as *mut *const i8).add(3) = c"productive".as_ptr();
        let range = initializer_list::<*const i8>::of(&raw mut t);
        for at_1 in rt::each(range.begin(), range.end()) {
            rt::scoped!(string, name = string::with_s(*at_1, rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, check = string::with_s(c"selection: scheduler '".as_ptr(), rt::zeroed!(allocator<i8>)));
            string::add_assign(&raw mut check, &raw const name);
            string::add_assign_2(&raw mut check, c"' picks match the golden trace".as_ptr());
            rt::scoped!(string, path = string::new_copy(&raw const dir));
            string::add_assign_2(&raw mut path, c"/scheduler_".as_ptr());
            string::add_assign(&raw mut path, &raw const name);
            string::add_assign_2(&raw mut path, c".trace".as_ptr());
            {
                rt::temp!(t_2, string);
                trace_scheduler(t_2.p(), &raw const name);
                compare_or_write(checker, &raw const check, &raw const path, t_2.live(), write_golden);
            }
        }
    }
    check_tunables(checker);
    check_config_dump(checker);
    check_d8_arg_layers(checker);
    check_adaptive_window(checker);
    check_amplify_config(checker);
    check_wrap_in_try(checker);
    check_edge_cases(checker);
}

/// Offline: every FAST node kind comes out of at least one generator, except
/// the kinds on a short list with a reason each (DESIGN.md 9). A new node
/// kind fails this check until a generator produces it or it is listed.
pub unsafe fn run_node_kind_checks(checker: *mut Checker) {
    TunableRegistry::reset(TunableRegistry::instance());
    rt::object!(VectorBool, seen = generated_kinds());
    rt::scoped!(vector<string, allocator<string>>, missing = vector::<string, allocator<string>>::new());
    rt::scoped!(vector<string, allocator<string>>, stale = vector::<string, allocator<string>>::new());
    for i in 0..NUM_NODE_KINDS {
        let mut name = node_kind_name(NodeKind::from_raw(i as u8));
        let listed = any_of_ungenerated_kind(
            begin_const::<UngeneratedKind, 4>(UNGENERATED_KINDS.p()),
            end_const::<UngeneratedKind, 4>(UNGENERATED_KINDS.p()),
            {
                let name = &raw const name;
                move |k: UngeneratedKind| {
                    eq_str(&rt::scoped(string::with_s(k.kind, rt::zeroed!(allocator<i8>))).0, *name)
                }
            },
        );
        if !VectorBool::index(seen, i as usize) && !listed {
            vector::<string, allocator<string>>::emplace_back_str(&raw mut missing, &raw mut name);
        }
        if VectorBool::index(seen, i as usize) && listed {
            vector::<string, allocator<string>>::emplace_back_str(&raw mut stale, &raw mut name);
        }
    }
    let join = |ret: *mut string, names: *const vector<string, allocator<string>>| {
        *ret = string::new();
        let _out = rt::guard(ret);
        for name in rt::each(
            vector::<string, allocator<string>>::begin(names).__i,
            vector::<string, allocator<string>>::end(names).__i,
        ) {
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), if string::empty(ret) { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }, name);
                string::add_assign(ret, t.live());
            }
        }
        core::mem::forget(_out);
    };
    {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        Checker::check(
            checker,
            c"node kinds: every FAST node kind comes out of a generator".as_ptr(),
            vector::<string, allocator<string>>::empty(&raw const missing),
            {
                if vector::<string, allocator<string>>::empty(&raw const missing) {
                    string_printf(t_2.p(), c"%d kinds".as_ptr(), rt::va!(NUM_NODE_KINDS));
                } else {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str(t_3.p(), c"no generator produces ".as_ptr(), {
                                join(t.p(), &raw const missing);
                                t.live()
                            });
                            t_3.live()
                        },
                        c" (add a generator, or list the kind in kUngeneratedKinds with a reason)".as_ptr(),
                    );
                }
                t_2.live()
            },
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        Checker::check(
            checker,
            c"node kinds: the list of ungenerated kinds is up to date".as_ptr(),
            vector::<string, allocator<string>>::empty(&raw const stale),
            {
                if vector::<string, allocator<string>>::empty(&raw const stale) {
                    *t_3.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    add_str_string(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"generators now produce ".as_ptr(), {
                                join(t.p(), &raw const stale);
                                t.live()
                            });
                            t_2.live()
                        },
                        c": remove them from kUngeneratedKinds".as_ptr(),
                    );
                }
                t_3.live()
            },
        );
    }
}

/// Offline: every preset in experimental/redline/presets loads and names only
/// existing strategies, mutators and generators. Skipped if the directory is not
/// found.
pub unsafe fn run_preset_checks(checker: *mut Checker) {
    rt::object!(
        string,
        dir = redline_data_dir(&rt::scoped(string::with_s(c"presets".as_ptr(), rt::zeroed!(allocator<i8>))).0)
    );
    Checker::check(checker, c"presets: locate experimental/redline/presets".as_ptr(), !string::empty(dir), dir);
    if string::empty(dir) {
        return;
    }
    rt::object!(vector<string, allocator<string>>, files = list_files(dir, &rt::scoped(string::with_s(c".json".as_ptr(), rt::zeroed!(allocator<i8>))).0));
    Checker::check(
        checker,
        c"presets: the directory has presets".as_ptr(),
        !vector::<string, allocator<string>>::empty(files),
        dir,
    );
    for path in rt::each(
        vector::<string, allocator<string>>::begin_mut(files).__i,
        vector::<string, allocator<string>>::end_mut(files).__i,
    ) {
        // The same path as `redline fuzz --preset=FILE`: the preset, then
        // the validation that every configuration goes through.
        let mut arg = rt::room!(string);
        add_str_copy(&raw mut arg, c"--preset=".as_ptr(), path);
        let _arg = rt::guard(&raw mut arg);
        let mut argv: [*const i8; 3] = [c"redline".as_ptr(), c"fuzz".as_ptr(), string::c_str(&raw const arg)];
        rt::object!(flags = Flags::parse(3, &raw mut argv as *const *const i8, 2));
        rt::object!(config = FuzzConfig::construct());
        rt::scoped!(string, error = string::new());
        let ok = FuzzConfig::load(flags, config, &raw mut error, /* for_run= */ false);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_str_string(
                t_3.p(),
                {
                    add_str(t_2.p(), c"presets: ".as_ptr(), {
                        base_name(t.p(), path);
                        t.live()
                    });
                    t_2.live()
                },
                c" loads".as_ptr(),
            );
            Checker::check(checker, string::c_str(t_3.live()), ok, &raw const error);
        }
        // The flag --d8-args keeps the d8_extra_args of the preset. A d8_args
        // key in --config removes them.
        rt::scoped!(string, text = string::new());
        rt::scoped!(JsonValue, json = JsonValue::new());
        if !ok
            || !read_file_to_string(path, &raw mut text, &raw mut error)
            || !JsonValue::parse(string::to_string_view(&raw const text), &raw mut json, &raw mut error)
            || !JsonValue::is_array(JsonValue::get(&raw const json, string_view::of(c"d8_extra_args")))
            || vector::<JsonValue, allocator<JsonValue>>::empty(JsonValue::as_array(JsonValue::get(
                &raw const json,
                string_view::of(c"d8_extra_args"),
            )))
        {
            continue;
        }
        rt::scoped!(string, preset_flags = string::new());
        let range = JsonValue::as_array(JsonValue::get(&raw const json, string_view::of(c"d8_extra_args")));
        for flag in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
        ) {
            if JsonValue::is_string(flag) {
                {
                    rt::temp!(t, string);
                    add_str_copy(t.p(), c" ".as_ptr(), JsonValue::as_string(flag));
                    string::add_assign(&raw mut preset_flags, t.live());
                }
            }
        }
        rt::object!(
            string,
            got = loaded_d8_args(initializer_list::<string>::of(
                &rt::scoped([
                    string::new_copy(&raw const arg),
                    string::with_s(c"--d8-args=--base-a".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator<i8>))
                ])
                .0
            ))
        );
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            add_str(t_2.p(), c"presets: --d8-args keeps the d8_extra_args of ".as_ptr(), {
                base_name(t.p(), path);
                t.live()
            });
            Checker::check(
                checker,
                string::c_str(t_2.live()),
                eq(got, {
                    add_str_string(
                        t_4.p(),
                        {
                            add_str_copy(t_3.p(), c"--base-a".as_ptr(), &raw const preset_flags);
                            t_3.live()
                        },
                        c" --extra-b".as_ptr(),
                    );
                    t_4.live()
                }),
                got,
            );
        }
        {
            rt::temp!(t, [string; 4]);
            rt::temp!(t_2, string);
            loaded_d8_args(
                t_2.p(),
                initializer_list::<string>::of({
                    *t.p() = [
                        string::new_copy(&raw const arg),
                        string::with_s(*D8_ARGS_CONFIG.p(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"--d8-args=--base-a".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator<i8>)),
                    ];
                    t.live()
                }),
            );
            string::assign_move(got, t_2.live());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"presets: a d8_args key removes the d8_extra_args of ".as_ptr(), {
                base_name(t.p(), path);
                t.live()
            });
            Checker::check(
                checker,
                string::c_str(t_2.live()),
                eq_str(got, c"--base-a --extra-a --extra-b".as_ptr()),
                got,
            );
        }
    }
    TunableRegistry::reset(TunableRegistry::instance());
}
