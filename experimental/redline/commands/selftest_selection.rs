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
use crate::experimental::redline::copies::lib::__functional::function::__Cr_function_fn_76416;
use crate::experimental::redline::copies::lib::__iterator::access::{
    begin_const_UngeneratedKind_4, end_const_UngeneratedKind_4,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Statement_ptr_ptr, op_eq___wrap_iter_Statement_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::{
    ProgramPtr, op_eq_Program, op_eq_const_Program, shared_ptr_Program,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_Tree_0, op_eq_AmplifyStrategy_0c43, op_eq_Tree_default_delete_Tree, op_eq_e648, unique_ptr_MutatorSet,
    unique_ptr_Selector_const_Program, unique_ptr_Tree,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_CaptureTrigger, vector_ExploreProbe, vector_FakeComponent_ptr, vector_Generator_ptr, vector_JsonValue,
    vector_Mutator_ptr, vector_Statement_ptr, vector_const_Tunable_ptr, vector_pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::initializer_list::initializer_list_FakeComponent_ptr;
use crate::experimental::redline::core_::adaptive_selector::{
    AdaptiveSelector_FakeComponent, AdaptiveSelector_FakeComponent_Settings,
};
use crate::experimental::redline::core_::builder::{Builder, Builder_Slot, js_type};
use crate::experimental::redline::core_::component::{Component, ComponentStats};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{SelectionConfig, SelectorRegistry_const_Program};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry};
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::engine::amplifier::{CreateAmplifyStrategy, StressRunsFor, WrapInTry};
use crate::experimental::redline::engine::config::{FuzzConfig, fuzz_config_detail};
use crate::experimental::redline::engine::prelude::DefaultPrelude;
use crate::experimental::redline::engine::stages::{CaptureRule, Stage, capture_trigger, stage};
use crate::experimental::redline::fast::ast::{
    Node, NodeKind, NodeKindName, Statement, fast_Walk_Lambda_Node_ptr_Lambda_ref_752_817bc, kNumNodeKinds,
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
use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::{initializer_list_const_i8_ptr, initializer_list_string};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_44e11;
use crate::src::copies::lib::__vector::comparison::op_eq_string_allocator_string;
use crate::src::copies::lib::__vector::vector::{vector_const_i8_ptr, vector_f64, vector_pair_string_f64};
use crate::src::copies::lib::initializer_list::initializer_list_f64;
use crate::third_party::libc__::src::src::string::to_string_f64;

// The fixed seed and sizes of the traces. Changing any of them invalidates
// the golden files (regenerate with --write-golden and explain why).
pub const kSeed: usize = 20261011;

pub const kMutatorPicks: i32 = 2000;

pub const kGeneratorPicks: i32 = 2000;

pub const kCodeGenMutations: i32 = 1000;

pub const kCorpusPrograms: i32 = 50;

pub const kCorpusPicks: i32 = 1000;

// A program with a few variables of different types, so that every
// generator finds something to work with.
pub static kProgram: rt::Const<*const i8> = rt::Const::new(c"let n = 42;\nlet s = \"text\";\nlet a = [1, 2, 3];\nlet o = {x: 1, y: \"two\"};\nfunction f(p, q) {\n    let t = p + q;\n    for (let i = 0; i < 3; i++) {\n        t += a[i];\n    }\n    return t;\n}\nlet r = f(n, 7);\nclass C {\n    constructor(v) { this.v = v; }\n    get value() { return this.v; }\n}\nlet c = new C(r);\n".as_ptr());

pub unsafe fn ParseOrDie(source: *const string, origin: *const string) -> shared_ptr_Program {
    let mut lineage = rt::room!(Lineage);
    Lineage::ctor(&raw mut lineage);
    let _lineage = rt::guard(&raw mut lineage);
    string::__Cr_op_assign_string_ref_d0e05(&raw mut lineage.origin, origin);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    let mut program: shared_ptr_Program = {
        rt::temp!(t_1, Lineage);
        Program::Parse(
            string::to_string_view(source),
            {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_1.p(), &raw const lineage);
                t_1.live()
            },
            &raw mut error,
        )
    };
    let _program = rt::guard(&raw mut program);
    if op_eq_Program(program, std::ptr::null_mut::<rt::c_void>()) {
        Log(
            log_level::kError,
            c"selftest".as_ptr(),
            c"selection check program does not parse: %s".as_ptr(),
            rt::va!(string::c_str(&raw const error)),
        );
        abort();
    }
    _program.forget();
    program
}

// Which mutator is applied: MutatorSet::Pick with and without a partner.
pub unsafe fn TraceMutatorPicks(ret: *mut string, mutators: *const MutatorSet) {
    let mut rng = Random::new(kSeed);
    string::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kMutatorPicks {
        let has_partner: bool = i % 3 != 0;
        let m = MutatorSet::Pick(mutators, &raw mut rng, has_partner);
        {
            rt::temp!(t_1, string);
            StringPrintf(
                t_1.p(),
                c"%d\t%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if has_partner { 1i32 } else { 0i32 },
                    if !m.is_null() { string::c_str(Component::name(m as *const Component)) } else { c"-".as_ptr() }
                ),
            );
            string::op_add_assign_string_ref(ret, t_1.live())
        };
    }
    _trace.forget();
}

// Which generator is chosen for a random insertion slot of the fixed
// program: GeneratorSet::Pick.
pub unsafe fn TraceGeneratorPicks(ret: *mut string, generators: *const GeneratorSet, env: *const Environment) {
    let mut rng = Random::new(kSeed);
    let mut program: ProgramPtr = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, shared_ptr_Program);
        string::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator_i8));
        *t_3.p() = ParseOrDie(t_1.live(), {
            string::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator_i8));
            t_2.live()
        });
        ProgramPtr::new_Program_0_418(t_3.live())
    };
    let _program = rt::guard(&raw mut program);
    string::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kGeneratorPicks {
        let mut tree = Program::CopyTree(program.op_arrow());
        let _tree = rt::guard(&raw mut tree);
        rt::large!(builder, Builder);
        Builder::ctor(builder, tree.get(), &raw mut rng);
        let _builder = rt::guard(builder);
        let slot = Builder::RandomInsertionSlot(builder);
        if !Builder_Slot::valid(&raw const slot) {
            {
                rt::temp!(t_4, string);
                StringPrintf(t_4.p(), c"%d\t(no slot)\n".as_ptr(), rt::va!(i));
                string::op_add_assign_string_ref(ret, t_4.live())
            };
            continue;
        }
        rt::large!(ctx, GenContext);
        MakeGenContext(ctx, builder, &raw const slot, generators, env);
        let _ctx = rt::guard(ctx);
        let g = GeneratorSet::Pick(generators, ctx);
        {
            rt::temp!(t_5, string);
            StringPrintf(
                t_5.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !g.is_null() { string::c_str(Component::name(g as *const Component)) } else { c"-".as_ptr() }
                ),
            );
            string::op_add_assign_string_ref(ret, t_5.live())
        };
    }
    _trace.forget();
}

// Which generators CodeGen inserts, through the whole mutator (its own
// generator filter and slot choice included): the `detail` of each mutation.
pub unsafe fn TraceCodeGen(
    ret: *mut string,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let codegen = MutatorSet::Find(mutators, string_view { __data_: c"CodeGen".as_ptr(), __size_: 7 });
    if codegen.is_null() {
        string::ctor_0(ret, c"(no CodeGen mutator)\n".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let mut rng = Random::new(kSeed);
    let mut program: ProgramPtr = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, shared_ptr_Program);
        string::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator_i8));
        *t_3.p() = ParseOrDie(t_1.live(), {
            string::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator_i8));
            t_2.live()
        });
        ProgramPtr::new_Program_0_418(t_3.live())
    };
    let _program = rt::guard(&raw mut program);
    string::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kCodeGenMutations {
        let mut detail = rt::room!(string);
        string::ctor(&raw mut detail);
        let _detail = rt::guard(&raw mut detail);
        let mut tree = ApplyMutation(
            codegen,
            program.op_deref(),
            &rt::scoped(ProgramPtr::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            &raw mut rng,
            env,
            generators,
            1,
            &raw mut detail,
            std::ptr::null_mut::<vector_ExploreProbe>(),
        );
        let _tree = rt::guard(&raw mut tree);
        {
            rt::temp!(t_4, string);
            StringPrintf(
                t_4.p(),
                c"%d\t%s\n".as_ptr(),
                rt::va!(
                    i,
                    if !op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>()) {
                        string::c_str(&raw const detail)
                    } else {
                        c"noop".as_ptr()
                    }
                ),
            );
            string::op_add_assign_string_ref(ret, t_4.live())
        };
    }
    _trace.forget();
}

// Which corpus program a scheduler picks next and which partner it offers,
// with the feedback a fuzzing session would give (every 7th mutation
// "interesting").
pub unsafe fn TraceScheduler(ret: *mut string, name: *const string) {
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    let registry: *mut SelectorRegistry_const_Program = SelectorRegistry_const_Program::Instance();
    let mut seeds: unique_ptr_Selector_const_Program = {
        rt::temp!(t_1, SelectionConfig);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).strategy, name);
        JsonValue::ctor(&raw mut (*v_2).params);
        SelectorRegistry_const_Program::Create(registry, t_1.live(), &raw mut error)
    };
    let _seeds = rt::guard(&raw mut seeds);
    if op_eq_e648(seeds, std::ptr::null_mut::<rt::c_void>()) {
        {
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"(".as_ptr(), &raw const error);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_3.live(), c")\n".as_ptr());
        }
        return;
    }
    let mut partners: unique_ptr_Selector_const_Program = {
        rt::temp!(t_4, SelectionConfig);
        let v_5 = t_4.p();
        string::ctor_0(&raw mut (*v_5).strategy, c"uniform-partner".as_ptr(), rt::zeroed!(allocator_i8));
        JsonValue::ctor(&raw mut (*v_5).params);
        SelectorRegistry_const_Program::Create(registry, t_4.live(), &raw mut error)
    };
    let _partners = rt::guard(&raw mut partners);
    if op_eq_e648(partners, std::ptr::null_mut::<rt::c_void>()) {
        {
            rt::temp!(t_6, string);
            op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c"(".as_ptr(), &raw const error);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_6.live(), c")\n".as_ptr());
        }
        return;
    }
    rt::large!(corpus, Corpus);
    Corpus::ctor(
        corpus,
        unique_ptr_Selector_const_Program::new(&raw mut seeds),
        unique_ptr_Selector_const_Program::new(&raw mut partners),
    );
    let _corpus = rt::guard(corpus);
    for i in 0..kCorpusPrograms {
        {
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_9, ProgramPtr);
            StringPrintf(t_7.p(), c"let v%d = %d;\n".as_ptr(), rt::va!(i, i));
            *t_9.p() = Corpus::Add(
                corpus,
                ParseOrDie(t_7.live(), {
                    string::ctor_0(t_8.p(), c"selftest".as_ptr(), rt::zeroed!(allocator_i8));
                    t_8.live()
                }),
            );
            t_9.live()
        };
    }
    let mut rng = Random::new(kSeed);
    string::ctor(ret);
    let _trace = rt::guard(ret);
    for i in 0..kCorpusPicks {
        let mut parent = Corpus::Pick(corpus, &raw mut rng);
        let _parent = rt::guard(&raw mut parent);
        if op_eq_const_Program(parent, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t_10, string);
                StringPrintf(t_10.p(), c"%d\t-\t-\n".as_ptr(), rt::va!(i));
                string::op_add_assign_string_ref(ret, t_10.live())
            };
            continue;
        }
        let mut partner = Corpus::PickPartner(corpus, parent.op_deref(), &raw mut rng);
        let _partner = rt::guard(&raw mut partner);
        Corpus::OnResult(corpus, parent.op_deref(), i % 7 == 0);
        {
            rt::temp!(t_11, string);
            StringPrintf(
                t_11.p(),
                c"%d\t%u\t%u\n".as_ptr(),
                rt::va!(
                    i,
                    (*parent.op_arrow()).id,
                    if !op_eq_const_Program(partner, std::ptr::null_mut::<rt::c_void>()) {
                        (*partner.op_arrow()).id
                    } else {
                        0u32
                    }
                ),
            );
            string::op_add_assign_string_ref(ret, t_11.live())
        };
    }
    _trace.forget();
}

