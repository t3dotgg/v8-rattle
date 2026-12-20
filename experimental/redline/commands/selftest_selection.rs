// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_selection.cc

use crate::experimental::redline::base::file_util::{
    BaseName, ListFiles, MakeDirectories, ReadFileToString, RedlineDataDir, WriteStringToFile,
};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{JsonPretty, JsonQuote};
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::commands::selftest_checker::Checker;
use crate::experimental::redline::copies::lib::__algorithm::any_of::any_of_const_UngeneratedKind_ptr_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::count::count___wrap_iter_const_i8_ptr_i8;
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelector, AdaptiveSelector_Settings};
use crate::experimental::redline::core_::builder::{Builder, Builder_Slot, js_type};
use crate::experimental::redline::core_::component::{Component, ComponentStats};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{SelectionConfig, Selector, SelectorRegistry};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry};
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategy, CreateAmplifyStrategy, StressRunsFor, WrapInTry};
use crate::experimental::redline::engine::config::{FuzzConfig, fuzz_config_detail};
use crate::experimental::redline::engine::prelude::DefaultPrelude;
use crate::experimental::redline::engine::stages::{CaptureRule, capture_trigger, stage};
use crate::experimental::redline::fast::ast::{
    ExpressionStatement, Node, NodeKind, NodeKindName, Statement, TryStatement,
    fast_Walk_Node_ptr_Lambda_ref_752_4b7d9, kNumNodeKinds,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, MakeGenContext};
use crate::experimental::redline::mutators::mutator::MutatorSet;
use crate::experimental::redline::mutators::mutators::ApplyMutation;
use crate::imports::abort;
use crate::lib::__atomic::atomic::atomic_usize;
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_8eaa9};
use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, __Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, make_unique_T_712, op_eq, unique_ptr_MutatorSet, unique_ptr_Selector_const_Program,
    unique_ptr_Tree,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::comparison::op_eq_string_allocator_string;
use crate::lib::__vector::vector::{
    __Cr_vector_Statement_ptr_35b77, __Cr_vector_pair_string_JsonValue_da383, vector_ExploreProbe,
    vector_FakeComponent_ptr, vector_Generator_ptr, vector_JsonValue, vector_Mutator_ptr, vector_const_Tunable_ptr,
    vector_const_i8_ptr, vector_f64, vector_i32, vector_pair_string_f64, vector_string,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::third_party::libc__::src::src::string::to_string_f64;

/// The fixed seed and sizes of the traces. Changing any of them invalidates
/// the golden files (regenerate with --write-golden and explain why).
pub const kSeed: usize = 20261011;

pub const kMutatorPicks: i32 = 2000;

pub const kGeneratorPicks: i32 = 2000;

pub const kCodeGenMutations: i32 = 1000;

pub const kCorpusPrograms: i32 = 50;

pub const kCorpusPicks: i32 = 1000;

/// A program with a few variables of different types, so that every
/// generator finds something to work with.
pub static kProgram: rt::Const<*const i8> = rt::Const::new(c"let n = 42;\nlet s = \"text\";\nlet a = [1, 2, 3];\nlet o = {x: 1, y: \"two\"};\nfunction f(p, q) {\n    let t = p + q;\n    for (let i = 0; i < 3; i++) {\n        t += a[i];\n    }\n    return t;\n}\nlet r = f(n, 7);\nclass C {\n    constructor(v) { this.v = v; }\n    get value() { return this.v; }\n}\nlet c = new C(r);\n".as_ptr());

pub unsafe fn ParseOrDie(source: *const basic_string<i8>, origin: *const basic_string<i8>) -> shared_ptr<Program> {
    rt::local!(lineage, Lineage);
    Lineage::ctor(lineage);
    let _lineage = rt::guard(lineage);
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).origin, origin);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let mut program: shared_ptr<Program> = {
        rt::temp!(t_1, Lineage);
        Program::Parse(
            <basic_string<i8>>::to_string_view(source),
            {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_1.p(), lineage);
                t_1.live()
            },
            error,
        )
    };
    let _program = rt::guard(&raw mut program);
    if __Cr_op_eq_T_mutrtcvoid_1005_5d793::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
        Log(
            log_level::kError,
            c"selftest".as_ptr(),
            c"selection check program does not parse: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        abort();
    }
    core::mem::forget(_program);
    program
}

// --- the four traces ------------------------------------------------------

/// Which mutator is applied: MutatorSet::Pick with and without a partner.
pub unsafe fn TraceMutatorPicks(ret: *mut basic_string<i8>, mutators: *const MutatorSet) {
    let mut rng = Random::new(kSeed);
    <basic_string<i8>>::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kMutatorPicks {
        let has_partner = i % 3 != 0;
        let m = MutatorSet::Pick(mutators, &raw mut rng, has_partner);
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(
                t_1.p(),
                c"%d\t%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if has_partner { 1i32 } else { 0i32 },
                    if !m.is_null() {
                        <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(m as *const Component))
                    } else {
                        c"-".as_ptr()
                    }
                ),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which generator is chosen for a random insertion slot of the fixed
/// program: GeneratorSet::Pick.
pub unsafe fn TraceGeneratorPicks(
    ret: *mut basic_string<i8>,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let mut rng = Random::new(kSeed);
    let mut program: shared_ptr<Program, *const Program> = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, shared_ptr<Program>);
        <basic_string<i8>>::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator<i8>));
        *t_3.p() = ParseOrDie(t_1.live(), {
            <basic_string<i8>>::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_3.live())
    };
    let _program = rt::guard(&raw mut program);
    <basic_string<i8>>::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kGeneratorPicks {
        let mut tree = Program::CopyTree(program.op_arrow());
        let _tree = rt::guard(&raw mut tree);
        rt::local!(builder, Builder);
        Builder::ctor(builder, tree.get(), &raw mut rng);
        let _builder = rt::guard(builder);
        let slot = Builder::RandomInsertionSlot(builder);
        if !Builder_Slot::valid(&raw const slot) {
            {
                rt::temp!(t_4, basic_string<i8>);
                StringPrintf(t_4.p(), c"%d\t(no slot)\n".as_ptr(), rt::va!(i));
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_4.live());
            }
            continue;
        }
        rt::local!(ctx, GenContext);
        MakeGenContext(ctx, builder, &raw const slot, generators, env);
        let _ctx = rt::guard(ctx);
        let g = GeneratorSet::Pick(generators, ctx);
        {
            rt::temp!(t_5, basic_string<i8>);
            StringPrintf(
                t_5.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !g.is_null() {
                        <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(g as *const Component))
                    } else {
                        c"-".as_ptr()
                    }
                ),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_5.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which generators CodeGen inserts, through the whole mutator (its own
/// generator filter and slot choice included): the `detail` of each mutation.
pub unsafe fn TraceCodeGen(
    ret: *mut basic_string<i8>,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let codegen = MutatorSet::Find(
        mutators,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"CodeGen".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    );
    if codegen.is_null() {
        <basic_string<i8>>::ctor_0(ret, c"(no CodeGen mutator)\n".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let mut rng = Random::new(kSeed);
    let mut program: shared_ptr<Program, *const Program> = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, shared_ptr<Program>);
        <basic_string<i8>>::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator<i8>));
        *t_3.p() = ParseOrDie(t_1.live(), {
            <basic_string<i8>>::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(t_3.live())
    };
    let _program = rt::guard(&raw mut program);
    <basic_string<i8>>::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kCodeGenMutations {
        rt::local!(detail, basic_string<i8>);
        <basic_string<i8>>::ctor(detail);
        let _detail = rt::guard(detail);
        let mut tree = ApplyMutation(
            codegen,
            program.op_deref(),
            &rt::scoped(shared_ptr::<Program, *const Program>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<
                rt::c_void,
            >()))
            .0,
            &raw mut rng,
            env,
            generators,
            /* rounds= */ 1,
            detail,
            std::ptr::null_mut::<vector_ExploreProbe>(),
        );
        let _tree = rt::guard(&raw mut tree);
        {
            rt::temp!(t_4, basic_string<i8>);
            StringPrintf(
                t_4.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                        <basic_string<i8>>::__Cr_c_str_const_e0295(detail)
                    } else {
                        c"noop".as_ptr()
                    }
                ),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_4.live());
        }
    }
    core::mem::forget(_trace);
}

/// Which corpus program a scheduler picks next and which partner it offers,
/// with the feedback a fuzzing session would give (every 7th mutation
/// "interesting").
pub unsafe fn TraceScheduler(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let registry = SelectorRegistry::<Program>::redline_Instance_c61e6();
    let mut seeds: unique_ptr_Selector_const_Program = {
        rt::temp!(t_1, SelectionConfig);
        let v_2 = t_1.p();
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).strategy, name);
        JsonValue::ctor(&raw mut (*v_2).params);
        SelectorRegistry::<Program>::Create(registry, t_1.live(), error)
    };
    let _seeds = rt::guard(&raw mut seeds);
    if op_eq::<Selector<Program>, __Cr_default_delete_b7b17<Selector<Program>>>(
        seeds,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"(".as_ptr(), error);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_3.live(), c")\n".as_ptr());
        }
        return;
    }
    let mut partners: unique_ptr_Selector_const_Program = {
        rt::temp!(t_4, SelectionConfig);
        let v_5 = t_4.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_5).strategy, c"uniform-partner".as_ptr(), rt::zeroed!(allocator<i8>));
        JsonValue::ctor(&raw mut (*v_5).params);
        SelectorRegistry::<Program>::Create(registry, t_4.live(), error)
    };
    let _partners = rt::guard(&raw mut partners);
    if op_eq::<Selector<Program>, __Cr_default_delete_b7b17<Selector<Program>>>(
        partners,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t_6, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c"(".as_ptr(), error);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_6.live(), c")\n".as_ptr());
        }
        return;
    }
    rt::local!(corpus, Corpus);
    Corpus::ctor(
        corpus,
        unique_ptr_Selector_const_Program::new(&raw mut seeds),
        unique_ptr_Selector_const_Program::new(&raw mut partners),
    );
    let _corpus = rt::guard(corpus);
    for i in 0..kCorpusPrograms {
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, shared_ptr<Program, *const Program>);
            StringPrintf(t_7.p(), c"let v%d = %d;\n".as_ptr(), rt::va!(i, i));
            *t_9.p() = Corpus::Add(
                corpus,
                ParseOrDie(t_7.live(), {
                    <basic_string<i8>>::ctor_0(t_8.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                }),
            );
            t_9.live();
        }
    }
    let mut rng = Random::new(kSeed);
    <basic_string<i8>>::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kCorpusPicks {
        let mut parent = Corpus::Pick(corpus, &raw mut rng);
        let _parent = rt::guard(&raw mut parent);
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(parent, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t_10, basic_string<i8>);
                StringPrintf(t_10.p(), c"%d\t-\t-\n".as_ptr(), rt::va!(i));
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_10.live());
            }
            continue;
        }
        let mut partner = Corpus::PickPartner(corpus, parent.op_deref(), &raw mut rng);
        let _partner = rt::guard(&raw mut partner);
        Corpus::OnResult(corpus, parent.op_deref(), i % 7 == 0);
        {
            rt::temp!(t_11, basic_string<i8>);
            StringPrintf(
                t_11.p(),
                c"%d\t%u\t%u\n".as_ptr(),
                rt::va!(
                    i,
                    (*parent.op_arrow()).id,
                    if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                        (*partner.op_arrow()).id
                    } else {
                        0u32
                    }
                ),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_11.live());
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

pub const kOutputsPerComponent: i32 = 5;

pub unsafe fn Glimpse(ret: *mut basic_string<i8>, source: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    for c in rt::values(
        <basic_string<i8>>::__Cr_begin_const_a7072(source).__i_,
        <basic_string<i8>>::__Cr_end_const_83253(source).__i_,
    ) {
        if <basic_string<i8>>::__Cr_size_const_a6eef(ret) >= 70 {
            break;
        }
        <basic_string<i8>>::op_add_assign(ret, if c as u8 == b'\n' || c == 9 { b' ' as i8 } else { c });
    }
    core::mem::forget(_out);
}

