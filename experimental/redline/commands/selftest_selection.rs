// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_selection.cc

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::core_::builder::JsType;
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry};
use crate::experimental::redline::engine::amplifier::{AmplifyStrategy, stress_runs_for};
use crate::imports::abort;
use crate::lib::algorithm::{any_of_ptr, count};
use crate::lib::atomic::AtomicUsize;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::functional::{function_2, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin_const, end_const, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, eq_x, eq_x_const, make_unique, shared_ptr};
use crate::lib::string::{
    CharTraitsI8, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string, eq,
    eq_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorF64Allocator, VectorJsonValue, VectorStrAllocator, VectorStringAllocator, VectorStringPairAllocatorF64,
    VectorStringPairAllocatorJsonValue, VectorTunable,
};
use crate::src::copies::lib::vector;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::third_party::libc__::src::src::string::to_string_f64;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::file_util::{
    base_name, list_files, make_directories, read_file_to_string, redline_data_dir, write_string_to_file,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::flags::Flags;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json::{json_pretty, json_quote};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::{redline_error, string_printf};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_checker::Checker;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelectorSettings, AdaptiveSelectorVtable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{Builder, BuilderSlot};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::{Component, ComponentStats};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::Environment;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::{Lineage, Program};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::{SelectionConfig, Selector, SelectorRegistry};
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::Corpus;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier::{create_amplify_strategy, wrap_in_try};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::config::{FuzzConfig, FuzzConfigDetail};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::prelude::default_prelude;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::stages::{CaptureRule, CaptureTrigger, Stage};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    ExpressionStatement, NUM_NODE_KINDS, Node, NodeKind, Statement, TryStatement, node_kind_name, walk,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::{PrintOptions, print};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::CodeGen;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::{FnGenerator, make_gen_context};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::MutatorSet;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutators::apply_mutation;
#[cfg(feature = "redline")]
use crate::lib::memory::{UniquePtrGeneratorSet, UniquePtrMutatorSet, UniquePtrProgramSelector, UniquePtrTree};
#[cfg(feature = "redline")]
use crate::lib::vector::{
    VectorCaptureTrigger, VectorExploreProbe, VectorFakeComponent, VectorGeneratorPtrAllocator,
    VectorMutatorPtrAllocator, VectorStatementPtrAllocator,
};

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

#[cfg(feature = "redline")]
pub unsafe fn parse_or_die(source: *const basic_string<i8>, origin: *const basic_string<i8>) -> shared_ptr<Program> {
    rt::object!(lineage = Lineage::construct());
    <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).origin, origin);
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    let mut program: shared_ptr<Program> = {
        rt::temp!(t, Lineage);
        Program::parse(
            <basic_string<i8>>::to_string_view(source),
            {
                Lineage::construct_copy(t.p(), lineage);
                t.live()
            },
            error,
        )
    };
    let _program = rt::guard(&raw mut program);
    if eq_x::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
        redline_error!(
            c"selftest".as_ptr(),
            c"selection check program does not parse: %s".as_ptr(),
            <basic_string<i8>>::c_str(error)
        );
        abort();
    }
    core::mem::forget(_program);
    program
}

// --- the four traces ------------------------------------------------------

/// Which mutator is applied: MutatorSet::pick with and without a partner.
#[cfg(feature = "redline")]
pub unsafe fn trace_mutator_picks(ret: *mut basic_string<i8>, mutators: *const MutatorSet) {
    let mut rng = Random::new(SEED);
    <basic_string<i8>>::construct(ret);
    let _trace = rt::guard(ret);
    for i in 0..MUTATOR_PICKS {
        let has_partner = i % 3 != 0;
        let m = MutatorSet::pick(mutators, &raw mut rng, has_partner);
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"%d\t%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if has_partner { 1i32 } else { 0i32 },
                    if !m.is_null() {
                        <basic_string<i8>>::c_str(Component::name(m as *const Component))
                    } else {
                        c"-".as_ptr()
                    }
                ),
            );
            <basic_string<i8>>::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which generator is chosen for a random insertion slot of the fixed
/// program: GeneratorSet::pick.
#[cfg(feature = "redline")]
pub unsafe fn trace_generator_picks(
    ret: *mut basic_string<i8>,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let mut rng = Random::new(SEED);
    rt::scoped!(shared_ptr<Program, *const Program>, program = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, shared_ptr<Program>);
        <basic_string<i8>>::construct_with_s(t.p(), *PROGRAM.p(), rt::zeroed!(allocator<i8>));
        *t_3.p() = parse_or_die(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        shared_ptr::<Program, *const Program>::from_shared_ptr_move(t_3.live())
    });
    <basic_string<i8>>::construct(ret);
    let _trace = rt::guard(ret);
    for i in 0..GENERATOR_PICKS {
        rt::scoped!(UniquePtrTree, tree = Program::copy_tree(program.arrow()));
        rt::object!(builder = Builder::construct(tree.get(), &raw mut rng));
        let slot = Builder::random_insertion_slot(builder);
        if !BuilderSlot::valid(&raw const slot) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"%d\t(no slot)\n".as_ptr(), rt::va!(i));
                <basic_string<i8>>::add_assign(ret, t.live());
            }
            continue;
        }
        rt::object!(GenContext, ctx = make_gen_context(builder, &raw const slot, generators, env));
        let g = GeneratorSet::pick(generators, ctx);
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !g.is_null() {
                        <basic_string<i8>>::c_str(Component::name(g as *const Component))
                    } else {
                        c"-".as_ptr()
                    }
                ),
            );
            <basic_string<i8>>::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which generators CodeGen inserts, through the whole mutator (its own
/// generator filter and slot choice included): the `detail` of each mutation.
#[cfg(feature = "redline")]
pub unsafe fn trace_code_gen(
    ret: *mut basic_string<i8>,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let codegen = MutatorSet::find(
        mutators,
        basic_string_view::<i8, CharTraitsI8> { __data: c"CodeGen".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    );
    if codegen.is_null() {
        <basic_string<i8>>::construct_with_s(ret, c"(no CodeGen mutator)\n".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let mut rng = Random::new(SEED);
    rt::scoped!(shared_ptr<Program, *const Program>, program = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, shared_ptr<Program>);
        <basic_string<i8>>::construct_with_s(t.p(), *PROGRAM.p(), rt::zeroed!(allocator<i8>));
        *t_3.p() = parse_or_die(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        shared_ptr::<Program, *const Program>::from_shared_ptr_move(t_3.live())
    });
    <basic_string<i8>>::construct(ret);
    let _trace = rt::guard(ret);
    for i in 0..CODE_GEN_MUTATIONS {
        rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
        rt::scoped!(
            UniquePtrTree,
            tree = apply_mutation(
                codegen,
                program.deref(),
                &rt::scoped(shared_ptr::<Program, *const Program>::from_mutrtcvoid_2(
                    std::ptr::null_mut::<rt::c_void>()
                ))
                .0,
                &raw mut rng,
                env,
                generators,
                /* rounds= */ 1,
                detail,
                std::ptr::null_mut::<VectorExploreProbe>()
            )
        );
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                        <basic_string<i8>>::c_str(detail)
                    } else {
                        c"noop".as_ptr()
                    }
                ),
            );
            <basic_string<i8>>::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which corpus program a scheduler picks next and which partner it offers,
/// with the feedback a fuzzing session would give (every 7th mutation
/// "interesting").
#[cfg(feature = "redline")]
pub unsafe fn trace_scheduler(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    let registry = SelectorRegistry::<Program>::instance();
    rt::scoped!(
        UniquePtrProgramSelector,
        seeds = {
            rt::temp!(t, SelectionConfig);
            let v = t.p();
            <basic_string<i8>>::construct_copy(&raw mut (*v).strategy, name);
            JsonValue::construct(&raw mut (*v).params);
            SelectorRegistry::<Program>::create(registry, t.live(), error)
        }
    );
    if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(seeds, std::ptr::null_mut::<rt::c_void>())
    {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"(".as_ptr(), error);
            add_move_str(ret, t.live(), c")\n".as_ptr());
        }
        return;
    }
    rt::scoped!(
        UniquePtrProgramSelector,
        partners = {
            rt::temp!(t, SelectionConfig);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).strategy,
                c"uniform-partner".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            JsonValue::construct(&raw mut (*v).params);
            SelectorRegistry::<Program>::create(registry, t.live(), error)
        }
    );
    if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(
        partners,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"(".as_ptr(), error);
            add_move_str(ret, t.live(), c")\n".as_ptr());
        }
        return;
    }
    rt::object!(
        corpus = Corpus::construct(
            UniquePtrProgramSelector::new_move(&raw mut seeds),
            UniquePtrProgramSelector::new_move(&raw mut partners)
        )
    );
    for i in 0..CORPUS_PROGRAMS {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, shared_ptr<Program, *const Program>);
            string_printf(t.p(), c"let v%d = %d;\n".as_ptr(), rt::va!(i, i));
            *t_3.p() = Corpus::add(
                corpus,
                parse_or_die(t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
            );
            t_3.live();
        }
    }
    let mut rng = Random::new(SEED);
    <basic_string<i8>>::construct(ret);
    let _trace = rt::guard(ret);
    for i in 0..CORPUS_PICKS {
        rt::scoped!(shared_ptr<Program, *const Program>, parent = Corpus::pick(corpus, &raw mut rng));
        if eq_x_const::<Program>(parent, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"%d\t-\t-\n".as_ptr(), rt::va!(i));
                <basic_string<i8>>::add_assign(ret, t.live());
            }
            continue;
        }
        rt::scoped!(shared_ptr<Program, *const Program>, partner = Corpus::pick_partner(corpus, parent.deref(), &raw mut rng));
        Corpus::on_result(corpus, parent.deref(), i % 7 == 0);
        {
            rt::temp!(t, basic_string<i8>);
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
            <basic_string<i8>>::add_assign(ret, t.live());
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

pub unsafe fn glimpse(ret: *mut basic_string<i8>, source: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    for c in rt::values(<basic_string<i8>>::begin_const(source).__i, <basic_string<i8>>::end_const(source).__i) {
        if <basic_string<i8>>::size(ret) >= 70 {
            break;
        }
        <basic_string<i8>>::add_assign_i8(ret, if c as u8 == b'\n' || c == 9 { b' ' as i8 } else { c });
    }
    core::mem::forget(_out);
}

/// Sample `i` of generator `g`: inserts its code at a random place of a copy
/// of `program`. Returns the tree and the generated statements in `*out`, or
/// nullptr if the generator produced nothing.
#[cfg(feature = "redline")]
pub unsafe fn generate_sample(
    g: *mut Generator,
    i: i32,
    program: *const Program,
    generators: *const GeneratorSet,
    env: *const Environment,
    out: *mut VectorStatementPtrAllocator,
) -> UniquePtrTree {
    let mut rng = Random::new(SEED.wrapping_add((i as usize).wrapping_mul(7919)).wrapping_add(Program::hash_source(
        <basic_string<i8>>::to_string_view(Component::name(g as *const Component)),
    )));
    rt::scoped!(UniquePtrTree, tree = Program::copy_tree(program));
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
        if FnGenerator::generate(g as *mut FnGenerator, ctx, out) && !VectorStatementPtrAllocator::empty(out) {
            Builder::insert_all(builder, &raw const slot, out);
            return UniquePtrTree::new_move(&raw mut tree);
        }
        break;
    }
    UniquePtrTree::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[cfg(feature = "redline")]
pub unsafe fn trace_generator_outputs(
    ret: *mut basic_string<i8>,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    rt::scoped!(
        shared_ptr<Program>,
        program = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), *PROGRAM.p(), rt::zeroed!(allocator<i8>));
            parse_or_die(t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        }
    );
    <basic_string<i8>>::construct(ret);
    let _trace = rt::guard(ret);
    let range = GeneratorSet::candidates(generators);
    for g in rt::values(
        VectorGeneratorPtrAllocator::begin_const(range).__i,
        VectorGeneratorPtrAllocator::end_const(range).__i,
    ) {
        for i in 0..OUTPUTS_PER_COMPONENT {
            rt::scoped!(VectorStatementPtrAllocator, out = VectorStatementPtrAllocator::new());
            rt::scoped!(UniquePtrTree, tree = generate_sample(g, i, program.deref(), generators, env, &raw mut out));
            let mut result = rt::room!(basic_string<i8>);
            if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                print(&raw mut result, Tree::root(tree.arrow()) as *const Node, &PrintOptions::new());
            } else {
                <basic_string<i8>>::construct_with_s(&raw mut result, c"noop".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                string_printf(
                    t_2.p(),
                    c"%s\t%d\t%016llx\t%s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(Component::name(g as *const Component)),
                        i,
                        Program::hash_source(<basic_string<i8>>::to_string_view(&raw const result)) as u64,
                        <basic_string<i8>>::c_str({
                            glimpse(t.p(), &raw const result);
                            t.live()
                        })
                    ),
                );
                <basic_string<i8>>::add_assign(ret, t_2.live());
            }
        }
    }
    core::mem::forget(_trace);
}