pub const kOutputsPerComponent: i32 = 5;

pub unsafe fn Glimpse(ret: *mut string, source: *const string) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    for c in rt::values(string::begin_const(source).__i_, string::end_const(source).__i_) {
        if string::size(ret) >= 70 {
            break;
        }
        string::op_add_assign(ret, if c as u8 == b'\n' || c == 9 { b' ' as i8 } else { c });
    }
    _out.forget();
}

// Sample `i` of generator `g`: inserts its code at a random place of a copy
// of `program`. Returns the tree and the generated statements in `*out`, or
// nullptr if the generator produced nothing.
pub unsafe fn GenerateSample(
    g: *mut Generator,
    i: i32,
    program: *const Program,
    generators: *const GeneratorSet,
    env: *const Environment,
    out: *mut vector_Statement_ptr,
) -> unique_ptr_Tree {
    let mut rng = Random::new(
        kSeed
            .wrapping_add((i as usize).wrapping_mul(7919))
            .wrapping_add(Program::HashSource(string::to_string_view(Component::name(g as *const Component)))),
    );
    let mut tree = Program::CopyTree(program);
    let _tree = rt::guard(&raw mut tree);
    rt::large!(builder, Builder);
    Builder::ctor(builder, tree.get(), &raw mut rng);
    let _builder = rt::guard(builder);
    for _ in 0..10i32 {
        let slot = Builder::RandomInsertionSlot(builder);
        if !Builder_Slot::valid(&raw const slot) {
            break;
        }
        rt::large!(ctx, GenContext);
        MakeGenContext(ctx, builder, &raw const slot, generators, env);
        let _ctx = rt::guard(ctx);
        if !Generator::Applicable(g, ctx) {
            continue;
        }
        (*ctx).out = out;
        if FnGenerator::Generate(g as *mut FnGenerator, ctx, out) && !vector_Statement_ptr::empty(out) {
            Builder::InsertAll(builder, &raw const slot, out);
            return unique_ptr_Tree::new(&raw mut tree);
        }
        break;
    }
    unique_ptr_Tree::new_default_delete_Tree_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn TraceGeneratorOutputs(ret: *mut string, generators: *const GeneratorSet, env: *const Environment) {
    let mut program: shared_ptr_Program = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        string::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator_i8));
        ParseOrDie(t_1.live(), {
            string::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator_i8));
            t_2.live()
        })
    };
    let _program = rt::guard(&raw mut program);
    string::ctor(ret);
    let _trace = rt::guard(ret);
    let range_1: *const vector_Generator_ptr = GeneratorSet::candidates(generators);
    for g in rt::values(vector_Generator_ptr::begin_const(range_1).__i_, vector_Generator_ptr::end_const(range_1).__i_)
    {
        for i in 0..kOutputsPerComponent {
            let mut out = vector_Statement_ptr::new();
            let _out = rt::guard(&raw mut out);
            let mut tree = GenerateSample(g, i, program.op_deref(), generators, env, &raw mut out);
            let _tree = rt::guard(&raw mut tree);
            let mut result = rt::room!(string);
            if !op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>()) {
                Print(&raw mut result, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
            } else {
                string::ctor_0(&raw mut result, c"noop".as_ptr(), rt::zeroed!(allocator_i8));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                StringPrintf(
                    t_3.p(),
                    c"%s\t%d\t%016llx\t%s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name(g as *const Component)),
                        i,
                        Program::HashSource(string::to_string_view(&raw const result)) as u64,
                        string::c_str({
                            Glimpse(t_4.p(), &raw const result);
                            t_4.live()
                        })
                    ),
                );
                string::op_add_assign_string_ref(ret, t_3.live())
            };
        }
    }
    _trace.forget();
}

pub unsafe fn TraceMutatorOutputs(
    ret: *mut string,
    mutators: *const MutatorSet,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    let mut program: shared_ptr_Program = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        string::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator_i8));
        ParseOrDie(t_1.live(), {
            string::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator_i8));
            t_2.live()
        })
    };
    let _program = rt::guard(&raw mut program);
    let mut partner: shared_ptr_Program = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        string::ctor_0(
            t_3.p(),
            c"function g(x) { return x * 2; }\nlet q = [g(1), g(2)];\nlet m = new Map([[1, 'a']]);\n".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        ParseOrDie(t_3.live(), {
            string::ctor_0(t_4.p(), c"selftest".as_ptr(), rt::zeroed!(allocator_i8));
            t_4.live()
        })
    };
    let _partner = rt::guard(&raw mut partner);
    string::ctor(ret);
    let _trace = rt::guard(ret);
    let range_1: *const vector_Mutator_ptr = MutatorSet::candidates(mutators);
    for m in rt::values(vector_Mutator_ptr::begin_const(range_1).__i_, vector_Mutator_ptr::end_const(range_1).__i_) {
        for i in 0..kOutputsPerComponent {
            let mut rng = Random::new(
                kSeed
                    .wrapping_add((i as usize).wrapping_mul(7919))
                    .wrapping_add(Program::HashSource(string::to_string_view(Component::name(m as *const Component)))),
            );
            let mut detail = rt::room!(string);
            string::ctor(&raw mut detail);
            let _detail = rt::guard(&raw mut detail);
            let mut tree = ApplyMutation(
                m,
                program.op_deref(),
                &rt::scoped(ProgramPtr::new_Program_0(partner)).0,
                &raw mut rng,
                env,
                generators,
                1,
                &raw mut detail,
                std::ptr::null_mut::<vector_ExploreProbe>(),
            );
            let _tree = rt::guard(&raw mut tree);
            let mut result = rt::room!(string);
            if !op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>()) {
                Print(&raw mut result, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
            } else {
                string::ctor_0(&raw mut result, c"noop".as_ptr(), rt::zeroed!(allocator_i8));
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
                StringPrintf(
                    t_5.p(),
                    c"%s\t%d\t%016llx\t%s\t%s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name(m as *const Component)),
                        i,
                        Program::HashSource(string::to_string_view(&raw const result)) as u64,
                        string::c_str(&raw const detail),
                        string::c_str({
                            Glimpse(t_6.p(), &raw const result);
                            t_6.live()
                        })
                    ),
                );
                string::op_add_assign_string_ref(ret, t_5.live())
            };
        }
    }
    _trace.forget();
}

// Returns the first line that differs, formatted for a FAIL message.
pub unsafe fn FirstDifference(ret: *mut string, expected: *const string, actual: *const string) {
    let mut line: usize = 1;
    let mut i: usize = 0;
    while i < string::size(expected)
        && i < string::size(actual)
        && *string::op_index_const(expected, i) == *string::op_index_const(actual, i)
    {
        if *string::op_index_const(expected, i) as u8 == b'\n' {
            line = line.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    let line_at = FirstDifference_Lambda { _empty: 0 };
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        StringPrintf(
            ret,
            c"first difference at line %zu: golden '%s', now '%s'".as_ptr(),
            rt::va!(
                line,
                string::c_str({
                    FirstDifference_Lambda::call(t_1.p(), &raw const line_at, expected, i);
                    t_1.live()
                }),
                string::c_str({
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
    pub unsafe fn call(ret: *mut string, this: *const Self, s: *const string, pos: usize) {
        let mut start = string::rfind(s, b'\n' as i8, if pos == 0 { 0 } else { pos.wrapping_sub(1) });
        start = if start == usize::MAX { 0 } else { start.wrapping_add(1) };
        let end = string::find(s, b'\n' as i8, pos);
        string::substr(ret, s, start, (if end == usize::MAX { string::size(s) } else { end }).wrapping_sub(start));
    }
}

// Removes the spaces and tabs at the end of each line. Gerrit marks trailing
// whitespace, so the golden files must not have it.
pub unsafe fn StripTrailingWhitespace(ret: *mut string, text: *const string) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    string::reserve(ret, string::size(text));
    let mut start: usize = 0;
    while start < string::size(text) {
        let newline = string::find(text, b'\n' as i8, start);
        let end: usize = if newline == usize::MAX { string::size(text) } else { newline };
        let mut last = end;
        while last > start
            && (*string::op_index_const(text, last.wrapping_sub(1)) as u8 == b' '
                || *string::op_index_const(text, last.wrapping_sub(1)) == 9)
        {
            last = last.wrapping_sub(1);
        }
        string::append_string_ref_usize_usize(ret, text, start, last.wrapping_sub(start));
        if newline == usize::MAX {
            break;
        }
        string::op_add_assign(ret, b'\n' as i8);
        start = newline.wrapping_add(1);
    }
    _out.forget();
}

pub unsafe fn CompareOrWrite(
    checker: *mut Checker,
    check_name: *const string,
    path: *const string,
    raw_trace: *const string,
    write_golden: bool,
) {
    let mut trace = rt::room!(string);
    StripTrailingWhitespace(&raw mut trace, raw_trace);
    let _trace = rt::guard(&raw mut trace);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    if write_golden {
        let ok = WriteStringToFile(path, string::to_string_view(&raw const trace), &raw mut error);
        {
            rt::temp!(t_1, string);
            Checker::Check(checker, string::c_str(check_name), ok, {
                if ok {
                    op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"written: ".as_ptr(), path);
                } else {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const error);
                }
                t_1.live()
            })
        };
        return;
    }
    let mut golden = rt::room!(string);
    string::ctor(&raw mut golden);
    let _golden = rt::guard(&raw mut golden);
    if !ReadFileToString(path, &raw mut golden, &raw mut error) {
        {
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            Checker::Check(checker, string::c_str(check_name), false, {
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
                            &raw const error,
                        );
                        t_3.live()
                    },
                    c"); --write-golden creates it".as_ptr(),
                );
                t_2.live()
            })
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const golden, &raw const trace) {
        let lines = count___wrap_iter_const_i8_ptr_i8(
            string::begin_const(&raw const trace),
            string::end_const(&raw const trace),
            &(b'\n' as i8),
        ) as usize;
        {
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            Checker::Check(checker, string::c_str(check_name), true, {
                StringPrintf(
                    t_6.p(),
                    c"%zu picks identical to %s".as_ptr(),
                    rt::va!(
                        lines,
                        string::c_str({
                            BaseName(t_7.p(), path);
                            t_7.live()
                        })
                    ),
                );
                t_6.live()
            })
        };
        return;
    }
    {
        rt::temp!(t_8, string);
        Checker::Check(checker, string::c_str(check_name), false, {
            FirstDifference(t_8.p(), &raw const golden, &raw const trace);
            t_8.live()
        })
    };
}

// Parses a JSON `selection` block the way FuzzConfig::Load does and runs the
// startup validation. Returns the error message ("" when accepted).
pub unsafe fn SelectionError(ret: *mut string, selection_json: *const string) {
    let mut text = rt::room!(string);
    {
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"{\"selection\": ".as_ptr(), selection_json);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut text, t_1.live(), c"}".as_ptr());
    }
    let _text = rt::guard(&raw mut text);
    let mut json = rt::room!(JsonValue);
    JsonValue::ctor(&raw mut json);
    let _json = rt::guard(&raw mut json);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    if !JsonValue::Parse(string::to_string_view(&raw const text), &raw mut json, &raw mut error) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"test bug, invalid JSON: ".as_ptr(), &raw const error);
        return;
    }
    rt::large!(config, FuzzConfig);
    FuzzConfig::ctor(config);
    let _config = rt::guard(config);
    // The JSON part of the real loader, then the startup validation that
    // Load() runs last.
    if !FuzzConfig::LoadJsonForTest(&raw const json, config, &raw mut error) {
        string::__Cr_ctor_string_ref_c350e(ret, &raw mut error);
        return;
    }
    if FuzzConfig::ValidateSelection(&raw const (*config).selection, &raw mut error) {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    } else {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const error);
    }
}