/// Sample `i` of generator `g`: inserts its code at a random place of a copy
/// of `program`. Returns the tree and the generated statements in `*out`, or
/// nullptr if the generator produced nothing.
pub unsafe fn GenerateSample(
    g: *mut Generator,
    i: i32,
    program: *const Program,
    generators: *const GeneratorSet,
    env: *const Environment,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> unique_ptr_Tree {
    let mut rng =
        Random::new(kSeed.wrapping_add((i as usize).wrapping_mul(7919)).wrapping_add(Program::HashSource(
            <basic_string<i8>>::to_string_view(Component::name(g as *const Component)),
        )));
    let mut tree = Program::CopyTree(program);
    let _tree = rt::guard(&raw mut tree);
    rt::local!(builder, Builder);
    Builder::ctor(builder, tree.get(), &raw mut rng);
    let _builder = rt::guard(builder);
    for _ in 0..10i32 {
        let slot = Builder::RandomInsertionSlot(builder);
        if !Builder_Slot::valid(&raw const slot) {
            break;
        }
        rt::local!(ctx, GenContext);
        MakeGenContext(ctx, builder, &raw const slot, generators, env);
        let _ctx = rt::guard(ctx);
        if !Generator::Applicable(g, ctx) {
            continue;
        }
        (*ctx).out = out;
        if FnGenerator::Generate(g as *mut FnGenerator, ctx, out) && !__Cr_vector_Statement_ptr_35b77::empty(out) {
            Builder::InsertAll(builder, &raw const slot, out);
            return unique_ptr_Tree::new(&raw mut tree);
        }
        break;
    }
    unique_ptr_Tree::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn TraceGeneratorOutputs(
    ret: *mut basic_string<i8>,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let mut program: shared_ptr<Program> = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator<i8>));
        ParseOrDie(t_1.live(), {
            <basic_string<i8>>::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    let _program = rt::guard(&raw mut program);
    <basic_string<i8>>::ctor(ret);
    let _trace = rt::guard(ret);
    let range_1 = GeneratorSet::candidates(generators);
    for g in rt::values(vector_Generator_ptr::begin_const(range_1).__i_, vector_Generator_ptr::end_const(range_1).__i_)
    {
        for i in 0..kOutputsPerComponent {
            let mut out = __Cr_vector_Statement_ptr_35b77::new();
            let _out = rt::guard(&raw mut out);
            let mut tree = GenerateSample(g, i, program.op_deref(), generators, env, &raw mut out);
            let _tree = rt::guard(&raw mut tree);
            let mut result = rt::room!(basic_string<i8>);
            if !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                Print(&raw mut result, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
            } else {
                <basic_string<i8>>::ctor_0(&raw mut result, c"noop".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                StringPrintf(
                    t_3.p(),
                    c"%s\t%d\t%016llx\t%s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(g as *const Component)),
                        i,
                        Program::HashSource(<basic_string<i8>>::to_string_view(&raw const result)) as u64,
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            Glimpse(t_4.p(), &raw const result);
                            t_4.live()
                        })
                    ),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_3.live());
            }
        }
    }
    core::mem::forget(_trace);
}

pub unsafe fn TraceMutatorOutputs(
    ret: *mut basic_string<i8>,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let mut program: shared_ptr<Program> = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator<i8>));
        ParseOrDie(t_1.live(), {
            <basic_string<i8>>::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    let _program = rt::guard(&raw mut program);
    let mut partner: shared_ptr<Program> = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_3.p(),
            c"function g(x) { return x * 2; }\nlet q = [g(1), g(2)];\nlet m = new Map([[1, 'a']]);\n".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        ParseOrDie(t_3.live(), {
            <basic_string<i8>>::ctor_0(t_4.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        })
    };
    let _partner = rt::guard(&raw mut partner);
    <basic_string<i8>>::ctor(ret);
    let _trace = rt::guard(ret);
    let range_1 = MutatorSet::candidates(mutators);
    for m in rt::values(vector_Mutator_ptr::begin_const(range_1).__i_, vector_Mutator_ptr::end_const(range_1).__i_) {
        for i in 0..kOutputsPerComponent {
            let mut rng = Random::new(kSeed.wrapping_add((i as usize).wrapping_mul(7919)).wrapping_add(
                Program::HashSource(<basic_string<i8>>::to_string_view(Component::name(m as *const Component))),
            ));
            rt::local!(detail, basic_string<i8>);
            <basic_string<i8>>::ctor(detail);
            let _detail = rt::guard(detail);
            let mut tree = ApplyMutation(
                m,
                program.op_deref(),
                &rt::scoped(shared_ptr::<Program, *const Program>::__Cr_new_T_407_63fd7(partner)).0,
                &raw mut rng,
                env,
                generators,
                /* rounds= */ 1,
                detail,
                std::ptr::null_mut::<vector_ExploreProbe>(),
            );
            let _tree = rt::guard(&raw mut tree);
            let mut result = rt::room!(basic_string<i8>);
            if !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                Print(&raw mut result, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
            } else {
                <basic_string<i8>>::ctor_0(&raw mut result, c"noop".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                StringPrintf(
                    t_5.p(),
                    c"%s\t%d\t%016llx\t%s\t%s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(m as *const Component)),
                        i,
                        Program::HashSource(<basic_string<i8>>::to_string_view(&raw const result)) as u64,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(detail),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            Glimpse(t_6.p(), &raw const result);
                            t_6.live()
                        })
                    ),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_5.live());
            }
        }
    }
    core::mem::forget(_trace);
}

// --- golden comparison ------------------------------------------------------

/// Returns the first line that differs, formatted for a FAIL message.
pub unsafe fn FirstDifference(
    ret: *mut basic_string<i8>,
    expected: *const basic_string<i8>,
    actual: *const basic_string<i8>,
) {
    let mut line: usize = 1;
    let mut i: usize = 0;
    while i < <basic_string<i8>>::__Cr_size_const_a6eef(expected)
        && i < <basic_string<i8>>::__Cr_size_const_a6eef(actual)
        && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(expected, i)
            == *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(actual, i)
    {
        if *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(expected, i) as u8 == b'\n' {
            line = line.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    let line_at = FirstDifference_Lambda { _empty: 0 };
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        StringPrintf(
            ret,
            c"first difference at line %zu: golden '%s', now '%s'".as_ptr(),
            rt::va!(
                line,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    FirstDifference_Lambda::call(t_1.p(), &raw const line_at, expected, i);
                    t_1.live()
                }),
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    FirstDifference_Lambda::call(t_2.p(), &raw const line_at, actual, i);
                    t_2.live()
                })
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstDifference_Lambda {
    pub _empty: u8,
}

impl FirstDifference_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, s: *const basic_string<i8>, pos: usize) {
        let mut start = <basic_string<i8>>::rfind(s, b'\n' as i8, if pos == 0 { 0 } else { pos.wrapping_sub(1) });
        start = if start == usize::MAX { 0 } else { start.wrapping_add(1) };
        let end = <basic_string<i8>>::find(s, b'\n' as i8, pos);
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
            ret,
            s,
            start,
            (if end == usize::MAX { <basic_string<i8>>::__Cr_size_const_a6eef(s) } else { end }).wrapping_sub(start),
        );
    }
}

/// Removes the spaces and tabs at the end of each line. Gerrit marks trailing
/// whitespace, so the golden files must not have it.
pub unsafe fn StripTrailingWhitespace(ret: *mut basic_string<i8>, text: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, <basic_string<i8>>::__Cr_size_const_a6eef(text));
    let mut start: usize = 0;
    while start < <basic_string<i8>>::__Cr_size_const_a6eef(text) {
        let newline = <basic_string<i8>>::find(text, b'\n' as i8, start);
        let end: usize = if newline == usize::MAX { <basic_string<i8>>::__Cr_size_const_a6eef(text) } else { newline };
        let mut last = end;
        while last > start
            && (*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(text, last.wrapping_sub(1)) as u8 == b' '
                || *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(text, last.wrapping_sub(1)) == 9)
        {
            last = last.wrapping_sub(1);
        }
        <basic_string<i8>>::append_string_ref_usize_usize(ret, text, start, last.wrapping_sub(start));
        if newline == usize::MAX {
            break;
        }
        <basic_string<i8>>::op_add_assign(ret, b'\n' as i8);
        start = newline.wrapping_add(1);
    }
    core::mem::forget(_out);
}

pub unsafe fn CompareOrWrite(
    checker: *mut Checker,
    check_name: *const basic_string<i8>,
    path: *const basic_string<i8>,
    raw_trace: *const basic_string<i8>,
    write_golden: bool,
) {
    rt::local!(trace, basic_string<i8>);
    StripTrailingWhitespace(trace, raw_trace);
    let _trace = rt::guard(trace);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if write_golden {
        let ok = WriteStringToFile(path, <basic_string<i8>>::to_string_view(trace), error);
        {
            rt::temp!(t_1, basic_string<i8>);
            Checker::Check(checker, <basic_string<i8>>::__Cr_c_str_const_e0295(check_name), ok, {
                if ok {
                    op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"written: ".as_ptr(), path);
                } else {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), error);
                }
                t_1.live()
            });
        }
        return;
    }
    rt::local!(golden, basic_string<i8>);
    <basic_string<i8>>::ctor(golden);
    let _golden = rt::guard(golden);
    if !ReadFileToString(path, golden, error) {
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Checker::Check(checker, <basic_string<i8>>::__Cr_c_str_const_e0295(check_name), false, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_4.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"cannot read ".as_ptr(), path);
                                        t_5.live()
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
    if op_eq_i8_char_traits_i8_allocator_i8_string_ref(golden, trace) {
        let lines = count___wrap_iter_const_i8_ptr_i8(
            <basic_string<i8>>::__Cr_begin_const_a7072(trace),
            <basic_string<i8>>::__Cr_end_const_83253(trace),
            &(b'\n' as i8),
        ) as usize;
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            Checker::Check(checker, <basic_string<i8>>::__Cr_c_str_const_e0295(check_name), true, {
                StringPrintf(
                    t_6.p(),
                    c"%zu picks identical to %s".as_ptr(),
                    rt::va!(
                        lines,
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            BaseName(t_7.p(), path);
                            t_7.live()
                        })
                    ),
                );
                t_6.live()
            });
        }
        return;
    }
    {
        rt::temp!(t_8, basic_string<i8>);
        Checker::Check(checker, <basic_string<i8>>::__Cr_c_str_const_e0295(check_name), false, {
            FirstDifference(t_8.p(), golden, trace);
            t_8.live()
        });
    }
}

/// Parses a JSON `selection` block the way FuzzConfig::Load does and runs the
/// startup validation. Returns the error message ("" when accepted).
pub unsafe fn SelectionError(ret: *mut basic_string<i8>, selection_json: *const basic_string<i8>) {
    let mut text = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"{\"selection\": ".as_ptr(), selection_json);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut text, t_1.live(), c"}".as_ptr());
    }
    let _text = rt::guard(&raw mut text);
    rt::local!(json, JsonValue);
    JsonValue::ctor(json);
    let _json = rt::guard(json);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if !JsonValue::Parse(<basic_string<i8>>::to_string_view(&raw const text), json, error) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"test bug, invalid JSON: ".as_ptr(), error);
        return;
    }
    rt::local!(config, FuzzConfig);
    FuzzConfig::ctor(config);
    let _config = rt::guard(config);
    // The JSON part of the real loader, then the startup validation that
    // Load() runs last.
    if !FuzzConfig::LoadJsonForTest(json, config, error) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, error);
        return;
    }
    if FuzzConfig::ValidateSelection(&raw const (*config).selection, error) {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, error);
    }
}