#[cfg(feature = "redline")]
pub unsafe fn trace_mutator_outputs(
    ret: *mut basic_string<i8>,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    rt::scoped!(
        shared_ptr<Program>,
        program = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), *PROGRAM.p(), rt::zeroed!(allocator<i8>));
            parse_or_die(t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        }
    );
    rt::scoped!(
        shared_ptr<Program>,
        partner = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"function g(x) { return x * 2; }\nlet q = [g(1), g(2)];\nlet m = new Map([[1, 'a']]);\n".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            parse_or_die(t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        }
    );
    <basic_string<i8>>::construct(ret);
    let _trace = rt::guard(ret);
    let range = MutatorSet::candidates(mutators);
    for m in
        rt::values(VectorMutatorPtrAllocator::begin_const(range).__i, VectorMutatorPtrAllocator::end_const(range).__i)
    {
        for i in 0..OUTPUTS_PER_COMPONENT {
            let mut rng = Random::new((SEED + i as usize * 7919).wrapping_add(Program::hash_source(
                <basic_string<i8>>::to_string_view(Component::name(m as *const Component)),
            )));
            rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
            rt::scoped!(
                UniquePtrTree,
                tree = apply_mutation(
                    m,
                    program.deref(),
                    &rt::scoped(shared_ptr::<Program, *const Program>::from_shared_ptr_2(partner)).0,
                    &raw mut rng,
                    env,
                    generators,
                    /* rounds= */ 1,
                    detail,
                    std::ptr::null_mut::<VectorExploreProbe>()
                )
            );
            let mut result = rt::room!(basic_string<i8>);
            if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                print(&raw mut result, Tree::root(tree.arrow()) as *const Node, &PrintOptions::new());
            } else {
                <basic_string<i8>>::construct_with_s(&raw mut result, c"noop".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                string_printf(
                    t_2.p(),
                    c"%s\t%d\t%016llx\t%s\t%s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(Component::name(m as *const Component)),
                        i,
                        Program::hash_source(<basic_string<i8>>::to_string_view(&raw const result)) as u64,
                        <basic_string<i8>>::c_str(detail),
                        <basic_string<i8>>::c_str({
                            glimpse(t.p(), &raw const result);
                            t.live()
                        })
                    ),
                );
                <basic_string<i8>>::add_assign(ret, t_2.live());
            }
        }
    }
    core::mem::forget(_trace);
}

// --- golden comparison ------------------------------------------------------