pub unsafe fn CheckConfigErrors(checker: *mut Checker) {
    for c in rt::each_in(CheckConfigErrors_cases.p()) {
        let mut error = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), (*c).json, rt::zeroed!(allocator_i8));
            SelectionError(&raw mut error, t_1.live());
        }
        let _error = rt::guard(&raw mut error);
        let ok: bool = if (*c).accepted {
            string::empty(&raw const error)
        } else {
            !string::empty(&raw const error)
                && string::find_i8_ptr_usize_const(&raw const error, (*c).expect, 0) != usize::MAX
        };
        {
            rt::temp!(t_2, string);
            Checker::Check(checker, (*c).name, ok, {
                if string::empty(&raw const error) {
                    string::ctor_0(t_2.p(), c"accepted".as_ptr(), rt::zeroed!(allocator_i8));
                } else {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const error);
                }
                t_2.live()
            })
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckConfigErrors_Case {
    pub name: *const i8,
    pub json: *const i8,
    pub accepted: bool,
    pub expect: *const i8,
}

pub static CheckConfigErrors_cases: rt::Const<[CheckConfigErrors_Case; 9]> = rt::Const::new([CheckConfigErrors_Case { name: c"selection: default block is accepted".as_ptr(), json: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckConfigErrors_Case { name: c"selection: all built-in strategies with parameters are accepted".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"recency\", \"params\": {\"recent_share\": 0.3}},\n             \"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 2}},\n             \"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n             \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown strategy is an error".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"ml-magic\"}}".as_ptr(), accepted: false, expect: c"unknown selection strategy 'ml-magic'".as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown parameter is an error".as_ptr(), json: c"{\"seeds\": {\"strategy\": \"tournament\", \"params\": {\"sizes\": 3}}}".as_ptr(), accepted: false, expect: c"unknown parameter 'sizes'".as_ptr() }, CheckConfigErrors_Case { name: c"selection: wrong parameter type is an error".as_ptr(), json: c"{\"partners\": {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": \"four\"}}}".as_ptr(), accepted: false, expect: c"must be a number".as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown mutator in weights is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splicer\": 4}}}}".as_ptr(), accepted: false, expect: c"unknown mutator in weights: Splicer".as_ptr() }, CheckConfigErrors_Case { name: c"selection: unknown generator in weights is an error".as_ptr(), json: c"{\"generators\": {\"params\": {\"weights\": {\"JitOptimise\": 1}}}}".as_ptr(), accepted: false, expect: c"unknown generator in weights: JitOptimise".as_ptr() }, CheckConfigErrors_Case { name: c"selection: a parameter the strategy does not take is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"tries\": 1}}}".as_ptr(), accepted: false, expect: c"unknown parameter 'tries'".as_ptr() }, CheckConfigErrors_Case { name: c"selection: a weight that is not a number is an error".as_ptr(), json: c"{\"mutators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": \"many\"}}}}".as_ptr(), accepted: false, expect: c"weight of 'Splice' must be a non-negative number".as_ptr() }]);

// The "stages" block: parameters land in the right fields, the block wins
// over the flat keys, and mistakes are reported.
pub unsafe fn CheckStageConfig(checker: *mut Checker) {
    let load = CheckStageConfig_Lambda { _empty: 0 };
    {
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        let mut error = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"{\"consecutive_mutations\": 9,\n                \"stages\": {\"prefix\": {\"min_values\": 3, \"extra_values\": 1, \"from_scratch\": false},\n                           \"mutate\": {\"consecutive\": 2, \"rounds\": 1, \"scratch_codegen\": 2, \"log\": \"events\",\n                                      \"capture\": {\"on\": \"timeout,invalid\", \"mutators\": [\"Input\"], \"max\": 3}},\n                           \"check\": {\"min_reruns\": 2, \"max_reruns\": 8, \"capture\": {\"on\": [\"flaky\"]}},\n                           \"minimize\": {\"enabled\": false, \"max_tests\": 12},\n                           \"publish\": {\"save_corpus\": false, \"stats\": false}}}".as_ptr(), rt::zeroed!(allocator_i8));
            CheckStageConfig_Lambda::call(&raw mut error, &raw const load, t_1.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t_3, [string; 1]);
            rt::temp!(t_2, vector_string);
            string::empty(&raw const error)
                && (*config).prefix_min_values == 3
                && (*config).prefix_extra_values == 1
                && !(*config).prefix_from_scratch
                && (*config).consecutive_mutations == 2
                && (*config).mutation_rounds == 1
                && (*config).scratch_codegen_links == 2
                && (*FuzzConfig::stage(config, stage::kMutate)).events
                && vector_CaptureTrigger::size(&raw const (*FuzzConfig::stage(config, stage::kMutate)).capture.on) == 2
                && op_eq_string_allocator_string(
                    &raw const (*FuzzConfig::stage(config, stage::kMutate)).capture.mutators,
                    {
                        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                            t_2.p(),
                            initializer_list_string {
                                __begin_: {
                                    let a_4 = t_3.p() as *mut string;
                                    string::ctor_0(a_4, c"Input".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_3.live()
                                } as *const string,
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
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                )
                && !(*config).minimize
                && (*config).minimizer.max_tests == 12
                && !(*config).save_corpus
                && !(*FuzzConfig::stage(config, stage::kPublish)).stats
        };
        {
            rt::temp!(t_5, string);
            Checker::Check(checker, c"stages: block sets the stage parameters and wins over flat keys".as_ptr(), ok, {
                if string::empty(&raw const error) {
                    string::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                } else {
                    string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const error);
                }
                t_5.live()
            })
        };
        // The block round-trips through ToJson (what the start event records).
        let mut again = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut again);
        let _again = rt::guard(&raw mut again);
        let mut parse_error = rt::room!(string);
        string::ctor(&raw mut parse_error);
        let _parse_error = rt::guard(&raw mut parse_error);
        let round_trip: bool = {
            rt::temp!(t_6, string);
            FuzzConfig::ToJson(t_6.p(), config, fuzz_config_detail::kCompact);
            JsonValue::Parse(string::to_string_view(t_6.live()), &raw mut again, &raw mut parse_error)
                && JsonValue::GetInt(
                    JsonValue::Get(
                        JsonValue::Get(&raw const again, string_view { __data_: c"stages".as_ptr(), __size_: 6 }),
                        string_view { __data_: c"mutate".as_ptr(), __size_: 6 },
                    ),
                    string_view { __data_: c"consecutive".as_ptr(), __size_: 11 },
                    0,
                ) == 2
                && JsonValue::GetInt(
                    JsonValue::Get(
                        JsonValue::Get(&raw const again, string_view { __data_: c"stages".as_ptr(), __size_: 6 }),
                        string_view { __data_: c"mutate".as_ptr(), __size_: 6 },
                    ),
                    string_view { __data_: c"scratch_codegen".as_ptr(), __size_: 15 },
                    0,
                ) == 2
                && !JsonValue::GetBool(
                    JsonValue::Get(
                        JsonValue::Get(&raw const again, string_view { __data_: c"stages".as_ptr(), __size_: 6 }),
                        string_view { __data_: c"prefix".as_ptr(), __size_: 6 },
                    ),
                    string_view { __data_: c"from_scratch".as_ptr(), __size_: 12 },
                    true,
                )
                && JsonValue::is_array(JsonValue::Get(
                    JsonValue::Get(
                        JsonValue::Get(
                            JsonValue::Get(&raw const again, string_view { __data_: c"stages".as_ptr(), __size_: 6 }),
                            string_view { __data_: c"mutate".as_ptr(), __size_: 6 },
                        ),
                        string_view { __data_: c"capture".as_ptr(), __size_: 7 },
                    ),
                    string_view { __data_: c"on".as_ptr(), __size_: 2 },
                ))
                && !JsonValue::GetBool(
                    JsonValue::Get(
                        JsonValue::Get(&raw const again, string_view { __data_: c"stages".as_ptr(), __size_: 6 }),
                        string_view { __data_: c"minimize".as_ptr(), __size_: 8 },
                    ),
                    string_view { __data_: c"enabled".as_ptr(), __size_: 7 },
                    true,
                )
        };
        Checker::Check(
            checker,
            c"stages: block round-trips through the recorded configuration".as_ptr(),
            round_trip,
            &raw const parse_error,
        );
    }
    for c in rt::each_in(CheckStageConfig_cases.p()) {
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_2 = rt::guard(config);
        let mut error = rt::room!(string);
        {
            rt::temp!(t_7, string);
            string::ctor_0(t_7.p(), (*c).json, rt::zeroed!(allocator_i8));
            CheckStageConfig_Lambda::call(&raw mut error, &raw const load, t_7.live(), config);
        }
        let _error_2 = rt::guard(&raw mut error);
        Checker::Check(
            checker,
            (*c).name,
            !string::empty(&raw const error)
                && string::find_i8_ptr_usize_const(&raw const error, (*c).expect, 0) != usize::MAX,
            &raw const error,
        );
    }
    // The flag form of a capture rule.
    {
        let mut stage: Stage = stage::kPick;
        let mut rule = CaptureRule::new();
        let _rule = rt::guard(&raw mut rule);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error_3 = rt::guard(&raw mut error);
        let mut ok: bool = CaptureRule::FromFlag(
            string_view { __data_: c"mutate:timeout,crash:Splice,Combine:7".as_ptr(), __size_: 37 },
            &raw mut stage,
            &raw mut rule,
            &raw mut error,
        ) && stage == stage::kMutate
            && vector_CaptureTrigger::size(&raw const rule.on) == 2
            && vector_string::__Cr_size_const_b1cb9(&raw const rule.mutators) == 2
            && rule.max == 7
            && CaptureRule::Matches(
                &raw const rule,
                capture_trigger::kCrash,
                string_view { __data_: c"Combine".as_ptr(), __size_: 7 },
            )
            && !CaptureRule::Matches(
                &raw const rule,
                capture_trigger::kCrash,
                string_view { __data_: c"Input".as_ptr(), __size_: 5 },
            );
        Checker::Check(checker, c"stages: --capture rule parses".as_ptr(), ok, &raw const error);
        ok = !CaptureRule::FromFlag(
            string_view { __data_: c"publish:timeout".as_ptr(), __size_: 15 },
            &raw mut stage,
            &raw mut rule,
            &raw mut error,
        ) && string::find_i8_ptr_usize_const(&raw const error, c"does not apply".as_ptr(), 0) != usize::MAX;
        Checker::Check(
            checker,
            c"stages: --capture with an inapplicable trigger is an error".as_ptr(),
            ok,
            &raw const error,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStageConfig_Lambda {
    pub _empty: u8,
}

impl CheckStageConfig_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, text: *const string, config: *mut FuzzConfig) {
        let mut json = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error = rt::guard(&raw mut error);
        if !JsonValue::Parse(string::to_string_view(text), &raw mut json, &raw mut error) {
            op_add_i8_char_traits_i8_allocator_i8(ret, c"test bug, invalid JSON: ".as_ptr(), &raw const error);
            return;
        }
        if FuzzConfig::LoadJsonForTest(&raw const json, config, &raw mut error) {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        } else {
            string::__Cr_ctor_string_ref_366d5(ret, &raw const error);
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

// Tunables (core/tunable.h): set from the config, validated, reported.
// A component for the adaptive selector tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeComponent {
    pub label: string,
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
        string::ctor(&raw mut (*this).label);
        (*this).base = 1.0;
        (*this).counters = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).label); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).label }

    #[inline]
    pub unsafe fn weight(this: *const Self) -> f64 { (*this).base }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut ComponentStats { &raw mut (*this).counters }
}