pub unsafe fn CheckConfigErrors(checker: *mut Checker) {
    for c in rt::each_in(CheckConfigErrors_cases.p()) {
        rt::local!(error, basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), (*c).json, rt::zeroed!(allocator<i8>));
            SelectionError(error, t_1.live());
        }
        let _error = rt::guard(error);
        let ok: bool = if (*c).accepted {
            <basic_string<i8>>::__Cr_empty_const_672c8(error)
        } else {
            !<basic_string<i8>>::__Cr_empty_const_672c8(error)
                && <basic_string<i8>>::find_i8_ptr_usize_const(error, (*c).expect, 0) != usize::MAX
        };
        {
            rt::temp!(t_2, basic_string<i8>);
            Checker::Check(checker, (*c).name, ok, {
                if <basic_string<i8>>::__Cr_empty_const_672c8(error) {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"accepted".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), error);
                }
                t_2.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckConfigErrors_Case {
    pub name: *const i8,
    pub json: *const i8,
    pub accepted: bool,
    /// substring of the error message
    pub expect: *const i8,
}

pub static CheckConfigErrors_cases: rt::Const<[CheckConfigErrors_Case; 9]> = rt::Const::new([CheckConfigErrors_Case { name: c"selection: default block is accepted".as_ptr(), json: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckConfigErrors_Case { name: c"selection: all built-in strategies with parameters are accepted".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"recency\", \"params\": {\"recent_share\": 0.3}},\n             \"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 2}},\n             \"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n             \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown strategy is an error".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"ml-magic\"}}".as_ptr(), accepted: false, expect: c"unknown selection strategy 'ml-magic'".as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown parameter is an error".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"tournament\", \"params\": {\"sizes\": 3}}}".as_ptr(), accepted: false, expect: c"unknown parameter 'sizes'".as_ptr() }, CheckConfigErrors_Case { name: c"selection: wrong parameter type is an error".as_ptr(), json: c"{\"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": \"four\"}}}".as_ptr(), accepted: false, expect: c"must be a number".as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown mutator in weights is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splicer\": 4}}}}".as_ptr(), accepted: false, expect: c"unknown mutator in weights: Splicer".as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown generator in weights is an error".as_ptr(), json: c"{\"generators\": {\"params\": {\"weights\": {\"JitOptimise\": 1}}}}".as_ptr(), accepted: false, expect: c"unknown generator in weights: JitOptimise".as_ptr() }, CheckConfigErrors_Case { name: c"selection: a parameter the strategy does not take is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"tries\": 1}}}".as_ptr(), accepted: false, expect: c"unknown parameter 'tries'".as_ptr() }, CheckConfigErrors_Case { name: c"selection: a weight that is not a number is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": \"many\"}}}}".as_ptr(), accepted: false, expect: c"weight of 'Splice' must be a non-negative number".as_ptr() }]);

/// The "stages" block: parameters land in the right fields, the block wins
/// over the flat keys, and mistakes are reported.
pub unsafe fn CheckStageConfig(checker: *mut Checker) {
    let load = CheckStageConfig_Lambda { _empty: 0 };
    {
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"{\"consecutive_mutations\": 9,\n                \"stages\": {\"prefix\": {\"min_values\": 3, \"extra_values\": 1, \"from_scratch\": false},\n                           \"mutate\": {\"consecutive\": 2, \"rounds\": 1, \"scratch_codegen\": 2, \"log\": \"events\",\n                                      \"capture\": {\"on\": \"timeout,invalid\", \"mutators\": [\"Input\"], \"max\": 3}},\n                           \"check\": {\"min_reruns\": 2, \"max_reruns\": 8, \"capture\": {\"on\": [\"flaky\"]}},\n                           \"minimize\": {\"enabled\": false, \"max_tests\": 12},\n                           \"publish\": {\"save_corpus\": false, \"stats\": false}}}".as_ptr(), rt::zeroed!(allocator<i8>));
            CheckStageConfig_Lambda::call(&raw mut error, &raw const load, t_1.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t_3, [basic_string<i8>; 1]);
            rt::temp!(t_2, vector_string);
            <basic_string<i8>>::__Cr_empty_const_672c8(&raw const error)
                && (*config).prefix_min_values == 3
                && (*config).prefix_extra_values == 1
                && !(*config).prefix_from_scratch
                && (*config).consecutive_mutations == 2
                && (*config).mutation_rounds == 1
                && (*config).scratch_codegen_links == 2
                && (*FuzzConfig::stage(config, stage::kMutate)).events
                && vector_i32::size(&raw const (*FuzzConfig::stage(config, stage::kMutate)).capture.on) == 2
                && op_eq_string_allocator_string(
                    &raw const (*FuzzConfig::stage(config, stage::kMutate)).capture.mutators,
                    {
                        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                            t_2.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin_: {
                                    <basic_string<i8>>::ctor_0(
                                        t_3.p() as *mut basic_string<i8>,
                                        c"Input".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                } as *const basic_string<i8>,
                                __size_: 1,
                            },
                        );
                        t_2.live()
                    },
                )
                && (*FuzzConfig::stage(config, stage::kMutate)).capture.max == 3
                && (*config).min_reruns == 2
                && (*config).max_reruns == 8
                && CaptureRule::Matches(
                    &raw const (*FuzzConfig::stage(config, stage::kCheck)).capture,
                    capture_trigger::kFlaky,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                )
                && !(*config).minimize
                && (*config).minimizer.max_tests == 12
                && !(*config).save_corpus
                && !(*FuzzConfig::stage(config, stage::kPublish)).stats
        };
        {
            rt::temp!(t_5, basic_string<i8>);
            Checker::Check(checker, c"stages: block sets the stage parameters and wins over flat keys".as_ptr(), ok, {
                if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const error) {
                    <basic_string<i8>>::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const error);
                }
                t_5.live()
            });
        }
        // The block round-trips through ToJson (what the start event records).
        rt::local!(again, JsonValue);
        JsonValue::ctor(again);
        let _again = rt::guard(again);
        rt::local!(parse_error, basic_string<i8>);
        <basic_string<i8>>::ctor(parse_error);
        let _parse_error = rt::guard(parse_error);
        let round_trip: bool = {
            rt::temp!(t_6, basic_string<i8>);
            FuzzConfig::ToJson(t_6.p(), config, fuzz_config_detail::kCompact);
            JsonValue::Parse(<basic_string<i8>>::to_string_view(t_6.live()), again, parse_error)
                && JsonValue::GetInt(
                    JsonValue::Get(
                        JsonValue::Get(
                            again,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"stages".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"mutate".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"consecutive".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    0,
                ) == 2
                && JsonValue::GetInt(
                    JsonValue::Get(
                        JsonValue::Get(
                            again,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"stages".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"mutate".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"scratch_codegen".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                    0,
                ) == 2
                && !JsonValue::GetBool(
                    JsonValue::Get(
                        JsonValue::Get(
                            again,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"stages".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"prefix".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"from_scratch".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    true,
                )
                && JsonValue::is_array(JsonValue::Get(
                    JsonValue::Get(
                        JsonValue::Get(
                            JsonValue::Get(
                                again,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"stages".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                            ),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"mutate".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"capture".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"on".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                ))
                && !JsonValue::GetBool(
                    JsonValue::Get(
                        JsonValue::Get(
                            again,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"stages".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"minimize".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"enabled".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    true,
                )
        };
        Checker::Check(
            checker,
            c"stages: block round-trips through the recorded configuration".as_ptr(),
            round_trip,
            parse_error,
        );
    }
    for c in rt::each_in(CheckStageConfig_cases.p()) {
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_2 = rt::guard(config);
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_7, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), (*c).json, rt::zeroed!(allocator<i8>));
            CheckStageConfig_Lambda::call(&raw mut error, &raw const load, t_7.live(), config);
        }
        let _error_2 = rt::guard(&raw mut error);
        Checker::Check(
            checker,
            (*c).name,
            !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const error)
                && <basic_string<i8>>::find_i8_ptr_usize_const(&raw const error, (*c).expect, 0) != usize::MAX,
            &raw const error,
        );
    }
    // The flag form of a capture rule.
    {
        let mut stage = stage::kPick;
        let mut rule = CaptureRule::new();
        let _rule = rt::guard(&raw mut rule);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error_3 = rt::guard(error);
        let mut ok = CaptureRule::FromFlag(
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"mutate:timeout,crash:Splice,Combine:7".as_ptr(),
                __size_: 37,
                _of: std::marker::PhantomData,
            },
            &raw mut stage,
            &raw mut rule,
            error,
        ) && stage == stage::kMutate
            && vector_i32::size(&raw const rule.on) == 2
            && vector_string::size(&raw const rule.mutators) == 2
            && rule.max == 7
            && CaptureRule::Matches(
                &raw const rule,
                capture_trigger::kCrash,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Combine".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            )
            && !CaptureRule::Matches(
                &raw const rule,
                capture_trigger::kCrash,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Input".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            );
        Checker::Check(checker, c"stages: --capture rule parses".as_ptr(), ok, error);
        ok = !CaptureRule::FromFlag(
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"publish:timeout".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            &raw mut stage,
            &raw mut rule,
            error,
        ) && <basic_string<i8>>::find_i8_ptr_usize_const(error, c"does not apply".as_ptr(), 0) != usize::MAX;
        Checker::Check(checker, c"stages: --capture with an inapplicable trigger is an error".as_ptr(), ok, error);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStageConfig_Lambda {
    pub _empty: u8,
}

impl CheckStageConfig_Lambda {
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        text: *const basic_string<i8>,
        config: *mut FuzzConfig,
    ) {
        rt::local!(json, JsonValue);
        JsonValue::ctor(json);
        let _json = rt::guard(json);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !JsonValue::Parse(<basic_string<i8>>::to_string_view(text), json, error) {
            op_add_i8_char_traits_i8_allocator_i8(ret, c"test bug, invalid JSON: ".as_ptr(), error);
            return;
        }
        if FuzzConfig::LoadJsonForTest(json, config, error) {
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, error);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStageConfig_Case {
    pub name: *const i8,
    pub json: *const i8,
    pub expect: *const i8,
}

pub static CheckStageConfig_cases: rt::Const<[CheckStageConfig_Case; 6]> = rt::Const::new([
    CheckStageConfig_Case {
        name: c"stages: unknown stage is an error".as_ptr(),
        json: c"{\"stages\": {\"mutat\": {}}}".as_ptr(),
        expect: c"unknown stage \"mutat\"".as_ptr(),
    },
    CheckStageConfig_Case {
        name: c"stages: unknown key is an error".as_ptr(),
        json: c"{\"stages\": {\"mutate\": {\"consecutiv\": 3}}}".as_ptr(),
        expect: c"unknown key \"consecutiv\" in stages.mutate".as_ptr(),
    },
    CheckStageConfig_Case {
        name: c"stages: trigger that does not apply is an error".as_ptr(),
        json: c"{\"stages\": {\"check\": {\"capture\": {\"on\": [\"interesting\"]}}}}".as_ptr(),
        expect: c"does not apply to the check stage".as_ptr(),
    },
    CheckStageConfig_Case {
        name: c"stages: bad log value is an error".as_ptr(),
        json: c"{\"stages\": {\"minimize\": {\"log\": \"verbose\"}}}".as_ptr(),
        expect: c"log must be \"events\" or \"off\"".as_ptr(),
    },
    CheckStageConfig_Case {
        name: c"stages: capture.mutators outside mutate is an error".as_ptr(),
        json: c"{\"stages\": {\"pick\": {\"capture\": {\"mutators\": [\"Splice\"]}}}}".as_ptr(),
        expect: c"only applies to the mutate stage".as_ptr(),
    },
    CheckStageConfig_Case {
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
    pub label: basic_string<i8>,
    pub base: f64,
    pub counters: ComponentStats,
}

impl rt::Destroy for FakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeComponent) { FakeComponent::dtor(this) }
}

impl FakeComponent {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).label);
        (*this).base = 1.0;
        (*this).counters = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).label); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).label }

    #[inline]
    pub unsafe fn weight(this: *const Self) -> f64 { (*this).base }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut ComponentStats { &raw mut (*this).counters }
}

pub unsafe fn CheckAdaptiveWindow(checker: *mut Checker) {
    let mut settings = AdaptiveSelector_Settings::<FakeComponent>::new();
    settings.prior_executions = 1e01;
    rt::local!(selector, AdaptiveSelector<FakeComponent>);
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, vector_pair_string_f64);
        <basic_string<i8>>::ctor_0(t_1.p(), c"component".as_ptr(), rt::zeroed!(allocator<i8>));
        AdaptiveSelector::<FakeComponent>::redline_ctor_string_vector_pair_string_f64_Settings_ref_418af(
            selector,
            t_1.live(),
            {
                *t_2.p() = vector_pair_string_f64::new();
                t_2.live()
            },
            &raw const settings,
        );
    }
    let _selector = rt::guard(selector);
    let mut now_us: usize = 0;
    {
        rt::temp!(t_3, __Cr_function_7c2b3<usize>);
        __Cr_function_7c2b3::<usize>::__Cr_ctor_Lambda_void_Lambda_647_89de2(
            t_3.p(),
            CheckAdaptiveWindow_Lambda_541 { now_us: &raw mut now_us },
        );
        AdaptiveSelector::<FakeComponent>::SetClockForTesting(selector, t_3.live());
    }
    rt::local!(cheap, FakeComponent);
    FakeComponent::ctor(cheap);
    let _cheap = rt::guard(cheap);
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*cheap).label, c"Cheap".as_ptr());
    rt::local!(costly, FakeComponent);
    FakeComponent::ctor(costly);
    let _costly = rt::guard(costly);
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*costly).label, c"Costly".as_ptr());
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let initialized: bool = {
        let mut t_5 = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_4, vector_FakeComponent_ptr);
        vector_FakeComponent_ptr::__Cr_ctor_T_494ed(
            t_4.p(),
            initializer_list::<*mut FakeComponent> {
                __begin_: {
                    t_5 = [cheap, costly];
                    &raw const t_5
                } as *const *mut FakeComponent,
                __size_: 2,
            },
        );
        AdaptiveSelector::<FakeComponent>::Initialize_vector_FakeComponent_ptr_ref(selector, t_4.live(), error)
    };
    // Same new edges; Costly spent 10 times more executions for them.
    atomic_usize::op_assign(&raw mut (*cheap).counters.new_edges, 100);
    atomic_usize::op_assign(&raw mut (*cheap).counters.spent, 1000);
    atomic_usize::op_assign(&raw mut (*costly).counters.new_edges, 100);
    atomic_usize::op_assign(&raw mut (*costly).counters.spent, 10000);
    let mut rng = Random::new(1);
    now_us = 1000000;
    {
        let mut t_8 = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_6, vector_FakeComponent_ptr);
        rt::temp!(t_7, __Cr_function_8eaa9<*const FakeComponent>);
        vector_FakeComponent_ptr::__Cr_ctor_T_494ed(
            t_6.p(),
            initializer_list::<*mut FakeComponent> {
                __begin_: {
                    t_8 = [cheap, costly];
                    &raw const t_8
                } as *const *mut FakeComponent,
                __size_: 2,
            },
        );
        AdaptiveSelector::<FakeComponent>::Pick_vector_FakeComponent_ptr_ref(selector, t_6.live(), &raw mut rng, {
            <__Cr_function_8eaa9<*const FakeComponent>>::__Cr_ctor_Lambda_void_Lambda_647_8d3d5(
                t_7.p(),
                CheckAdaptiveWindow_Lambda_556 { _empty: 0 },
            );
            t_7.live()
        });
    }
    Checker::Check(
        checker,
        c"adaptive: no weight update before window_sec".as_ptr(),
        initialized
            && AdaptiveSelector::<FakeComponent>::WeightOf_FakeComponent_ref(selector, cheap)
                == AdaptiveSelector::<FakeComponent>::WeightOf_FakeComponent_ref(selector, costly),
        error,
    );
    now_us = 601000000;
    {
        let mut t_11 = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_9, vector_FakeComponent_ptr);
        rt::temp!(t_10, __Cr_function_8eaa9<*const FakeComponent>);
        vector_FakeComponent_ptr::__Cr_ctor_T_494ed(
            t_9.p(),
            initializer_list::<*mut FakeComponent> {
                __begin_: {
                    t_11 = [cheap, costly];
                    &raw const t_11
                } as *const *mut FakeComponent,
                __size_: 2,
            },
        );
        AdaptiveSelector::<FakeComponent>::Pick_vector_FakeComponent_ptr_ref(selector, t_9.live(), &raw mut rng, {
            <__Cr_function_8eaa9<*const FakeComponent>>::__Cr_ctor_Lambda_void_Lambda_647_68dbe(
                t_10.p(),
                CheckAdaptiveWindow_Lambda_563 { _empty: 0 },
            );
            t_10.live()
        });
    }
    {
        rt::temp!(t_12, basic_string<i8>);
        Checker::Check(
            checker,
            c"adaptive: the time window updates the weights, and new edges per spent execution favour the cheap one"
                .as_ptr(),
            AdaptiveSelector::<FakeComponent>::WeightOf_FakeComponent_ref(selector, cheap)
                > AdaptiveSelector::<FakeComponent>::WeightOf_FakeComponent_ref(selector, costly),
            {
                StringPrintf(
                    t_12.p(),
                    c"Cheap %.2f, Costly %.2f".as_ptr(),
                    rt::va!(
                        AdaptiveSelector::<FakeComponent>::WeightOf_FakeComponent_ref(selector, cheap),
                        AdaptiveSelector::<FakeComponent>::WeightOf_FakeComponent_ref(selector, costly)
                    ),
                );
                t_12.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAdaptiveWindow_Lambda_541 {
    pub now_us: *mut usize,
}

impl CheckAdaptiveWindow_Lambda_541 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { *(*this).now_us }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAdaptiveWindow_Lambda_556 {
    pub _empty: u8,
}

impl CheckAdaptiveWindow_Lambda_556 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAdaptiveWindow_Lambda_563 {
    pub _empty: u8,
}

impl CheckAdaptiveWindow_Lambda_563 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FakeComponent) -> bool { true }
}

pub unsafe fn CheckAmplifyConfig(checker: *mut Checker) {
    for c in rt::each_in(CheckAmplifyConfig_cases.p()) {
        rt::local!(params, JsonValue);
        JsonValue::ctor(params);
        let _params = rt::guard(params);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        JsonValue::Parse(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*c).params), params, error);
        let built = !op_eq::<AmplifyStrategy, __Cr_default_delete_b7b17<AmplifyStrategy>>(
            rt::scoped(CreateAmplifyStrategy(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*c).strategy),
                params,
                error,
            ))
            .0,
            std::ptr::null_mut::<rt::c_void>(),
        );
        let ok: bool = if (*c).accepted {
            built
        } else {
            !built && <basic_string<i8>>::find_i8_ptr_usize_const(error, (*c).expect, 0) != usize::MAX
        };
        {
            rt::temp!(t_1, basic_string<i8>);
            Checker::Check(checker, (*c).name, ok, {
                if built {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"accepted".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), error);
                }
                t_1.live()
            });
        }
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        Checker::Check(
            checker,
            c"amplify: --stress-runs follows the run time within [2, max_loops]".as_ptr(),
            StressRunsFor(215000, 1e01, 100) == 46
                && StressRunsFor(100, 1e01, 100) == 100
                && StressRunsFor(60000000, 1e01, 100) == 2,
            {
                StringPrintf(
                    t_2.p(),
                    c"%d, %d, %d".as_ptr(),
                    rt::va!(
                        StressRunsFor(215000, 1e01, 100),
                        StressRunsFor(100, 1e01, 100),
                        StressRunsFor(60000000, 1e01, 100)
                    ),
                );
                t_2.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAmplifyConfig_Case {
    pub name: *const i8,
    pub strategy: *const i8,
    pub params: *const i8,
    pub accepted: bool,
    /// substring of the error message
    pub expect: *const i8,
}

pub static CheckAmplifyConfig_cases: rt::Const<[CheckAmplifyConfig_Case; 7]> = rt::Const::new([CheckAmplifyConfig_Case { name: c"amplify: the default strategy is accepted".as_ptr(), strategy: c"flags".as_ptr(), params: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: none is accepted".as_ptr(), strategy: c"none".as_ptr(), params: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: rules are accepted".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"rules\": [{\"frames\": [\"Heap::\"], \"args\": \"--stress-compaction\"}], \"processes\": 3, \"min_hits\": 2}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: unknown strategy is an error".as_ptr(), strategy: c"magic".as_ptr(), params: c"{}".as_ptr(), accepted: false, expect: c"unknown amplify strategy".as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: unknown param is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"retries\": 3}".as_ptr(), accepted: false, expect: c"unknown amplify param".as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: min_hits above processes is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"processes\": 3, \"min_hits\": 4}".as_ptr(), accepted: false, expect: c"min_hits <= processes".as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: a rule without args is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"rules\": [{\"frames\": [\"Heap::\"]}]}".as_ptr(), accepted: false, expect: c"needs \"frames\"".as_ptr() }]);

/// WrapInTry on a real script (Redline's own prelude): the result parses, and
/// everything except a leading directive prologue is in one try statement.
pub unsafe fn CheckWrapInTry(checker: *mut Checker) {
    rt::local!(wrapped, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(t_1.p(), DefaultPrelude(), rt::zeroed!(allocator<i8>));
        WrapInTry(wrapped, t_1.live());
    }
    let _wrapped = rt::guard(wrapped);
    rt::local!(error, ParseError);
    ParseError::ctor(error);
    let _error = rt::guard(error);
    let mut tree: unique_ptr_Tree = if <basic_string<i8>>::__Cr_empty_const_672c8(wrapped) {
        unique_ptr_Tree::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    } else {
        Parser::ParseScript(<basic_string<i8>>::to_string_view(wrapped), &ParseOptions::new(), error)
    };
    let _tree = rt::guard(&raw mut tree);
    let mut statements: usize = 0;
    let mut last_is_try = false;
    if !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>())
        && !Tree::root(tree.op_arrow()).is_null()
    {
        let range_1 = &raw mut (*Tree::root(tree.op_arrow())).body;
        let mut begin_1 = __Cr_vector_Statement_ptr_35b77::begin(range_1);
        let end_1 = __Cr_vector_Statement_ptr_35b77::end(range_1);
        while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_1, end_1) {
            let s = *begin_1.op_deref() as *const Statement;
            let e = Node::As_const::<ExpressionStatement, { ExpressionStatement::kKind }>(s as *const Node);
            if e.is_null() || !(*e).is_directive {
                statements = statements.wrapping_add(1);
            }
            __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        last_is_try = !__Cr_vector_Statement_ptr_35b77::empty(&raw const (*Tree::root(tree.op_arrow())).body)
            && !Node::As::<TryStatement, { TryStatement::kKind }>(*__Cr_vector_Statement_ptr_35b77::back(
                &raw mut (*Tree::root(tree.op_arrow())).body,
            ) as *mut Node)
            .is_null();
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        Checker::Check(
            checker,
            c"amplify: WrapInTry puts the program into one try statement that parses".as_ptr(),
            statements == 1 && last_is_try,
            {
                if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_2.p(),
                        c"does not parse: ".as_ptr(),
                        &raw const (*error).message,
                    );
                } else {
                    StringPrintf(t_2.p(), c"%zu top-level statements".as_ptr(), rt::va!(statements));
                }
                t_2.live()
            },
        );
    }
    {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        Checker::Check(
            checker,
            c"amplify: WrapInTry of an empty program is empty".as_ptr(),
            <basic_string<i8>>::__Cr_empty_const_672c8({
                WrapInTry(t_3.p(), {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
                t_3.live()
            }),
            {
                <basic_string<i8>>::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_5.live()
            },
        );
    }
}

pub unsafe fn CheckTunables(checker: *mut Checker) {
    let registry = TunableRegistry::Instance();
    TunableRegistry::Reset(registry);
    rt::local!(all, vector_const_Tunable_ptr);
    TunableRegistry::All(all, registry);
    let _all = rt::guard(all);
    {
        rt::temp!(t_1, basic_string<i8>);
        Checker::Check(
            checker,
            c"tunables: the registry is populated".as_ptr(),
            !vector_const_Tunable_ptr::empty(all),
            {
                StringPrintf(t_1.p(), c"%zu tunables declared".as_ptr(), rt::va!(vector_const_Tunable_ptr::size(all)));
                t_1.live()
            },
        );
    }
    if vector_const_Tunable_ptr::empty(all) {
        return;
    }
    let t = *vector_const_Tunable_ptr::front(all);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    // A value inside the range is accepted and visible; the recorded
    // configuration lists it as non-default.
    let inside: f64 =
        if Tunable::min(t) == Tunable::max(t) { Tunable::min(t) } else { (Tunable::min(t) + Tunable::max(t)) / 2.0 };
    let mut ok = TunableRegistry::Set(registry, Tunable::name(t), inside, error) && Tunable::call(t) == inside;
    {
        rt::temp!(t_2, basic_string<i8>);
        Checker::Check(checker, c"tunables: a value in range is set".as_ptr(), ok, {
            if <basic_string<i8>>::__Cr_empty_const_672c8(error) {
                <basic_string<i8>>::ctor_string_view_0(t_2.p(), Tunable::name(t), rt::zeroed!(allocator<i8>));
            } else {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), error);
            }
            t_2.live()
        });
    }
    rt::local!(json, basic_string<i8>);
    TunableRegistry::NonDefaultsJson(json, registry);
    let _json = rt::guard(json);
    {
        rt::temp!(t_3, basic_string<i8>);
        Checker::Check(
            checker,
            c"tunables: changed values appear in the recorded configuration".as_ptr(),
            inside == Tunable::default_value(t)
                || <basic_string<i8>>::find_string_ref(
                    json,
                    {
                        <basic_string<i8>>::ctor_string_view_0(t_3.p(), Tunable::name(t), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    0,
                ) != usize::MAX,
            json,
        );
    }
    TunableRegistry::Reset(registry);
    {
        rt::temp!(t_4, basic_string<i8>);
        Checker::Check(
            checker,
            c"tunables: Reset restores the default".as_ptr(),
            Tunable::call(t) == Tunable::default_value(t),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
        );
    }
    ok = !TunableRegistry::Set(registry, Tunable::name(t), Tunable::max(t) + 1.0, error)
        && <basic_string<i8>>::find_i8_ptr_usize_const(error, c"outside its range".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: a value outside the range is an error".as_ptr(), ok, error);
    ok = !TunableRegistry::Set(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.NoSuchThing.chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.5,
        error,
    ) && <basic_string<i8>>::find_i8_ptr_usize_const(error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: an unknown name is an error".as_ptr(), ok, error);
    {
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            t_5.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_6.p(),
                    {
                        <basic_string<i8>>::ctor_string_view_0(t_7.p(), Tunable::name(t), rt::zeroed!(allocator<i8>));
                        t_7.live()
                    },
                    c"=".as_ptr(),
                );
                t_6.live()
            },
            {
                to_string_f64(t_8.p(), inside);
                t_8.live()
            },
        );
        ok = TunableRegistry::SetFromList(registry, <basic_string<i8>>::to_string_view(t_5.live()), error)
            && Tunable::call(t) == inside;
    }
    Checker::Check(checker, c"tunables: --tunable=name=value parses".as_ptr(), ok, error);
    TunableRegistry::Reset(registry);
    ok = !TunableRegistry::SetFromList(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"nonsense".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        error,
    ) && <basic_string<i8>>::find_i8_ptr_usize_const(error, c"NAME=VALUE".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: a malformed --tunable is an error".as_ptr(), ok, error);
    // Through the config loader.
    rt::local!(cfg, JsonValue);
    JsonValue::ctor(cfg);
    let _cfg = rt::guard(cfg);
    rt::local!(config, FuzzConfig);
    FuzzConfig::ctor(config);
    let _config = rt::guard(config);
    rt::local!(parse, basic_string<i8>);
    <basic_string<i8>>::ctor(parse);
    let _parse = rt::guard(parse);
    JsonValue::Parse(
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"{\"tunables\": {\"generators.NoSuchThing.chance\": 1}}".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
        cfg,
        parse,
    );
    ok = !FuzzConfig::LoadJsonForTest(cfg, config, error)
        && <basic_string<i8>>::find_i8_ptr_usize_const(error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: unknown name in the config file is an error".as_ptr(), ok, error);
    TunableRegistry::Reset(registry);
}

/// The engine options that used to be constants, inline --config JSON, and
/// the full configuration dump: complete, loadable, identical after a round
/// trip.
pub unsafe fn CheckConfigDump(checker: *mut Checker) {
    TunableRegistry::Reset(TunableRegistry::Instance());
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    // The engine knobs land in their fields.
    {
        rt::local!(json, JsonValue);
        JsonValue::ctor(json);
        let _json = rt::guard(json);
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        JsonValue::Parse(basic_string_view::<i8, char_traits_i8> { __data_: c"{\"introspect_timeout_ms\": 5000, \"crash_reruns_stop_after\": 1,\n                \"stages\": {\"minimize\": {\"probe_timeout_factor\": 2, \"probe_timeout_extra_ms\": 10,\n                                        \"probe_timeout_min_ms\": 30, \"verify_attempts\": 5}}}".as_ptr(), __size_: 250, _of: std::marker::PhantomData }, json, error);
        let mut ok = FuzzConfig::LoadJsonForTest(json, config, error)
            && (*config).introspect_timeout_ms == 5e03
            && (*config).crash_reruns_stop_after == 1
            && (*config).probe_timeout_factor == 2.0
            && (*config).probe_timeout_extra_ms == 1e01
            && (*config).probe_timeout_min_ms == 3e01
            && (*config).verify_attempts == 5;
        Checker::Check(checker, c"config: engine options are read from the JSON".as_ptr(), ok, error);
    }
    // Inline JSON on the command line goes through the same reader.
    {
        let mut argv: [*const i8; 3] = [
            c"redline".as_ptr(),
            c"fuzz".as_ptr(),
            c"--config={\"stages\": {\"minimize\": {\"verify_attempts\": 7}}}".as_ptr(),
        ];
        rt::local!(flags, Flags);
        Flags::Parse(flags, 3, &raw mut argv as *const *const i8, 2);
        let _flags = rt::guard(flags);
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_2 = rt::guard(config);
        let mut ok = FuzzConfig::Load(flags, config, error, /* for_run= */ false) && (*config).verify_attempts == 7;
        Checker::Check(checker, c"config: --config accepts inline JSON".as_ptr(), ok, error);
        let mut bad: [*const i8; 3] =
            [c"redline".as_ptr(), c"fuzz".as_ptr(), c"--config={\"stages\": nonsense}".as_ptr()];
        {
            rt::temp!(t_1, Flags);
            Flags::Parse(t_1.p(), 3, &raw mut bad as *const *const i8, 2);
            Flags::op_assign(flags, t_1.live());
        }
        ok = !FuzzConfig::Load(flags, config, error, /* for_run= */ false)
            && <basic_string<i8>>::find_i8_ptr_usize_const(error, c"--config:".as_ptr(), 0) != usize::MAX;
        Checker::Check(checker, c"config: malformed inline JSON is an error naming --config".as_ptr(), ok, error);
    }
    // The full dump: every tunable and every weight, and it round-trips.
    {
        <basic_string<i8>>::clear(error);
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_3 = rt::guard(config);
        rt::local!(dump, basic_string<i8>);
        FuzzConfig::ToJson(dump, config, fuzz_config_detail::kFull);
        let _dump = rt::guard(dump);
        rt::local!(json, JsonValue);
        JsonValue::ctor(json);
        let _json_2 = rt::guard(json);
        let mut ok = JsonValue::Parse(<basic_string<i8>>::to_string_view(dump), json, error);
        let tunables: usize = if ok {
            __Cr_vector_pair_string_JsonValue_da383::size(JsonValue::as_object(JsonValue::Get(
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"tunables".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            )))
        } else {
            0
        };
        let weights: usize = if ok {
            __Cr_vector_pair_string_JsonValue_da383::size(JsonValue::as_object(JsonValue::Get(
                JsonValue::Get(
                    JsonValue::Get(
                        JsonValue::Get(
                            json,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"selection".as_ptr(),
                                __size_: 9,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"mutators".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"params".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"weights".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            )))
        } else {
            0
        };
        {
            rt::temp!(t_2, unique_ptr_MutatorSet);
            ok = ok
                && tunables == TunableRegistry::size(TunableRegistry::Instance())
                && weights
                    == vector_Mutator_ptr::size(MutatorSet::candidates(
                        (*{
                            *t_2.p() = MutatorSet::CreateDefault();
                            t_2.live()
                        })
                        .op_arrow(),
                    ))
                && JsonValue::Has(
                    json,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"introspect_timeout_ms".as_ptr(),
                        __size_: 21,
                        _of: std::marker::PhantomData,
                    },
                )
                && JsonValue::Has(
                    JsonValue::Get(
                        JsonValue::Get(
                            json,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"stages".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"minimize".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"verify_attempts".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            Checker::Check(
                checker,
                c"config: the full dump lists every tunable and every mutator weight".as_ptr(),
                ok,
                {
                    StringPrintf(t_3.p(), c"%zu tunables, %zu weights".as_ptr(), rt::va!(tunables, weights));
                    t_3.live()
                },
            );
        }
        rt::local!(again, FuzzConfig);
        FuzzConfig::ctor(again);
        let _again = rt::guard(again);
        {
            rt::temp!(t_4, basic_string<i8>);
            ok = FuzzConfig::LoadJsonForTest(json, again, error)
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    {
                        FuzzConfig::ToJson(t_4.p(), again, fuzz_config_detail::kFull);
                        t_4.live()
                    },
                    dump,
                );
        }
        Checker::Check(checker, c"config: the full dump loads back to an identical configuration".as_ptr(), ok, error);
        // The compact form only lists what differs from the defaults.
        rt::local!(compact, JsonValue);
        JsonValue::ctor(compact);
        let _compact = rt::guard(compact);
        {
            rt::temp!(t_5, basic_string<i8>);
            FuzzConfig::ToJson(t_5.p(), config, fuzz_config_detail::kCompact);
            ok = JsonValue::Parse(<basic_string<i8>>::to_string_view(t_5.live()), compact, error)
                && __Cr_vector_pair_string_JsonValue_da383::empty(JsonValue::as_object(JsonValue::Get(
                    compact,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"tunables".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                )));
        }
        Checker::Check(
            checker,
            c"config: the compact form lists no tunable when all are at their default".as_ptr(),
            ok,
            error,
        );
        // The pretty form is the same JSON.
        rt::local!(pretty, JsonValue);
        JsonValue::ctor(pretty);
        let _pretty = rt::guard(pretty);
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            JsonPretty(t_6.p(), <basic_string<i8>>::to_string_view(dump), 2);
            ok = JsonValue::Parse(<basic_string<i8>>::to_string_view(t_6.live()), pretty, error)
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    {
                        JsonValue::ToString(t_7.p(), pretty);
                        t_7.live()
                    },
                    {
                        JsonValue::ToString(t_8.p(), json);
                        t_8.live()
                    },
                );
        }
        Checker::Check(checker, c"json: the pretty form parses to the same value".as_ptr(), ok, error);
    }
    {
        // Event logs must stay valid UTF-8: UTF-8 is kept, other bytes
        // (a lone surrogate from a string literal) become U+FFFD.
        rt::local!(quoted, basic_string<i8>);
        JsonQuote(
            quoted,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"aé€😀|\xed\xa0\x80|\xff|\xc3".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
        );
        let _quoted = rt::guard(quoted);
        rt::local!(expect, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            expect,
            c"\"aé€😀|\\ufffd\\ufffd\\ufffd|\\ufffd|\\ufffd\"".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _expect = rt::guard(expect);
        Checker::Check(
            checker,
            c"json: strings are quoted as valid UTF-8".as_ptr(),
            op_eq_i8_char_traits_i8_allocator_i8_string_ref(quoted, expect),
            quoted,
        );
    }
    TunableRegistry::Reset(TunableRegistry::Instance());
}

/// A --config flag with the two d8 keys, for the checks of the d8 flags.
pub static kD8ArgsConfig: rt::Const<*const i8> =
    rt::Const::new(c"--config={\"d8_args\": [\"--file-a\"], \"d8_extra_args\": [\"--extra-a\"]}".as_ptr());

/// Loads the configuration of `redline fuzz ARGS` and returns its d8 flags,
/// with a space between two flags. If the configuration is not correct, it
/// returns the error.
pub unsafe fn LoadedD8Args(ret: *mut basic_string<i8>, args: initializer_list<basic_string<i8>>) {
    rt::local!(argv, vector_const_i8_ptr);
    vector_const_i8_ptr::__Cr_ctor_T_494ed(
        argv,
        initializer_list::<*const i8> {
            __begin_: &[c"redline".as_ptr(), c"fuzz".as_ptr()] as *const [*const i8; 2] as *const *const i8,
            __size_: 2,
        },
    );
    let _argv = rt::guard(argv);
    for arg in rt::each(args.begin(), args.end()) {
        vector_const_i8_ptr::__Cr_push_back_T_780bf(argv, <basic_string<i8>>::__Cr_c_str_const_e0295(arg));
    }
    rt::local!(flags, Flags);
    Flags::Parse(flags, vector_const_i8_ptr::size(argv) as i32, vector_const_i8_ptr::data(argv), 2);
    let _flags = rt::guard(flags);
    rt::local!(config, FuzzConfig);
    FuzzConfig::ctor(config);
    let _config = rt::guard(config);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if !FuzzConfig::Load(flags, config, error, /* for_run= */ false) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"error: ".as_ptr(), error);
        return;
    }
    <basic_string<i8>>::ctor(ret);
    let _joined = rt::guard(ret);
    for arg in rt::each(
        vector_string::begin(&raw mut (*config).target.args).__i_,
        vector_string::end(&raw mut (*config).target.args).__i_,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(
                t_1.p(),
                if <basic_string<i8>>::__Cr_empty_const_672c8(ret) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
                arg,
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
        }
    }
    core::mem::forget(_joined);
}

/// The flag --d8-args replaces the d8_args key of the configuration. The
/// d8_extra_args key of the configuration stays after the flags of --d8-args.
pub unsafe fn CheckD8ArgLayers(checker: *mut Checker) {
    rt::local!(got, basic_string<i8>);
    {
        rt::temp!(t_1, [basic_string<i8>; 3]);
        let a_2 = t_1.p() as *mut basic_string<i8>;
        <basic_string<i8>>::ctor_0(a_2, *kD8ArgsConfig.p(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_2.add(1), c"--d8-args=--base-a --base-b".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_2.add(2), c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator<i8>));
        LoadedD8Args(
            got,
            initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 3 },
        );
    }
    let _got = rt::guard(got);
    Checker::Check(
        checker,
        c"config: --d8-args keeps the d8_extra_args of --config".as_ptr(),
        op_eq_i8_char_traits_i8_allocator_i8(got, c"--base-a --base-b --extra-a --extra-b".as_ptr()),
        got,
    );
    TunableRegistry::Reset(TunableRegistry::Instance());
}

/// The "init" and "accept" blocks and stages.minimize.reducers: values land
/// in their fields, mistakes are reported.
pub unsafe fn CheckStrategyBlocks(checker: *mut Checker) {
    let load = CheckStrategyBlocks_Lambda { _empty: 0 };
    {
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"{\"init\": {\"strategy\": \"import\", \"params\": {\"paths\": [\"a.js\", \"dir\"], \"root\": \"/r\", \"keep\": \"all\"}},\n                \"accept\": {\"strategy\": \"new-edges\"},\n                \"stages\": {\"minimize\": {\"reducers\": [\"truncate\", \"statements\"]}}}".as_ptr(), rt::zeroed!(allocator<i8>));
            CheckStrategyBlocks_Lambda::call(&raw mut error, &raw const load, t_1.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t_3, [basic_string<i8>; 2]);
            rt::temp!(t_2, vector_string);
            rt::temp!(t_6, [basic_string<i8>; 2]);
            rt::temp!(t_5, vector_string);
            <basic_string<i8>>::__Cr_empty_const_672c8(&raw const error)
                && op_eq_string_allocator_string(&raw const (*config).imports, {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_4 = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_4, c"a.js".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_4.add(1), c"dir".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_3.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    t_2.live()
                })
                && op_eq_i8_char_traits_i8_allocator_i8(&raw const (*config).import_root, c"/r".as_ptr())
                && (*config).import_all
                && op_eq_string_allocator_string(&raw const (*config).minimizer_reducers, {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_5.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_7 = t_6.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_7, c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(
                                    a_7.add(1),
                                    c"statements".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_6.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    t_5.live()
                })
        };
        Checker::Check(checker, c"init, accept, reducers: the blocks set their fields".as_ptr(), ok, &raw const error);
        {
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            CheckStrategyBlocks_Lambda::call(
                t_8.p(),
                &raw const load,
                {
                    <basic_string<i8>>::ctor_0(
                        t_9.p(),
                        c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"programs\": 5}}}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_9.live()
                },
                config,
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut error, t_8.live());
        }
        ok = <basic_string<i8>>::__Cr_empty_const_672c8(&raw const error)
            && vector_string::empty(&raw const (*config).imports)
            && (*config).initial_programs == 5;
        Checker::Check(
            checker,
            c"init: generate clears the imports and sets the program count".as_ptr(),
            ok,
            &raw const error,
        );
    }
    for c in rt::each_in(CheckStrategyBlocks_cases.p()) {
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_2 = rt::guard(config);
        let mut error = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_10, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), (*c).json, rt::zeroed!(allocator<i8>));
            CheckStrategyBlocks_Lambda::call(&raw mut error, &raw const load, t_10.live(), config);
        }
        let _error_2 = rt::guard(&raw mut error);
        Checker::Check(
            checker,
            (*c).name,
            !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const error)
                && <basic_string<i8>>::find_i8_ptr_usize_const(&raw const error, (*c).expect, 0) != usize::MAX,
            &raw const error,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStrategyBlocks_Lambda {
    pub _empty: u8,
}

impl CheckStrategyBlocks_Lambda {
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        text: *const basic_string<i8>,
        config: *mut FuzzConfig,
    ) {
        rt::local!(json, JsonValue);
        JsonValue::ctor(json);
        let _json = rt::guard(json);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !JsonValue::Parse(<basic_string<i8>>::to_string_view(text), json, error) {
            op_add_i8_char_traits_i8_allocator_i8(ret, c"test bug, invalid JSON: ".as_ptr(), error);
            return;
        }
        if !FuzzConfig::LoadJsonForTest(json, config, error) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, error);
            return;
        }
        if FuzzConfig::ValidateReducers(&raw const (*config).minimizer_reducers, error) {
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, error);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStrategyBlocks_Case {
    pub name: *const i8,
    pub json: *const i8,
    pub expect: *const i8,
}

