// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_selection.cc

use std::marker::PhantomData;
use crate::experimental::redline::base::file_util::{
    base_name, list_files, make_directories, read_file_to_string, redline_data_dir, write_string_to_file,
};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{json_pretty, json_quote};
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::commands::selftest_checker::Checker;
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelector, AdaptiveSelectorSettings};
use crate::experimental::redline::core_::builder::{Builder, js_type};
use crate::experimental::redline::core_::component::ComponentStats;
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{SelectionConfig, SelectorRegistry};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry};
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::engine::amplifier::{create_amplify_strategy, stress_runs_for, wrap_in_try};
use crate::experimental::redline::engine::config::{FuzzConfig, FuzzConfigDetail};
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::engine::stages::{CaptureRule, CaptureTrigger, Stage};
use crate::experimental::redline::fast::ast::{
    ExpressionStatement, NUM_NODE_KINDS, Node, NodeKind, Statement, TryStatement, node_kind_name, walk,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
use crate::experimental::redline::mutators::mutator::MutatorSet;
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::abort;
use crate::lib::algorithm::{any_of_4, count};
use crate::lib::functional::{function_2, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{begin, end, eq_wrap_iter};
use crate::lib::memory::{
    ProgramPtr, UniquePtrProgram, allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, make_unique,
    unique_ptr,
};
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, eq, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorStringPairF64, eq_2, vector};
use crate::src::copies::lib::vector::VectorBool;
use crate::third_party::libc__::src::src::string::to_string_f64;
use rt::{Place as _, Ptr, Text as _};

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
pub static PROGRAM: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"let n = 42;\nlet s = \"text\";\nlet a = [1, 2, 3];\nlet o = {x: 1, y: \"two\"};\nfunction f(p, q) {\n    let t = p + q;\n    for (let i = 0; i < 3; i++) {\n        t += a[i];\n    }\n    return t;\n}\nlet r = f(n, 7);\nclass C {\n    constructor(v) { this.v = v; }\n    get value() { return this.v; }\n}\nlet c = new C(r);\n".as_ptr()));

pub unsafe fn parse_or_die(source: Ptr<string>, origin: Ptr<string>) -> ProgramPtr {
    rt::scoped!(Lineage, lineage = Lineage::new());
    lineage.origin.assign_str_str_2(origin);
    rt::scoped!(string, error = string::new());
    let mut program = Program::parse(
        source.to_basic_string_view(),
        Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
        error.p(),
    );
    let _program = rt::guard(program.p());
    if eq_value_ptrrtcvoid(program, Ptr::null()) {
        redline_error!(c"selftest".p(), c"selection check program does not parse: %s".p(), error.c_str());
        abort();
    }
    core::mem::forget(_program);
    program
}

// --- the four traces ------------------------------------------------------

/// Which mutator is applied: MutatorSet::pick with and without a partner.
pub unsafe fn trace_mutator_picks(ret: Ptr<string>, mutators: Ptr<MutatorSet>) {
    let mut rng = Random::new(SEED);
    *ret.m() = string::new();
    let _trace = rt::guard(ret);
    for i in 0..MUTATOR_PICKS {
        let has_partner = i % 3 != 0;
        let m = mutators.pick(rng.p(), has_partner);
        rt::object!(
            string,
            t = string_printf(
                c"%d\t%d\t%s\n".p(),
                rt::va!(
                    i,
                    if has_partner { 1i32 } else { 0i32 },
                    if !m.is_null() { m.name().c_str() } else { c"-".p() }
                )
            )
        );
        ret.add_assign(t);
    }
    core::mem::forget(_trace);
}

/// Which generator is chosen for a random insertion slot of the fixed
/// program: GeneratorSet::pick.
pub unsafe fn trace_generator_picks(ret: Ptr<string>, generators: Ptr<GeneratorSet>, env: Ptr<Environment>) {
    let mut rng = Random::new(SEED);
    rt::scoped!(
        ProgramPtr,
        program = ProgramPtr::from_shared_ptr_2(Ptr::to(
            &mut rt::scoped(parse_or_die(
                Ptr::to(&mut rt::scoped(string::with_value(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"selftest".p(), rt::zeroed!(allocator<i8>))).0)
            ))
            .0
        ))
    );
    *ret.m() = string::new();
    let _trace = rt::guard(ret);
    for i in 0..GENERATOR_PICKS {
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = program.arrow().copy_tree());
        rt::object!(builder = Builder::construct(tree.get(), rng.p()));
        let slot = builder.random_insertion_slot();
        if !slot.valid() {
            {
                rt::object!(string, t = string_printf(c"%d\t(no slot)\n".p(), rt::va!(i)));
                ret.add_assign(t);
            }
            continue;
        }
        rt::object!(GenContext, ctx = make_gen_context(builder, slot.p(), generators, env));
        let g = generators.pick(ctx);
        rt::object!(
            string,
            t = string_printf(c"%d\t%s\n".p(), rt::va!(i, if !g.is_null() { g.name().c_str() } else { c"-".p() }))
        );
        ret.add_assign(t);
    }
    core::mem::forget(_trace);
}