pub unsafe fn CheckAdaptiveWindow(checker: *mut Checker) {
    let mut settings = AdaptiveSelector_FakeComponent_Settings::new();
    settings.prior_executions = 1e01;
    rt::large!(selector, AdaptiveSelector_FakeComponent);
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, vector_pair_string_f64);
        string::ctor_0(t_1.p(), c"component".as_ptr(), rt::zeroed!(allocator_i8));
        AdaptiveSelector_FakeComponent::ctor(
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
        rt::large_temp!(t_3, __Cr_function_fn_44e11);
        __Cr_function_fn_44e11::__Cr_ctor_Lambda_void_Lambda_647_89de2(
            t_3.p(),
            CheckAdaptiveWindow_Lambda_541 { now_us: &raw mut now_us },
        );
        AdaptiveSelector_FakeComponent::SetClockForTesting(selector, t_3.live());
    }
    rt::large!(cheap, FakeComponent);
    FakeComponent::ctor(cheap);
    let _cheap = rt::guard(cheap);
    string::op_assign_i8_ptr(&raw mut (*cheap).label, c"Cheap".as_ptr());
    rt::large!(costly, FakeComponent);
    FakeComponent::ctor(costly);
    let _costly = rt::guard(costly);
    string::op_assign_i8_ptr(&raw mut (*costly).label, c"Costly".as_ptr());
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    let initialized: bool = {
        let mut t_5 = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_4, vector_FakeComponent_ptr);
        vector_FakeComponent_ptr::ctor(
            t_4.p(),
            initializer_list_FakeComponent_ptr {
                __begin_: {
                    t_5 = [cheap, costly];
                    &raw const t_5
                } as *const *mut FakeComponent,
                __size_: 2,
            },
        );
        AdaptiveSelector_FakeComponent::Initialize(selector, t_4.live(), &raw mut error)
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
        rt::large_temp!(t_7, __Cr_function_fn_76416);
        vector_FakeComponent_ptr::ctor(
            t_6.p(),
            initializer_list_FakeComponent_ptr {
                __begin_: {
                    t_8 = [cheap, costly];
                    &raw const t_8
                } as *const *mut FakeComponent,
                __size_: 2,
            },
        );
        AdaptiveSelector_FakeComponent::Pick(selector, t_6.live(), &raw mut rng, {
            __Cr_function_fn_76416::__Cr_ctor_Lambda_void_Lambda_647_8d3d5(
                t_7.p(),
                CheckAdaptiveWindow_Lambda_556 { _empty: 0 },
            );
            t_7.live()
        })
    };
    Checker::Check(
        checker,
        c"adaptive: no weight update before window_sec".as_ptr(),
        initialized
            && AdaptiveSelector_FakeComponent::WeightOf(selector, cheap)
                == AdaptiveSelector_FakeComponent::WeightOf(selector, costly),
        &raw const error,
    );
    now_us = 601000000;
    {
        let mut t_11 = rt::room!([*mut FakeComponent; 2]);
        rt::temp!(t_9, vector_FakeComponent_ptr);
        rt::large_temp!(t_10, __Cr_function_fn_76416);
        vector_FakeComponent_ptr::ctor(
            t_9.p(),
            initializer_list_FakeComponent_ptr {
                __begin_: {
                    t_11 = [cheap, costly];
                    &raw const t_11
                } as *const *mut FakeComponent,
                __size_: 2,
            },
        );
        AdaptiveSelector_FakeComponent::Pick(selector, t_9.live(), &raw mut rng, {
            __Cr_function_fn_76416::__Cr_ctor_Lambda_void_Lambda_647_68dbe(
                t_10.p(),
                CheckAdaptiveWindow_Lambda_563 { _empty: 0 },
            );
            t_10.live()
        })
    };
    {
        rt::temp!(t_12, string);
        Checker::Check(
            checker,
            c"adaptive: the time window updates the weights, and new edges per spent execution favour the cheap one"
                .as_ptr(),
            AdaptiveSelector_FakeComponent::WeightOf(selector, cheap)
                > AdaptiveSelector_FakeComponent::WeightOf(selector, costly),
            {
                StringPrintf(
                    t_12.p(),
                    c"Cheap %.2f, Costly %.2f".as_ptr(),
                    rt::va!(
                        AdaptiveSelector_FakeComponent::WeightOf(selector, cheap),
                        AdaptiveSelector_FakeComponent::WeightOf(selector, costly)
                    ),
                );
                t_12.live()
            },
        )
    };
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
        let mut params = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error = rt::guard(&raw mut error);
        JsonValue::Parse(string_view::__Cr_new_i8_ptr_1bb49((*c).params), &raw mut params, &raw mut error);
        let built: bool = !op_eq_AmplifyStrategy_0c43(
            rt::scoped(CreateAmplifyStrategy(
                string_view::__Cr_new_i8_ptr_1bb49((*c).strategy),
                &raw const params,
                &raw mut error,
            ))
            .0,
            std::ptr::null_mut::<rt::c_void>(),
        );
        let ok: bool = if (*c).accepted {
            built
        } else {
            !built && string::find_i8_ptr_usize_const(&raw const error, (*c).expect, 0) != usize::MAX
        };
        {
            rt::temp!(t_1, string);
            Checker::Check(checker, (*c).name, ok, {
                if built {
                    string::ctor_0(t_1.p(), c"accepted".as_ptr(), rt::zeroed!(allocator_i8));
                } else {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const error);
                }
                t_1.live()
            })
        };
    }
    {
        rt::temp!(t_2, string);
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
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAmplifyConfig_Case {
    pub name: *const i8,
    pub strategy: *const i8,
    pub params: *const i8,
    pub accepted: bool,
    pub expect: *const i8,
}

pub static CheckAmplifyConfig_cases: rt::Const<[CheckAmplifyConfig_Case; 7]> = rt::Const::new([CheckAmplifyConfig_Case { name: c"amplify: the default strategy is accepted".as_ptr(), strategy: c"flags".as_ptr(), params: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: none is accepted".as_ptr(), strategy: c"none".as_ptr(), params: c"{}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: rules are accepted".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"rules\": [{\"frames\": [\"Heap::\"], \"args\": \"--stress-compaction\"}], \"processes\": 3, \"min_hits\": 2}".as_ptr(), accepted: true, expect: rt::EMPTY.as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: unknown strategy is an error".as_ptr(), strategy: c"magic".as_ptr(), params: c"{}".as_ptr(), accepted: false, expect: c"unknown amplify strategy".as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: unknown param is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"retries\": 3}".as_ptr(), accepted: false, expect: c"unknown amplify param".as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: min_hits above processes is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"processes\": 3, \"min_hits\": 4}".as_ptr(), accepted: false, expect: c"min_hits <= processes".as_ptr() }, CheckAmplifyConfig_Case { name: c"amplify: a rule without args is an error".as_ptr(), strategy: c"flags".as_ptr(), params: c"{\"rules\": [{\"frames\": [\"Heap::\"]}]}".as_ptr(), accepted: false, expect: c"needs \"frames\"".as_ptr() }]);

// WrapInTry on a real script (Redline's own prelude): the result parses, and
// everything except a leading directive prologue is in one try statement.
pub unsafe fn CheckWrapInTry(checker: *mut Checker) {
    let mut wrapped = rt::room!(string);
    {
        rt::temp!(t_1, string);
        string::ctor_string_view_0(t_1.p(), DefaultPrelude(), rt::zeroed!(allocator_i8));
        WrapInTry(&raw mut wrapped, t_1.live());
    }
    let _wrapped = rt::guard(&raw mut wrapped);
    let mut error = rt::room!(ParseError);
    ParseError::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    let mut tree: unique_ptr_Tree = if string::empty(&raw const wrapped) {
        unique_ptr_Tree::new_default_delete_Tree_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    } else {
        Parser::ParseScript(string::to_string_view(&raw const wrapped), &ParseOptions::new(), &raw mut error)
    };
    let _tree = rt::guard(&raw mut tree);
    let mut statements: usize = 0;
    let mut last_is_try: bool = false;
    if !op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>())
        && !Tree::root(tree.op_arrow()).is_null()
    {
        let range_1: *mut vector_Statement_ptr = &raw mut (*Tree::root(tree.op_arrow())).body;
        let mut begin_1 = vector_Statement_ptr::begin(range_1);
        let end_1 = vector_Statement_ptr::end(range_1);
        while !op_eq___wrap_iter_Statement_ptr_ptr_ref(begin_1, end_1) {
            let s = *begin_1.op_deref() as *const Statement;
            let e = Node::As_ExpressionStatement_const(s as *const Node);
            if e.is_null() || !(*e).is_directive {
                statements = statements.wrapping_add(1);
            }
            __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut begin_1);
        }
        last_is_try = !vector_Statement_ptr::empty(&raw const (*Tree::root(tree.op_arrow())).body)
            && !Node::As_TryStatement(
                *vector_Statement_ptr::back(&raw mut (*Tree::root(tree.op_arrow())).body) as *mut Node
            )
            .is_null();
    }
    {
        rt::temp!(t_2, string);
        Checker::Check(
            checker,
            c"amplify: WrapInTry puts the program into one try statement that parses".as_ptr(),
            statements == 1 && last_is_try,
            {
                if op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>()) {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_2.p(),
                        c"does not parse: ".as_ptr(),
                        &raw const error.message,
                    );
                } else {
                    StringPrintf(t_2.p(), c"%zu top-level statements".as_ptr(), rt::va!(statements));
                }
                t_2.live()
            },
        )
    };
    {
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_5, string);
        Checker::Check(
            checker,
            c"amplify: WrapInTry of an empty program is empty".as_ptr(),
            string::empty({
                WrapInTry(t_3.p(), {
                    string::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                    t_4.live()
                });
                t_3.live()
            }),
            {
                string::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_5.live()
            },
        )
    };
}