pub static CheckStrategyBlocks_cases: rt::Const<[CheckStrategyBlocks_Case; 5]> = rt::Const::new([
    CheckStrategyBlocks_Case {
        name: c"init: unknown strategy is an error".as_ptr(),
        json: c"{\"init\": {\"strategy\": \"resume\"}}".as_ptr(),
        expect: c"unknown init strategy".as_ptr(),
    },
    CheckStrategyBlocks_Case {
        name: c"init: unknown parameter is an error".as_ptr(),
        json: c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"paths\": []}}}".as_ptr(),
        expect: c"unknown parameter \"paths\"".as_ptr(),
    },
    CheckStrategyBlocks_Case {
        name: c"init: bad keep value is an error".as_ptr(),
        json: c"{\"init\": {\"strategy\": \"import\", \"params\": {\"keep\": \"some\"}}}".as_ptr(),
        expect: c"keep must be".as_ptr(),
    },
    CheckStrategyBlocks_Case {
        name: c"accept: unknown criterion is an error".as_ptr(),
        json: c"{\"accept\": {\"strategy\": \"rarity\"}}".as_ptr(),
        expect: c"unknown accept strategy".as_ptr(),
    },
    CheckStrategyBlocks_Case {
        name: c"minimize: unknown reducer is an error".as_ptr(),
        json: c"{\"stages\": {\"minimize\": {\"reducers\": [\"statements\", \"shrink\"]}}}".as_ptr(),
        expect: c"unknown reducer \"shrink\"".as_ptr(),
    },
]);