/// Returns the first line that differs, formatted for a FAIL message.
#[cfg(feature = "redline")]
pub unsafe fn first_difference(
    ret: *mut basic_string<i8>,
    expected: *const basic_string<i8>,
    actual: *const basic_string<i8>,
) {
    let mut line: usize = 1;
    let mut i: usize = 0;
    while i < <basic_string<i8>>::size(expected)
        && i < <basic_string<i8>>::size(actual)
        && *<basic_string<i8>>::index(expected, i) == *<basic_string<i8>>::index(actual, i)
    {
        if *<basic_string<i8>>::index(expected, i) as u8 == b'\n' {
            line = line.wrapping_add(1);
        }
        i += 1;
    }
    let line_at = FirstDifferenceClosure { _empty: 0 };
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        string_printf(
            ret,
            c"first difference at line %zu: golden '%s', now '%s'".as_ptr(),
            rt::va!(
                line,
                <basic_string<i8>>::c_str({
                    FirstDifferenceClosure::call(t.p(), &raw const line_at, expected, i);
                    t.live()
                }),
                <basic_string<i8>>::c_str({
                    FirstDifferenceClosure::call(t_2.p(), &raw const line_at, actual, i);
                    t_2.live()
                })
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstDifferenceClosure {
    pub _empty: u8,
}

impl FirstDifferenceClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, s: *const basic_string<i8>, pos: usize) {
        let mut start = <basic_string<i8>>::rfind_2(s, b'\n' as i8, if pos == 0 { 0 } else { pos - 1 });
        start = if start == usize::MAX { 0 } else { start + 1 };
        let end = <basic_string<i8>>::find_2(s, b'\n' as i8, pos);
        <basic_string<i8>>::substr(
            ret,
            s,
            start,
            (if end == usize::MAX { <basic_string<i8>>::size(s) } else { end }).wrapping_sub(start),
        );
    }
}

/// Removes the spaces and tabs at the end of each line. Gerrit marks trailing
/// whitespace, so the golden files must not have it.
pub unsafe fn strip_trailing_whitespace(ret: *mut basic_string<i8>, text: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::reserve(ret, <basic_string<i8>>::size(text));
    let mut start: usize = 0;
    while start < <basic_string<i8>>::size(text) {
        let newline = <basic_string<i8>>::find_2(text, b'\n' as i8, start);
        let end: usize = if newline == usize::MAX { <basic_string<i8>>::size(text) } else { newline };
        let mut last = end;
        while last > start
            && (*<basic_string<i8>>::index(text, last - 1) as u8 == b' '
                || *<basic_string<i8>>::index(text, last - 1) == 9)
        {
            last -= 1;
        }
        <basic_string<i8>>::append_with_pos(ret, text, start, last.wrapping_sub(start));
        if newline == usize::MAX {
            break;
        }
        <basic_string<i8>>::add_assign_i8(ret, b'\n' as i8);
        start = newline + 1;
    }
    core::mem::forget(_out);
}

#[cfg(feature = "redline")]
pub unsafe fn compare_or_write(
    checker: *mut Checker,
    check_name: *const basic_string<i8>,
    path: *const basic_string<i8>,
    raw_trace: *const basic_string<i8>,
    write_golden: bool,
) {
    rt::object!(basic_string<i8>, trace = strip_trailing_whitespace(raw_trace));
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if write_golden {
        let ok = write_string_to_file(path, <basic_string<i8>>::to_string_view(trace), error);
        {
            rt::temp!(t, basic_string<i8>);
            Checker::check(checker, <basic_string<i8>>::c_str(check_name), ok, {
                if ok {
                    add_str(t.p(), c"written: ".as_ptr(), path);
                } else {
                    <basic_string<i8>>::construct_copy(t.p(), error);
                }
                t.live()
            });
        }
        return;
    }
    rt::object!(basic_string<i8>, golden = <basic_string<i8>>::construct());
    if !read_file_to_string(path, golden, error) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Checker::check(checker, <basic_string<i8>>::c_str(check_name), false, {
                add_move_str(
                    t_2.p(),
                    {
                        add_move(
                            t_3.p(),
                            {
                                add_move_str(
                                    t_4.p(),
                                    {
                                        add_str(t.p(), c"cannot read ".as_ptr(), path);
                                        t.live()
                                    },
                                    c" (".as_ptr(),
                                );
                                t_4.live()
                            },
                            error,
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
    if eq(golden, trace) {
        let lines = count::<__wrap_iter<*const i8>, *const i8>(
            <basic_string<i8>>::begin_const(trace),
            <basic_string<i8>>::end_const(trace),
            &(b'\n' as i8),
        ) as usize;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Checker::check(checker, <basic_string<i8>>::c_str(check_name), true, {
                string_printf(
                    t_2.p(),
                    c"%zu picks identical to %s".as_ptr(),
                    rt::va!(
                        lines,
                        <basic_string<i8>>::c_str({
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
        rt::temp!(t, basic_string<i8>);
        Checker::check(checker, <basic_string<i8>>::c_str(check_name), false, {
            first_difference(t.p(), golden, trace);
            t.live()
        });
    }
}

/// Parses a JSON `selection` block the way FuzzConfig::load does and runs the
/// startup validation. Returns the error message ("" when accepted).
#[cfg(feature = "redline")]
pub unsafe fn selection_error(ret: *mut basic_string<i8>, selection_json: *const basic_string<i8>) {
    let mut text = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        add_str(t.p(), c"{\"selection\": ".as_ptr(), selection_json);
        add_move_str(&raw mut text, t.live(), c"}".as_ptr());
    }
    let _text = rt::guard(&raw mut text);
    rt::object!(json = JsonValue::construct());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !JsonValue::parse(<basic_string<i8>>::to_string_view(&raw const text), json, error) {
        add_str(ret, c"test bug, invalid JSON: ".as_ptr(), error);
        return;
    }
    rt::object!(config = FuzzConfig::construct());
    // The JSON part of the real loader, then the startup validation that
    // load() runs last.
    if !FuzzConfig::load_json_for_test(json, config, error) {
        <basic_string<i8>>::construct_move(ret, error);
        return;
    }
    if FuzzConfig::validate_selection(&raw const (*config).selection, error) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::construct_copy(ret, error);
    }
}

#[cfg(feature = "redline")]
pub unsafe fn check_config_errors(checker: *mut Checker) {
    for c in rt::each_in(CHECK_CONFIG_ERRORS_CASES.p()) {
        rt::local!(error, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), (*c).json, rt::zeroed!(allocator<i8>));
            selection_error(error, t.live());
        }
        let _error = rt::guard(error);
        let ok: bool = if (*c).accepted {
            <basic_string<i8>>::empty(error)
        } else {
            !<basic_string<i8>>::empty(error) && <basic_string<i8>>::find_str(error, (*c).expect, 0) != usize::MAX
        };
        {
            rt::temp!(t, basic_string<i8>);
            Checker::check(checker, (*c).name, ok, {
                if <basic_string<i8>>::empty(error) {
                    <basic_string<i8>>::construct_with_s(t.p(), c"accepted".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::construct_copy(t.p(), error);
                }
                t.live()
            });
        }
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
#[cfg(feature = "redline")]
pub unsafe fn check_stage_config(checker: *mut Checker) {
    let load = CheckStageConfigClosure { _empty: 0 };
    {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"{\"consecutive_mutations\": 9,\n                \"stages\": {\"prefix\": {\"min_values\": 3, \"extra_values\": 1, \"from_scratch\": false},\n                           \"mutate\": {\"consecutive\": 2, \"rounds\": 1, \"scratch_codegen\": 2, \"log\": \"events\",\n                                      \"capture\": {\"on\": \"timeout,invalid\", \"mutators\": [\"Input\"], \"max\": 3}},\n                           \"check\": {\"min_reruns\": 2, \"max_reruns\": 8, \"capture\": {\"on\": [\"flaky\"]}},\n                           \"minimize\": {\"enabled\": false, \"max_tests\": 12},\n                           \"publish\": {\"save_corpus\": false, \"stats\": false}}}".as_ptr(), rt::zeroed!(allocator<i8>));
            CheckStageConfigClosure::call(&raw mut error, &raw const load, t.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, VectorStringAllocator);
            <basic_string<i8>>::empty(&raw const error)
                && (*config).prefix_min_values == 3
                && (*config).prefix_extra_values == 1
                && !(*config).prefix_from_scratch
                && (*config).consecutive_mutations == 2
                && (*config).mutation_rounds == 1
                && (*config).scratch_codegen_links == 2
                && (*FuzzConfig::stage(config, Stage::Mutate)).events
                && VectorCaptureTrigger::size(&raw const (*FuzzConfig::stage(config, Stage::Mutate)).capture.on) == 2
                && vector::eq(&raw const (*FuzzConfig::stage(config, Stage::Mutate)).capture.mutators, {
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                <basic_string<i8>>::construct_with_s(
                                    t.p() as *mut basic_string<i8>,
                                    c"Input".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 1,
                        },
                    );
                    t_2.live()
                })
                && (*FuzzConfig::stage(config, Stage::Mutate)).capture.max == 3
                && (*config).min_reruns == 2
                && (*config).max_reruns == 8
                && CaptureRule::matches(
                    &raw const (*FuzzConfig::stage(config, Stage::Check)).capture,
                    CaptureTrigger::Flaky,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                )
                && !(*config).minimize
                && (*config).minimizer.max_tests == 12
                && !(*config).save_corpus
                && !(*FuzzConfig::stage(config, Stage::Publish)).stats
        };
        {
            rt::temp!(t, basic_string<i8>);
            Checker::check(checker, c"stages: block sets the stage parameters and wins over flat keys".as_ptr(), ok, {
                if <basic_string<i8>>::empty(&raw const error) {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const error);
                }
                t.live()
            });
        }
        // The block round-trips through to_json (what the start event records).
        rt::object!(again = JsonValue::construct());
        rt::object!(basic_string<i8>, parse_error = <basic_string<i8>>::construct());
        let round_trip: bool = {
            rt::temp!(t, basic_string<i8>);
            FuzzConfig::to_json(t.p(), config, FuzzConfigDetail::Compact);
            JsonValue::parse(<basic_string<i8>>::to_string_view(t.live()), again, parse_error)
                && JsonValue::get_int(
                    JsonValue::get(
                        JsonValue::get(
                            again,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"stages".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"mutate".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"consecutive".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    0,
                ) == 2
                && JsonValue::get_int(
                    JsonValue::get(
                        JsonValue::get(
                            again,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"stages".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"mutate".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"scratch_codegen".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    0,
                ) == 2
                && !JsonValue::get_bool(
                    JsonValue::get(
                        JsonValue::get(
                            again,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"stages".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"prefix".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"from_scratch".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    true,
                )
                && JsonValue::is_array(JsonValue::get(
                    JsonValue::get(
                        JsonValue::get(
                            JsonValue::get(
                                again,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"stages".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                            ),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"mutate".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"capture".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"on".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                ))
                && !JsonValue::get_bool(
                    JsonValue::get(
                        JsonValue::get(
                            again,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"stages".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"minimize".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"enabled".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    true,
                )
        };
        Checker::check(
            checker,
            c"stages: block round-trips through the recorded configuration".as_ptr(),
            round_trip,
            parse_error,
        );
    }
    for c in rt::each_in(CHECK_STAGE_CONFIG_CASES.p()) {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), (*c).json, rt::zeroed!(allocator<i8>));
            CheckStageConfigClosure::call(&raw mut error, &raw const load, t.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        Checker::check(
            checker,
            (*c).name,
            !<basic_string<i8>>::empty(&raw const error)
                && <basic_string<i8>>::find_str(&raw const error, (*c).expect, 0) != usize::MAX,
            &raw const error,
        );
    }
    // The flag form of a capture rule.
    {
        let mut stage = Stage::Pick;
        rt::scoped!(CaptureRule, rule = CaptureRule::new());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        let mut ok = CaptureRule::from_flag(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"mutate:timeout,crash:Splice,Combine:7".as_ptr(),
                __size: 37,
                _of: std::marker::PhantomData,
            },
            &raw mut stage,
            &raw mut rule,
            error,
        ) && matches!(stage, Stage::Mutate)
            && VectorCaptureTrigger::size(&raw const rule.on) == 2
            && VectorStringAllocator::size(&raw const rule.mutators) == 2
            && rule.max == 7
            && CaptureRule::matches(
                &raw const rule,
                CaptureTrigger::Crash,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Combine".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            )
            && !CaptureRule::matches(
                &raw const rule,
                CaptureTrigger::Crash,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Input".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            );
        Checker::check(checker, c"stages: --capture rule parses".as_ptr(), ok, error);
        ok = !CaptureRule::from_flag(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"publish:timeout".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            &raw mut stage,
            &raw mut rule,
            error,
        ) && <basic_string<i8>>::find_str(error, c"does not apply".as_ptr(), 0) != usize::MAX;
        Checker::check(checker, c"stages: --capture with an inapplicable trigger is an error".as_ptr(), ok, error);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStageConfigClosure {
    pub _empty: u8,
}

impl CheckStageConfigClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        text: *const basic_string<i8>,
        config: *mut FuzzConfig,
    ) {
        rt::object!(json = JsonValue::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !JsonValue::parse(<basic_string<i8>>::to_string_view(text), json, error) {
            add_str(ret, c"test bug, invalid JSON: ".as_ptr(), error);
            return;
        }
        if FuzzConfig::load_json_for_test(json, config, error) {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::construct_copy(ret, error);
        }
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
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeComponent {
    pub label: basic_string<i8>,
    pub base: f64,
    pub counters: ComponentStats,
}

#[cfg(feature = "redline")]
impl FakeComponent {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).label);
        (*this).base = 1.0;
        (*this).counters = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).label); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).label }

    #[inline]
    pub unsafe fn weight(this: *const Self) -> f64 { (*this).base }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut ComponentStats { &raw mut (*this).counters }
}

#[cfg(feature = "redline")]
impl rt::Destroy for FakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeComponent) { FakeComponent::destroy(this) }
}

#[cfg(feature = "redline")]
pub unsafe fn check_adaptive_window(checker: *mut Checker) {
    let mut settings = AdaptiveSelectorSettings::<FakeComponent>::new();
    settings.prior_executions = 1e01;
    rt::local!(selector, AdaptiveSelectorVtable<FakeComponent>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, VectorStringPairAllocatorF64);
        <basic_string<i8>>::construct_with_s(t.p(), c"component".as_ptr(), rt::zeroed!(allocator<i8>));
        AdaptiveSelectorVtable::<FakeComponent>::construct(
            selector,
            t.live(),
            {
                *t_2.p() = VectorStringPairAllocatorF64::new();
                t_2.live()
            },
            &raw const settings,
        );
    }
    let _selector = rt::guard(selector);
    let mut now_us: usize = 0;
    {
        rt::temp!(t, function_2<usize>);
        function_2::<usize>::construct::<CheckAdaptiveWindowClosure>(
            t.p(),
            CheckAdaptiveWindowClosure { now_us: &raw mut now_us },
        );
        AdaptiveSelectorVtable::<FakeComponent>::set_clock_for_testing(selector, t.live());
    }
    rt::object!(cheap = FakeComponent::construct());
    <basic_string<i8>>::assign_str_2(&raw mut (*cheap).label, c"Cheap".as_ptr());
    rt::object!(costly = FakeComponent::construct());
    <basic_string<i8>>::assign_str_2(&raw mut (*costly).label, c"Costly".as_ptr());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    let initialized: bool = {
        let mut t = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_2, VectorFakeComponent);
        VectorFakeComponent::construct_from_initializer_list(
            t_2.p(),
            initializer_list::<*mut FakeComponent> {
                __begin: {
                    t = [cheap, costly];
                    &raw const t
                } as *const *mut FakeComponent,
                __size: 2,
            },
        );
        AdaptiveSelectorVtable::<FakeComponent>::initialize(selector, t_2.live(), error)
    };
    // Same new edges; Costly spent 10 times more executions for them.
    AtomicUsize::assign(&raw mut (*cheap).counters.new_edges, 100);
    AtomicUsize::assign(&raw mut (*cheap).counters.spent, 1000);
    AtomicUsize::assign(&raw mut (*costly).counters.new_edges, 100);
    AtomicUsize::assign(&raw mut (*costly).counters.spent, 10000);
    let mut rng = Random::new(1);
    now_us = 1000000;
    {
        let mut t = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_2, VectorFakeComponent);
        rt::temp!(t_3, function_3<*const FakeComponent>);
        VectorFakeComponent::construct_from_initializer_list(
            t_2.p(),
            initializer_list::<*mut FakeComponent> {
                __begin: {
                    t = [cheap, costly];
                    &raw const t
                } as *const *mut FakeComponent,
                __size: 2,
            },
        );
        AdaptiveSelectorVtable::<FakeComponent>::pick(selector, t_2.live(), &raw mut rng, {
            <function_3<*const FakeComponent>>::construct_2::<CheckAdaptiveWindowClosure_2>(
                t_3.p(),
                CheckAdaptiveWindowClosure_2 { _empty: 0 },
            );
            t_3.live()
        });
    }
    Checker::check(
        checker,
        c"adaptive: no weight update before window_sec".as_ptr(),
        initialized
            && AdaptiveSelectorVtable::<FakeComponent>::weight_of(selector, cheap)
                == AdaptiveSelectorVtable::<FakeComponent>::weight_of(selector, costly),
        error,
    );
    now_us = 601000000;
    {
        let mut t = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_2, VectorFakeComponent);
        rt::temp!(t_3, function_3<*const FakeComponent>);
        VectorFakeComponent::construct_from_initializer_list(
            t_2.p(),
            initializer_list::<*mut FakeComponent> {
                __begin: {
                    t = [cheap, costly];
                    &raw const t
                } as *const *mut FakeComponent,
                __size: 2,
            },
        );
        AdaptiveSelectorVtable::<FakeComponent>::pick(selector, t_2.live(), &raw mut rng, {
            <function_3<*const FakeComponent>>::construct_2::<CheckAdaptiveWindowClosure_3>(
                t_3.p(),
                CheckAdaptiveWindowClosure_3 { _empty: 0 },
            );
            t_3.live()
        });
    }
    {
        rt::temp!(t, basic_string<i8>);
        Checker::check(
            checker,
            c"adaptive: the time window updates the weights, and new edges per spent execution favour the cheap one"
                .as_ptr(),
            AdaptiveSelectorVtable::<FakeComponent>::weight_of(selector, cheap)
                > AdaptiveSelectorVtable::<FakeComponent>::weight_of(selector, costly),
            {
                string_printf(
                    t.p(),
                    c"Cheap %.2f, Costly %.2f".as_ptr(),
                    rt::va!(
                        AdaptiveSelectorVtable::<FakeComponent>::weight_of(selector, cheap),
                        AdaptiveSelectorVtable::<FakeComponent>::weight_of(selector, costly)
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
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAdaptiveWindowClosure_3 {
    pub _empty: u8,
}

impl CheckAdaptiveWindowClosure_3 {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { true }
}

pub trait Call<T, const N: u16>: Sized {
    unsafe fn call(this: *const Self) -> T;
}

impl Call<usize, 0> for CheckAdaptiveWindowClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> usize { CheckAdaptiveWindowClosure::call(this) }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<*const FakeComponent, bool, 0, (), 0> for CheckAdaptiveWindowClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { CheckAdaptiveWindowClosure_2::call(this, p1) }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<*const FakeComponent, bool, 0, (), 0> for CheckAdaptiveWindowClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { CheckAdaptiveWindowClosure_3::call(this, p1) }
}

#[cfg(feature = "redline")]
pub unsafe fn check_amplify_config(checker: *mut Checker) {
    for c in rt::each_in(CHECK_AMPLIFY_CONFIG_CASES.p()) {
        rt::object!(params = JsonValue::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        JsonValue::parse(basic_string_view::<i8, CharTraitsI8>::from_s((*c).params), params, error);
        let built = !eq_unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>(
            rt::scoped(create_amplify_strategy(
                basic_string_view::<i8, CharTraitsI8>::from_s((*c).strategy),
                params,
                error,
            ))
            .0,
            std::ptr::null_mut::<rt::c_void>(),
        );
        let ok: bool = if (*c).accepted {
            built
        } else {
            !built && <basic_string<i8>>::find_str(error, (*c).expect, 0) != usize::MAX
        };
        {
            rt::temp!(t, basic_string<i8>);
            Checker::check(checker, (*c).name, ok, {
                if built {
                    <basic_string<i8>>::construct_with_s(t.p(), c"accepted".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::construct_copy(t.p(), error);
                }
                t.live()
            });
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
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
#[cfg(feature = "redline")]
pub unsafe fn check_wrap_in_try(checker: *mut Checker) {
    rt::local!(wrapped, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), default_prelude(), rt::zeroed!(allocator<i8>));
        wrap_in_try(wrapped, t.live());
    }
    let _wrapped = rt::guard(wrapped);
    rt::object!(error = ParseError::construct());
    rt::scoped!(
        UniquePtrTree,
        tree = if <basic_string<i8>>::empty(wrapped) {
            UniquePtrTree::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            Parser::parse_script(<basic_string<i8>>::to_string_view(wrapped), &ParseOptions::new(), error)
        }
    );
    let mut statements: usize = 0;
    let mut last_is_try = false;
    if !eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>())
        && !Tree::root(tree.arrow()).is_null()
    {
        let range = &raw mut (*Tree::root(tree.arrow())).body;
        let mut begin = VectorStatementPtrAllocator::begin(range);
        let end = VectorStatementPtrAllocator::end(range);
        while !eq_wrap_iter::<*mut Statement>(begin, end) {
            let s = *begin.deref() as *const Statement;
            let e = Node::as_const::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(s as *const Node);
            if e.is_null() || !(*e).is_directive {
                statements = statements.wrapping_add(1);
            }
            __wrap_iter::<*mut *mut Statement>::inc_2(&raw mut begin);
        }
        last_is_try = !VectorStatementPtrAllocator::empty(&raw const (*Tree::root(tree.arrow())).body)
            && !Node::as_::<TryStatement, { TryStatement::KIND as u8 }>(*VectorStatementPtrAllocator::back(
                &raw mut (*Tree::root(tree.arrow())).body,
            ) as *mut Node)
            .is_null();
    }
    {
        rt::temp!(t, basic_string<i8>);
        Checker::check(
            checker,
            c"amplify: WrapInTry puts the program into one try statement that parses".as_ptr(),
            statements == 1 && last_is_try,
            {
                if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                    add_str(t.p(), c"does not parse: ".as_ptr(), &raw const (*error).message);
                } else {
                    string_printf(t.p(), c"%zu top-level statements".as_ptr(), rt::va!(statements));
                }
                t.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        Checker::check(
            checker,
            c"amplify: WrapInTry of an empty program is empty".as_ptr(),
            <basic_string<i8>>::empty({
                wrap_in_try(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            }),
            {
                <basic_string<i8>>::construct_with_s(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
        );
    }
}

#[cfg(feature = "redline")]
pub unsafe fn check_tunables(checker: *mut Checker) {
    let registry = TunableRegistry::instance();
    TunableRegistry::reset(registry);
    rt::object!(VectorTunable, all = TunableRegistry::all(registry));
    {
        rt::temp!(t, basic_string<i8>);
        Checker::check(checker, c"tunables: the registry is populated".as_ptr(), !VectorTunable::empty(all), {
            string_printf(t.p(), c"%zu tunables declared".as_ptr(), rt::va!(VectorTunable::size(all)));
            t.live()
        });
    }
    if VectorTunable::empty(all) {
        return;
    }
    let t = *VectorTunable::front(all);
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    // A value inside the range is accepted and visible; the recorded
    // configuration lists it as non-default.
    let inside: f64 =
        if Tunable::min(t) == Tunable::max(t) { Tunable::min(t) } else { (Tunable::min(t) + Tunable::max(t)) / 2.0 };
    let mut ok = TunableRegistry::set(registry, Tunable::name(t), inside, error) && Tunable::call(t) == inside;
    {
        rt::temp!(t_2, basic_string<i8>);
        Checker::check(checker, c"tunables: a value in range is set".as_ptr(), ok, {
            if <basic_string<i8>>::empty(error) {
                <basic_string<i8>>::construct_with_t(t_2.p(), Tunable::name(t), rt::zeroed!(allocator<i8>));
            } else {
                <basic_string<i8>>::construct_copy(t_2.p(), error);
            }
            t_2.live()
        });
    }
    rt::object!(basic_string<i8>, json = TunableRegistry::non_defaults_json(registry));
    {
        rt::temp!(t_2, basic_string<i8>);
        Checker::check(
            checker,
            c"tunables: changed values appear in the recorded configuration".as_ptr(),
            inside == Tunable::default_value(t)
                || <basic_string<i8>>::find(
                    json,
                    {
                        <basic_string<i8>>::construct_with_t(t_2.p(), Tunable::name(t), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                ) != usize::MAX,
            json,
        );
    }
    TunableRegistry::reset(registry);
    {
        rt::temp!(t_2, basic_string<i8>);
        Checker::check(
            checker,
            c"tunables: Reset restores the default".as_ptr(),
            Tunable::call(t) == Tunable::default_value(t),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
        );
    }
    ok = !TunableRegistry::set(registry, Tunable::name(t), Tunable::max(t) + 1.0, error)
        && <basic_string<i8>>::find_str(error, c"outside its range".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: a value outside the range is an error".as_ptr(), ok, error);
    ok = !TunableRegistry::set(
        registry,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NoSuchThing.chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.5,
        error,
    ) && <basic_string<i8>>::find_str(error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: an unknown name is an error".as_ptr(), ok, error);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        add_move_move(
            t_5.p(),
            {
                add_move_str(
                    t_3.p(),
                    {
                        <basic_string<i8>>::construct_with_t(t_2.p(), Tunable::name(t), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    c"=".as_ptr(),
                );
                t_3.live()
            },
            {
                to_string_f64(t_4.p(), inside);
                t_4.live()
            },
        );
        ok = TunableRegistry::set_from_list(registry, <basic_string<i8>>::to_string_view(t_5.live()), error)
            && Tunable::call(t) == inside;
    }
    Checker::check(checker, c"tunables: --tunable=name=value parses".as_ptr(), ok, error);
    TunableRegistry::reset(registry);
    ok = !TunableRegistry::set_from_list(
        registry,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"nonsense".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        error,
    ) && <basic_string<i8>>::find_str(error, c"NAME=VALUE".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: a malformed --tunable is an error".as_ptr(), ok, error);
    // Through the config loader.
    rt::object!(cfg = JsonValue::construct());
    rt::object!(config = FuzzConfig::construct());
    rt::object!(basic_string<i8>, parse = <basic_string<i8>>::construct());
    JsonValue::parse(
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"{\"tunables\": {\"generators.NoSuchThing.chance\": 1}}".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
        cfg,
        parse,
    );
    ok = !FuzzConfig::load_json_for_test(cfg, config, error)
        && <basic_string<i8>>::find_str(error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::check(checker, c"tunables: unknown name in the config file is an error".as_ptr(), ok, error);
    TunableRegistry::reset(registry);
}

/// The engine options that used to be constants, inline --config JSON, and
/// the full configuration dump: complete, loadable, identical after a round
/// trip.
#[cfg(feature = "redline")]
pub unsafe fn check_config_dump(checker: *mut Checker) {
    TunableRegistry::reset(TunableRegistry::instance());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    // The engine knobs land in their fields.
    {
        rt::object!(json = JsonValue::construct());
        rt::object!(config = FuzzConfig::construct());
        JsonValue::parse(basic_string_view::<i8, CharTraitsI8> { __data: c"{\"introspect_timeout_ms\": 5000, \"crash_reruns_stop_after\": 1,\n                \"stages\": {\"minimize\": {\"probe_timeout_factor\": 2, \"probe_timeout_extra_ms\": 10,\n                                        \"probe_timeout_min_ms\": 30, \"verify_attempts\": 5}}}".as_ptr(), __size: 250, _of: std::marker::PhantomData }, json, error);
        let mut ok = FuzzConfig::load_json_for_test(json, config, error)
            && (*config).introspect_timeout_ms == 5e03
            && (*config).crash_reruns_stop_after == 1
            && (*config).probe_timeout_factor == 2.0
            && (*config).probe_timeout_extra_ms == 1e01
            && (*config).probe_timeout_min_ms == 3e01
            && (*config).verify_attempts == 5;
        Checker::check(checker, c"config: engine options are read from the JSON".as_ptr(), ok, error);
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
        let mut ok = FuzzConfig::load(flags, config, error, /* for_run= */ false) && (*config).verify_attempts == 7;
        Checker::check(checker, c"config: --config accepts inline JSON".as_ptr(), ok, error);
        let mut bad: [*const i8; 3] =
            [c"redline".as_ptr(), c"fuzz".as_ptr(), c"--config={\"stages\": nonsense}".as_ptr()];
        {
            rt::temp!(t, Flags);
            Flags::parse(t.p(), 3, &raw mut bad as *const *const i8, 2);
            Flags::assign_move(flags, t.live());
        }
        ok = !FuzzConfig::load(flags, config, error, /* for_run= */ false)
            && <basic_string<i8>>::find_str(error, c"--config:".as_ptr(), 0) != usize::MAX;
        Checker::check(checker, c"config: malformed inline JSON is an error naming --config".as_ptr(), ok, error);
    }
    // The full dump: every tunable and every weight, and it round-trips.
    {
        <basic_string<i8>>::clear(error);
        rt::object!(config = FuzzConfig::construct());
        rt::object!(basic_string<i8>, dump = FuzzConfig::to_json(config, FuzzConfigDetail::Full));
        rt::object!(json = JsonValue::construct());
        let mut ok = JsonValue::parse(<basic_string<i8>>::to_string_view(dump), json, error);
        let tunables: usize = if ok {
            VectorStringPairAllocatorJsonValue::size(JsonValue::as_object(JsonValue::get(
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"tunables".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            )))
        } else {
            0
        };
        let weights: usize = if ok {
            VectorStringPairAllocatorJsonValue::size(JsonValue::as_object(JsonValue::get(
                JsonValue::get(
                    JsonValue::get(
                        JsonValue::get(
                            json,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"selection".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"mutators".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"params".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"weights".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            )))
        } else {
            0
        };
        {
            rt::temp!(t, UniquePtrMutatorSet);
            ok = ok
                && tunables == TunableRegistry::size(TunableRegistry::instance())
                && weights
                    == VectorMutatorPtrAllocator::size(MutatorSet::candidates(
                        (*{
                            *t.p() = MutatorSet::create_default();
                            t.live()
                        })
                        .arrow(),
                    ))
                && JsonValue::has(
                    json,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"introspect_timeout_ms".as_ptr(),
                        __size: 21,
                        _of: std::marker::PhantomData,
                    },
                )
                && JsonValue::has(
                    JsonValue::get(
                        JsonValue::get(
                            json,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"stages".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"minimize".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"verify_attempts".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                );
        }
        {
            rt::temp!(t, basic_string<i8>);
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
            rt::temp!(t, basic_string<i8>);
            ok = FuzzConfig::load_json_for_test(json, again, error)
                && eq(
                    {
                        FuzzConfig::to_json(t.p(), again, FuzzConfigDetail::Full);
                        t.live()
                    },
                    dump,
                );
        }
        Checker::check(checker, c"config: the full dump loads back to an identical configuration".as_ptr(), ok, error);
        // The compact form only lists what differs from the defaults.
        rt::object!(compact = JsonValue::construct());
        {
            rt::temp!(t, basic_string<i8>);
            FuzzConfig::to_json(t.p(), config, FuzzConfigDetail::Compact);
            ok = JsonValue::parse(<basic_string<i8>>::to_string_view(t.live()), compact, error)
                && VectorStringPairAllocatorJsonValue::empty(JsonValue::as_object(JsonValue::get(
                    compact,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"tunables".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                )));
        }
        Checker::check(
            checker,
            c"config: the compact form lists no tunable when all are at their default".as_ptr(),
            ok,
            error,
        );
        // The pretty form is the same JSON.
        rt::object!(pretty = JsonValue::construct());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            json_pretty(t.p(), <basic_string<i8>>::to_string_view(dump), 2);
            ok = JsonValue::parse(<basic_string<i8>>::to_string_view(t.live()), pretty, error)
                && eq(
                    {
                        JsonValue::to_string(t_2.p(), pretty);
                        t_2.live()
                    },
                    {
                        JsonValue::to_string(t_3.p(), json);
                        t_3.live()
                    },
                );
        }
        Checker::check(checker, c"json: the pretty form parses to the same value".as_ptr(), ok, error);
    }
    {
        // Event logs must stay valid UTF-8: UTF-8 is kept, other bytes
        // (a lone surrogate from a string literal) become U+FFFD.
        rt::object!(
            basic_string<i8>,
            quoted = json_quote(basic_string_view::<i8, CharTraitsI8> {
                __data: c"aé€😀|\xed\xa0\x80|\xff|\xc3".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData
            })
        );
        rt::object!(
            basic_string<i8>,
            expect = <basic_string<i8>>::construct_with_s(
                c"\"aé€😀|\\ufffd\\ufffd\\ufffd|\\ufffd|\\ufffd\"".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        Checker::check(checker, c"json: strings are quoted as valid UTF-8".as_ptr(), eq(quoted, expect), quoted);
    }
    TunableRegistry::reset(TunableRegistry::instance());
}

/// A --config flag with the two d8 keys, for the checks of the d8 flags.
pub static D8_ARGS_CONFIG: rt::Const<*const i8> =
    rt::Const::new(c"--config={\"d8_args\": [\"--file-a\"], \"d8_extra_args\": [\"--extra-a\"]}".as_ptr());

/// Loads the configuration of `redline fuzz ARGS` and returns its d8 flags,
/// with a space between two flags. If the configuration is not correct, it
/// returns the error.
#[cfg(feature = "redline")]
pub unsafe fn loaded_d8_args(ret: *mut basic_string<i8>, args: initializer_list<basic_string<i8>>) {
    rt::object!(
        argv = VectorStrAllocator::construct_from_initializer_list(initializer_list::<*const i8> {
            __begin: &[c"redline".as_ptr(), c"fuzz".as_ptr()] as *const [*const i8; 2] as *const *const i8,
            __size: 2
        })
    );
    for arg in rt::each(args.begin(), args.end()) {
        VectorStrAllocator::push_back_move_move(argv, <basic_string<i8>>::c_str(arg));
    }
    rt::object!(flags = Flags::parse(VectorStrAllocator::size(argv) as i32, VectorStrAllocator::data(argv), 2));
    rt::object!(config = FuzzConfig::construct());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !FuzzConfig::load(flags, config, error, /* for_run= */ false) {
        add_str(ret, c"error: ".as_ptr(), error);
        return;
    }
    <basic_string<i8>>::construct(ret);
    let _joined = rt::guard(ret);
    for arg in rt::each(
        VectorStringAllocator::begin(&raw mut (*config).target.args).__i,
        VectorStringAllocator::end(&raw mut (*config).target.args).__i,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), if <basic_string<i8>>::empty(ret) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() }, arg);
            <basic_string<i8>>::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_joined);
}

/// The flag --d8-args replaces the d8_args key of the configuration. The
/// d8_extra_args key of the configuration stays after the flags of --d8-args.
#[cfg(feature = "redline")]
pub unsafe fn check_d8_arg_layers(checker: *mut Checker) {
    rt::local!(got, basic_string<i8>);
    {
        rt::temp!(t, [basic_string<i8>; 3]);
        let a = t.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a, *D8_ARGS_CONFIG.p(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            a.add(1),
            c"--d8-args=--base-a --base-b".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            a.add(2),
            c"--d8-extra-args=--extra-b".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        loaded_d8_args(
            got,
            initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 3 },
        );
    }
    let _got = rt::guard(got);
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
#[cfg(feature = "redline")]
pub unsafe fn check_strategy_blocks(checker: *mut Checker) {
    let load = CheckStrategyBlocksClosure { _empty: 0 };
    {
        rt::object!(config = FuzzConfig::construct());
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"{\"init\": {\"strategy\": \"import\", \"params\": {\"paths\": [\"a.js\", \"dir\"], \"root\": \"/r\", \"keep\": \"all\"}},\n                \"accept\": {\"strategy\": \"new-edges\"},\n                \"stages\": {\"minimize\": {\"reducers\": [\"truncate\", \"statements\"]}}}".as_ptr(), rt::zeroed!(allocator<i8>));
            CheckStrategyBlocksClosure::call(&raw mut error, &raw const load, t.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            rt::temp!(t_3, [basic_string<i8>; 2]);
            rt::temp!(t_4, VectorStringAllocator);
            <basic_string<i8>>::empty(&raw const error)
                && vector::eq(&raw const (*config).imports, {
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"a.js".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"dir".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                })
                && eq_str(&raw const (*config).import_root, c"/r".as_ptr())
                && (*config).import_all
                && vector::eq(&raw const (*config).minimizer_reducers, {
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_4.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"truncate".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"statements".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    t_4.live()
                })
        };
        Checker::check(checker, c"init, accept, reducers: the blocks set their fields".as_ptr(), ok, &raw const error);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            CheckStrategyBlocksClosure::call(
                t_2.p(),
                &raw const load,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"programs\": 5}}}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                config,
            );
            <basic_string<i8>>::assign_move(&raw mut error, t_2.live());
        }
        ok = <basic_string<i8>>::empty(&raw const error)
            && VectorStringAllocator::empty(&raw const (*config).imports)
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
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), (*c).json, rt::zeroed!(allocator<i8>));
            CheckStrategyBlocksClosure::call(&raw mut error, &raw const load, t.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        Checker::check(
            checker,
            (*c).name,
            !<basic_string<i8>>::empty(&raw const error)
                && <basic_string<i8>>::find_str(&raw const error, (*c).expect, 0) != usize::MAX,
            &raw const error,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStrategyBlocksClosure {
    pub _empty: u8,
}

impl CheckStrategyBlocksClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        text: *const basic_string<i8>,
        config: *mut FuzzConfig,
    ) {
        rt::object!(json = JsonValue::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !JsonValue::parse(<basic_string<i8>>::to_string_view(text), json, error) {
            add_str(ret, c"test bug, invalid JSON: ".as_ptr(), error);
            return;
        }
        if !FuzzConfig::load_json_for_test(json, config, error) {
            <basic_string<i8>>::construct_move(ret, error);
            return;
        }
        if FuzzConfig::validate_reducers(&raw const (*config).minimizer_reducers, error) {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::construct_copy(ret, error);
        }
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
#[cfg(feature = "redline")]
pub unsafe fn generated_kinds(ret: *mut VectorBoolAllocator) {
    rt::scoped!(UniquePtrGeneratorSet, generators = GeneratorSet::create_default());
    let env = Environment::default();
    rt::scoped!(
        shared_ptr<Program>,
        program = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), *PROGRAM.p(), rt::zeroed!(allocator<i8>));
            parse_or_die(t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        }
    );
    VectorBoolAllocator::construct_with_x(ret, NUM_NODE_KINDS as usize, &false);
    let _seen = rt::guard(ret);
    let range = GeneratorSet::candidates(generators.arrow());
    for g in rt::values(
        VectorGeneratorPtrAllocator::begin_const(range).__i,
        VectorGeneratorPtrAllocator::end_const(range).__i,
    ) {
        for i in 0..KIND_SAMPLES {
            rt::scoped!(VectorStatementPtrAllocator, out = VectorStatementPtrAllocator::new());
            // The statements live in the tree's arena: keep the tree.
            rt::scoped!(
                UniquePtrTree,
                tree = generate_sample(g, i, program.deref(), generators.deref(), env, &raw mut out)
            );
            if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                continue;
            }
            for statement in rt::values(
                VectorStatementPtrAllocator::begin(&raw mut out).__i,
                VectorStatementPtrAllocator::end(&raw mut out).__i,
            ) {
                walk::<GeneratedKindsClosure, GeneratedKindsClosure>(
                    statement as *mut Node,
                    &mut GeneratedKindsClosure { seen: ret },
                );
            }
        }
    }
    core::mem::forget(_seen);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedKindsClosure {
    pub seen: *mut VectorBoolAllocator,
}

impl GeneratedKindsClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        __bit_reference::<VectorBoolAllocator>::assign(
            &mut VectorBoolAllocator::index((*this).seen, (*node).kind as usize),
            true,
        );
        true
    }
}

#[cfg(feature = "redline")]
pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, node: *mut Node) -> bool;
}

#[cfg(feature = "redline")]
impl Call_2 for GeneratedKindsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool { GeneratedKindsClosure::call(this, node) }
}

#[cfg(feature = "redline")]
pub unsafe fn check_edge_cases(checker: *mut Checker) {
    // Lexer & Parser edge cases: invalid UTF-8, invalid numeric literals,
    // `for (await using of ...)` disambiguation, and deep expression chains.
    {
        let opts = ParseOptions::new();
        rt::object!(err = ParseError::construct());
        let rejected_overlong: bool = {
            rt::temp!(t, UniquePtrTree);
            rt::temp!(t_2, UniquePtrTree);
            *t.p() = Parser::parse_script(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"let \xc0\xaf = 1;".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                &raw const opts,
                err,
            );
            eq_unique_ptr::<Tree, default_delete<Tree>>(*t.live(), std::ptr::null_mut::<rt::c_void>())
                && eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_2.p() = Parser::parse_script(
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"let \xf4\x90\x80\x80 = 1;".as_ptr(),
                                __size: 13,
                                _of: std::marker::PhantomData,
                            },
                            &raw const opts,
                            err,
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
            &raw const (*err).message,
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
                rt::scoped(Parser::parse_script(
                    basic_string_view::<i8, CharTraitsI8>::from_s(src),
                    &raw const opts,
                    err,
                ))
                .0,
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
            &raw const (*err).message,
        );
        let for_await_using_ok: bool = {
            rt::temp!(t, UniquePtrTree);
            rt::temp!(t_2, UniquePtrTree);
            rt::temp!(t_3, UniquePtrTree);
            rt::temp!(t_4, UniquePtrTree);
            *t.p() = Parser::parse_script(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"async function f(x) { for await (using of x) {} }".as_ptr(),
                    __size: 49,
                    _of: std::marker::PhantomData,
                },
                &raw const opts,
                err,
            );
            !eq_unique_ptr::<Tree, default_delete<Tree>>(*t.live(), std::ptr::null_mut::<rt::c_void>())
                && !eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_2.p() = Parser::parse_script(
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"async function f(x) { for (await using y of x) {} }".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            &raw const opts,
                            err,
                        );
                        t_2.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_3.p() = Parser::parse_script(
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"async function f(x) { for (await using of of x) {} }".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            &raw const opts,
                            err,
                        );
                        t_3.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !eq_unique_ptr::<Tree, default_delete<Tree>>(
                    *{
                        *t_4.p() = Parser::parse_script(
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"for (using \\u006ff of []) {}".as_ptr(),
                                __size: 28,
                                _of: std::marker::PhantomData,
                            },
                            &raw const opts,
                            err,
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
            &raw const (*err).message,
        );
        rt::object!(
            basic_string<i8>,
            deep = <basic_string<i8>>::construct_with_s(c"let x = 0".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        for _ in 0..1300i32 {
            <basic_string<i8>>::add_assign_2(deep, c" + 1".as_ptr());
        }
        <basic_string<i8>>::add_assign_2(deep, c";".as_ptr());
        let deep_rejected: bool = {
            rt::temp!(t, UniquePtrTree);
            *t.p() = Parser::parse_script(<basic_string<i8>>::to_string_view(deep), &raw const opts, err);
            eq_unique_ptr::<Tree, default_delete<Tree>>(*t.live(), std::ptr::null_mut::<rt::c_void>())
                && <basic_string<i8>>::find_str(&raw const (*err).message, c"nesting".as_ptr(), 0) != usize::MAX
        };
        Checker::check(
            checker,
            c"parser: excessive binary expression nesting is rejected".as_ptr(),
            deep_rejected,
            &raw const (*err).message,
        );
    }
    // JSON and Random edge cases.
    {
        rt::object!(val = JsonValue::construct());
        rt::object!(basic_string<i8>, err = <basic_string<i8>>::construct());
        let surrogate_not_swallowed = JsonValue::parse(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"\"\\uD800\\u0041\"".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            val,
            err,
        ) && <basic_string<i8>>::size(JsonValue::as_string(val)) == 4
            && *<basic_string<i8>>::back_const(JsonValue::as_string(val)) as u8 == b'A';
        rt::object!(pos_huge = JsonValue::construct());
        rt::object!(neg_huge = JsonValue::construct());
        let clamp_ok = JsonValue::parse(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"1e100".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            pos_huge,
            err,
        ) && JsonValue::as_int(pos_huge) == isize::MAX
            && JsonValue::parse(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-1e100".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                neg_huge,
                err,
            )
            && JsonValue::as_int(neg_huge) == isize::MIN;
        Checker::check(
            checker,
            c"json: non-surrogate \\u after high surrogate and out-of-range as_int()".as_ptr(),
            surrogate_not_swallowed && clamp_ok,
            err,
        );
        let mut rng = Random::new(42);
        Random::range(&raw mut rng, -isize::MAX - 1, isize::MAX);
        rt::object!(
            weights = VectorF64Allocator::construct_from_initializer_list(initializer_list::<f64> {
                __begin: &[1.0f64, 0.0] as *const [f64; 2] as *const f64,
                __size: 2
            })
        );
        let mut weighted_ok = true;
        for _ in 0..32i32 {
            if Random::weighted(&raw mut rng, weights) != 0 {
                weighted_ok = false;
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            Checker::check(
                checker,
                c"random: full int64 Range and trailing zero weight in Weighted".as_ptr(),
                weighted_ok,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
    }
    // CodeGen recursion cap under adversarial tunable settings.
    {
        let reg = TunableRegistry::instance();
        rt::object!(basic_string<i8>, err = <basic_string<i8>>::construct());
        let set_ok = TunableRegistry::set(
            reg,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"codegen.argument.reuse_chance".as_ptr(),
                __size: 29,
                _of: std::marker::PhantomData,
            },
            0.0,
            err,
        ) && TunableRegistry::set(
            reg,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"codegen.value.variable_chance".as_ptr(),
                __size: 29,
                _of: std::marker::PhantomData,
            },
            0.0,
            err,
        ) && TunableRegistry::set(
            reg,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"codegen.argument.optional_stop_chance".as_ptr(),
                __size: 37,
                _of: std::marker::PhantomData,
            },
            0.0,
            err,
        ) && TunableRegistry::set(
            reg,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"codegen.expression.max_depth".as_ptr(),
                __size: 28,
                _of: std::marker::PhantomData,
            },
            16.0,
            err,
        ) && TunableRegistry::set(
            reg,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"codegen.argument.max_depth".as_ptr(),
                __size: 26,
                _of: std::marker::PhantomData,
            },
            16.0,
            err,
        ) && TunableRegistry::set(
            reg,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"codegen.max_expr_depth".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            10.0,
            err,
        );
        rt::scoped!(UniquePtrGeneratorSet, generators = GeneratorSet::create_default());
        let env = Environment::default();
        let mut rng = Random::new(12345);
        let mut depth_ok = set_ok;
        let mut i: i32 = 0;
        while i < 300 && depth_ok {
            {
                rt::scoped!(UniquePtrTree, tree = make_unique::<Tree>(Tree::new()));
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
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut (*Tree::root(tree.arrow())).body,
                    CodeGen::stmt(&raw mut cg, e1),
                );
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut (*Tree::root(tree.arrow())).body,
                    CodeGen::stmt(&raw mut cg, e2),
                );
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut (*Tree::root(tree.arrow())).body,
                    CodeGen::stmt(&raw mut cg, e3),
                );
                rt::object!(parse_err = ParseError::construct());
                if {
                    let mut t = rt::room!(PrintOptions);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, UniquePtrTree);
                    print(t_2.p(), Tree::root(tree.arrow()) as *const Node, {
                        t = PrintOptions::new();
                        &raw const t
                    });
                    *t_3.p() = Parser::parse_script(
                        <basic_string<i8>>::to_string_view(t_2.live()),
                        &ParseOptions::new(),
                        parse_err,
                    );
                    eq_unique_ptr::<Tree, default_delete<Tree>>(*t_3.live(), std::ptr::null_mut::<rt::c_void>())
                } {
                    <basic_string<i8>>::assign_str_str_2(err, &raw const (*parse_err).message);
                    depth_ok = false;
                }
            }
            i += 1;
        }
        TunableRegistry::reset(reg);
        Checker::check(checker, c"codegen: expression recursion depth stays bounded".as_ptr(), depth_ok, err);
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
#[cfg(feature = "redline")]
pub unsafe fn run_selection_checks(checker: *mut Checker, testdata_dir: *const basic_string<i8>, write_golden: bool) {
    // Defaults everywhere before the traces are compared.
    TunableRegistry::reset(TunableRegistry::instance());
    check_config_errors(checker);
    check_stage_config(checker);
    check_strategy_blocks(checker);
    let mut dir = rt::room!(basic_string<i8>);
    add_str_string(&raw mut dir, testdata_dir, c"/selection".as_ptr());
    let _dir = rt::guard(&raw mut dir);
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if write_golden && !make_directories(&raw const dir, error) {
        Checker::check(checker, c"selection: create golden directory".as_ptr(), false, error);
        return;
    }
    rt::scoped!(UniquePtrMutatorSet, mutators = MutatorSet::create_default());
    rt::scoped!(UniquePtrGeneratorSet, generators = GeneratorSet::create_default());
    let env = Environment::default();
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"selection: mutator picks match the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_str_string(t_2.p(), &raw const dir, c"/mutators.trace".as_ptr());
                t_2.live()
            },
            {
                trace_mutator_picks(t_3.p(), mutators.deref());
                t_3.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"selection: generator picks match the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_str_string(t_2.p(), &raw const dir, c"/generators.trace".as_ptr());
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"selection: CodeGen insertions match the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_str_string(t_2.p(), &raw const dir, c"/codegen.trace".as_ptr());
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"components: every generator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_str_string(t_2.p(), &raw const dir, c"/generator_outputs.trace".as_ptr());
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"components: every mutator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        compare_or_write(
            checker,
            t.live(),
            {
                add_str_string(t_2.p(), &raw const dir, c"/mutator_outputs.trace".as_ptr());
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
        let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 4 };
        for at_1 in rt::each(range.begin(), range.end()) {
            rt::object!(
                basic_string<i8>,
                name = <basic_string<i8>>::construct_with_s(*at_1, rt::zeroed!(allocator<i8>))
            );
            rt::object!(
                basic_string<i8>,
                check = <basic_string<i8>>::construct_with_s(
                    c"selection: scheduler '".as_ptr(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            <basic_string<i8>>::add_assign(check, name);
            <basic_string<i8>>::add_assign_2(check, c"' picks match the golden trace".as_ptr());
            rt::object!(basic_string<i8>, path = <basic_string<i8>>::construct_copy(&raw const dir));
            <basic_string<i8>>::add_assign_2(path, c"/scheduler_".as_ptr());
            <basic_string<i8>>::add_assign(path, name);
            <basic_string<i8>>::add_assign_2(path, c".trace".as_ptr());
            {
                rt::temp!(t_2, basic_string<i8>);
                trace_scheduler(t_2.p(), name);
                compare_or_write(checker, check, path, t_2.live(), write_golden);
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
#[cfg(feature = "redline")]
pub unsafe fn run_node_kind_checks(checker: *mut Checker) {
    TunableRegistry::reset(TunableRegistry::instance());
    rt::object!(VectorBoolAllocator, seen = generated_kinds());
    rt::scoped!(VectorStringAllocator, missing = VectorStringAllocator::new());
    rt::scoped!(VectorStringAllocator, stale = VectorStringAllocator::new());
    for i in 0..NUM_NODE_KINDS {
        let mut name = node_kind_name(NodeKind::node_kind(i as u8));
        let listed = any_of_ptr::<UngeneratedKind, RunNodeKindChecksClosure>(
            begin_const::<UngeneratedKind, 4>(UNGENERATED_KINDS.p()),
            end_const::<UngeneratedKind, 4>(UNGENERATED_KINDS.p()),
            RunNodeKindChecksClosure { name: &raw mut name },
        );
        if !VectorBoolAllocator::index_const(seen, i as usize) && !listed {
            VectorStringAllocator::emplace_back_18::<*const i8>(&raw mut missing, &raw mut name);
        }
        if VectorBoolAllocator::index_const(seen, i as usize) && listed {
            VectorStringAllocator::emplace_back_18::<*const i8>(&raw mut stale, &raw mut name);
        }
    }
    let join = RunNodeKindChecksClosure_2 { _empty: 0 };
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        Checker::check(
            checker,
            c"node kinds: every FAST node kind comes out of a generator".as_ptr(),
            VectorStringAllocator::empty(&raw const missing),
            {
                if VectorStringAllocator::empty(&raw const missing) {
                    string_printf(t_3.p(), c"%d kinds".as_ptr(), rt::va!(NUM_NODE_KINDS));
                } else {
                    add_move_str(
                        t_3.p(),
                        {
                            add_str_move(t_2.p(), c"no generator produces ".as_ptr(), {
                                RunNodeKindChecksClosure_2::call(t.p(), &raw const join, &raw const missing);
                                t.live()
                            });
                            t_2.live()
                        },
                        c" (add a generator, or list the kind in kUngeneratedKinds with a reason)".as_ptr(),
                    );
                }
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        Checker::check(
            checker,
            c"node kinds: the list of ungenerated kinds is up to date".as_ptr(),
            VectorStringAllocator::empty(&raw const stale),
            {
                if VectorStringAllocator::empty(&raw const stale) {
                    <basic_string<i8>>::construct_with_s(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    add_move_str(
                        t_3.p(),
                        {
                            add_str_move(t_2.p(), c"generators now produce ".as_ptr(), {
                                RunNodeKindChecksClosure_2::call(t.p(), &raw const join, &raw const stale);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNodeKindChecksClosure {
    pub name: *mut *const i8,
}

impl RunNodeKindChecksClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, k: UngeneratedKind) -> bool {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), k.kind, rt::zeroed!(allocator<i8>));
        eq_str(t.live(), *(*this).name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNodeKindChecksClosure_2 {
    pub _empty: u8,
}

impl RunNodeKindChecksClosure_2 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, names: *const VectorStringAllocator) {
        <basic_string<i8>>::construct(ret);
        let _out = rt::guard(ret);
        for name in rt::each(VectorStringAllocator::begin_const(names).__i, VectorStringAllocator::end_const(names).__i)
        {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), if <basic_string<i8>>::empty(ret) { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }, name);
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        core::mem::forget(_out);
    }
}

impl minimize_command::Call<UngeneratedKind, bool, 0, (), 0> for RunNodeKindChecksClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: UngeneratedKind) -> bool { RunNodeKindChecksClosure::call(this, k) }
}

/// Offline: every preset in experimental/redline/presets loads and names only
/// existing strategies, mutators and generators. Skipped if the directory is not
/// found.
#[cfg(feature = "redline")]
pub unsafe fn run_preset_checks(checker: *mut Checker) {
    rt::local!(dir, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"presets".as_ptr(), rt::zeroed!(allocator<i8>));
        redline_data_dir(dir, t.live());
    }
    let _dir = rt::guard(dir);
    Checker::check(
        checker,
        c"presets: locate experimental/redline/presets".as_ptr(),
        !<basic_string<i8>>::empty(dir),
        dir,
    );
    if <basic_string<i8>>::empty(dir) {
        return;
    }
    rt::local!(files, VectorStringAllocator);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c".json".as_ptr(), rt::zeroed!(allocator<i8>));
        list_files(files, dir, t.live());
    }
    let _files = rt::guard(files);
    Checker::check(checker, c"presets: the directory has presets".as_ptr(), !VectorStringAllocator::empty(files), dir);
    for path in rt::each(VectorStringAllocator::begin(files).__i, VectorStringAllocator::end(files).__i) {
        // The same path as `redline fuzz --preset=FILE`: the preset, then
        // the validation that every configuration goes through.
        let mut arg = rt::room!(basic_string<i8>);
        add_str(&raw mut arg, c"--preset=".as_ptr(), path);
        let _arg = rt::guard(&raw mut arg);
        let mut argv: [*const i8; 3] =
            [c"redline".as_ptr(), c"fuzz".as_ptr(), <basic_string<i8>>::c_str(&raw const arg)];
        rt::object!(flags = Flags::parse(3, &raw mut argv as *const *const i8, 2));
        rt::object!(config = FuzzConfig::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        let ok = FuzzConfig::load(flags, config, error, /* for_run= */ false);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                t_3.p(),
                {
                    add_str_move(t_2.p(), c"presets: ".as_ptr(), {
                        base_name(t.p(), path);
                        t.live()
                    });
                    t_2.live()
                },
                c" loads".as_ptr(),
            );
            Checker::check(checker, <basic_string<i8>>::c_str(t_3.live()), ok, error);
        }
        // The flag --d8-args keeps the d8_extra_args of the preset. A d8_args
        // key in --config removes them.
        rt::object!(basic_string<i8>, text = <basic_string<i8>>::construct());
        rt::object!(json = JsonValue::construct());
        if !ok
            || !read_file_to_string(path, text, error)
            || !JsonValue::parse(<basic_string<i8>>::to_string_view(text), json, error)
            || !JsonValue::is_array(JsonValue::get(
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8_extra_args".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            ))
            || VectorJsonValue::empty(JsonValue::as_array(JsonValue::get(
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8_extra_args".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            )))
        {
            continue;
        }
        rt::object!(basic_string<i8>, preset_flags = <basic_string<i8>>::construct());
        let range = JsonValue::as_array(JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"d8_extra_args".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        ));
        for flag in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
            if JsonValue::is_string(flag) {
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(t.p(), c" ".as_ptr(), JsonValue::as_string(flag));
                    <basic_string<i8>>::add_assign(preset_flags, t.live());
                }
            }
        }
        rt::local!(got, basic_string<i8>);
        {
            rt::temp!(t, [basic_string<i8>; 3]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_copy(a, &raw const arg);
            <basic_string<i8>>::construct_with_s(a.add(1), c"--d8-args=--base-a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(
                a.add(2),
                c"--d8-extra-args=--extra-b".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            loaded_d8_args(
                got,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 3 },
            );
        }
        let _got = rt::guard(got);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_str_move(t_2.p(), c"presets: --d8-args keeps the d8_extra_args of ".as_ptr(), {
                base_name(t.p(), path);
                t.live()
            });
            Checker::check(
                checker,
                <basic_string<i8>>::c_str(t_2.live()),
                eq(got, {
                    add_move_str(
                        t_4.p(),
                        {
                            add_str(t_3.p(), c"--base-a".as_ptr(), preset_flags);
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
            rt::temp!(t, [basic_string<i8>; 4]);
            rt::temp!(t_2, basic_string<i8>);
            loaded_d8_args(
                t_2.p(),
                initializer_list::<basic_string<i8>> {
                    __begin: {
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_copy(a, &raw const arg);
                        <basic_string<i8>>::construct_with_s(a.add(1), *D8_ARGS_CONFIG.p(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(
                            a.add(2),
                            c"--d8-args=--base-a".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        <basic_string<i8>>::construct_with_s(
                            a.add(3),
                            c"--d8-extra-args=--extra-b".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    } as *const basic_string<i8>,
                    __size: 4,
                },
            );
            <basic_string<i8>>::assign_move(got, t_2.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"presets: a d8_args key removes the d8_extra_args of ".as_ptr(), {
                base_name(t.p(), path);
                t.live()
            });
            Checker::check(
                checker,
                <basic_string<i8>>::c_str(t_2.live()),
                eq_str(got, c"--base-a --extra-a --extra-b".as_ptr()),
                got,
            );
        }
    }
    TunableRegistry::reset(TunableRegistry::instance());
}