pub unsafe fn CheckTunables(checker: *mut Checker) {
    let registry: *mut TunableRegistry = TunableRegistry::Instance();
    TunableRegistry::Reset(registry);
    let mut all = rt::room!(vector_const_Tunable_ptr);
    TunableRegistry::All(&raw mut all, registry);
    let _all = rt::guard(&raw mut all);
    {
        rt::temp!(t_1, string);
        Checker::Check(
            checker,
            c"tunables: the registry is populated".as_ptr(),
            !vector_const_Tunable_ptr::empty(&raw const all),
            {
                StringPrintf(
                    t_1.p(),
                    c"%zu tunables declared".as_ptr(),
                    rt::va!(vector_const_Tunable_ptr::size(&raw const all)),
                );
                t_1.live()
            },
        )
    };
    if vector_const_Tunable_ptr::empty(&raw const all) {
        return;
    }
    let t = *vector_const_Tunable_ptr::front(&raw mut all);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    // A value inside the range is accepted and visible; the recorded
    // configuration lists it as non-default.
    let inside: f64 =
        if Tunable::min(t) == Tunable::max(t) { Tunable::min(t) } else { (Tunable::min(t) + Tunable::max(t)) / 2.0 };
    let mut ok: bool =
        TunableRegistry::Set(registry, Tunable::name(t), inside, &raw mut error) && Tunable::call(t) == inside;
    {
        rt::temp!(t_2, string);
        Checker::Check(checker, c"tunables: a value in range is set".as_ptr(), ok, {
            if string::empty(&raw const error) {
                string::ctor_string_view_0(t_2.p(), Tunable::name(t), rt::zeroed!(allocator_i8));
            } else {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const error);
            }
            t_2.live()
        })
    };
    let mut json = rt::room!(string);
    TunableRegistry::NonDefaultsJson(&raw mut json, registry);
    let _json = rt::guard(&raw mut json);
    {
        rt::temp!(t_3, string);
        Checker::Check(
            checker,
            c"tunables: changed values appear in the recorded configuration".as_ptr(),
            inside == Tunable::default_value(t)
                || string::find_string_ref(
                    &raw const json,
                    {
                        string::ctor_string_view_0(t_3.p(), Tunable::name(t), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                    0,
                ) != usize::MAX,
            &raw const json,
        )
    };
    TunableRegistry::Reset(registry);
    {
        rt::temp!(t_4, string);
        Checker::Check(
            checker,
            c"tunables: Reset restores the default".as_ptr(),
            Tunable::call(t) == Tunable::default_value(t),
            {
                string::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_4.live()
            },
        )
    };
    ok = !TunableRegistry::Set(registry, Tunable::name(t), Tunable::max(t) + 1.0, &raw mut error)
        && string::find_i8_ptr_usize_const(&raw const error, c"outside its range".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: a value outside the range is an error".as_ptr(), ok, &raw const error);
    ok = !TunableRegistry::Set(
        registry,
        string_view { __data_: c"generators.NoSuchThing.chance".as_ptr(), __size_: 29 },
        0.5,
        &raw mut error,
    ) && string::find_i8_ptr_usize_const(&raw const error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: an unknown name is an error".as_ptr(), ok, &raw const error);
    {
        rt::temp!(t_7, string);
        rt::temp!(t_6, string);
        rt::temp!(t_8, string);
        rt::temp!(t_5, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            t_5.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_6.p(),
                    {
                        string::ctor_string_view_0(t_7.p(), Tunable::name(t), rt::zeroed!(allocator_i8));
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
        ok = TunableRegistry::SetFromList(registry, string::to_string_view(t_5.live()), &raw mut error)
            && Tunable::call(t) == inside;
    }
    Checker::Check(checker, c"tunables: --tunable=name=value parses".as_ptr(), ok, &raw const error);
    TunableRegistry::Reset(registry);
    ok = !TunableRegistry::SetFromList(
        registry,
        string_view { __data_: c"nonsense".as_ptr(), __size_: 8 },
        &raw mut error,
    ) && string::find_i8_ptr_usize_const(&raw const error, c"NAME=VALUE".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: a malformed --tunable is an error".as_ptr(), ok, &raw const error);
    // Through the config loader.
    let mut cfg = rt::room!(JsonValue);
    JsonValue::ctor(&raw mut cfg);
    let _cfg = rt::guard(&raw mut cfg);
    rt::large!(config, FuzzConfig);
    FuzzConfig::ctor(config);
    let _config = rt::guard(config);
    let mut parse = rt::room!(string);
    string::ctor(&raw mut parse);
    let _parse = rt::guard(&raw mut parse);
    JsonValue::Parse(
        string_view { __data_: c"{\"tunables\": {\"generators.NoSuchThing.chance\": 1}}".as_ptr(), __size_: 50 },
        &raw mut cfg,
        &raw mut parse,
    );
    ok = !FuzzConfig::LoadJsonForTest(&raw const cfg, config, &raw mut error)
        && string::find_i8_ptr_usize_const(&raw const error, c"unknown tunable".as_ptr(), 0) != usize::MAX;
    Checker::Check(checker, c"tunables: unknown name in the config file is an error".as_ptr(), ok, &raw const error);
    TunableRegistry::Reset(registry);
}

// The engine options that used to be constants, inline --config JSON, and
// the full configuration dump: complete, loadable, identical after a round
// trip.
pub unsafe fn CheckConfigDump(checker: *mut Checker) {
    TunableRegistry::Reset(TunableRegistry::Instance());
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    // The engine knobs land in their fields.
    {
        let mut json = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        JsonValue::Parse(string_view { __data_: c"{\"introspect_timeout_ms\": 5000, \"crash_reruns_stop_after\": 1,\n                \"stages\": {\"minimize\": {\"probe_timeout_factor\": 2, \"probe_timeout_extra_ms\": 10,\n                                        \"probe_timeout_min_ms\": 30, \"verify_attempts\": 5}}}".as_ptr(), __size_: 250 }, &raw mut json, &raw mut error);
        let mut ok: bool = FuzzConfig::LoadJsonForTest(&raw const json, config, &raw mut error)
            && (*config).introspect_timeout_ms == 5e03
            && (*config).crash_reruns_stop_after == 1
            && (*config).probe_timeout_factor == 2.0
            && (*config).probe_timeout_extra_ms == 1e01
            && (*config).probe_timeout_min_ms == 3e01
            && (*config).verify_attempts == 5;
        Checker::Check(checker, c"config: engine options are read from the JSON".as_ptr(), ok, &raw const error);
    }
    // Inline JSON on the command line goes through the same reader.
    {
        let mut argv: [*const i8; 3] = [
            c"redline".as_ptr(),
            c"fuzz".as_ptr(),
            c"--config={\"stages\": {\"minimize\": {\"verify_attempts\": 7}}}".as_ptr(),
        ];
        let mut flags = rt::room!(Flags);
        Flags::Parse(&raw mut flags, 3, &raw mut argv as *const *const i8, 2);
        let _flags = rt::guard(&raw mut flags);
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_2 = rt::guard(config);
        let mut ok: bool =
            FuzzConfig::Load(&raw const flags, config, &raw mut error, false) && (*config).verify_attempts == 7;
        Checker::Check(checker, c"config: --config accepts inline JSON".as_ptr(), ok, &raw const error);
        let mut bad: [*const i8; 3] =
            [c"redline".as_ptr(), c"fuzz".as_ptr(), c"--config={\"stages\": nonsense}".as_ptr()];
        {
            rt::temp!(t_1, Flags);
            Flags::Parse(t_1.p(), 3, &raw mut bad as *const *const i8, 2);
            Flags::op_assign(&raw mut flags, t_1.live())
        };
        ok = !FuzzConfig::Load(&raw const flags, config, &raw mut error, false)
            && string::find_i8_ptr_usize_const(&raw const error, c"--config:".as_ptr(), 0) != usize::MAX;
        Checker::Check(
            checker,
            c"config: malformed inline JSON is an error naming --config".as_ptr(),
            ok,
            &raw const error,
        );
    }
    // The full dump: every tunable and every weight, and it round-trips.
    {
        string::clear(&raw mut error);
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_3 = rt::guard(config);
        let mut dump = rt::room!(string);
        FuzzConfig::ToJson(&raw mut dump, config, fuzz_config_detail::kFull);
        let _dump = rt::guard(&raw mut dump);
        let mut json = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut json);
        let _json_2 = rt::guard(&raw mut json);
        let mut ok = JsonValue::Parse(string::to_string_view(&raw const dump), &raw mut json, &raw mut error);
        let tunables: usize = if ok {
            vector_pair_string_JsonValue::size(JsonValue::as_object(JsonValue::Get(
                &raw const json,
                string_view { __data_: c"tunables".as_ptr(), __size_: 8 },
            )))
        } else {
            0
        };
        let weights: usize = if ok {
            vector_pair_string_JsonValue::size(JsonValue::as_object(JsonValue::Get(
                JsonValue::Get(
                    JsonValue::Get(
                        JsonValue::Get(&raw const json, string_view { __data_: c"selection".as_ptr(), __size_: 9 }),
                        string_view { __data_: c"mutators".as_ptr(), __size_: 8 },
                    ),
                    string_view { __data_: c"params".as_ptr(), __size_: 6 },
                ),
                string_view { __data_: c"weights".as_ptr(), __size_: 7 },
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
                    &raw const json,
                    string_view { __data_: c"introspect_timeout_ms".as_ptr(), __size_: 21 },
                )
                && JsonValue::Has(
                    JsonValue::Get(
                        JsonValue::Get(&raw const json, string_view { __data_: c"stages".as_ptr(), __size_: 6 }),
                        string_view { __data_: c"minimize".as_ptr(), __size_: 8 },
                    ),
                    string_view { __data_: c"verify_attempts".as_ptr(), __size_: 15 },
                );
        }
        {
            rt::temp!(t_3, string);
            Checker::Check(
                checker,
                c"config: the full dump lists every tunable and every mutator weight".as_ptr(),
                ok,
                {
                    StringPrintf(t_3.p(), c"%zu tunables, %zu weights".as_ptr(), rt::va!(tunables, weights));
                    t_3.live()
                },
            )
        };
        rt::large!(again, FuzzConfig);
        FuzzConfig::ctor(again);
        let _again = rt::guard(again);
        {
            rt::temp!(t_4, string);
            ok = FuzzConfig::LoadJsonForTest(&raw const json, again, &raw mut error)
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    {
                        FuzzConfig::ToJson(t_4.p(), again, fuzz_config_detail::kFull);
                        t_4.live()
                    },
                    &raw const dump,
                );
        }
        Checker::Check(
            checker,
            c"config: the full dump loads back to an identical configuration".as_ptr(),
            ok,
            &raw const error,
        );
        // The compact form only lists what differs from the defaults.
        let mut compact = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut compact);
        let _compact = rt::guard(&raw mut compact);
        {
            rt::temp!(t_5, string);
            FuzzConfig::ToJson(t_5.p(), config, fuzz_config_detail::kCompact);
            ok = JsonValue::Parse(string::to_string_view(t_5.live()), &raw mut compact, &raw mut error)
                && vector_pair_string_JsonValue::empty(JsonValue::as_object(JsonValue::Get(
                    &raw const compact,
                    string_view { __data_: c"tunables".as_ptr(), __size_: 8 },
                )));
        }
        Checker::Check(
            checker,
            c"config: the compact form lists no tunable when all are at their default".as_ptr(),
            ok,
            &raw const error,
        );
        // The pretty form is the same JSON.
        let mut pretty = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut pretty);
        let _pretty = rt::guard(&raw mut pretty);
        {
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            JsonPretty(t_6.p(), string::to_string_view(&raw const dump), 2);
            ok = JsonValue::Parse(string::to_string_view(t_6.live()), &raw mut pretty, &raw mut error)
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    {
                        JsonValue::ToString(t_7.p(), &raw const pretty);
                        t_7.live()
                    },
                    {
                        JsonValue::ToString(t_8.p(), &raw const json);
                        t_8.live()
                    },
                );
        }
        Checker::Check(checker, c"json: the pretty form parses to the same value".as_ptr(), ok, &raw const error);
    }
    {
        // Event logs must stay valid UTF-8: UTF-8 is kept, other bytes
        // (a lone surrogate from a string literal) become U+FFFD.
        let mut quoted = rt::room!(string);
        JsonQuote(&raw mut quoted, string_view { __data_: c"aé€😀|\xed\xa0\x80|\xff|\xc3".as_ptr(), __size_: 18 });
        let _quoted = rt::guard(&raw mut quoted);
        let mut expect = rt::room!(string);
        string::ctor_0(
            &raw mut expect,
            c"\"aé€😀|\\ufffd\\ufffd\\ufffd|\\ufffd|\\ufffd\"".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        let _expect = rt::guard(&raw mut expect);
        Checker::Check(
            checker,
            c"json: strings are quoted as valid UTF-8".as_ptr(),
            op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const quoted, &raw const expect),
            &raw const quoted,
        );
    }
    TunableRegistry::Reset(TunableRegistry::Instance());
}

// A --config flag with the two d8 keys, for the checks of the d8 flags.
pub static kD8ArgsConfig: rt::Const<*const i8> =
    rt::Const::new(c"--config={\"d8_args\": [\"--file-a\"], \"d8_extra_args\": [\"--extra-a\"]}".as_ptr());

// Loads the configuration of `redline fuzz ARGS` and returns its d8 flags,
// with a space between two flags. If the configuration is not correct, it
// returns the error.
pub unsafe fn LoadedD8Args(ret: *mut string, args: initializer_list_string) {
    let mut argv = rt::room!(vector_const_i8_ptr);
    vector_const_i8_ptr::ctor_initializer_list_const_i8_ptr(
        &raw mut argv,
        initializer_list_const_i8_ptr {
            __begin_: &[c"redline".as_ptr(), c"fuzz".as_ptr()] as *const [*const i8; 2] as *const *const i8,
            __size_: 2,
        },
    );
    let _argv = rt::guard(&raw mut argv);
    for arg in rt::each(args.begin(), args.end()) {
        vector_const_i8_ptr::__Cr_push_back_i8_ptr_ref_1e36c(&raw mut argv, &mut string::c_str(arg));
    }
    let mut flags = rt::room!(Flags);
    Flags::Parse(
        &raw mut flags,
        vector_const_i8_ptr::size(&raw const argv) as i32,
        vector_const_i8_ptr::data(&raw mut argv),
        2,
    );
    let _flags = rt::guard(&raw mut flags);
    rt::large!(config, FuzzConfig);
    FuzzConfig::ctor(config);
    let _config = rt::guard(config);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    if !FuzzConfig::Load(&raw const flags, config, &raw mut error, false) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"error: ".as_ptr(), &raw const error);
        return;
    }
    string::ctor(ret);
    let _joined = rt::guard(ret);
    for arg in rt::each(
        vector_string::__Cr_begin_03773(&raw mut (*config).target.args).__i_,
        vector_string::__Cr_end_a9b74(&raw mut (*config).target.args).__i_,
    ) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8(
                t_1.p(),
                if string::empty(ret) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
                arg,
            );
            string::op_add_assign_string_ref(ret, t_1.live())
        };
    }
    _joined.forget();
}