// --- FAST node kinds --------------------------------------------------------

/// Samples per generator for the node-kind check. Fixed seeds: the result
/// only changes when a generator changes.
pub const kKindSamples: i32 = 40;

/// The node kinds that no generator produces, with the reason. A kind that
/// a generator starts to produce must leave this list (the check says so).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UngeneratedKind {
    pub kind: *const i8,
    pub reason: *const i8,
}

pub static kUngeneratedKinds: rt::Const<[UngeneratedKind; 4]> = rt::Const::new([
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
pub unsafe fn GeneratedKinds(ret: *mut vector_bool) {
    let mut generators = GeneratorSet::CreateDefault();
    let _generators = rt::guard(&raw mut generators);
    let env = Environment::Default_();
    let mut program: shared_ptr<Program> = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator<i8>));
        ParseOrDie(t_1.live(), {
            <basic_string<i8>>::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    let _program = rt::guard(&raw mut program);
    vector_bool::ctor_bool_ref(ret, kNumNodeKinds as usize, &false);
    let _seen = rt::guard(ret);
    let range_1 = GeneratorSet::candidates(generators.op_arrow());
    for g in rt::values(vector_Generator_ptr::begin_const(range_1).__i_, vector_Generator_ptr::end_const(range_1).__i_)
    {
        for i in 0..kKindSamples {
            let mut out = __Cr_vector_Statement_ptr_35b77::new();
            let _out = rt::guard(&raw mut out);
            // The statements live in the tree's arena: keep the tree.
            let mut tree = GenerateSample(g, i, program.op_deref(), generators.op_deref(), env, &raw mut out);
            let _tree = rt::guard(&raw mut tree);
            if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                continue;
            }
            for statement in rt::values(
                __Cr_vector_Statement_ptr_35b77::begin(&raw mut out).__i_,
                __Cr_vector_Statement_ptr_35b77::end(&raw mut out).__i_,
            ) {
                fast_Walk_Node_ptr_Lambda_ref_752_4b7d9::<GeneratedKinds_Lambda>(
                    statement as *mut Node,
                    &mut GeneratedKinds_Lambda { seen: ret },
                );
            }
        }
    }
    core::mem::forget(_seen);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedKinds_Lambda {
    pub seen: *mut vector_bool,
}

impl GeneratedKinds_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        __bit_reference::<vector_bool>::op_assign(
            &mut vector_bool::op_index((*this).seen, (*node).kind as usize),
            true,
        );
        true
    }
}