/// Which generators CodeGen inserts, through the whole mutator (its own
/// generator filter and slot choice included): the `detail` of each mutation.
pub unsafe fn trace_code_gen(
    ret: Ptr<string>,
    mutators: Ptr<MutatorSet>,
    generators: Ptr<GeneratorSet>,
    env: Ptr<Environment>,
) {
    let codegen = mutators.find(string_view::of(c"CodeGen"));
    if codegen.is_null() {
        *ret.m() = string::with_value(c"(no CodeGen mutator)\n".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    let mut rng = Random::new(SEED);
    rt::scoped!(
        ProgramPtr,
        program = ProgramPtr::from_shared_ptr_2(Ptr::to(
            &mut rt::scoped(parse_or_die(
                Ptr::to(&mut rt::scoped(string::with_value(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"selftest".p(), rt::zeroed!(allocator<i8>))).0)
            ))
            .0
        ))
    );
    *ret.m() = string::new();
    let _trace = rt::guard(ret);
    for i in 0..CODE_GEN_MUTATIONS {
        rt::scoped!(string, detail = string::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(codegen, program.deref(), Ptr::to(&mut rt::scoped(ProgramPtr::from_ptrrtcvoid(Ptr::null())).0), rng.p(), env, generators, /* rounds= */ 1, detail.p(), Ptr::null()));
        rt::object!(
            string,
            t = string_printf(
                c"%d\t%s\n".p(),
                rt::va!(i, if !eq_unique_ptr(tree, Ptr::null()) { detail.c_str() } else { c"noop".p() })
            )
        );
        ret.add_assign(t);
    }
    core::mem::forget(_trace);
}

/// Which corpus program a scheduler picks next and which partner it offers,
/// with the feedback a fuzzing session would give (every 7th mutation
/// "interesting").
pub unsafe fn trace_scheduler(ret: Ptr<string>, name: Ptr<string>) {
    rt::scoped!(string, error = string::new());
    let registry = SelectorRegistry::<Program>::instance();
    rt::scoped!(
        UniquePtrProgram,
        seeds = registry.create(
            Ptr::to(&mut rt::scoped(SelectionConfig { strategy: string::new_copy(name), params: JsonValue::new() }).0),
            error.p()
        )
    );
    if eq_unique_ptr(seeds, Ptr::null()) {
        {
            rt::object!(string, t = add_str_copy(c"(".p(), error.p()));
            add_string(ret, t, c")\n".p());
        }
        return;
    }
    rt::scoped!(
        UniquePtrProgram,
        partners = registry.create(
            Ptr::to(
                &mut rt::scoped(SelectionConfig {
                    strategy: string::with_value(c"uniform-partner".p(), rt::zeroed!(allocator<i8>)),
                    params: JsonValue::new()
                })
                .0
            ),
            error.p()
        )
    );
    if eq_unique_ptr(partners, Ptr::null()) {
        {
            rt::object!(string, t = add_str_copy(c"(".p(), error.p()));
            add_string(ret, t, c")\n".p());
        }
        return;
    }
    rt::object!(
        corpus = Corpus::construct(UniquePtrProgram::new_move(seeds.p()), UniquePtrProgram::new_move(partners.p()))
    );
    for i in 0..CORPUS_PROGRAMS {
        rt::object!(string, t = string_printf(c"let v%d = %d;\n".p(), rt::va!(i, i)));
        rt::scoped!(string, t_2 = string::with_value(c"selftest".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(ProgramPtr, t_3 = (*corpus).add(parse_or_die(t, t_2.p())));
    }
    let mut rng = Random::new(SEED);
    *ret.m() = string::new();
    let _trace = rt::guard(ret);
    for i in 0..CORPUS_PICKS {
        rt::scoped!(ProgramPtr, parent = corpus.pick(rng.p()));
        if eq_value_ptrrtcvoid(parent, Ptr::null()) {
            {
                rt::object!(string, t = string_printf(c"%d\t-\t-\n".p(), rt::va!(i)));
                ret.add_assign(t);
            }
            continue;
        }
        rt::scoped!(ProgramPtr, partner = corpus.pick_partner(parent.deref(), rng.p()));
        corpus.on_result(parent.deref(), i % 7 == 0);
        rt::object!(
            string,
            t = string_printf(
                c"%d\t%u\t%u\n".p(),
                rt::va!(
                    i,
                    parent.arrow().id,
                    if !eq_value_ptrrtcvoid(partner, Ptr::null()) { partner.arrow().id } else { 0u32 }
                )
            )
        );
        ret.add_assign(t);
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

pub unsafe fn glimpse(ret: Ptr<string>, source: Ptr<string>) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    for c in rt::values(source.begin().__i, source.end().__i) {
        if ret.size() >= 70 {
            break;
        }
        ret.add_assign_i8(if c as u8 == b'\n' || c == 9 { b' ' as i8 } else { c });
    }
    core::mem::forget(_out);
}

/// Sample `i` of generator `g`: inserts its code at a random place of a copy
/// of `program`. Returns the tree and the generated statements in `*out`, or
/// nullptr if the generator produced nothing.
pub unsafe fn generate_sample(
    g: Ptr<Generator>,
    i: i32,
    program: Ptr<Program>,
    generators: Ptr<GeneratorSet>,
    env: Ptr<Environment>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> unique_ptr<Tree, default_delete<Tree>> {
    let mut rng = Random::new(
        SEED.wrapping_add((i as usize).wrapping_mul(7919))
            .wrapping_add(Program::hash_source(g.name().to_basic_string_view())),
    );
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = program.copy_tree());
    rt::object!(builder = Builder::construct(tree.get(), rng.p()));
    for _ in 0..10i32 {
        let slot = builder.random_insertion_slot();
        if !slot.valid() {
            break;
        }
        rt::object!(GenContext, ctx = make_gen_context(builder, slot.p(), generators, env));
        if !g.applicable(ctx) {
            continue;
        }
        ctx.m().out = out;
        if g.cast::<FnGenerator>().generate(ctx, out) && !out.empty() {
            builder.insert_all(slot.p(), out);
            return unique_ptr::new_move(tree.p());
        }
        break;
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn trace_generator_outputs(ret: Ptr<string>, generators: Ptr<GeneratorSet>, env: Ptr<Environment>) {
    rt::scoped!(
        ProgramPtr,
        program = parse_or_die(
            Ptr::to(&mut rt::scoped(string::with_value(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"selftest".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    *ret.m() = string::new();
    let _trace = rt::guard(ret);
    let range = generators.candidates();
    for g in rt::values(range.begin().__i, range.end().__i) {
        for i in 0..OUTPUTS_PER_COMPONENT {
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                out = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = generate_sample(g, i, program.deref(), generators, env, out.p()));
            let mut result = rt::room!(string);
            if !eq_unique_ptr(tree, Ptr::null()) {
                print(result.p(), tree.root().cast(), Ptr::to(&mut PrintOptions::new()));
            } else {
                result = string::with_value(c"noop".p(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(result.p());
            let a = g.name().c_str();
            let a_2 = Program::hash_source(result.to_basic_string_view()) as u64;
            rt::object!(string, t = glimpse(result.p()));
            rt::object!(string, t_2 = string_printf(c"%s\t%d\t%016llx\t%s\n".p(), rt::va!(a, i, a_2, t.c_str())));
            ret.add_assign(t_2);
        }
    }
    core::mem::forget(_trace);
}

pub unsafe fn trace_mutator_outputs(
    ret: Ptr<string>,
    mutators: Ptr<MutatorSet>,
    generators: Ptr<GeneratorSet>,
    env: Ptr<Environment>,
) {
    rt::scoped!(
        ProgramPtr,
        program = parse_or_die(
            Ptr::to(&mut rt::scoped(string::with_value(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"selftest".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    rt::scoped!(
        ProgramPtr,
        partner = parse_or_die(
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"function g(x) { return x * 2; }\nlet q = [g(1), g(2)];\nlet m = new Map([[1, 'a']]);\n".p(),
                    rt::zeroed!(allocator<i8>)
                ))
                .0
            ),
            Ptr::to(&mut rt::scoped(string::with_value(c"selftest".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    *ret.m() = string::new();
    let _trace = rt::guard(ret);
    let range = mutators.candidates();
    for m in rt::values(range.begin().__i, range.end().__i) {
        for i in 0..OUTPUTS_PER_COMPONENT {
            let mut rng = Random::new(
                (SEED + i as usize * 7919).wrapping_add(Program::hash_source(m.name().to_basic_string_view())),
            );
            rt::scoped!(string, detail = string::new());
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(m, program.deref(), Ptr::to(&mut rt::scoped(ProgramPtr::from_shared_ptr_copy_2(partner)).0), rng.p(), env, generators, /* rounds= */ 1, detail.p(), Ptr::null()));
            let mut result = rt::room!(string);
            if !eq_unique_ptr(tree, Ptr::null()) {
                print(result.p(), tree.root().cast(), Ptr::to(&mut PrintOptions::new()));
            } else {
                result = string::with_value(c"noop".p(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(result.p());
            rt::temp!(t, string);
            rt::object!(
                string,
                t_2 = string_printf(
                    c"%s\t%d\t%016llx\t%s\t%s\n".p(),
                    rt::va!(
                        m.name().c_str(),
                        i,
                        Program::hash_source(result.to_basic_string_view()) as u64,
                        detail.c_str(),
                        ({
                            glimpse(t.p(), result.p());
                            t.live()
                        })
                        .c_str()
                    )
                )
            );
            ret.add_assign(t_2);
        }
    }
    core::mem::forget(_trace);
}

// --- golden comparison ------------------------------------------------------

/// Returns the first line that differs, formatted for a FAIL message.
pub unsafe fn first_difference(ret: Ptr<string>, expected: Ptr<string>, actual: Ptr<string>) {
    let mut line: usize = 1;
    let mut i: usize = 0;
    while i < expected.size() && i < actual.size() && *expected.index(i) == *actual.index(i) {
        if *expected.index(i) as u8 == b'\n' {
            line = line.wrapping_add(1);
        }
        i += 1;
    }
    let line_at = |ret: Ptr<string>, s: Ptr<string>, pos: usize| {
        let mut start = s.rfind_2(b'\n' as i8, if pos == 0 { 0 } else { pos - 1 });
        start = if start == usize::MAX { 0 } else { start.wrapping_add(1) };
        let end = s.find_2(b'\n' as i8, pos);
        s.substr(ret, start, (if end == usize::MAX { s.size() } else { end }).wrapping_sub(start));
    };
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    string_printf(
        ret,
        c"first difference at line %zu: golden '%s', now '%s'".p(),
        rt::va!(
            line,
            ({
                line_at(t.p(), expected, i);
                t.live()
            })
            .c_str(),
            ({
                line_at(t_2.p(), actual, i);
                t_2.live()
            })
            .c_str()
        ),
    );
}

/// Removes the spaces and tabs at the end of each line. Gerrit marks trailing
/// whitespace, so the golden files must not have it.
pub unsafe fn strip_trailing_whitespace(ret: Ptr<string>, text: Ptr<string>) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    ret.reserve(text.size());
    let mut start: usize = 0;
    while start < text.size() {
        let newline = text.find_2(b'\n' as i8, start);
        let end: usize = if newline == usize::MAX { text.size() } else { newline };
        let mut last = end;
        while last > start && (*text.index(last - 1) as u8 == b' ' || *text.index(last - 1) == 9) {
            last -= 1;
        }
        ret.append_with_pos(text, start, last.wrapping_sub(start));
        if newline == usize::MAX {
            break;
        }
        ret.add_assign_i8(b'\n' as i8);
        start = newline.wrapping_add(1);
    }
    core::mem::forget(_out);
}

pub unsafe fn compare_or_write(
    checker: Ptr<Checker>,
    check_name: Ptr<string>,
    path: Ptr<string>,
    raw_trace: Ptr<string>,
    write_golden: bool,
) {
    rt::object!(string, trace = strip_trailing_whitespace(raw_trace));
    rt::scoped!(string, error = string::new());
    if write_golden {
        let ok = write_string_to_file(path, trace.to_basic_string_view(), error.p());
        {
            rt::temp!(t, string);
            checker.check(check_name.c_str(), ok, {
                if ok {
                    add_str_copy(t.p(), c"written: ".p(), path);
                } else {
                    *t.p().m() = string::new_copy(error.p());
                }
                t.live()
            });
        }
        return;
    }
    rt::scoped!(string, golden = string::new());
    if !read_file_to_string(path, golden.p(), error.p()) {
        {
            let a = check_name.c_str();
            rt::object!(string, t = add_str_copy(c"cannot read ".p(), path));
            rt::object!(string, t_4 = add_string(t, c" (".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_4, error.p()));
            rt::object!(string, t_2 = add_string(t_3, c"); --write-golden creates it".p()));
            checker.check(a, false, t_2);
        }
        return;
    }
    if eq(golden.p(), trace) {
        let lines = count::<_, Ptr<i8>>(trace.begin(), trace.end(), Ptr::to(&mut (b'\n' as i8))) as usize;
        {
            let a = check_name.c_str();
            rt::object!(string, t = base_name(path));
            rt::object!(string, t_2 = string_printf(c"%zu picks identical to %s".p(), rt::va!(lines, t.c_str())));
            checker.check(a, true, t_2);
        }
        return;
    }
    let a = check_name.c_str();
    rt::object!(string, t = first_difference(golden.p(), trace));
    checker.check(a, false, t);
}

/// Parses a JSON `selection` block the way FuzzConfig::load does and runs the
/// startup validation. Returns the error message ("" when accepted).
pub unsafe fn selection_error(ret: Ptr<string>, selection_json: Ptr<string>) {
    let mut text = rt::room!(string);
    {
        rt::object!(string, t = add_str_copy(c"{\"selection\": ".p(), selection_json));
        add_string(text.p(), t, c"}".p());
    }
    let _text = rt::guard(text.p());
    rt::scoped!(JsonValue, json = JsonValue::new());
    rt::scoped!(string, error = string::new());
    if !JsonValue::parse(text.to_basic_string_view(), json.p(), error.p()) {
        add_str_copy(ret, c"test bug, invalid JSON: ".p(), error.p());
        return;
    }
    rt::object!(config = FuzzConfig::construct());
    // The JSON part of the real loader, then the startup validation that
    // load() runs last.
    if !FuzzConfig::load_json_for_test(json.p(), config, error.p()) {
        *ret.m() = string::new_move(error.p());
        return;
    }
    *ret.m() = if FuzzConfig::validate_selection(config.selection.p(), error.p()) {
        string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
    } else {
        string::new_copy(error.p())
    };
}

pub unsafe fn check_config_errors(checker: Ptr<Checker>) {
    for c in rt::each_in(CHECK_CONFIG_ERRORS_CASES.p()) {
        rt::object!(
            string,
            error = selection_error(Ptr::to(&mut rt::scoped(string::with_value(c.json, rt::zeroed!(allocator<i8>))).0))
        );
        let ok: bool =
            if c.accepted { error.empty() } else { !error.empty() && error.find_str(c.expect, 0) != usize::MAX };
        checker.check(
            c.name,
            ok,
            Ptr::to(
                &mut rt::scoped(if error.empty() {
                    string::with_value(c"accepted".p(), rt::zeroed!(allocator<i8>))
                } else {
                    string::new_copy(error)
                })
                .0,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckConfigErrorsCase {
    pub name: Ptr<i8>,
    pub json: Ptr<i8>,
    pub accepted: bool,
    /// substring of the error message
    pub expect: Ptr<i8>,
}

pub static CHECK_CONFIG_ERRORS_CASES: rt::Const<[CheckConfigErrorsCase; 9]> = rt::Const::new([CheckConfigErrorsCase { name: Ptr::new(c"selection: default block is accepted".as_ptr()), json: Ptr::new(c"{}".as_ptr()), accepted: true, expect: Ptr::new(rt::EMPTY.as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: all built-in strategies with parameters are accepted".as_ptr()), json: Ptr::new(c"{\"seeds\": {\"strategy\": \"recency\", \"params\": {\"recent_share\": 0.3}},\n             \"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 2}},\n             \"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n             \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}}".as_ptr()), accepted: true, expect: Ptr::new(rt::EMPTY.as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: unknown strategy is an error".as_ptr()), json: Ptr::new(c"{\"seeds\": {\"strategy\": \"ml-magic\"}}".as_ptr()), accepted: false, expect: Ptr::new(c"unknown selection strategy 'ml-magic'".as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: unknown parameter is an error".as_ptr()), json: Ptr::new(c"{\"seeds\": {\"strategy\": \"tournament\", \"params\": {\"sizes\": 3}}}".as_ptr()), accepted: false, expect: Ptr::new(c"unknown parameter 'sizes'".as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: wrong parameter type is an error".as_ptr()), json: Ptr::new(c"{\"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": \"four\"}}}".as_ptr()), accepted: false, expect: Ptr::new(c"must be a number".as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: unknown mutator in weights is an error".as_ptr()), json: Ptr::new(c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splicer\": 4}}}}".as_ptr()), accepted: false, expect: Ptr::new(c"unknown mutator in weights: Splicer".as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: unknown generator in weights is an error".as_ptr()), json: Ptr::new(c"{\"generators\": {\"params\": {\"weights\": {\"JitOptimise\": 1}}}}".as_ptr()), accepted: false, expect: Ptr::new(c"unknown generator in weights: JitOptimise".as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: a parameter the strategy does not take is an error".as_ptr()), json: Ptr::new(c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"tries\": 1}}}".as_ptr()), accepted: false, expect: Ptr::new(c"unknown parameter 'tries'".as_ptr()) }, CheckConfigErrorsCase { name: Ptr::new(c"selection: a weight that is not a number is an error".as_ptr()), json: Ptr::new(c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": \"many\"}}}}".as_ptr()), accepted: false, expect: Ptr::new(c"weight of 'Splice' must be a non-negative number".as_ptr()) }]);

/// The "stages" block: parameters land in the right fields, the block wins
/// over the flat keys, and mistakes are reported.
pub unsafe fn check_stage_config(checker: Ptr<Checker>) {
    let load = |ret: Ptr<string>, text: Ptr<string>, config: Ptr<FuzzConfig>| {
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::scoped!(string, error = string::new());
        if !JsonValue::parse(text.to_basic_string_view(), json.p(), error.p()) {
            add_str_copy(ret, c"test bug, invalid JSON: ".p(), error.p());
            return;
        }
        *ret.m() = if FuzzConfig::load_json_for_test(json.p(), config, error.p()) {
            string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
        } else {
            string::new_copy(error.p())
        };
    };
    {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(error.p(), Ptr::to(&mut rt::scoped(string::with_value(c"{\"consecutive_mutations\": 9,\n                \"stages\": {\"prefix\": {\"min_values\": 3, \"extra_values\": 1, \"from_scratch\": false},\n                           \"mutate\": {\"consecutive\": 2, \"rounds\": 1, \"scratch_codegen\": 2, \"log\": \"events\",\n                                      \"capture\": {\"on\": \"timeout,invalid\", \"mutators\": [\"Input\"], \"max\": 3}},\n                           \"check\": {\"min_reruns\": 2, \"max_reruns\": 8, \"capture\": {\"on\": [\"flaky\"]}},\n                           \"minimize\": {\"enabled\": false, \"max_tests\": 12},\n                           \"publish\": {\"save_corpus\": false, \"stats\": false}}}".p(), rt::zeroed!(allocator<i8>))).0), config);
        let _error = rt::guard(error.p());
        let mut ok: bool = {
            rt::temp!(t, [string; 1]);
            rt::temp!(t_2, vector<string, allocator<string>>);
            error.empty()
                && config.prefix_min_values == 3
                && config.prefix_extra_values == 1
                && !config.prefix_from_scratch
                && config.consecutive_mutations == 2
                && config.mutation_rounds == 1
                && config.scratch_codegen_links == 2
                && config.stage_mut(Stage::Mutate).events
                && config.stage_mut(Stage::Mutate).capture.on.size() == 2
                && eq_2(config.stage_mut(Stage::Mutate).capture.mutators.p(), {
                    *t.p().m() = [string::with_value(c"Input".p(), rt::zeroed!(allocator<i8>))];
                    *t_2.p().m() =
                        vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
                    t_2.live()
                })
                && config.stage_mut(Stage::Mutate).capture.max == 3
                && config.min_reruns == 2
                && config.max_reruns == 8
                && config.stage_mut(Stage::Check).capture.matches(
                    CaptureTrigger::Flaky,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                )
                && !config.minimize
                && config.minimizer.max_tests == 12
                && !config.save_corpus
                && !config.stage_mut(Stage::Publish).stats
        };
        checker.check(
            c"stages: block sets the stage parameters and wins over flat keys".p(),
            ok,
            Ptr::to(
                &mut rt::scoped(if error.empty() {
                    string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
                } else {
                    string::new_copy(error.p())
                })
                .0,
            ),
        );
        // The block round-trips through to_json (what the start event records).
        rt::scoped!(JsonValue, again = JsonValue::new());
        rt::scoped!(string, parse_error = string::new());
        let round_trip: bool = {
            rt::object!(string, t = config.to_json(FuzzConfigDetail::Compact));
            JsonValue::parse(t.to_basic_string_view(), again.p(), parse_error.p())
                && again
                    .get(string_view::of(c"stages"))
                    .get(string_view::of(c"mutate"))
                    .get_int(string_view::of(c"consecutive"), 0)
                    == 2
                && again
                    .get(string_view::of(c"stages"))
                    .get(string_view::of(c"mutate"))
                    .get_int(string_view::of(c"scratch_codegen"), 0)
                    == 2
                && !again
                    .get(string_view::of(c"stages"))
                    .get(string_view::of(c"prefix"))
                    .get_bool(string_view::of(c"from_scratch"), true)
                && again
                    .get(string_view::of(c"stages"))
                    .get(string_view::of(c"mutate"))
                    .get(string_view::of(c"capture"))
                    .get(string_view::of(c"on"))
                    .is_array()
                && !again
                    .get(string_view::of(c"stages"))
                    .get(string_view::of(c"minimize"))
                    .get_bool(string_view::of(c"enabled"), true)
        };
        checker.check(c"stages: block round-trips through the recorded configuration".p(), round_trip, parse_error.p());
    }
    for c in rt::each_in(CHECK_STAGE_CONFIG_CASES.p()) {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(error.p(), Ptr::to(&mut rt::scoped(string::with_value(c.json, rt::zeroed!(allocator<i8>))).0), config);
        let _error = rt::guard(error.p());
        checker.check(c.name, !error.empty() && error.find_str(c.expect, 0) != usize::MAX, error.p());
    }
    // The flag form of a capture rule.
    let mut stage = Stage::Pick;
    rt::scoped!(CaptureRule, rule = CaptureRule::new());
    rt::scoped!(string, error = string::new());
    let mut ok = CaptureRule::from_flag(
        string_view::of(c"mutate:timeout,crash:Splice,Combine:7"),
        stage.p(),
        rule.p(),
        error.p(),
    ) && matches!(stage, Stage::Mutate)
        && rule.on.size() == 2
        && rule.mutators.size() == 2
        && rule.max == 7
        && rule.matches(CaptureTrigger::Crash, string_view::of(c"Combine"))
        && !rule.matches(CaptureTrigger::Crash, string_view::of(c"Input"));
    checker.check(c"stages: --capture rule parses".p(), ok, error.p());
    ok = !CaptureRule::from_flag(string_view::of(c"publish:timeout"), stage.p(), rule.p(), error.p())
        && error.find_str(c"does not apply".p(), 0) != usize::MAX;
    checker.check(c"stages: --capture with an inapplicable trigger is an error".p(), ok, error.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStageConfigCase {
    pub name: Ptr<i8>,
    pub json: Ptr<i8>,
    pub expect: Ptr<i8>,
}

pub static CHECK_STAGE_CONFIG_CASES: rt::Const<[CheckStageConfigCase; 6]> = rt::Const::new([
    CheckStageConfigCase {
        name: Ptr::new(c"stages: unknown stage is an error".as_ptr()),
        json: Ptr::new(c"{\"stages\": {\"mutat\": {}}}".as_ptr()),
        expect: Ptr::new(c"unknown stage \"mutat\"".as_ptr()),
    },
    CheckStageConfigCase {
        name: Ptr::new(c"stages: unknown key is an error".as_ptr()),
        json: Ptr::new(c"{\"stages\": {\"mutate\": {\"consecutiv\": 3}}}".as_ptr()),
        expect: Ptr::new(c"unknown key \"consecutiv\" in stages.mutate".as_ptr()),
    },
    CheckStageConfigCase {
        name: Ptr::new(c"stages: trigger that does not apply is an error".as_ptr()),
        json: Ptr::new(c"{\"stages\": {\"check\": {\"capture\": {\"on\": [\"interesting\"]}}}}".as_ptr()),
        expect: Ptr::new(c"does not apply to the check stage".as_ptr()),
    },
    CheckStageConfigCase {
        name: Ptr::new(c"stages: bad log value is an error".as_ptr()),
        json: Ptr::new(c"{\"stages\": {\"minimize\": {\"log\": \"verbose\"}}}".as_ptr()),
        expect: Ptr::new(c"log must be \"events\" or \"off\"".as_ptr()),
    },
    CheckStageConfigCase {
        name: Ptr::new(c"stages: capture.mutators outside mutate is an error".as_ptr()),
        json: Ptr::new(c"{\"stages\": {\"pick\": {\"capture\": {\"mutators\": [\"Splice\"]}}}}".as_ptr()),
        expect: Ptr::new(c"only applies to the mutate stage".as_ptr()),
    },
    CheckStageConfigCase {
        name: Ptr::new(c"stages: unknown trigger is an error".as_ptr()),
        json: Ptr::new(c"{\"stages\": {\"mutate\": {\"capture\": {\"on\": [\"slow\"]}}}}".as_ptr()),
        expect: Ptr::new(c"unknown capture trigger 'slow'".as_ptr()),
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
    pub unsafe fn construct(&self) {
        self.m().label = string::new();
        self.m().base = 1.0;
        self.m().counters = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.label.destroy(); }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.label.p() }

    #[inline]
    pub unsafe fn weight(&self) -> f64 { self.base }

    #[inline]
    pub unsafe fn stats(&self) -> Ptr<ComponentStats> { self.counters.p() }
}

impl rt::Destroy for FakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeComponent) { FakeComponent::destroy(&*this) }
}

pub unsafe fn check_adaptive_window(checker: Ptr<Checker>) {
    let mut settings = AdaptiveSelectorSettings::<FakeComponent>::new();
    settings.prior_executions = 1e01;
    rt::object!(
        selector = AdaptiveSelector::<FakeComponent>::construct(
            Ptr::to(&mut rt::scoped(string::with_value(c"component".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(VectorStringPairF64::new()).0),
            settings.p()
        )
    );
    let mut now_us: usize = 0;
    selector.set_clock_for_testing(Ptr::to(
        &mut rt::scoped::<function_3<usize>>(rt::function!({
            let now_us = now_us.p();
            move || *now_us
        }))
        .0,
    ));
    rt::object!(cheap = FakeComponent::construct());
    cheap.label.assign_str_2(c"Cheap".p());
    rt::object!(costly = FakeComponent::construct());
    costly.label.assign_str_2(c"Costly".p());
    rt::scoped!(string, error = string::new());
    let initialized = selector.initialize(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cheap, costly]))).0),
        error.p(),
    );
    // Same new edges; Costly spent 10 times more executions for them.
    cheap.counters.new_edges.assign(100);
    cheap.counters.spent.assign(1000);
    costly.counters.new_edges.assign(100);
    costly.counters.spent.assign(10000);
    let mut rng = Random::new(1);
    now_us = 1000000;
    selector.pick(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cheap, costly]))).0),
        rng.p(),
        Ptr::to(
            &mut rt::scoped::<function_2<*const FakeComponent>>(rt::function!(|_: Ptr<FakeComponent>| -> bool {
                true
            }))
            .0,
        ),
    );
    checker.check(
        c"adaptive: no weight update before window_sec".p(),
        initialized && selector.weight_of(cheap) == selector.weight_of(costly),
        error.p(),
    );
    now_us = 601000000;
    selector.pick(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cheap, costly]))).0),
        rng.p(),
        Ptr::to(
            &mut rt::scoped::<function_2<*const FakeComponent>>(rt::function!(|_: Ptr<FakeComponent>| -> bool {
                true
            }))
            .0,
        ),
    );
    let a = selector.weight_of(cheap) > selector.weight_of(costly);
    rt::object!(
        string,
        t = string_printf(
            c"Cheap %.2f, Costly %.2f".p(),
            rt::va!(selector.weight_of(cheap), selector.weight_of(costly))
        )
    );
    checker.check(
        c"adaptive: the time window updates the weights, and new edges per spent execution favour the cheap one".p(),
        a,
        t,
    );
}

pub unsafe fn check_amplify_config(checker: Ptr<Checker>) {
    for c in rt::each_in(CHECK_AMPLIFY_CONFIG_CASES.p()) {
        rt::scoped!(JsonValue, params = JsonValue::new());
        rt::scoped!(string, error = string::new());
        JsonValue::parse(string_view::from_value(c.params), params.p(), error.p());
        let built = !eq_unique_ptr(
            rt::scoped(create_amplify_strategy(string_view::from_value(c.strategy), params.p(), error.p())).0,
            Ptr::null(),
        );
        let ok: bool = if c.accepted { built } else { !built && error.find_str(c.expect, 0) != usize::MAX };
        checker.check(
            c.name,
            ok,
            Ptr::to(
                &mut rt::scoped(if built {
                    string::with_value(c"accepted".p(), rt::zeroed!(allocator<i8>))
                } else {
                    string::new_copy(error.p())
                })
                .0,
            ),
        );
    }
    let a = stress_runs_for(215000, 1e01, 100) == 46
        && stress_runs_for(100, 1e01, 100) == 100
        && stress_runs_for(60000000, 1e01, 100) == 2;
    rt::object!(
        string,
        t = string_printf(
            c"%d, %d, %d".p(),
            rt::va!(
                stress_runs_for(215000, 1e01, 100),
                stress_runs_for(100, 1e01, 100),
                stress_runs_for(60000000, 1e01, 100)
            )
        )
    );
    checker.check(c"amplify: --stress-runs follows the run time within [2, max_loops]".p(), a, t);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAmplifyConfigCase {
    pub name: Ptr<i8>,
    pub strategy: Ptr<i8>,
    pub params: Ptr<i8>,
    pub accepted: bool,
    /// substring of the error message
    pub expect: Ptr<i8>,
}

pub static CHECK_AMPLIFY_CONFIG_CASES: rt::Const<[CheckAmplifyConfigCase; 7]> = rt::Const::new([CheckAmplifyConfigCase { name: Ptr::new(c"amplify: the default strategy is accepted".as_ptr()), strategy: Ptr::new(c"flags".as_ptr()), params: Ptr::new(c"{}".as_ptr()), accepted: true, expect: Ptr::new(rt::EMPTY.as_ptr()) }, CheckAmplifyConfigCase { name: Ptr::new(c"amplify: none is accepted".as_ptr()), strategy: Ptr::new(c"none".as_ptr()), params: Ptr::new(c"{}".as_ptr()), accepted: true, expect: Ptr::new(rt::EMPTY.as_ptr()) }, CheckAmplifyConfigCase { name: Ptr::new(c"amplify: rules are accepted".as_ptr()), strategy: Ptr::new(c"flags".as_ptr()), params: Ptr::new(c"{\"rules\": [{\"frames\": [\"Heap::\"], \"args\": \"--stress-compaction\"}], \"processes\": 3, \"min_hits\": 2}".as_ptr()), accepted: true, expect: Ptr::new(rt::EMPTY.as_ptr()) }, CheckAmplifyConfigCase { name: Ptr::new(c"amplify: unknown strategy is an error".as_ptr()), strategy: Ptr::new(c"magic".as_ptr()), params: Ptr::new(c"{}".as_ptr()), accepted: false, expect: Ptr::new(c"unknown amplify strategy".as_ptr()) }, CheckAmplifyConfigCase { name: Ptr::new(c"amplify: unknown param is an error".as_ptr()), strategy: Ptr::new(c"flags".as_ptr()), params: Ptr::new(c"{\"retries\": 3}".as_ptr()), accepted: false, expect: Ptr::new(c"unknown amplify param".as_ptr()) }, CheckAmplifyConfigCase { name: Ptr::new(c"amplify: min_hits above processes is an error".as_ptr()), strategy: Ptr::new(c"flags".as_ptr()), params: Ptr::new(c"{\"processes\": 3, \"min_hits\": 4}".as_ptr()), accepted: false, expect: Ptr::new(c"min_hits <= processes".as_ptr()) }, CheckAmplifyConfigCase { name: Ptr::new(c"amplify: a rule without args is an error".as_ptr()), strategy: Ptr::new(c"flags".as_ptr()), params: Ptr::new(c"{\"rules\": [{\"frames\": [\"Heap::\"]}]}".as_ptr()), accepted: false, expect: Ptr::new(c"needs \"frames\"".as_ptr()) }]);

/// wrap_in_try on a real script (Redline's own prelude): the result parses, and
/// everything except a leading directive prologue is in one try statement.
pub unsafe fn check_wrap_in_try(checker: Ptr<Checker>) {
    rt::object!(
        string,
        wrapped = wrap_in_try(Ptr::to(
            &mut rt::scoped(string::with_string_view(default_prelude(), rt::zeroed!(allocator<i8>))).0
        ))
    );
    rt::scoped!(ParseError, error = ParseError::new());
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = if wrapped.empty() { unique_ptr::<Tree, default_delete<Tree>>::from_ptrrtcvoid(Ptr::null()) } else { Parser::parse_script(wrapped.to_basic_string_view(), Ptr::to(&mut ParseOptions::new()), error.p()) });
    let mut statements: usize = 0;
    let mut last_is_try = false;
    if !eq_unique_ptr(tree, Ptr::null()) && !tree.root().is_null() {
        let range = tree.root().body.p();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !eq_wrap_iter(begin, end) {
            let s = *begin.deref();
            let e = s.as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>();
            if e.is_null() || !e.is_directive {
                statements = statements.wrapping_add(1);
            }
            begin.inc();
        }
        last_is_try = !tree.root().body.empty()
            && !(*tree.root().body.back_mut()).as_mut::<TryStatement, { TryStatement::KIND as u8 }>().is_null();
    }
    {
        rt::temp!(t, string);
        checker.check(
            c"amplify: WrapInTry puts the program into one try statement that parses".p(),
            statements == 1 && last_is_try,
            {
                if eq_unique_ptr(tree, Ptr::null()) {
                    add_str_copy(t.p(), c"does not parse: ".p(), error.message.p());
                } else {
                    string_printf(t.p(), c"%zu top-level statements".p(), rt::va!(statements));
                }
                t.live()
            },
        );
    }
    rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
    rt::object!(string, t_2 = wrap_in_try(t.p()));
    let a = t_2.empty();
    rt::scoped!(string, t_3 = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
    checker.check(c"amplify: WrapInTry of an empty program is empty".p(), a, t_3.p());
}

pub unsafe fn check_tunables(checker: Ptr<Checker>) {
    let registry = TunableRegistry::instance();
    registry.reset();
    rt::object!(vector<Ptr<Tunable>, allocator<Ptr<Tunable>>>, all = registry.all());
    {
        let a = !all.empty();
        rt::object!(string, t = string_printf(c"%zu tunables declared".p(), rt::va!(all.size())));
        checker.check(c"tunables: the registry is populated".p(), a, t);
    }
    if all.empty() {
        return;
    }
    let t = *all.front_mut();
    rt::scoped!(string, error = string::new());
    // A value inside the range is accepted and visible; the recorded
    // configuration lists it as non-default.
    let inside: f64 = if t.min() == t.max() { t.min() } else { (t.min() + t.max()) / 2.0 };
    let mut ok = registry.set(t.name(), inside, error.p()) && t.call() == inside;
    checker.check(
        c"tunables: a value in range is set".p(),
        ok,
        Ptr::to(
            &mut rt::scoped(if error.empty() {
                string::with_string_view(t.name(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(error.p())
            })
            .0,
        ),
    );
    rt::object!(string, json = registry.non_defaults_json());
    {
        rt::temp!(t_2, string);
        checker.check(
            c"tunables: changed values appear in the recorded configuration".p(),
            inside == t.default_value()
                || json.find(
                    {
                        *t_2.p().m() = string::with_string_view(t.name(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                ) != usize::MAX,
            json,
        );
    }
    registry.reset();
    checker.check(
        c"tunables: Reset restores the default".p(),
        t.call() == t.default_value(),
        Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
    );
    ok = !registry.set(t.name(), t.max() + 1.0, error.p()) && error.find_str(c"outside its range".p(), 0) != usize::MAX;
    checker.check(c"tunables: a value outside the range is an error".p(), ok, error.p());
    ok = !registry.set(string_view::of(c"generators.NoSuchThing.chance"), 0.5, error.p())
        && error.find_str(c"unknown tunable".p(), 0) != usize::MAX;
    checker.check(c"tunables: an unknown name is an error".p(), ok, error.p());
    {
        rt::scoped!(string, t_2 = string::with_string_view(t.name(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_4 = add_string(t_2.p(), c"=".p()));
        rt::temp!(t_5, string);
        rt::object!(
            string,
            t_3 = add_string_string(t_4, {
                to_string_f64(t_5.p().raw(), inside);
                t_5.live()
            })
        );
        ok = registry.set_from_list(t_3.to_basic_string_view(), error.p()) && t.call() == inside;
    }
    checker.check(c"tunables: --tunable=name=value parses".p(), ok, error.p());
    registry.reset();
    ok = !registry.set_from_list(string_view::of(c"nonsense"), error.p())
        && error.find_str(c"NAME=VALUE".p(), 0) != usize::MAX;
    checker.check(c"tunables: a malformed --tunable is an error".p(), ok, error.p());
    // Through the config loader.
    rt::scoped!(JsonValue, cfg = JsonValue::new());
    rt::object!(config = FuzzConfig::construct());
    rt::scoped!(string, parse = string::new());
    JsonValue::parse(string_view::of(c"{\"tunables\": {\"generators.NoSuchThing.chance\": 1}}"), cfg.p(), parse.p());
    ok = !FuzzConfig::load_json_for_test(cfg.p(), config, error.p())
        && error.find_str(c"unknown tunable".p(), 0) != usize::MAX;
    checker.check(c"tunables: unknown name in the config file is an error".p(), ok, error.p());
    registry.reset();
}

/// The engine options that used to be constants, inline --config JSON, and
/// the full configuration dump: complete, loadable, identical after a round
/// trip.
pub unsafe fn check_config_dump(checker: Ptr<Checker>) {
    TunableRegistry::instance().reset();
    rt::scoped!(string, error = string::new());
    // The engine knobs land in their fields.
    {
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::object!(config = FuzzConfig::construct());
        JsonValue::parse(string_view::of(c"{\"introspect_timeout_ms\": 5000, \"crash_reruns_stop_after\": 1,\n                \"stages\": {\"minimize\": {\"probe_timeout_factor\": 2, \"probe_timeout_extra_ms\": 10,\n                                        \"probe_timeout_min_ms\": 30, \"verify_attempts\": 5}}}"), json.p(), error.p());
        let mut ok = FuzzConfig::load_json_for_test(json.p(), config, error.p())
            && config.introspect_timeout_ms == 5e03
            && config.crash_reruns_stop_after == 1
            && config.probe_timeout_factor == 2.0
            && config.probe_timeout_extra_ms == 1e01
            && config.probe_timeout_min_ms == 3e01
            && config.verify_attempts == 5;
        checker.check(c"config: engine options are read from the JSON".p(), ok, error.p());
    }
    // Inline JSON on the command line goes through the same reader.
    {
        let mut argv: [Ptr<i8>; 3] =
            [c"redline".p(), c"fuzz".p(), c"--config={\"stages\": {\"minimize\": {\"verify_attempts\": 7}}}".p()];
        rt::object!(flags = Flags::parse(3, argv.p().cast(), 2));
        rt::object!(config = FuzzConfig::construct());
        let mut ok = FuzzConfig::load(flags, config, error.p(), /* for_run= */ false) && config.verify_attempts == 7;
        checker.check(c"config: --config accepts inline JSON".p(), ok, error.p());
        let mut bad: [Ptr<i8>; 3] = [c"redline".p(), c"fuzz".p(), c"--config={\"stages\": nonsense}".p()];
        {
            rt::object!(t = Flags::parse(3, bad.p().cast(), 2));
            flags.assign_move(t);
        }
        ok = !FuzzConfig::load(flags, config, error.p(), /* for_run= */ false)
            && error.find_str(c"--config:".p(), 0) != usize::MAX;
        checker.check(c"config: malformed inline JSON is an error naming --config".p(), ok, error.p());
    }
    // The full dump: every tunable and every weight, and it round-trips.
    {
        error.clear();
        rt::object!(config = FuzzConfig::construct());
        rt::object!(string, dump = config.to_json(FuzzConfigDetail::Full));
        rt::scoped!(JsonValue, json = JsonValue::new());
        let mut ok = JsonValue::parse(dump.to_basic_string_view(), json.p(), error.p());
        let tunables: usize = if ok { json.get(string_view::of(c"tunables")).as_object().size() } else { 0 };
        let weights: usize = if ok {
            json.get(string_view::of(c"selection"))
                .get(string_view::of(c"mutators"))
                .get(string_view::of(c"params"))
                .get(string_view::of(c"weights"))
                .as_object()
                .size()
        } else {
            0
        };
        {
            rt::temp!(t, unique_ptr<MutatorSet, default_delete<MutatorSet>>);
            ok = ok
                && tunables == TunableRegistry::instance().size()
                && weights
                    == ({
                        *t.p().m() = MutatorSet::create_default();
                        t.live()
                    })
                    .candidates()
                    .size()
                && json.has(string_view::of(c"introspect_timeout_ms"))
                && json
                    .get(string_view::of(c"stages"))
                    .get(string_view::of(c"minimize"))
                    .has(string_view::of(c"verify_attempts"));
        }
        {
            rt::object!(string, t = string_printf(c"%zu tunables, %zu weights".p(), rt::va!(tunables, weights)));
            checker.check(c"config: the full dump lists every tunable and every mutator weight".p(), ok, t);
        }
        rt::object!(again = FuzzConfig::construct());
        {
            rt::temp!(t, string);
            ok = FuzzConfig::load_json_for_test(json.p(), again, error.p())
                && eq(
                    {
                        again.to_json(t.p(), FuzzConfigDetail::Full);
                        t.live()
                    },
                    dump,
                );
        }
        checker.check(c"config: the full dump loads back to an identical configuration".p(), ok, error.p());
        // The compact form only lists what differs from the defaults.
        rt::scoped!(JsonValue, compact = JsonValue::new());
        {
            rt::object!(string, t = config.to_json(FuzzConfigDetail::Compact));
            ok = JsonValue::parse(t.to_basic_string_view(), compact.p(), error.p())
                && compact.get(string_view::of(c"tunables")).as_object().empty();
        }
        checker.check(c"config: the compact form lists no tunable when all are at their default".p(), ok, error.p());
        // The pretty form is the same JSON.
        rt::scoped!(JsonValue, pretty = JsonValue::new());
        {
            rt::object!(string, t = json_pretty(dump.to_basic_string_view(), 2));
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            ok = JsonValue::parse(t.to_basic_string_view(), pretty.p(), error.p())
                && eq(
                    {
                        pretty.to_string(t_2.p());
                        t_2.live()
                    },
                    {
                        json.to_string(t_3.p());
                        t_3.live()
                    },
                );
        }
        checker.check(c"json: the pretty form parses to the same value".p(), ok, error.p());
    }
    {
        // Event logs must stay valid UTF-8: UTF-8 is kept, other bytes
        // (a lone surrogate from a string literal) become U+FFFD.
        rt::object!(string, quoted = json_quote(string_view::of(c"aé€😀|\xed\xa0\x80|\xff|\xc3")));
        rt::scoped!(
            string,
            expect =
                string::with_value(c"\"aé€😀|\\ufffd\\ufffd\\ufffd|\\ufffd|\\ufffd\"".p(), rt::zeroed!(allocator<i8>))
        );
        checker.check(c"json: strings are quoted as valid UTF-8".p(), eq(quoted, expect.p()), quoted);
    }
    TunableRegistry::instance().reset();
}

/// A --config flag with the two d8 keys, for the checks of the d8 flags.
pub static D8_ARGS_CONFIG: rt::Const<Ptr<i8>> =
    rt::Const::new(Ptr::new(c"--config={\"d8_args\": [\"--file-a\"], \"d8_extra_args\": [\"--extra-a\"]}".as_ptr()));

/// Loads the configuration of `redline fuzz ARGS` and returns its d8 flags,
/// with a space between two flags. If the configuration is not correct, it
/// returns the error.
pub unsafe fn loaded_d8_args(ret: Ptr<string>, args: initializer_list<string>) {
    rt::scoped!(
        vector<Ptr<i8>, allocator<Ptr<i8>>>,
        argv = vector::from_initializer_list(initializer_list::of(&[c"redline".p(), c"fuzz".p()]))
    );
    for arg in rt::each(args.begin(), args.end()) {
        argv.push_back_move(arg.c_str());
    }
    rt::object!(flags = Flags::parse(argv.size() as i32, argv.data_mut(), 2));
    rt::object!(config = FuzzConfig::construct());
    rt::scoped!(string, error = string::new());
    if !FuzzConfig::load(flags, config, error.p(), /* for_run= */ false) {
        add_str_copy(ret, c"error: ".p(), error.p());
        return;
    }
    *ret.m() = string::new();
    let _joined = rt::guard(ret);
    for arg in rt::each(config.target.args.begin_mut().__i, config.target.args.end_mut().__i) {
        rt::object!(string, t = add_str_copy(if ret.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c" ".p() }, arg));
        ret.add_assign(t);
    }
    core::mem::forget(_joined);
}

/// The flag --d8-args replaces the d8_args key of the configuration. The
/// d8_extra_args key of the configuration stays after the flags of --d8-args.
pub unsafe fn check_d8_arg_layers(checker: Ptr<Checker>) {
    rt::object!(
        string,
        got = loaded_d8_args(initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(*D8_ARGS_CONFIG.p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"--d8-args=--base-a --base-b".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"--d8-extra-args=--extra-b".p(), rt::zeroed!(allocator<i8>))
            ])
            .0
        ))
    );
    checker.check(
        c"config: --d8-args keeps the d8_extra_args of --config".p(),
        eq_str(got, c"--base-a --base-b --extra-a --extra-b".p()),
        got,
    );
    TunableRegistry::instance().reset();
}

/// The "init" and "accept" blocks and stages.minimize.reducers: values land
/// in their fields, mistakes are reported.
pub unsafe fn check_strategy_blocks(checker: Ptr<Checker>) {
    let load = |ret: Ptr<string>, text: Ptr<string>, config: Ptr<FuzzConfig>| {
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::scoped!(string, error = string::new());
        if !JsonValue::parse(text.to_basic_string_view(), json.p(), error.p()) {
            add_str_copy(ret, c"test bug, invalid JSON: ".p(), error.p());
            return;
        }
        if !FuzzConfig::load_json_for_test(json.p(), config, error.p()) {
            *ret.m() = string::new_move(error.p());
            return;
        }
        *ret.m() = if FuzzConfig::validate_reducers(config.minimizer_reducers.p(), error.p()) {
            string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
        } else {
            string::new_copy(error.p())
        };
    };
    {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(error.p(), Ptr::to(&mut rt::scoped(string::with_value(c"{\"init\": {\"strategy\": \"import\", \"params\": {\"paths\": [\"a.js\", \"dir\"], \"root\": \"/r\", \"keep\": \"all\"}},\n                \"accept\": {\"strategy\": \"new-edges\"},\n                \"stages\": {\"minimize\": {\"reducers\": [\"truncate\", \"statements\"]}}}".p(), rt::zeroed!(allocator<i8>))).0), config);
        let _error = rt::guard(error.p());
        let mut ok: bool = {
            rt::temp!(t, [string; 2]);
            rt::temp!(t_2, vector<string, allocator<string>>);
            error.empty()
                && eq_2(config.imports.p(), {
                    *t.p().m() = [
                        string::with_value(c"a.js".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"dir".p(), rt::zeroed!(allocator<i8>)),
                    ];
                    *t_2.p().m() =
                        vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
                    t_2.live()
                })
                && eq_str(config.import_root.p(), c"/r".p())
                && config.import_all
                && {
                    rt::scoped!(
                        [string; 2],
                        t_3 = [
                            string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"statements".p(), rt::zeroed!(allocator<i8>))
                        ]
                    );
                    rt::scoped!(vector<string, allocator<string>>, t_4 = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_3.p().raw())));
                    eq_2(config.minimizer_reducers.p(), t_4.p())
                }
        };
        checker.check(c"init, accept, reducers: the blocks set their fields".p(), ok, error.p());
        {
            rt::scoped!(
                string,
                t = string::with_value(
                    c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"programs\": 5}}}".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::temp!(t_2, string);
            load(t_2.p(), t.p(), config);
            error.assign_move(t_2.live());
        }
        ok = error.empty() && config.imports.empty() && config.initial_programs == 5;
        checker.check(c"init: generate clears the imports and sets the program count".p(), ok, error.p());
    }
    for c in rt::each_in(CHECK_STRATEGY_BLOCKS_CASES.p()) {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(string);
        load(error.p(), Ptr::to(&mut rt::scoped(string::with_value(c.json, rt::zeroed!(allocator<i8>))).0), config);
        let _error = rt::guard(error.p());
        checker.check(c.name, !error.empty() && error.find_str(c.expect, 0) != usize::MAX, error.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStrategyBlocksCase {
    pub name: Ptr<i8>,
    pub json: Ptr<i8>,
    pub expect: Ptr<i8>,
}

pub static CHECK_STRATEGY_BLOCKS_CASES: rt::Const<[CheckStrategyBlocksCase; 5]> = rt::Const::new([
    CheckStrategyBlocksCase {
        name: Ptr::new(c"init: unknown strategy is an error".as_ptr()),
        json: Ptr::new(c"{\"init\": {\"strategy\": \"resume\"}}".as_ptr()),
        expect: Ptr::new(c"unknown init strategy".as_ptr()),
    },
    CheckStrategyBlocksCase {
        name: Ptr::new(c"init: unknown parameter is an error".as_ptr()),
        json: Ptr::new(c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"paths\": []}}}".as_ptr()),
        expect: Ptr::new(c"unknown parameter \"paths\"".as_ptr()),
    },
    CheckStrategyBlocksCase {
        name: Ptr::new(c"init: bad keep value is an error".as_ptr()),
        json: Ptr::new(c"{\"init\": {\"strategy\": \"import\", \"params\": {\"keep\": \"some\"}}}".as_ptr()),
        expect: Ptr::new(c"keep must be".as_ptr()),
    },
    CheckStrategyBlocksCase {
        name: Ptr::new(c"accept: unknown criterion is an error".as_ptr()),
        json: Ptr::new(c"{\"accept\": {\"strategy\": \"rarity\"}}".as_ptr()),
        expect: Ptr::new(c"unknown accept strategy".as_ptr()),
    },
    CheckStrategyBlocksCase {
        name: Ptr::new(c"minimize: unknown reducer is an error".as_ptr()),
        json: Ptr::new(c"{\"stages\": {\"minimize\": {\"reducers\": [\"statements\", \"shrink\"]}}}".as_ptr()),
        expect: Ptr::new(c"unknown reducer \"shrink\"".as_ptr()),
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
    pub kind: Ptr<i8>,
    pub reason: Ptr<i8>,
}

pub static UNGENERATED_KINDS: rt::Const<[UngeneratedKind; 4]> = rt::Const::new([
    UngeneratedKind {
        kind: Ptr::new(c"Program".as_ptr()),
        reason: Ptr::new(c"the root of every tree, never inside generated code".as_ptr()),
    },
    UngeneratedKind {
        kind: Ptr::new(c"EmptyStatement".as_ptr()),
        reason: Ptr::new(c"`;` has no behaviour to test".as_ptr()),
    },
    UngeneratedKind {
        kind: Ptr::new(c"DebuggerStatement".as_ptr()),
        reason: Ptr::new(c"`debugger;` does nothing without an attached debugger, and d8 runs without one".as_ptr()),
    },
    UngeneratedKind {
        kind: Ptr::new(c"ImportExpression".as_ptr()),
        reason: Ptr::new(c"import() loads module files, and a fuzzed program is one script without modules".as_ptr()),
    },
]);

/// Which node kinds appear in the code of any generator.
pub unsafe fn generated_kinds(ret: Ptr<VectorBool>) {
    rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
    let env = Environment::default();
    rt::scoped!(
        ProgramPtr,
        program = parse_or_die(
            Ptr::to(&mut rt::scoped(string::with_value(*PROGRAM.p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"selftest".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    ret.construct_with_bool(NUM_NODE_KINDS as usize, Ptr::to(&mut false));
    let _seen = rt::guard(ret);
    let range = generators.candidates();
    for g in rt::values(range.begin().__i, range.end().__i) {
        for i in 0..KIND_SAMPLES {
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                out = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            // The statements live in the tree's arena: keep the tree.
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = generate_sample(g, i, program.deref(), generators.deref(), env, out.p()));
            if eq_unique_ptr(tree, Ptr::null()) {
                continue;
            }
            for statement in rt::values(out.begin_mut().__i, out.end_mut().__i) {
                walk(statement.cast(), move |node: Ptr<Node>| -> bool {
                    Ptr::to(&mut ret.index_mut(node.kind as usize)).assign(true);
                    true
                });
            }
        }
    }
    core::mem::forget(_seen);
}

pub unsafe fn check_edge_cases(checker: Ptr<Checker>) {
    // Lexer & Parser edge cases: invalid UTF-8, invalid numeric literals,
    // `for (await using of ...)` disambiguation, and deep expression chains.
    {
        let opts = ParseOptions::new();
        rt::scoped!(ParseError, err = ParseError::new());
        let rejected_overlong: bool = {
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, t = Parser::parse_script(string_view::of(c"let \xc0\xaf = 1;"), opts.p(), err.p()));
            eq_unique_ptr(t, Ptr::null())
                && {
                    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, t_2 = Parser::parse_script(string_view::of(c"let \xf4\x90\x80\x80 = 1;"), opts.p(), err.p()));
                    eq_unique_ptr(t_2, Ptr::null())
                }
        };
        checker.check(
            c"lexer: overlong and out-of-range UTF-8 sequences are rejected".p(),
            rejected_overlong,
            err.message.p(),
        );
        let mut bad_numbers: [Ptr<i8>; 7] = [
            c"let x = 0_1;".p(),
            c"let x = 07_7;".p(),
            c"let x = 0x1g;".p(),
            c"let x = 0b12;".p(),
            c"let x = 0o78;".p(),
            c"let x = 1n2;".p(),
            c"let x = 08a;".p(),
        ];
        let mut all_bad_rejected = true;
        for src in rt::values_in(bad_numbers.p()) {
            if !eq_unique_ptr(
                rt::scoped(Parser::parse_script(string_view::from_value(src), opts.p(), err.p())).0,
                Ptr::null(),
            ) {
                all_bad_rejected = false;
                break;
            }
        }
        checker.check(
            c"lexer: invalid numeric separators and trailing identifier chars are rejected".p(),
            all_bad_rejected,
            err.message.p(),
        );
        let for_await_using_ok: bool = {
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, t = Parser::parse_script(string_view::of(c"async function f(x) { for await (using of x) {} }"), opts.p(), err.p()));
            rt::temp!(t_2, unique_ptr<Tree, default_delete<Tree>>);
            rt::temp!(t_3, unique_ptr<Tree, default_delete<Tree>>);
            !eq_unique_ptr(t, Ptr::null())
                && !eq_unique_ptr(
                    *{
                        *t_2.p().m() = Parser::parse_script(
                            string_view::of(c"async function f(x) { for (await using y of x) {} }"),
                            opts.p(),
                            err.p(),
                        );
                        t_2.live()
                    },
                    Ptr::null(),
                )
                && !eq_unique_ptr(
                    *{
                        *t_3.p().m() = Parser::parse_script(
                            string_view::of(c"async function f(x) { for (await using of of x) {} }"),
                            opts.p(),
                            err.p(),
                        );
                        t_3.live()
                    },
                    Ptr::null(),
                )
                && {
                    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, t_4 = Parser::parse_script(string_view::of(c"for (using \\u006ff of []) {}"), opts.p(), err.p()));
                    !eq_unique_ptr(t_4, Ptr::null())
                }
        };
        checker.check(
            c"parser: for-await with 'using' identifier vs declaration".p(),
            for_await_using_ok,
            err.message.p(),
        );
        rt::scoped!(string, deep = string::with_value(c"let x = 0".p(), rt::zeroed!(allocator<i8>)));
        for _ in 0..1300i32 {
            deep.add_assign_2(c" + 1".p());
        }
        deep.add_assign_2(c";".p());
        let deep_rejected: bool = {
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, t = Parser::parse_script(deep.to_basic_string_view(), opts.p(), err.p()));
            eq_unique_ptr(t, Ptr::null()) && err.message.find_str(c"nesting".p(), 0) != usize::MAX
        };
        checker.check(c"parser: excessive binary expression nesting is rejected".p(), deep_rejected, err.message.p());
    }
    // JSON and Random edge cases.
    {
        rt::scoped!(JsonValue, val = JsonValue::new());
        rt::scoped!(string, err = string::new());
        let surrogate_not_swallowed = JsonValue::parse(string_view::of(c"\"\\uD800\\u0041\""), val.p(), err.p())
            && val.as_string().size() == 4
            && *val.as_string().back() as u8 == b'A';
        rt::scoped!(JsonValue, pos_huge = JsonValue::new());
        rt::scoped!(JsonValue, neg_huge = JsonValue::new());
        let clamp_ok = JsonValue::parse(string_view::of(c"1e100"), pos_huge.p(), err.p())
            && pos_huge.as_int() == isize::MAX
            && JsonValue::parse(string_view::of(c"-1e100"), neg_huge.p(), err.p())
            && neg_huge.as_int() == isize::MIN;
        checker.check(
            c"json: non-surrogate \\u after high surrogate and out-of-range as_int()".p(),
            surrogate_not_swallowed && clamp_ok,
            err.p(),
        );
        let mut rng = Random::new(42);
        rng.range(-isize::MAX - 1, isize::MAX);
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::from_initializer_list(initializer_list::<f64>::of(&[1.0, 0.0])));
        let mut weighted_ok = true;
        for _ in 0..32i32 {
            if rng.weighted(weights.p()) != 0 {
                weighted_ok = false;
            }
        }
        checker.check(
            c"random: full int64 Range and trailing zero weight in Weighted".p(),
            weighted_ok,
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
    }
    // CodeGen recursion cap under adversarial tunable settings.
    let reg = TunableRegistry::instance();
    rt::scoped!(string, err = string::new());
    let set_ok = reg.set(string_view::of(c"codegen.argument.reuse_chance"), 0.0, err.p())
        && reg.set(string_view::of(c"codegen.value.variable_chance"), 0.0, err.p())
        && reg.set(string_view::of(c"codegen.argument.optional_stop_chance"), 0.0, err.p())
        && reg.set(string_view::of(c"codegen.expression.max_depth"), 16.0, err.p())
        && reg.set(string_view::of(c"codegen.argument.max_depth"), 16.0, err.p())
        && reg.set(string_view::of(c"codegen.max_expr_depth"), 10.0, err.p());
    rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
    let env = Environment::default();
    let mut rng = Random::new(12345);
    let mut depth_ok = set_ok;
    let mut i: i32 = 0;
    while i < 300 && depth_ok {
        {
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = make_unique::<_, unique_ptr<Tree, default_delete<Tree>>>(Tree::new()));
            tree.set_root(tree.make_program(-1, -1));
            rt::object!(builder = Builder::construct(tree.get(), rng.p()));
            rt::object!(ctx = GenContext::construct(builder, generators.deref(), env));
            let cg = CodeGen::new(ctx);
            let e1 = cg.expression(0);
            let e2 = cg.builtin_call();
            let e3 = cg.construct(js_type::UNKNOWN);
            if ctx.expr_depth != 0 || e1.is_null() || e2.is_null() || e3.is_null() {
                depth_ok = false;
                break;
            }
            tree.root().body.push_back_move(cg.stmt(e1));
            tree.root().body.push_back_move(cg.stmt(e2));
            tree.root().body.push_back_move(cg.stmt(e3));
            rt::scoped!(ParseError, parse_err = ParseError::new());
            if {
                let mut t = rt::room!(PrintOptions);
                rt::object!(
                    string,
                    t_2 = print(tree.root().cast(), {
                        t = PrintOptions::new();
                        t.p()
                    })
                );
                rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, t_3 = Parser::parse_script(t_2.to_basic_string_view(), Ptr::to(&mut ParseOptions::new()), parse_err.p()));
                eq_unique_ptr(t_3, Ptr::null())
            } {
                err.assign_str_str_2(parse_err.message.p());
                depth_ok = false;
            }
        }
        i += 1;
    }
    reg.reset();
    checker.check(c"codegen: expression recursion depth stays bounded".p(), depth_ok, err.p());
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
pub unsafe fn run_selection_checks(checker: Ptr<Checker>, testdata_dir: Ptr<string>, write_golden: bool) {
    // Defaults everywhere before the traces are compared.
    TunableRegistry::instance().reset();
    check_config_errors(checker);
    check_stage_config(checker);
    check_strategy_blocks(checker);
    rt::object!(string, mut dir = add_string_copy(testdata_dir, c"/selection".p()));
    rt::scoped!(string, error = string::new());
    if write_golden && !make_directories(dir.p(), error.p()) {
        checker.check(c"selection: create golden directory".p(), false, error.p());
        return;
    }
    rt::scoped!(unique_ptr<MutatorSet, default_delete<MutatorSet>>, mutators = MutatorSet::create_default());
    rt::scoped!(unique_ptr<GeneratorSet, default_delete<GeneratorSet>>, generators = GeneratorSet::create_default());
    let env = Environment::default();
    {
        rt::scoped!(
            string,
            t = string::with_value(c"selection: mutator picks match the golden trace".p(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(string, t_3 = add_string_copy(dir.p(), c"/mutators.trace".p()));
        rt::object!(string, t_2 = trace_mutator_picks(mutators.deref()));
        compare_or_write(checker, t.p(), t_3, t_2, write_golden);
    }
    {
        rt::scoped!(
            string,
            t = string::with_value(
                c"selection: generator picks match the golden trace".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = add_string_copy(dir.p(), c"/generators.trace".p()));
        rt::object!(string, t_3 = trace_generator_picks(generators.deref(), env));
        compare_or_write(checker, t.p(), t_2, t_3, write_golden);
    }
    {
        rt::scoped!(
            string,
            t = string::with_value(
                c"selection: CodeGen insertions match the golden trace".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = add_string_copy(dir.p(), c"/codegen.trace".p()));
        rt::object!(string, t_3 = trace_code_gen(mutators.deref(), generators.deref(), env));
        compare_or_write(checker, t.p(), t_2, t_3, write_golden);
    }
    {
        rt::scoped!(
            string,
            t = string::with_value(
                c"components: every generator's output matches the golden trace".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = add_string_copy(dir.p(), c"/generator_outputs.trace".p()));
        rt::object!(string, t_3 = trace_generator_outputs(generators.deref(), env));
        compare_or_write(checker, t.p(), t_2, t_3, write_golden);
    }
    {
        rt::scoped!(
            string,
            t = string::with_value(
                c"components: every mutator's output matches the golden trace".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = add_string_copy(dir.p(), c"/mutator_outputs.trace".p()));
        rt::object!(string, t_3 = trace_mutator_outputs(mutators.deref(), generators.deref(), env));
        compare_or_write(checker, t.p(), t_2, t_3, write_golden);
    }
    {
        let mut t = rt::room!([Ptr<i8>; 4]);
        *t.p().cast::<Ptr<i8>>().m() = c"uniform".p();
        *t.p().cast::<Ptr<i8>>().add(1).m() = c"recency".p();
        *t.p().cast::<Ptr<i8>>().add(2).m() = c"tournament".p();
        *t.p().cast::<Ptr<i8>>().add(3).m() = c"productive".p();
        let range = initializer_list::<Ptr<i8>>::of(t.p().raw());
        for at_1 in rt::each(range.begin(), range.end()) {
            rt::scoped!(string, name = string::with_value(*at_1, rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, check = string::with_value(c"selection: scheduler '".p(), rt::zeroed!(allocator<i8>)));
            check.add_assign(name.p());
            check.add_assign_2(c"' picks match the golden trace".p());
            rt::scoped!(string, path = string::new_copy(dir.p()));
            path.add_assign_2(c"/scheduler_".p());
            path.add_assign(name.p());
            path.add_assign_2(c".trace".p());
            rt::object!(string, t_2 = trace_scheduler(name.p()));
            compare_or_write(checker, check.p(), path.p(), t_2, write_golden);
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
pub unsafe fn run_node_kind_checks(checker: Ptr<Checker>) {
    TunableRegistry::instance().reset();
    rt::object!(VectorBool, seen = generated_kinds());
    rt::scoped!(vector<string, allocator<string>>, missing = vector::<string, allocator<string>>::new());
    rt::scoped!(vector<string, allocator<string>>, stale = vector::<string, allocator<string>>::new());
    for i in 0..NUM_NODE_KINDS {
        let mut name = node_kind_name(NodeKind::from_raw(i as u8));
        let listed = any_of_4(
            begin::<UngeneratedKind, 4>(UNGENERATED_KINDS.p()),
            end::<UngeneratedKind, 4>(UNGENERATED_KINDS.p()),
            {
                let name = name.p();
                move |k: UngeneratedKind| {
                    eq_str(Ptr::to(&mut rt::scoped(string::with_value(k.kind, rt::zeroed!(allocator<i8>))).0), *name)
                }
            },
        );
        if !seen.index(i as usize) && !listed {
            missing.emplace_back_with_arg_3::<Ptr<Ptr<i8>>, _>(name.p());
        }
        if seen.index(i as usize) && listed {
            stale.emplace_back_with_arg_3::<Ptr<Ptr<i8>>, _>(name.p());
        }
    }
    let join = |ret: Ptr<string>, names: Ptr<vector<string, allocator<string>>>| {
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        for name in rt::each(names.begin().__i, names.end().__i) {
            rt::object!(
                string,
                t = add_str_copy(if ret.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c", ".p() }, name)
            );
            ret.add_assign(t);
        }
        core::mem::forget(_out);
    };
    {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        checker.check(c"node kinds: every FAST node kind comes out of a generator".p(), missing.empty(), {
            if missing.empty() {
                string_printf(t_2.p(), c"%d kinds".p(), rt::va!(NUM_NODE_KINDS));
            } else {
                join(t.p(), missing.p());
                add_str(t_3.p(), c"no generator produces ".p(), t.live());
                add_string(
                    t_2.p(),
                    t_3.live(),
                    c" (add a generator, or list the kind in kUngeneratedKinds with a reason)".p(),
                );
            }
            t_2.live()
        });
    }
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    checker.check(c"node kinds: the list of ungenerated kinds is up to date".p(), stale.empty(), {
        if stale.empty() {
            *t_3.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        } else {
            join(t.p(), stale.p());
            add_str(t_2.p(), c"generators now produce ".p(), t.live());
            add_string(t_3.p(), t_2.live(), c": remove them from kUngeneratedKinds".p());
        }
        t_3.live()
    });
}

/// Offline: every preset in experimental/redline/presets loads and names only
/// existing strategies, mutators and generators. Skipped if the directory is not
/// found.
pub unsafe fn run_preset_checks(checker: Ptr<Checker>) {
    rt::object!(
        string,
        dir = redline_data_dir(Ptr::to(
            &mut rt::scoped(string::with_value(c"presets".p(), rt::zeroed!(allocator<i8>))).0
        ))
    );
    checker.check(c"presets: locate experimental/redline/presets".p(), !dir.empty(), dir);
    if dir.empty() {
        return;
    }
    rt::object!(vector<string, allocator<string>>, files = list_files(dir, Ptr::to(&mut rt::scoped(string::with_value(c".json".p(), rt::zeroed!(allocator<i8>))).0)));
    checker.check(c"presets: the directory has presets".p(), !files.empty(), dir);
    for path in rt::each(files.begin_mut().__i, files.end_mut().__i) {
        // The same path as `redline fuzz --preset=FILE`: the preset, then
        // the validation that every configuration goes through.
        rt::object!(string, mut arg = add_str_copy(c"--preset=".p(), path));
        let mut argv: [Ptr<i8>; 3] = [c"redline".p(), c"fuzz".p(), arg.c_str()];
        rt::object!(flags = Flags::parse(3, argv.p().cast(), 2));
        rt::object!(config = FuzzConfig::construct());
        rt::scoped!(string, error = string::new());
        let ok = FuzzConfig::load(flags, config, error.p(), /* for_run= */ false);
        {
            rt::object!(string, t = base_name(path));
            rt::object!(string, t_2 = add_str(c"presets: ".p(), t));
            rt::object!(string, t_3 = add_string(t_2, c" loads".p()));
            checker.check(t_3.c_str(), ok, error.p());
        }
        // The flag --d8-args keeps the d8_extra_args of the preset. A d8_args
        // key in --config removes them.
        rt::scoped!(string, text = string::new());
        rt::scoped!(JsonValue, json = JsonValue::new());
        if !ok
            || !read_file_to_string(path, text.p(), error.p())
            || !JsonValue::parse(text.to_basic_string_view(), json.p(), error.p())
            || !json.get(string_view::of(c"d8_extra_args")).is_array()
            || json.get(string_view::of(c"d8_extra_args")).as_array().empty()
        {
            continue;
        }
        rt::scoped!(string, preset_flags = string::new());
        let range = json.get(string_view::of(c"d8_extra_args")).as_array();
        for flag in rt::each(range.begin().__i, range.end().__i) {
            if flag.is_string() {
                rt::object!(string, t = add_str_copy(c" ".p(), flag.as_string()));
                preset_flags.add_assign(t);
            }
        }
        rt::object!(
            string,
            got = loaded_d8_args(initializer_list::<string>::of(
                &rt::scoped([
                    string::new_copy(arg.p()),
                    string::with_value(c"--d8-args=--base-a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"--d8-extra-args=--extra-b".p(), rt::zeroed!(allocator<i8>))
                ])
                .0
            ))
        );
        {
            rt::object!(string, t = base_name(path));
            rt::object!(string, t_2 = add_str(c"presets: --d8-args keeps the d8_extra_args of ".p(), t));
            let a = t_2.c_str();
            rt::object!(string, t_3 = add_str_copy(c"--base-a".p(), preset_flags.p()));
            rt::object!(string, t_4 = add_string(t_3, c" --extra-b".p()));
            checker.check(a, eq(got, t_4), got);
        }
        {
            rt::scoped!(
                [string; 4],
                t = [
                    string::new_copy(arg.p()),
                    string::with_value(*D8_ARGS_CONFIG.p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"--d8-args=--base-a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"--d8-extra-args=--extra-b".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            rt::object!(string, t_2 = loaded_d8_args(initializer_list::<string>::of(t.p().raw())));
            got.assign_move(t_2);
        }
        rt::object!(string, t = base_name(path));
        rt::object!(string, t_2 = add_str(c"presets: a d8_args key removes the d8_extra_args of ".p(), t));
        checker.check(t_2.c_str(), eq_str(got, c"--base-a --extra-a --extra-b".p()), got);
    }
    TunableRegistry::instance().reset();
}