// The flag --d8-args replaces the d8_args key of the configuration. The
// d8_extra_args key of the configuration stays after the flags of --d8-args.
pub unsafe fn CheckD8ArgLayers(checker: *mut Checker) {
    let mut got = rt::room!(string);
    {
        rt::temp!(t_1, [string; 3]);
        let a_2 = t_1.p() as *mut string;
        string::ctor_0(a_2, *kD8ArgsConfig.p(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_2.add(1), c"--d8-args=--base-a --base-b".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_2.add(2), c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator_i8));
        LoadedD8Args(&raw mut got, initializer_list_string { __begin_: t_1.live() as *const string, __size_: 3 });
    }
    let _got = rt::guard(&raw mut got);
    Checker::Check(
        checker,
        c"config: --d8-args keeps the d8_extra_args of --config".as_ptr(),
        op_eq_i8_char_traits_i8_allocator_i8(&raw const got, c"--base-a --base-b --extra-a --extra-b".as_ptr()),
        &raw const got,
    );
    TunableRegistry::Reset(TunableRegistry::Instance());
}

// The "init" and "accept" blocks and stages.minimize.reducers: values land
// in their fields, mistakes are reported.
pub unsafe fn CheckStrategyBlocks(checker: *mut Checker) {
    let load = CheckStrategyBlocks_Lambda { _empty: 0 };
    {
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        let mut error = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"{\"init\": {\"strategy\": \"import\", \"params\": {\"paths\": [\"a.js\", \"dir\"], \"root\": \"/r\", \"keep\": \"all\"}},\n                \"accept\": {\"strategy\": \"new-edges\"},\n                \"stages\": {\"minimize\": {\"reducers\": [\"truncate\", \"statements\"]}}}".as_ptr(), rt::zeroed!(allocator_i8));
            CheckStrategyBlocks_Lambda::call(&raw mut error, &raw const load, t_1.live(), config);
        }
        let _error = rt::guard(&raw mut error);
        let mut ok: bool = {
            rt::temp!(t_3, [string; 2]);
            rt::temp!(t_2, vector_string);
            rt::temp!(t_6, [string; 2]);
            rt::temp!(t_5, vector_string);
            string::empty(&raw const error)
                && op_eq_string_allocator_string(&raw const (*config).imports, {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_2.p(),
                        initializer_list_string {
                            __begin_: {
                                let a_4 = t_3.p() as *mut string;
                                string::ctor_0(a_4, c"a.js".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_4.add(1), c"dir".as_ptr(), rt::zeroed!(allocator_i8));
                                t_3.live()
                            } as *const string,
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
                        initializer_list_string {
                            __begin_: {
                                let a_7 = t_6.p() as *mut string;
                                string::ctor_0(a_7, c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_7.add(1), c"statements".as_ptr(), rt::zeroed!(allocator_i8));
                                t_6.live()
                            } as *const string,
                            __size_: 2,
                        },
                    );
                    t_5.live()
                })
        };
        Checker::Check(checker, c"init, accept, reducers: the blocks set their fields".as_ptr(), ok, &raw const error);
        {
            rt::temp!(t_9, string);
            rt::temp!(t_8, string);
            CheckStrategyBlocks_Lambda::call(
                t_8.p(),
                &raw const load,
                {
                    string::ctor_0(
                        t_9.p(),
                        c"{\"init\": {\"strategy\": \"generate\", \"params\": {\"programs\": 5}}}".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_9.live()
                },
                config,
            );
            string::__Cr_op_assign_string_ref_7549b(&raw mut error, t_8.live())
        };
        ok = string::empty(&raw const error)
            && vector_string::__Cr_empty_const_18faa(&raw const (*config).imports)
            && (*config).initial_programs == 5;
        Checker::Check(
            checker,
            c"init: generate clears the imports and sets the program count".as_ptr(),
            ok,
            &raw const error,
        );
    }
    for c in rt::each_in(CheckStrategyBlocks_cases.p()) {
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config_2 = rt::guard(config);
        let mut error = rt::room!(string);
        {
            rt::temp!(t_10, string);
            string::ctor_0(t_10.p(), (*c).json, rt::zeroed!(allocator_i8));
            CheckStrategyBlocks_Lambda::call(&raw mut error, &raw const load, t_10.live(), config);
        }
        let _error_2 = rt::guard(&raw mut error);
        Checker::Check(
            checker,
            (*c).name,
            !string::empty(&raw const error)
                && string::find_i8_ptr_usize_const(&raw const error, (*c).expect, 0) != usize::MAX,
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
    pub unsafe fn call(ret: *mut string, this: *const Self, text: *const string, config: *mut FuzzConfig) {
        let mut json = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error = rt::guard(&raw mut error);
        if !JsonValue::Parse(string::to_string_view(text), &raw mut json, &raw mut error) {
            op_add_i8_char_traits_i8_allocator_i8(ret, c"test bug, invalid JSON: ".as_ptr(), &raw const error);
            return;
        }
        if !FuzzConfig::LoadJsonForTest(&raw const json, config, &raw mut error) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut error);
            return;
        }
        if FuzzConfig::ValidateReducers(&raw const (*config).minimizer_reducers, &raw mut error) {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        } else {
            string::__Cr_ctor_string_ref_366d5(ret, &raw const error);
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

// Samples per generator for the node-kind check. Fixed seeds: the result
// only changes when a generator changes.
pub const kKindSamples: i32 = 40;

// The node kinds that no generator produces, with the reason. A kind that
// a generator starts to produce must leave this list (the check says so).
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

// Which node kinds appear in the code of any generator.
pub unsafe fn GeneratedKinds(ret: *mut vector_bool) {
    let mut generators = GeneratorSet::CreateDefault();
    let _generators = rt::guard(&raw mut generators);
    let env: *const Environment = Environment::Default_();
    let mut program: shared_ptr_Program = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        string::ctor_0(t_1.p(), *kProgram.p(), rt::zeroed!(allocator_i8));
        ParseOrDie(t_1.live(), {
            string::ctor_0(t_2.p(), c"selftest".as_ptr(), rt::zeroed!(allocator_i8));
            t_2.live()
        })
    };
    let _program = rt::guard(&raw mut program);
    vector_bool::ctor_bool_ref(ret, kNumNodeKinds as usize, &false);
    let _seen = rt::guard(ret);
    let range_1: *const vector_Generator_ptr = GeneratorSet::candidates(generators.op_arrow());
    for g in rt::values(vector_Generator_ptr::begin_const(range_1).__i_, vector_Generator_ptr::end_const(range_1).__i_)
    {
        for i in 0..kKindSamples {
            let mut out = vector_Statement_ptr::new();
            let _out = rt::guard(&raw mut out);
            // The statements live in the tree's arena: keep the tree.
            let mut tree =
                GenerateSample(g, i, program.op_deref(), generators.op_deref_GeneratorSet_ptr_0(), env, &raw mut out);
            let _tree = rt::guard(&raw mut tree);
            if op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>()) {
                continue;
            }
            for statement in
                rt::values(vector_Statement_ptr::begin(&raw mut out).__i_, vector_Statement_ptr::end(&raw mut out).__i_)
            {
                fast_Walk_Lambda_Node_ptr_Lambda_ref_752_817bc(
                    statement as *mut Node,
                    &mut GeneratedKinds_Lambda { seen: ret },
                );
            }
        }
    }
    _seen.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedKinds_Lambda {
    pub seen: *mut vector_bool,
}

impl GeneratedKinds_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        __bit_reference_vector_bool_1::op_assign(&mut vector_bool::op_index((*this).seen, (*node).kind as usize), true);
        true
    }
}