pub unsafe fn CheckEdgeCases(checker: *mut Checker) {
    // Lexer & Parser edge cases: invalid UTF-8, invalid numeric literals,
    // `for (await using of ...)` disambiguation, and deep expression chains.
    {
        let opts = ParseOptions::new();
        rt::local!(err, ParseError);
        ParseError::ctor(err);
        let _err = rt::guard(err);
        let rejected_overlong: bool = {
            rt::temp!(t_1, unique_ptr_Tree);
            rt::temp!(t_2, unique_ptr_Tree);
            *t_1.p() = Parser::ParseScript(
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"let \xc0\xaf = 1;".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                &raw const opts,
                err,
            );
            op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(*t_1.live(), std::ptr::null_mut::<rt::c_void>())
                && op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(
                    *{
                        *t_2.p() = Parser::ParseScript(
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"let \xf4\x90\x80\x80 = 1;".as_ptr(),
                                __size_: 13,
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
        Checker::Check(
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
            if !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(
                rt::scoped(Parser::ParseScript(
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(src),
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
        Checker::Check(
            checker,
            c"lexer: invalid numeric separators and trailing identifier chars are rejected".as_ptr(),
            all_bad_rejected,
            &raw const (*err).message,
        );
        let for_await_using_ok: bool = {
            rt::temp!(t_3, unique_ptr_Tree);
            rt::temp!(t_4, unique_ptr_Tree);
            rt::temp!(t_5, unique_ptr_Tree);
            rt::temp!(t_6, unique_ptr_Tree);
            *t_3.p() = Parser::ParseScript(
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"async function f(x) { for await (using of x) {} }".as_ptr(),
                    __size_: 49,
                    _of: std::marker::PhantomData,
                },
                &raw const opts,
                err,
            );
            !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(*t_3.live(), std::ptr::null_mut::<rt::c_void>())
                && !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(
                    *{
                        *t_4.p() = Parser::ParseScript(
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"async function f(x) { for (await using y of x) {} }".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            &raw const opts,
                            err,
                        );
                        t_4.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(
                    *{
                        *t_5.p() = Parser::ParseScript(
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"async function f(x) { for (await using of of x) {} }".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            &raw const opts,
                            err,
                        );
                        t_5.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(
                    *{
                        *t_6.p() = Parser::ParseScript(
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"for (using \\u006ff of []) {}".as_ptr(),
                                __size_: 28,
                                _of: std::marker::PhantomData,
                            },
                            &raw const opts,
                            err,
                        );
                        t_6.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
        };
        Checker::Check(
            checker,
            c"parser: for-await with 'using' identifier vs declaration".as_ptr(),
            for_await_using_ok,
            &raw const (*err).message,
        );
        rt::local!(deep, basic_string<i8>);
        <basic_string<i8>>::ctor_0(deep, c"let x = 0".as_ptr(), rt::zeroed!(allocator<i8>));
        let _deep = rt::guard(deep);
        for _ in 0..1300i32 {
            <basic_string<i8>>::op_add_assign_i8_ptr(deep, c" + 1".as_ptr());
        }
        <basic_string<i8>>::op_add_assign_i8_ptr(deep, c";".as_ptr());
        let deep_rejected: bool = {
            rt::temp!(t_7, unique_ptr_Tree);
            *t_7.p() = Parser::ParseScript(<basic_string<i8>>::to_string_view(deep), &raw const opts, err);
            op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(*t_7.live(), std::ptr::null_mut::<rt::c_void>())
                && <basic_string<i8>>::find_i8_ptr_usize_const(&raw const (*err).message, c"nesting".as_ptr(), 0)
                    != usize::MAX
        };
        Checker::Check(
            checker,
            c"parser: excessive binary expression nesting is rejected".as_ptr(),
            deep_rejected,
            &raw const (*err).message,
        );
    }
    // JSON and Random edge cases.
    {
        rt::local!(val, JsonValue);
        JsonValue::ctor(val);
        let _val = rt::guard(val);
        rt::local!(err, basic_string<i8>);
        <basic_string<i8>>::ctor(err);
        let _err_2 = rt::guard(err);
        let surrogate_not_swallowed = JsonValue::Parse(
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"\"\\uD800\\u0041\"".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            val,
            err,
        ) && <basic_string<i8>>::__Cr_size_const_a6eef(JsonValue::as_string(val)) == 4
            && *<basic_string<i8>>::back_const(JsonValue::as_string(val)) as u8 == b'A';
        rt::local!(pos_huge, JsonValue);
        JsonValue::ctor(pos_huge);
        let _pos_huge = rt::guard(pos_huge);
        rt::local!(neg_huge, JsonValue);
        JsonValue::ctor(neg_huge);
        let _neg_huge = rt::guard(neg_huge);
        let clamp_ok = JsonValue::Parse(
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"1e100".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            pos_huge,
            err,
        ) && JsonValue::as_int(pos_huge) == isize::MAX
            && JsonValue::Parse(
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-1e100".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                neg_huge,
                err,
            )
            && JsonValue::as_int(neg_huge) == isize::MIN;
        Checker::Check(
            checker,
            c"json: non-surrogate \\u after high surrogate and out-of-range as_int()".as_ptr(),
            surrogate_not_swallowed && clamp_ok,
            err,
        );
        let mut rng = Random::new(42);
        Random::Range(&raw mut rng, (-isize::MAX).wrapping_sub(1), isize::MAX);
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_T_494ed(
            weights,
            initializer_list::<f64> { __begin_: &[1.0f64, 0.0] as *const [f64; 2] as *const f64, __size_: 2 },
        );
        let _weights = rt::guard(weights);
        let mut weighted_ok = true;
        for _ in 0..32i32 {
            if Random::Weighted(&raw mut rng, weights) != 0 {
                weighted_ok = false;
            }
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            Checker::Check(
                checker,
                c"random: full int64 Range and trailing zero weight in Weighted".as_ptr(),
                weighted_ok,
                {
                    <basic_string<i8>>::ctor_0(t_8.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                },
            );
        }
    }
    // CodeGen recursion cap under adversarial tunable settings.
    {
        let reg = TunableRegistry::Instance();
        rt::local!(err, basic_string<i8>);
        <basic_string<i8>>::ctor(err);
        let _err_3 = rt::guard(err);
        let set_ok = TunableRegistry::Set(
            reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"codegen.argument.reuse_chance".as_ptr(),
                __size_: 29,
                _of: std::marker::PhantomData,
            },
            0.0,
            err,
        ) && TunableRegistry::Set(
            reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"codegen.value.variable_chance".as_ptr(),
                __size_: 29,
                _of: std::marker::PhantomData,
            },
            0.0,
            err,
        ) && TunableRegistry::Set(
            reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"codegen.argument.optional_stop_chance".as_ptr(),
                __size_: 37,
                _of: std::marker::PhantomData,
            },
            0.0,
            err,
        ) && TunableRegistry::Set(
            reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"codegen.expression.max_depth".as_ptr(),
                __size_: 28,
                _of: std::marker::PhantomData,
            },
            16.0,
            err,
        ) && TunableRegistry::Set(
            reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"codegen.argument.max_depth".as_ptr(),
                __size_: 26,
                _of: std::marker::PhantomData,
            },
            16.0,
            err,
        ) && TunableRegistry::Set(
            reg,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"codegen.max_expr_depth".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            10.0,
            err,
        );
        let mut generators = GeneratorSet::CreateDefault();
        let _generators = rt::guard(&raw mut generators);
        let env = Environment::Default_();
        let mut rng = Random::new(12345);
        let mut depth_ok = set_ok;
        let mut i: i32 = 0;
        while i < 300 && depth_ok {
            {
                let mut tree = make_unique_T_712::<Tree>(Tree::new());
                let _tree = rt::guard(&raw mut tree);
                Tree::set_root(tree.op_arrow(), Tree::New_Program(tree.op_arrow(), -1, -1));
                rt::local!(builder, Builder);
                Builder::ctor(builder, tree.get(), &raw mut rng);
                let _builder = rt::guard(builder);
                rt::local!(ctx, GenContext);
                GenContext::ctor_Builder_ref(ctx, builder, generators.op_deref(), env);
                let _ctx = rt::guard(ctx);
                let mut cg = CodeGen::new(ctx);
                let e1 = CodeGen::Expression(&raw mut cg, 0);
                let e2 = CodeGen::BuiltinCall(&raw mut cg);
                let e3 = CodeGen::Construct(&raw mut cg, js_type::kUnknown);
                if (*ctx).expr_depth != 0 || e1.is_null() || e2.is_null() || e3.is_null() {
                    depth_ok = false;
                    break;
                }
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut (*Tree::root(tree.op_arrow())).body,
                    CodeGen::Stmt(&raw mut cg, e1),
                );
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut (*Tree::root(tree.op_arrow())).body,
                    CodeGen::Stmt(&raw mut cg, e2),
                );
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut (*Tree::root(tree.op_arrow())).body,
                    CodeGen::Stmt(&raw mut cg, e3),
                );
                rt::local!(parse_err, ParseError);
                ParseError::ctor(parse_err);
                let _parse_err = rt::guard(parse_err);
                if {
                    let mut t_13 = rt::room!(PrintOptions);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_14, unique_ptr_Tree);
                    Print(t_12.p(), Tree::root(tree.op_arrow()) as *const Node, {
                        t_13 = PrintOptions::new();
                        &raw const t_13
                    });
                    *t_14.p() = Parser::ParseScript(
                        <basic_string<i8>>::to_string_view(t_12.live()),
                        &ParseOptions::new(),
                        parse_err,
                    );
                    op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(*t_14.live(), std::ptr::null_mut::<rt::c_void>())
                } {
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(err, &raw const (*parse_err).message);
                    depth_ok = false;
                }
            }
            i = i.wrapping_add(1);
        }
        TunableRegistry::Reset(reg);
        Checker::Check(checker, c"codegen: expression recursion depth stays bounded".as_ptr(), depth_ok, err);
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
pub unsafe fn RunSelectionChecks(checker: *mut Checker, testdata_dir: *const basic_string<i8>, write_golden: bool) {
    // Defaults everywhere before the traces are compared.
    TunableRegistry::Reset(TunableRegistry::Instance());
    CheckConfigErrors(checker);
    CheckStageConfig(checker);
    CheckStrategyBlocks(checker);
    let mut dir = rt::room!(basic_string<i8>);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(&raw mut dir, testdata_dir, c"/selection".as_ptr());
    let _dir = rt::guard(&raw mut dir);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if write_golden && !MakeDirectories(&raw const dir, error) {
        Checker::Check(checker, c"selection: create golden directory".as_ptr(), false, error);
        return;
    }
    let mut mutators = MutatorSet::CreateDefault();
    let _mutators = rt::guard(&raw mut mutators);
    let mut generators = GeneratorSet::CreateDefault();
    let _generators = rt::guard(&raw mut generators);
    let env = Environment::Default_();
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"selection: mutator picks match the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        CompareOrWrite(
            checker,
            t_1.live(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_2.p(),
                    &raw const dir,
                    c"/mutators.trace".as_ptr(),
                );
                t_2.live()
            },
            {
                TraceMutatorPicks(t_3.p(), mutators.op_deref());
                t_3.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_4.p(),
            c"selection: generator picks match the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        CompareOrWrite(
            checker,
            t_4.live(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_5.p(),
                    &raw const dir,
                    c"/generators.trace".as_ptr(),
                );
                t_5.live()
            },
            {
                TraceGeneratorPicks(t_6.p(), generators.op_deref(), env);
                t_6.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_9, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_7.p(),
            c"selection: CodeGen insertions match the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        CompareOrWrite(
            checker,
            t_7.live(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_8.p(),
                    &raw const dir,
                    c"/codegen.trace".as_ptr(),
                );
                t_8.live()
            },
            {
                TraceCodeGen(t_9.p(), mutators.op_deref(), generators.op_deref(), env);
                t_9.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_10, basic_string<i8>);
        rt::temp!(t_11, basic_string<i8>);
        rt::temp!(t_12, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_10.p(),
            c"components: every generator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        CompareOrWrite(
            checker,
            t_10.live(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_11.p(),
                    &raw const dir,
                    c"/generator_outputs.trace".as_ptr(),
                );
                t_11.live()
            },
            {
                TraceGeneratorOutputs(t_12.p(), generators.op_deref(), env);
                t_12.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_13, basic_string<i8>);
        rt::temp!(t_14, basic_string<i8>);
        rt::temp!(t_15, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_13.p(),
            c"components: every mutator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        CompareOrWrite(
            checker,
            t_13.live(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_14.p(),
                    &raw const dir,
                    c"/mutator_outputs.trace".as_ptr(),
                );
                t_14.live()
            },
            {
                TraceMutatorOutputs(t_15.p(), mutators.op_deref(), generators.op_deref(), env);
                t_15.live()
            },
            write_golden,
        );
    }
    {
        let mut t_16 = rt::room!([*const i8; 4]);
        *(&raw mut t_16 as *mut *const i8) = c"uniform".as_ptr();
        *(&raw mut t_16 as *mut *const i8).add(1) = c"recency".as_ptr();
        *(&raw mut t_16 as *mut *const i8).add(2) = c"tournament".as_ptr();
        *(&raw mut t_16 as *mut *const i8).add(3) = c"productive".as_ptr();
        let range_1 = initializer_list::<*const i8> { __begin_: &raw mut t_16 as *const *const i8, __size_: 4 };
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            rt::local!(name, basic_string<i8>);
            <basic_string<i8>>::ctor_0(name, *at_1, rt::zeroed!(allocator<i8>));
            let _name = rt::guard(name);
            rt::local!(check, basic_string<i8>);
            <basic_string<i8>>::ctor_0(check, c"selection: scheduler '".as_ptr(), rt::zeroed!(allocator<i8>));
            let _check = rt::guard(check);
            <basic_string<i8>>::op_add_assign_string_ref(check, name);
            <basic_string<i8>>::op_add_assign_i8_ptr(check, c"' picks match the golden trace".as_ptr());
            rt::local!(path, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(path, &raw const dir);
            let _path = rt::guard(path);
            <basic_string<i8>>::op_add_assign_i8_ptr(path, c"/scheduler_".as_ptr());
            <basic_string<i8>>::op_add_assign_string_ref(path, name);
            <basic_string<i8>>::op_add_assign_i8_ptr(path, c".trace".as_ptr());
            {
                rt::temp!(t_17, basic_string<i8>);
                TraceScheduler(t_17.p(), name);
                CompareOrWrite(checker, check, path, t_17.live(), write_golden);
            }
        }
    }
    CheckTunables(checker);
    CheckConfigDump(checker);
    CheckD8ArgLayers(checker);
    CheckAdaptiveWindow(checker);
    CheckAmplifyConfig(checker);
    CheckWrapInTry(checker);
    CheckEdgeCases(checker);
}

/// Offline: every FAST node kind comes out of at least one generator, except
/// the kinds on a short list with a reason each (DESIGN.md 9). A new node
/// kind fails this check until a generator produces it or it is listed.
pub unsafe fn RunNodeKindChecks(checker: *mut Checker) {
    TunableRegistry::Reset(TunableRegistry::Instance());
    rt::local!(seen, vector_bool);
    GeneratedKinds(seen);
    let _seen = rt::guard(seen);
    let mut missing = vector_string::new();
    let _missing = rt::guard(&raw mut missing);
    let mut stale = vector_string::new();
    let _stale = rt::guard(&raw mut stale);
    for i in 0..kNumNodeKinds {
        let mut name = NodeKindName(i as NodeKind);
        let listed = any_of_const_UngeneratedKind_ptr_Lambda(
            __Cr_begin_T_23_2e67b::<UngeneratedKind, 4>(kUngeneratedKinds.p()),
            __Cr_end_T_28_45b61::<UngeneratedKind, 4>(kUngeneratedKinds.p()),
            RunNodeKindChecks_Lambda_1144 { name: &raw mut name },
        );
        if !vector_bool::op_index_const(seen, i as usize) && !listed {
            vector_string::__Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1091_5fba9(&raw mut missing, &raw mut name);
        }
        if vector_bool::op_index_const(seen, i as usize) && listed {
            vector_string::__Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1091_5fba9(&raw mut stale, &raw mut name);
        }
    }
    let join = RunNodeKindChecks_Lambda_1152 { _empty: 0 };
    {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        Checker::Check(
            checker,
            c"node kinds: every FAST node kind comes out of a generator".as_ptr(),
            vector_string::empty(&raw const missing),
            {
                if vector_string::empty(&raw const missing) {
                    StringPrintf(t_1.p(), c"%d kinds".as_ptr(), rt::va!(kNumNodeKinds));
                } else {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"no generator produces ".as_ptr(), {
                                RunNodeKindChecks_Lambda_1152::call(t_3.p(), &raw const join, &raw const missing);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        c" (add a generator, or list the kind in kUngeneratedKinds with a reason)".as_ptr(),
                    );
                }
                t_1.live()
            },
        );
    }
    {
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        Checker::Check(
            checker,
            c"node kinds: the list of ungenerated kinds is up to date".as_ptr(),
            vector_string::empty(&raw const stale),
            {
                if vector_string::empty(&raw const stale) {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_5.p(), c"generators now produce ".as_ptr(), {
                                RunNodeKindChecks_Lambda_1152::call(t_6.p(), &raw const join, &raw const stale);
                                t_6.live()
                            });
                            t_5.live()
                        },
                        c": remove them from kUngeneratedKinds".as_ptr(),
                    );
                }
                t_4.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNodeKindChecks_Lambda_1144 {
    pub name: *mut *const i8,
}

impl RunNodeKindChecks_Lambda_1144 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: UngeneratedKind) -> bool {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), k.kind, rt::zeroed!(allocator<i8>));
        op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), *(*this).name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNodeKindChecks_Lambda_1152 {
    pub _empty: u8,
}

impl RunNodeKindChecks_Lambda_1152 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, names: *const vector_string) {
        <basic_string<i8>>::ctor(ret);
        let _out = rt::guard(ret);
        for name in rt::each(vector_string::begin_const(names).__i_, vector_string::end_const(names).__i_) {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_1.p(),
                    if <basic_string<i8>>::__Cr_empty_const_672c8(ret) { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                    name,
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
        }
        core::mem::forget(_out);
    }
}