pub unsafe fn CheckEdgeCases(checker: *mut Checker) {
    // Lexer & Parser edge cases: invalid UTF-8, invalid numeric literals,
    // `for (await using of ...)` disambiguation, and deep expression chains.
    {
        let opts = ParseOptions::new();
        let mut err = rt::room!(ParseError);
        ParseError::ctor(&raw mut err);
        let _err = rt::guard(&raw mut err);
        let rejected_overlong: bool = {
            rt::temp!(t_1, unique_ptr_Tree);
            rt::temp!(t_2, unique_ptr_Tree);
            *t_1.p() = Parser::ParseScript(
                string_view { __data_: c"let \xc0\xaf = 1;".as_ptr(), __size_: 11 },
                &raw const opts,
                &raw mut err,
            );
            op_eq_Tree_default_delete_Tree(*t_1.live(), std::ptr::null_mut::<rt::c_void>())
                && op_eq_Tree_default_delete_Tree(
                    *{
                        *t_2.p() = Parser::ParseScript(
                            string_view { __data_: c"let \xf4\x90\x80\x80 = 1;".as_ptr(), __size_: 13 },
                            &raw const opts,
                            &raw mut err,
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
        let mut all_bad_rejected: bool = true;
        for src in rt::values_in(&raw const bad_numbers) {
            if !op_eq_Tree_default_delete_Tree(
                rt::scoped(Parser::ParseScript(string_view::__Cr_new_i8_ptr_1bb49(src), &raw const opts, &raw mut err))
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
            &raw const err.message,
        );
        let for_await_using_ok: bool = {
            rt::temp!(t_3, unique_ptr_Tree);
            rt::temp!(t_4, unique_ptr_Tree);
            rt::temp!(t_5, unique_ptr_Tree);
            rt::temp!(t_6, unique_ptr_Tree);
            *t_3.p() = Parser::ParseScript(
                string_view { __data_: c"async function f(x) { for await (using of x) {} }".as_ptr(), __size_: 49 },
                &raw const opts,
                &raw mut err,
            );
            !op_eq_Tree_default_delete_Tree(*t_3.live(), std::ptr::null_mut::<rt::c_void>())
                && !op_eq_Tree_default_delete_Tree(
                    *{
                        *t_4.p() = Parser::ParseScript(
                            string_view {
                                __data_: c"async function f(x) { for (await using y of x) {} }".as_ptr(),
                                __size_: 51,
                            },
                            &raw const opts,
                            &raw mut err,
                        );
                        t_4.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !op_eq_Tree_default_delete_Tree(
                    *{
                        *t_5.p() = Parser::ParseScript(
                            string_view {
                                __data_: c"async function f(x) { for (await using of of x) {} }".as_ptr(),
                                __size_: 52,
                            },
                            &raw const opts,
                            &raw mut err,
                        );
                        t_5.live()
                    },
                    std::ptr::null_mut::<rt::c_void>(),
                )
                && !op_eq_Tree_default_delete_Tree(
                    *{
                        *t_6.p() = Parser::ParseScript(
                            string_view { __data_: c"for (using \\u006ff of []) {}".as_ptr(), __size_: 28 },
                            &raw const opts,
                            &raw mut err,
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
            &raw const err.message,
        );
        let mut deep = rt::room!(string);
        string::ctor_0(&raw mut deep, c"let x = 0".as_ptr(), rt::zeroed!(allocator_i8));
        let _deep = rt::guard(&raw mut deep);
        for _ in 0..1300i32 {
            string::op_add_assign_i8_ptr(&raw mut deep, c" + 1".as_ptr());
        }
        string::op_add_assign_i8_ptr(&raw mut deep, c";".as_ptr());
        let deep_rejected: bool = {
            rt::temp!(t_7, unique_ptr_Tree);
            *t_7.p() = Parser::ParseScript(string::to_string_view(&raw const deep), &raw const opts, &raw mut err);
            op_eq_Tree_default_delete_Tree(*t_7.live(), std::ptr::null_mut::<rt::c_void>())
                && string::find_i8_ptr_usize_const(&raw const err.message, c"nesting".as_ptr(), 0) != usize::MAX
        };
        Checker::Check(
            checker,
            c"parser: excessive binary expression nesting is rejected".as_ptr(),
            deep_rejected,
            &raw const err.message,
        );
    }
    // JSON and Random edge cases.
    {
        let mut val = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        let mut err = rt::room!(string);
        string::ctor(&raw mut err);
        let _err_2 = rt::guard(&raw mut err);
        let surrogate_not_swallowed: bool = JsonValue::Parse(
            string_view { __data_: c"\"\\uD800\\u0041\"".as_ptr(), __size_: 14 },
            &raw mut val,
            &raw mut err,
        ) && string::size(JsonValue::as_string(&raw const val)) == 4
            && *string::back_const(JsonValue::as_string(&raw const val)) as u8 == b'A';
        let mut pos_huge = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut pos_huge);
        let _pos_huge = rt::guard(&raw mut pos_huge);
        let mut neg_huge = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut neg_huge);
        let _neg_huge = rt::guard(&raw mut neg_huge);
        let clamp_ok: bool =
            JsonValue::Parse(string_view { __data_: c"1e100".as_ptr(), __size_: 5 }, &raw mut pos_huge, &raw mut err)
                && JsonValue::as_int(&raw const pos_huge) == isize::MAX
                && JsonValue::Parse(
                    string_view { __data_: c"-1e100".as_ptr(), __size_: 6 },
                    &raw mut neg_huge,
                    &raw mut err,
                )
                && JsonValue::as_int(&raw const neg_huge) == isize::MIN;
        Checker::Check(
            checker,
            c"json: non-surrogate \\u after high surrogate and out-of-range as_int()".as_ptr(),
            surrogate_not_swallowed && clamp_ok,
            &raw const err,
        );
        let mut rng = Random::new(42);
        let r = Random::Range(&raw mut rng, (-isize::MAX).wrapping_sub(1), isize::MAX);
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor_initializer_list_f64(
            &raw mut weights,
            initializer_list_f64 { __begin_: &[1.0f64, 0.0] as *const [f64; 2] as *const f64, __size_: 2 },
        );
        let _weights = rt::guard(&raw mut weights);
        let mut weighted_ok: bool = true;
        for _ in 0..32i32 {
            if Random::Weighted(&raw mut rng, &raw const weights) != 0 {
                weighted_ok = false;
            }
        }
        {
            rt::temp!(t_8, string);
            Checker::Check(
                checker,
                c"random: full int64 Range and trailing zero weight in Weighted".as_ptr(),
                weighted_ok,
                {
                    string::ctor_0(t_8.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                    t_8.live()
                },
            )
        };
    }
    // CodeGen recursion cap under adversarial tunable settings.
    {
        let reg: *mut TunableRegistry = TunableRegistry::Instance();
        let mut err = rt::room!(string);
        string::ctor(&raw mut err);
        let _err_3 = rt::guard(&raw mut err);
        let set_ok: bool = TunableRegistry::Set(
            reg,
            string_view { __data_: c"codegen.argument.reuse_chance".as_ptr(), __size_: 29 },
            0.0,
            &raw mut err,
        ) && TunableRegistry::Set(
            reg,
            string_view { __data_: c"codegen.value.variable_chance".as_ptr(), __size_: 29 },
            0.0,
            &raw mut err,
        ) && TunableRegistry::Set(
            reg,
            string_view { __data_: c"codegen.argument.optional_stop_chance".as_ptr(), __size_: 37 },
            0.0,
            &raw mut err,
        ) && TunableRegistry::Set(
            reg,
            string_view { __data_: c"codegen.expression.max_depth".as_ptr(), __size_: 28 },
            16.0,
            &raw mut err,
        ) && TunableRegistry::Set(
            reg,
            string_view { __data_: c"codegen.argument.max_depth".as_ptr(), __size_: 26 },
            16.0,
            &raw mut err,
        ) && TunableRegistry::Set(
            reg,
            string_view { __data_: c"codegen.max_expr_depth".as_ptr(), __size_: 22 },
            10.0,
            &raw mut err,
        );
        let mut generators = GeneratorSet::CreateDefault();
        let _generators = rt::guard(&raw mut generators);
        let env: *const Environment = Environment::Default_();
        let mut rng = Random::new(12345);
        let mut depth_ok = set_ok;
        let mut i: i32 = 0;
        while i < 300 && depth_ok {
            {
                let mut tree = make_unique_Tree_0();
                let _tree = rt::guard(&raw mut tree);
                Tree::set_root(tree.op_arrow(), Tree::New_Program(tree.op_arrow(), -1, -1));
                rt::large!(builder, Builder);
                Builder::ctor(builder, tree.get(), &raw mut rng);
                let _builder = rt::guard(builder);
                rt::large!(ctx, GenContext);
                GenContext::ctor_Builder_ref(ctx, builder, generators.op_deref_GeneratorSet_ptr_0(), env);
                let _ctx = rt::guard(ctx);
                let mut cg = CodeGen::new(ctx);
                let e1 = CodeGen::Expression(&raw mut cg, 0);
                let e2 = CodeGen::BuiltinCall(&raw mut cg);
                let e3 = CodeGen::Construct(&raw mut cg, js_type::kUnknown);
                if (*ctx).expr_depth != 0 || e1.is_null() || e2.is_null() || e3.is_null() {
                    depth_ok = false;
                    break;
                }
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    &raw mut (*Tree::root(tree.op_arrow())).body,
                    &mut CodeGen::Stmt(&raw mut cg, e1),
                );
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    &raw mut (*Tree::root(tree.op_arrow())).body,
                    &mut CodeGen::Stmt(&raw mut cg, e2),
                );
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    &raw mut (*Tree::root(tree.op_arrow())).body,
                    &mut CodeGen::Stmt(&raw mut cg, e3),
                );
                let mut parse_err = rt::room!(ParseError);
                ParseError::ctor(&raw mut parse_err);
                let _parse_err = rt::guard(&raw mut parse_err);
                if {
                    let mut t_10 = rt::room!(PrintOptions);
                    rt::temp!(t_9, string);
                    rt::temp!(t_11, unique_ptr_Tree);
                    Print(t_9.p(), Tree::root(tree.op_arrow()) as *const Node, {
                        t_10 = PrintOptions::new();
                        &raw const t_10
                    });
                    *t_11.p() = Parser::ParseScript(
                        string::to_string_view(t_9.live()),
                        &ParseOptions::new(),
                        &raw mut parse_err,
                    );
                    op_eq_Tree_default_delete_Tree(*t_11.live(), std::ptr::null_mut::<rt::c_void>())
                } {
                    string::__Cr_op_assign_string_ref_d0e05(&raw mut err, &raw const parse_err.message);
                    depth_ok = false;
                }
            }
            i = i.wrapping_add(1);
        }
        TunableRegistry::Reset(reg);
        Checker::Check(
            checker,
            c"codegen: expression recursion depth stays bounded".as_ptr(),
            depth_ok,
            &raw const err,
        );
    }
}

pub unsafe fn RunSelectionChecks(checker: *mut Checker, testdata_dir: *const string, write_golden: bool) {
    // Defaults everywhere before the traces are compared.
    TunableRegistry::Reset(TunableRegistry::Instance());
    CheckConfigErrors(checker);
    CheckStageConfig(checker);
    CheckStrategyBlocks(checker);
    let mut dir = rt::room!(string);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(&raw mut dir, testdata_dir, c"/selection".as_ptr());
    let _dir = rt::guard(&raw mut dir);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    if write_golden && !MakeDirectories(&raw const dir, &raw mut error) {
        Checker::Check(checker, c"selection: create golden directory".as_ptr(), false, &raw const error);
        return;
    }
    let mut mutators = MutatorSet::CreateDefault();
    let _mutators = rt::guard(&raw mut mutators);
    let mut generators = GeneratorSet::CreateDefault();
    let _generators = rt::guard(&raw mut generators);
    let env: *const Environment = Environment::Default_();
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        string::ctor_0(t_1.p(), c"selection: mutator picks match the golden trace".as_ptr(), rt::zeroed!(allocator_i8));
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
                TraceMutatorPicks(t_3.p(), mutators.op_deref_MutatorSet_ptr_0());
                t_3.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        string::ctor_0(
            t_4.p(),
            c"selection: generator picks match the golden trace".as_ptr(),
            rt::zeroed!(allocator_i8),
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
                TraceGeneratorPicks(t_6.p(), generators.op_deref_GeneratorSet_ptr_0(), env);
                t_6.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_7, string);
        rt::temp!(t_8, string);
        rt::temp!(t_9, string);
        string::ctor_0(
            t_7.p(),
            c"selection: CodeGen insertions match the golden trace".as_ptr(),
            rt::zeroed!(allocator_i8),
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
                TraceCodeGen(
                    t_9.p(),
                    mutators.op_deref_MutatorSet_ptr_0(),
                    generators.op_deref_GeneratorSet_ptr_0(),
                    env,
                );
                t_9.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_10, string);
        rt::temp!(t_11, string);
        rt::temp!(t_12, string);
        string::ctor_0(
            t_10.p(),
            c"components: every generator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator_i8),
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
                TraceGeneratorOutputs(t_12.p(), generators.op_deref_GeneratorSet_ptr_0(), env);
                t_12.live()
            },
            write_golden,
        );
    }
    {
        rt::temp!(t_13, string);
        rt::temp!(t_14, string);
        rt::temp!(t_15, string);
        string::ctor_0(
            t_13.p(),
            c"components: every mutator's output matches the golden trace".as_ptr(),
            rt::zeroed!(allocator_i8),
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
                TraceMutatorOutputs(
                    t_15.p(),
                    mutators.op_deref_MutatorSet_ptr_0(),
                    generators.op_deref_GeneratorSet_ptr_0(),
                    env,
                );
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
        let range_1 = initializer_list_const_i8_ptr { __begin_: &raw mut t_16 as *const *const i8, __size_: 4 };
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let mut name = rt::room!(string);
            string::ctor_0(&raw mut name, *at_1, rt::zeroed!(allocator_i8));
            let _name = rt::guard(&raw mut name);
            let mut check = rt::room!(string);
            string::ctor_0(&raw mut check, c"selection: scheduler '".as_ptr(), rt::zeroed!(allocator_i8));
            let _check = rt::guard(&raw mut check);
            string::op_add_assign_string_ref(&raw mut check, &raw const name);
            string::op_add_assign_i8_ptr(&raw mut check, c"' picks match the golden trace".as_ptr());
            let mut path = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(&raw mut path, &raw const dir);
            let _path = rt::guard(&raw mut path);
            string::op_add_assign_i8_ptr(&raw mut path, c"/scheduler_".as_ptr());
            string::op_add_assign_string_ref(&raw mut path, &raw const name);
            string::op_add_assign_i8_ptr(&raw mut path, c".trace".as_ptr());
            {
                rt::temp!(t_17, string);
                TraceScheduler(t_17.p(), &raw const name);
                CompareOrWrite(checker, &raw const check, &raw const path, t_17.live(), write_golden);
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

pub unsafe fn RunNodeKindChecks(checker: *mut Checker) {
    TunableRegistry::Reset(TunableRegistry::Instance());
    let mut seen = rt::room!(vector_bool);
    GeneratedKinds(&raw mut seen);
    let _seen = rt::guard(&raw mut seen);
    let mut missing = vector_string::__Cr_new_5aa64();
    let _missing = rt::guard(&raw mut missing);
    let mut stale = vector_string::__Cr_new_5aa64();
    let _stale = rt::guard(&raw mut stale);
    for i in 0..kNumNodeKinds {
        let mut name = NodeKindName(i as NodeKind);
        let listed = any_of_const_UngeneratedKind_ptr_Lambda(
            begin_const_UngeneratedKind_4(kUngeneratedKinds.p()),
            end_const_UngeneratedKind_4(kUngeneratedKinds.p()),
            RunNodeKindChecks_Lambda_1144 { name: &raw mut name },
        );
        if !vector_bool::op_index_const(&raw const seen, i as usize) && !listed {
            vector_string::__Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1084_5fba9(&raw mut missing, &raw mut name);
        }
        if vector_bool::op_index_const(&raw const seen, i as usize) && listed {
            vector_string::__Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1084_5fba9(&raw mut stale, &raw mut name);
        }
    }
    let join = RunNodeKindChecks_Lambda_1152 { _empty: 0 };
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        Checker::Check(
            checker,
            c"node kinds: every FAST node kind comes out of a generator".as_ptr(),
            vector_string::__Cr_empty_const_18faa(&raw const missing),
            {
                if vector_string::__Cr_empty_const_18faa(&raw const missing) {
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
        )
    };
    {
        rt::temp!(t_6, string);
        rt::temp!(t_5, string);
        rt::temp!(t_4, string);
        Checker::Check(
            checker,
            c"node kinds: the list of ungenerated kinds is up to date".as_ptr(),
            vector_string::__Cr_empty_const_18faa(&raw const stale),
            {
                if vector_string::__Cr_empty_const_18faa(&raw const stale) {
                    string::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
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
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNodeKindChecks_Lambda_1144 {
    pub name: *mut *const i8,
}

impl RunNodeKindChecks_Lambda_1144 {
    #[inline]
    pub unsafe fn call(this: *const Self, k: UngeneratedKind) -> bool {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), k.kind, rt::zeroed!(allocator_i8));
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
    pub unsafe fn call(ret: *mut string, this: *const Self, names: *const vector_string) {
        string::ctor(ret);
        let _out = rt::guard(ret);
        for name in
            rt::each(vector_string::__Cr_begin_const_912fb(names).__i_, vector_string::__Cr_end_const_a4519(names).__i_)
        {
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_1.p(),
                    if string::empty(ret) { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                    name,
                );
                string::op_add_assign_string_ref(ret, t_1.live())
            };
        }
        _out.forget();
    }
}

pub unsafe fn RunPresetChecks(checker: *mut Checker) {
    let mut dir = rt::room!(string);
    {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), c"presets".as_ptr(), rt::zeroed!(allocator_i8));
        RedlineDataDir(&raw mut dir, t_1.live());
    }
    let _dir = rt::guard(&raw mut dir);
    Checker::Check(
        checker,
        c"presets: locate experimental/redline/presets".as_ptr(),
        !string::empty(&raw const dir),
        &raw const dir,
    );
    if string::empty(&raw const dir) {
        return;
    }
    let mut files = rt::room!(vector_string);
    {
        rt::temp!(t_2, string);
        string::ctor_0(t_2.p(), c".json".as_ptr(), rt::zeroed!(allocator_i8));
        ListFiles(&raw mut files, &raw const dir, t_2.live());
    }
    let _files = rt::guard(&raw mut files);
    Checker::Check(
        checker,
        c"presets: the directory has presets".as_ptr(),
        !vector_string::__Cr_empty_const_18faa(&raw const files),
        &raw const dir,
    );
    for path in rt::each(
        vector_string::__Cr_begin_03773(&raw mut files).__i_,
        vector_string::__Cr_end_a9b74(&raw mut files).__i_,
    ) {
        // The same path as `redline fuzz --preset=FILE`: the preset, then
        // the validation that every configuration goes through.
        let mut arg = rt::room!(string);
        op_add_i8_char_traits_i8_allocator_i8(&raw mut arg, c"--preset=".as_ptr(), path);
        let _arg = rt::guard(&raw mut arg);
        let mut argv: [*const i8; 3] = [c"redline".as_ptr(), c"fuzz".as_ptr(), string::c_str(&raw const arg)];
        let mut flags = rt::room!(Flags);
        Flags::Parse(&raw mut flags, 3, &raw mut argv as *const *const i8, 2);
        let _flags = rt::guard(&raw mut flags);
        rt::large!(config, FuzzConfig);
        FuzzConfig::ctor(config);
        let _config = rt::guard(config);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error = rt::guard(&raw mut error);
        let ok = FuzzConfig::Load(&raw const flags, config, &raw mut error, false);
        {
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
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
            Checker::Check(checker, string::c_str(t_3.live()), ok, &raw const error)
        };
        // The flag --d8-args keeps the d8_extra_args of the preset. A d8_args
        // key in --config removes them.
        let mut text = rt::room!(string);
        string::ctor(&raw mut text);
        let _text = rt::guard(&raw mut text);
        let mut json = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        if !ok
            || !ReadFileToString(path, &raw mut text, &raw mut error)
            || !JsonValue::Parse(string::to_string_view(&raw const text), &raw mut json, &raw mut error)
            || !JsonValue::is_array(JsonValue::Get(
                &raw const json,
                string_view { __data_: c"d8_extra_args".as_ptr(), __size_: 13 },
            ))
            || vector_JsonValue::empty(JsonValue::as_array(JsonValue::Get(
                &raw const json,
                string_view { __data_: c"d8_extra_args".as_ptr(), __size_: 13 },
            )))
        {
            continue;
        }
        let mut preset_flags = rt::room!(string);
        string::ctor(&raw mut preset_flags);
        let _preset_flags = rt::guard(&raw mut preset_flags);
        let range_2: *const vector_JsonValue = JsonValue::as_array(JsonValue::Get(
            &raw const json,
            string_view { __data_: c"d8_extra_args".as_ptr(), __size_: 13 },
        ));
        for flag in rt::each(vector_JsonValue::begin(range_2).__i_, vector_JsonValue::end_const(range_2).__i_) {
            if JsonValue::is_string(flag) {
                {
                    rt::temp!(t_6, string);
                    op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c" ".as_ptr(), JsonValue::as_string(flag));
                    string::op_add_assign_string_ref(&raw mut preset_flags, t_6.live())
                };
            }
        }
        let mut got = rt::room!(string);
        {
            rt::temp!(t_7, [string; 3]);
            let a_8 = t_7.p() as *mut string;
            string::__Cr_ctor_string_ref_366d5(a_8, &raw const arg);
            string::ctor_0(a_8.add(1), c"--d8-args=--base-a".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_8.add(2), c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator_i8));
            LoadedD8Args(&raw mut got, initializer_list_string { __begin_: t_7.live() as *const string, __size_: 3 });
        }
        let _got = rt::guard(&raw mut got);
        {
            rt::temp!(t_10, string);
            rt::temp!(t_9, string);
            rt::temp!(t_12, string);
            rt::temp!(t_11, string);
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
                string::c_str(t_9.live()),
                op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const got, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_11.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_12.p(),
                                c"--base-a".as_ptr(),
                                &raw const preset_flags,
                            );
                            t_12.live()
                        },
                        c" --extra-b".as_ptr(),
                    );
                    t_11.live()
                }),
                &raw const got,
            )
        };
        {
            rt::temp!(t_14, [string; 4]);
            rt::temp!(t_13, string);
            LoadedD8Args(
                t_13.p(),
                initializer_list_string {
                    __begin_: {
                        let a_15 = t_14.p() as *mut string;
                        string::__Cr_ctor_string_ref_366d5(a_15, &raw const arg);
                        string::ctor_0(a_15.add(1), *kD8ArgsConfig.p(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_15.add(2), c"--d8-args=--base-a".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_15.add(3), c"--d8-extra-args=--extra-b".as_ptr(), rt::zeroed!(allocator_i8));
                        t_14.live()
                    } as *const string,
                    __size_: 4,
                },
            );
            string::__Cr_op_assign_string_ref_7549b(&raw mut got, t_13.live())
        };
        {
            rt::temp!(t_17, string);
            rt::temp!(t_16, string);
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
                string::c_str(t_16.live()),
                op_eq_i8_char_traits_i8_allocator_i8(&raw const got, c"--base-a --extra-a --extra-b".as_ptr()),
                &raw const got,
            )
        };
    }
    TunableRegistry::Reset(TunableRegistry::Instance());
}