/// Offline: every preset in experimental/redline/presets loads and names only
/// existing strategies, mutators and generators. Skipped if the directory is not
/// found.
pub unsafe fn RunPresetChecks(checker: *mut Checker) {
    rt::local!(dir, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"presets".as_ptr(), rt::zeroed!(allocator<i8>));
        RedlineDataDir(dir, t_1.live());
    }
    let _dir = rt::guard(dir);
    Checker::Check(
        checker,
        c"presets: locate experimental/redline/presets".as_ptr(),
        !<basic_string<i8>>::__Cr_empty_const_672c8(dir),
        dir,
    );
    if <basic_string<i8>>::__Cr_empty_const_672c8(dir) {
        return;
    }
    rt::local!(files, vector_string);
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c".json".as_ptr(), rt::zeroed!(allocator<i8>));
        ListFiles(files, dir, t_2.live());
    }
    let _files = rt::guard(files);
    Checker::Check(checker, c"presets: the directory has presets".as_ptr(), !vector_string::empty(files), dir);
    for path in rt::each(vector_string::begin(files).__i_, vector_string::end(files).__i_) {
        // The same path as `redline fuzz --preset=FILE`: the preset, then
        // the validation that every configuration goes through.
        let mut arg = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(&raw mut arg, c"--preset=".as_ptr(), path);
        let _arg = rt::guard(&raw mut arg);
        let mut argv: [*const i8; 3] =
            [c"redline".as_ptr(), c"fuzz".as_ptr(), <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const arg)];
        rt::local!(flags, Flags);
        Flags::Parse(flags, 3, &raw mut argv as *const *const i8, 2);
        let _flags = rt::guard(flags);
        rt::local!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        let ok = FuzzConfig::Load(flags, config, error, /* for_run= */ false);
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_3.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"presets: ".as_ptr(), {
                        BaseName(t_5.p(), path);
                        t_5.live()
                    });
                    t_4.live()
                },
                c" loads".as_ptr(),
            );
            Checker::Check(checker, <basic_string<i8>>::__Cr_c_str_const_e0295(t_3.live()), ok, error);
        }
        // The flag --d8-args keeps the d8_extra_args of the preset. A d8_args
        // key in --config removes them.
        rt::local!(text, basic_string<i8>);
        <basic_string<i8>>::ctor(text);
        let _text = rt::guard(text);
        rt::local!(json, JsonValue);
        JsonValue::ctor(json);
        let _json = rt::guard(json);
        if !ok
            || !ReadFileToString(path, text, error)
            || !JsonValue::Parse(<basic_string<i8>>::to_string_view(text), json, error)
            || !JsonValue::is_array(JsonValue::Get(
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8_extra_args".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            ))
            || vector_JsonValue::empty(JsonValue::as_array(JsonValue::Get(
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8_extra_args".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            )))
        {
            continue;
        }
        rt::local!(preset_flags, basic_string<i8>);
        <basic_string<i8>>::ctor(preset_flags);
        let _preset_flags = rt::guard(preset_flags);
        let range_2 = JsonValue::as_array(JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8_extra_args".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
        ));
        for flag in rt::each(vector_JsonValue::begin_const(range_2).__i_, vector_JsonValue::end_const(range_2).__i_) {
            if JsonValue::is_string(flag) {
                {
                    rt::temp!(t_6, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c" ".as_ptr(), JsonValue::as_string(flag));
                    <basic_string<i8>>::op_add_assign_string_ref(preset_flags, t_6.live());
                }
            }
        }
        rt::local!(got, basic_string<i8>);
        {
            rt::temp!(t_7, [basic_string<i8>; 3]);
            let a_8 = t_7.p() as *mut basic_string<i8>;
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(a_8, &raw const arg);
            <basic_string<i8>>::ctor_0(a_8.add(1), c"--d8-args=--base-a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_8.add(2), c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator<i8>));
            LoadedD8Args(
                got,
                initializer_list::<basic_string<i8>> { __begin_: t_7.live() as *const basic_string<i8>, __size_: 3 },
            );
        }
        let _got = rt::guard(got);
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(
                t_9.p(),
                c"presets: --d8-args keeps the d8_extra_args of ".as_ptr(),
                {
                    BaseName(t_10.p(), path);
                    t_10.live()
                },
            );
            Checker::Check(
                checker,
                <basic_string<i8>>::__Cr_c_str_const_e0295(t_9.live()),
                op_eq_i8_char_traits_i8_allocator_i8_string_ref(got, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_11.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_12.p(), c"--base-a".as_ptr(), preset_flags);
                            t_12.live()
                        },
                        c" --extra-b".as_ptr(),
                    );
                    t_11.live()
                }),
                got,
            );
        }
        {
            rt::temp!(t_14, [basic_string<i8>; 4]);
            rt::temp!(t_13, basic_string<i8>);
            LoadedD8Args(
                t_13.p(),
                initializer_list::<basic_string<i8>> {
                    __begin_: {
                        let a_15 = t_14.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(a_15, &raw const arg);
                        <basic_string<i8>>::ctor_0(a_15.add(1), *kD8ArgsConfig.p(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(
                            a_15.add(2),
                            c"--d8-args=--base-a".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        <basic_string<i8>>::ctor_0(
                            a_15.add(3),
                            c"--d8-extra-args=--extra-b".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_14.live()
                    } as *const basic_string<i8>,
                    __size_: 4,
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(got, t_13.live());
        }
        {
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_16, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(
                t_16.p(),
                c"presets: a d8_args key removes the d8_extra_args of ".as_ptr(),
                {
                    BaseName(t_17.p(), path);
                    t_17.live()
                },
            );
            Checker::Check(
                checker,
                <basic_string<i8>>::__Cr_c_str_const_e0295(t_16.live()),
                op_eq_i8_char_traits_i8_allocator_i8(got, c"--base-a --extra-a --extra-b".as_ptr()),
                got,
            );
        }
    }
    TunableRegistry::Reset(TunableRegistry::Instance());
}
