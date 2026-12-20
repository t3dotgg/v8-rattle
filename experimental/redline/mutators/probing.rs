// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/probing.cc, experimental/redline/mutators/probing.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy, JsonValue};
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    assign, bool_, call_method, expr_stmt, function, id, index, member, method, object, prop, return_, str_, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, JsType, Variable};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{AssignOp, Expression, Identifier, Node, Statement};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::generators::make_gen_context;
use crate::experimental::redline::mutators::explore;
use crate::experimental::redline::mutators::explore::{ExploreProbe, RuntimeAssistedMutator};
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::lib::map;
use crate::lib::algorithm::{find_ptr___wrap_iter_4, stable_sort};
use crate::lib::functional::function_3;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{WrapIterBuilderSlot, eq_wrap_iter};
use crate::lib::map::{MapHit, MapI32StringView, __map_iterator, ne};
use crate::lib::memory::{UniquePtrStringTreeNode, allocator};
use crate::lib::set::SetStringString;
use crate::lib::string::{CharTraitsI8, add_move, add_move_str, add_str, add_str_string, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tree::{TreeIteratorHit, TreeIteratorI32StringView, TreeNodeI8CharTraitsString, __tree_node};
use crate::lib::utility::{PairStringBasicStringConstHit, PairStringViewBasicStringViewConstI32, pair};
use crate::lib::vector::{
    VectorBuilderSlotAllocator, VectorBuilderSlotPairAllocator, VectorExploreProbe, VectorExpressionPtrAllocator,
    VectorF64Allocator, VectorHit, VectorNodePtrAllocator, VectorStatementPtrAllocator, VectorStringAllocator,
    VectorStringViewAllocator, VectorVariableAllocator, VectorVariablePtrAllocator,
};
use crate::opaque::{ValueTypeHit, ValueTypeI32StringView};

/// The runtime-assisted "Probing" mutator, after Fuzzilli's ProbingMutator.
///
/// Where Explore asks "what can be done with this value", Probing asks "what
/// does the program try to do with it that does not exist yet":
///
///  1. Mutate(): turns a few object-valued variables into probes with
///     `__redline_probe("pN", v)`: the probe swaps the object's prototype for
///     a Proxy around the original one, which sees every load, store and
///     `in` test of a property the object does not have.
///  2. The worker executes the instrumented program with kProbeRuntime
///     prepended; each distinct missing property is reported once as
///     "PROBE_HIT: {"id","kind","key"}" on fuzzout (string keys and
///     well-known symbols only).
///  3. ApplyProbeActions() replaces each probe by code that installs one or
///     two of the reported properties on the object: a plain value, an
///     accessor pair via Object.defineProperty, or a well-known-symbol
///     method (Symbol.toPrimitive, Symbol.iterator, ...). Probes without
///     hits are removed.
///
/// Installing exactly the properties the program looks for exercises the
/// engine's property lookup, IC and prototype-chain machinery along paths
/// that generated code rarely reaches by accident.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutator {
    pub base: RuntimeAssistedMutator,
}

impl ProbingMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RuntimeAssistedMutator::destroy(this as *mut RuntimeAssistedMutator); }
}

pub static PROBE_FUNCTION: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"__redline_probe".as_ptr(),
        __size: 15,
        _of: std::marker::PhantomData,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutatorVtable {
    pub destroy: unsafe fn(*mut ProbingMutator),
    pub delete: unsafe fn(*mut ProbingMutator),
    pub description: unsafe fn(*const ProbingMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut ProbingMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ProbingMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut ProbingMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const ProbingMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub apply: unsafe fn(
        *mut ProbingMutator,
        *mut Builder,
        *const VectorExploreProbe,
        *const basic_string<i8>,
        *mut MutationContext,
        *mut basic_string<i8>,
    ) -> i32,
}

pub static PROBING_MUTATOR_VTABLE: rt::Const<(rt::VTable<ProbingMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProbingMutatorVtable {
        destroy: ProbingMutator::destroy,
        delete: |p0| unsafe {
            ProbingMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: ProbingMutator::mutate,
        runtime_assisted: |p0| unsafe { RuntimeAssistedMutator::runtime_assisted(p0 as *const RuntimeAssistedMutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
        runtime: ProbingMutator::runtime,
        apply: ProbingMutator::apply,
    },
},));

/// Reports each missing property an object is asked for, once, as
/// "PROBE_HIT: {"id": ..., "kind": "get"|"set", "key": ...}". Well-known
/// symbols are reported by their description ("Symbol.toPrimitive").
pub static PROBE_RUNTIME: rt::Const<[i8; 2430]> = rt::Const::new(rt::chars(b"const __redline_probe = (function() {\n  const ReflectGet = Reflect.get;\n  const ReflectSet = Reflect.set;\n  const ReflectHas = Reflect.has;\n  const ObjectGetPrototypeOf = Object.getPrototypeOf;\n  const ObjectSetPrototypeOf = Object.setPrototypeOf;\n  const ProxyConstructor = Proxy;\n  const JSONStringify = JSON.stringify;\n  const emit = typeof redline === 'function' ? function(s) { redline('REDLINE_PRINT', s); }\n                                              : function(s) {};\n  const seen = {__proto__: null};\n  let reporting = false;\n  function record(id, kind, target, key) {\n    if (reporting) return;\n    reporting = true;\n    try {\n      if (ReflectHas(target, key) &&\n          (kind !== 'get' ||\n           (key !== 'valueOf' && key !== 'toString' && key !== 'constructor'))) {\n        return;\n      }\n      let name = key;\n      if (typeof key === 'symbol') {\n        const d = key.description;\n        if (typeof d !== 'string' || d.length < 8 || d.substring(0, 7) !== 'Symbol.') return;\n        name = d;\n      } else if (typeof key !== 'string' || key.length === 0 || key.length > 40) {\n        return;\n      }\n      const token = id + '|' + kind + '|' + name;\n      if (seen[token]) return;\n      seen[token] = true;\n      emit('PROBE_HIT: ' + JSONStringify({id: id, kind: kind, key: name}));\n    } catch (e) {\n    } finally {\n      reporting = false;\n    }\n  }\n  function probe(id, v) {\n    if (v === null || (typeof v !== 'object' && typeof v !== 'function')) return;\n    let proto, newProto;\n    const handler = {\n      get(target, key, receiver) {\n        if (key === '__proto__' && receiver === v) return proto;\n        if (receiver === newProto) return ReflectGet(target, key);\n        record(id, 'get', target, key);\n        return ReflectGet(target, key, receiver);\n      },\n      set(target, key, value, receiver) {\n        if (receiver === newProto) return ReflectSet(target, key, value);\n        record(id, 'set', target, key);\n        return ReflectSet(target, key, value, receiver);\n      },\n      has(target, key) {\n        record(id, 'get', target, key);\n        return ReflectHas(target, key);\n      },\n    };\n    try {\n      proto = ObjectGetPrototypeOf(v);\n      newProto = new ProxyConstructor(proto === null ? {__proto__: null} : proto, handler);\n      ObjectSetPrototypeOf(v, newProto);\n    } catch (e) {}\n  }\n  return probe;\n})();\ntry { %NeverOptimizeFunction(__redline_probe); } catch (e) {}\n"));

pub unsafe fn probe_worthy(v: *const Variable) -> bool {
    match (*v).type_ {
        JsType::Number | JsType::String | JsType::Boolean | JsType::BigInt | JsType::Symbol | JsType::Nullish => false,
        _ => {
            !eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) && !eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"undefined".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hit {
    /// "get" or "set"
    pub kind: basic_string<i8>,
    pub key: basic_string<i8>,
}

impl Hit {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).kind, &raw mut (*p1).kind);
        <basic_string<i8>>::construct_move(&raw mut (*this).key, &raw mut (*p1).key);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).key);
        <basic_string<i8>>::destroy(&raw mut (*this).kind);
    }
}

impl ConstructCopy<*mut Hit, 0, (), (), (), (), (), (), (), (), (), (), 0> for Hit {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Hit::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Hit {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Hit::destroy(this) }
}

impl rt::Destroy for Hit {
    #[inline(always)]
    unsafe fn destroy(this: *mut Hit) { Hit::destroy(this) }
}

/// `v.key = value`, `v["key"] = value`, or `v[Symbol.name] = value`.
pub unsafe fn target(
    t: *mut Tree,
    variable: basic_string_view<i8, CharTraitsI8>,
    key: *const basic_string<i8>,
) -> *mut Expression {
    let object = id(t, variable) as *mut Expression;
    if <basic_string<i8>>::starts_with_str(key, c"Symbol.".as_ptr()) {
        return {
            rt::temp!(t_2, basic_string<i8>);
            index(
                t,
                object,
                member(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Symbol".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    <basic_string<i8>>::to_string_view({
                        <basic_string<i8>>::substr(t_2.p(), key, 7, usize::MAX);
                        t_2.live()
                    }),
                ) as *mut Expression,
            ) as *mut Expression
        };
    }
    if is_identifier_name(<basic_string<i8>>::to_string_view(key)) {
        return member(t, object, <basic_string<i8>>::to_string_view(key)) as *mut Expression;
    }
    index(t, object, str_(t, <basic_string<i8>>::to_string_view(key)) as *mut Expression) as *mut Expression
}

pub unsafe fn key_expression(t: *mut Tree, key: *const basic_string<i8>) -> *mut Expression {
    if <basic_string<i8>>::starts_with_str(key, c"Symbol.".as_ptr()) {
        return {
            rt::temp!(t_2, basic_string<i8>);
            member(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                <basic_string<i8>>::to_string_view({
                    <basic_string<i8>>::substr(t_2.p(), key, 7, usize::MAX);
                    t_2.live()
                }),
            ) as *mut Expression
        };
    }
    str_(t, <basic_string<i8>>::to_string_view(key)) as *mut Expression
}

/// A function suitable as the value of a well-known symbol property.
pub unsafe fn symbol_hook(cg: *mut CodeGen, t: *mut Tree, key: *const basic_string<i8>) -> *mut Expression {
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    if eq_str(key, c"Symbol.iterator".as_ptr()) || eq_str(key, c"Symbol.asyncIterator".as_ptr()) {
        // function*() { yield <value>; yield <value>; }
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            expr_stmt(t, yield_(t, CodeGen::value(cg, JsType::Unknown, 1), false) as *mut Expression) as *mut Statement,
        );
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            expr_stmt(t, yield_(t, CodeGen::value(cg, JsType::Unknown, 1), false) as *mut Expression) as *mut Statement,
        );
        return function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
            eq_str(key, c"Symbol.asyncIterator".as_ptr()),
            /* is_generator= */ true,
        ) as *mut Expression;
    }
    if eq_str(key, c"Symbol.hasInstance".as_ptr()) {
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            return_(t, CodeGen::boolean(cg)) as *mut Statement,
        );
        return {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_4, VectorStringViewAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            function(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_4.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"v".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                }];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_3.p() = VectorStatementPtrAllocator::new_move(&raw mut body);
                    t_3.live()
                },
                false,
                false,
            ) as *mut Expression
        };
    }
    if eq_str(key, c"Symbol.species".as_ptr()) {
        return CodeGen::callable(cg);
    }
    if eq_str(key, c"Symbol.toStringTag".as_ptr()) {
        return CodeGen::string(cg);
    }
    if eq_str(key, c"Symbol.isConcatSpreadable".as_ptr()) {
        return CodeGen::boolean(cg);
    }
    // Symbol.toPrimitive and the string/regexp hooks: a function returning a
    // value.
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        return_(t, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Statement,
    );
    {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_4, VectorStringViewAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_4.p(),
                    InitializerListStringView {
                        __begin: {
                            t_2 = [basic_string_view::<i8, CharTraitsI8> {
                                __data: c"hint".as_ptr(),
                                __size: 4,
                                _of: std::marker::PhantomData,
                            }];
                            &raw const t_2
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 1,
                    },
                );
                t_4.live()
            },
            {
                *t_3.p() = VectorStatementPtrAllocator::new_move(&raw mut body);
                t_3.live()
            },
            false,
            false,
        ) as *mut Expression
    }
}

impl ProbingMutator {
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Probing".as_ptr(), rt::zeroed!(allocator<i8>));
            RuntimeAssistedMutator::construct(
                this as *mut RuntimeAssistedMutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"finds which missing properties a program asks an object for and installs them".as_ptr(),
                    __size: 77,
                    _of: std::marker::PhantomData,
                },
                2.0,
                false,
                1,
            );
        }
        *(this as *mut *const rt::Table) = &raw const PROBING_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Construct for ProbingMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ProbingMutator::construct(this) }
}

impl ProbingMutator {
    pub unsafe fn runtime(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8>::from_s(PROBE_RUNTIME.p() as *const i8)
    }
}

pub static PROBING_MAX_PROBES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_max_probes() {
    Tunable::construct(
        PROBING_MAX_PROBES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Probing.max_probes".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most variables probed per application".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROBING_ATTEMPTS_PER_PROBE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_attempts_per_probe() {
    Tunable::construct(
        PROBING_ATTEMPTS_PER_PROBE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Probing.attempts_per_probe".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"slot draws per wanted probe before giving up".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROBING_UNREFERENCED_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_unreferenced_candidate_chance() {
    Tunable::construct(
        PROBING_UNREFERENCED_CANDIDATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Probing.unreferenced_candidate_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a variable the program never references is still a probe candidate".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

impl ProbingMutator {
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        VectorExploreProbe::clear_2(&raw mut (*ctx).probes);
        rt::object!(VectorBuilderSlotAllocator, slots = Builder::insertion_slots(b));
        if VectorBuilderSlotAllocator::empty(slots) {
            return false;
        }
        // A probe only learns something if the program goes on to use the
        // object: weight candidates by how often they are referenced.
        rt::object!(references = MapI32StringView::construct());
        let scopes = Builder::scopes(b);
        {
            rt::local!(range, VectorNodePtrAllocator);
            {
                rt::temp!(t, function_3<*mut Node>);
                <function_3<*mut Node>>::construct_2::<ProbingMutatorMutateClosure>(
                    t.p(),
                    ProbingMutatorMutateClosure { scopes },
                );
                Builder::collect(range, b, t.live());
            }
            let _range = rt::guard(range);
            for n in rt::values(VectorNodePtrAllocator::begin(range).__i, VectorNodePtrAllocator::end(range).__i) {
                let p = MapI32StringView::index_4(references, &raw const (*Node::cast::<Identifier>(n)).name);
                *p = (*p).wrapping_add(1);
            }
        }
        let wanted: i32 =
            1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROBING_MAX_PROBES.p()).wrapping_sub(1), 0.5));
        rt::scoped!(VectorBuilderSlotPairAllocator, insertions = VectorBuilderSlotPairAllocator::new());
        rt::scoped!(VectorStringAllocator, probed = VectorStringAllocator::new());
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(PROBING_ATTEMPTS_PER_PROBE.p()).wrapping_mul(wanted)
            && (VectorExploreProbe::size(&raw const (*ctx).probes) as i32) < wanted
        {
            'next: {
                let slot =
                    VectorBuilderSlotAllocator::index(slots, Random::index(r, VectorBuilderSlotAllocator::size(slots)))
                        as *const BuilderSlot;
                rt::object!(BuilderContext, syntax = Builder::context_at_slot(b, slot));
                if (*syntax).in_class_field {
                    break 'next;
                }
                rt::object!(VectorVariableAllocator, visible = Builder::visible_at_slot(b, slot));
                rt::scoped!(VectorVariablePtrAllocator, candidates = VectorVariablePtrAllocator::new());
                rt::scoped!(VectorF64Allocator, weights = VectorF64Allocator::new());
                for v in
                    rt::each(VectorVariableAllocator::begin(visible).__i, VectorVariableAllocator::end(visible).__i)
                {
                    if !probe_worthy(v) {
                        continue;
                    }
                    if {
                        rt::temp!(t, basic_string<i8>);
                        !eq_wrap_iter::<basic_string<i8>>(
                            find_ptr___wrap_iter_4::<*mut basic_string<i8>, basic_string<i8>>(
                                VectorStringAllocator::begin(&raw mut probed),
                                VectorStringAllocator::end(&raw mut probed),
                                {
                                    <basic_string<i8>>::construct_with_t(t.p(), (*v).name, rt::zeroed!(allocator<i8>));
                                    t.live()
                                },
                            ),
                            VectorStringAllocator::end(&raw mut probed),
                        )
                    } {
                        continue;
                    }
                    let it = MapI32StringView::find(references, &raw const (*v).name);
                    let uses: i32 = if map::eq::<
                        basic_string_view<i8, CharTraitsI8>,
                        i32,
                        __tree_node<ValueTypeI32StringView, PairStringViewBasicStringViewConstI32>,
                    >(it, MapI32StringView::end(references))
                    {
                        0
                    } else {
                        (*__map_iterator::<TreeIteratorI32StringView>::arrow(&raw const it)).second
                    };
                    if uses == 0 && !Random::chance(r, Tunable::call(PROBING_UNREFERENCED_CANDIDATE_CHANCE.p())) {
                        continue;
                    }
                    VectorVariablePtrAllocator::push_back_move_move(&raw mut candidates, v);
                    VectorF64Allocator::push_back_move_move(&raw mut weights, 1.0 + uses as f64);
                }
                if VectorVariablePtrAllocator::empty(&raw const candidates) {
                    break 'next;
                }
                let target =
                    *VectorVariablePtrAllocator::index(&raw mut candidates, Random::weighted(r, &raw const weights));
                rt::object!(probe = ExploreProbe::construct());
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(t.p(), c"p%u".as_ptr(), rt::va!((Random::next(r) % 100000) as u32));
                    <basic_string<i8>>::assign_move(&raw mut (*probe).id, t.live());
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_t(t.p(), (*target).name, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::assign_move(&raw mut (*probe).variable, t.live());
                }
                VectorBuilderSlotPairAllocator::emplace_back::<
                    *const BuilderSlot,
                    *mut Statement,
                    *const BuilderSlot,
                    *mut Statement,
                >(
                    &raw mut insertions,
                    slot,
                    RuntimeAssistedMutator::make_probe(
                        Builder::tree(b),
                        *PROBE_FUNCTION.p(),
                        probe,
                        &rt::scoped(VectorExpressionPtrAllocator::new()).0,
                    ),
                );
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut probed, &raw const (*probe).variable);
                VectorExploreProbe::push_back_move_move_3(&raw mut (*ctx).probes, probe);
            }
            attempt += 1;
        }
        if VectorExploreProbe::empty(&raw const (*ctx).probes) {
            return false;
        }
        stable_sort::<WrapIterBuilderSlot, ProbingMutatorMutateClosure_2, 0>(
            VectorBuilderSlotPairAllocator::begin(&raw mut insertions),
            VectorBuilderSlotPairAllocator::end(&raw mut insertions),
            ProbingMutatorMutateClosure_2 { _empty: 0 },
        );
        let mut begin = VectorBuilderSlotPairAllocator::begin(&raw mut insertions);
        let end = VectorBuilderSlotPairAllocator::end(&raw mut insertions);
        while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(begin, end) {
            let parts = begin.deref();
            let slot = &raw mut (*parts).first;
            let statement = &raw mut (*parts).second;
            Builder::insert(b, slot, *statement);
            WrapIterBuilderSlot::inc_2(&raw mut begin);
        }
        <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"probing".as_ptr());
        for p in rt::each(
            VectorExploreProbe::begin(&raw mut (*ctx).probes).__i,
            VectorExploreProbe::end(&raw mut (*ctx).probes).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c" ".as_ptr(), &raw const (*p).variable);
                <basic_string<i8>>::add_assign(&raw mut (*ctx).detail, t.live());
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutatorMutateClosure {
    pub scopes: *mut ScopeAnalysis,
}

impl ProbingMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(n);
        !id.is_null() && ScopeAnalysis::is_reference((*this).scopes, id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutatorMutateClosure_2 {
    pub _empty: u8,
}

impl ProbingMutatorMutateClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        x: *const pair<BuilderSlot, *mut Statement>,
        y: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        (*x).first.index > (*y).first.index
    }
}

impl Call<*mut Node, bool, 0, (), 0> for ProbingMutatorMutateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { ProbingMutatorMutateClosure::call(this, n) }
}

impl
    explore::Call<
        *const pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        pair<BuilderSlot, *mut Statement>,
        pair<BuilderSlot, *mut Statement>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for ProbingMutatorMutateClosure_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        x: *const pair<BuilderSlot, *mut Statement>,
        y: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        ProbingMutatorMutateClosure_2::call(this, x, y)
    }
}

pub static PROBING_SECOND_INSTALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_second_install_chance() {
    Tunable::construct(
        PROBING_SECOND_INSTALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Probing.second_install_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of installing a second missing property when several were asked for".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROBING_ACCESSOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_accessor_chance() {
    Tunable::construct(
        PROBING_ACCESSOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Probing.accessor_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.35,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of installing a missing property as a getter/setter rather than a plain value"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROBING_REUSE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_reuse_function_chance() {
    Tunable::construct(
        PROBING_REUSE_FUNCTION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Probing.reuse_function_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callable property gets a visible function variable rather than a new function"
                .as_ptr(),
            __size: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROBING_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_method_max_statements() {
    Tunable::construct(
        PROBING_METHOD_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Probing.method_max_statements".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in a new callable property".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

/// Whether the engine or a builtin expects a function when it reads `key`.
pub unsafe fn is_callable_property(key: basic_string_view<i8, CharTraitsI8>) -> bool {
    eq(
        key,
        basic_string_view::<i8, CharTraitsI8> { __data: c"valueOf".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) || eq(
        key,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"toString".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        key,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"constructor".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        key,
        basic_string_view::<i8, CharTraitsI8> { __data: c"then".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) || eq(
        key,
        basic_string_view::<i8, CharTraitsI8> { __data: c"next".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) || eq(
        key,
        basic_string_view::<i8, CharTraitsI8> { __data: c"get".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) || eq(
        key,
        basic_string_view::<i8, CharTraitsI8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    )
}

pub unsafe fn select_property_value(
    gen_: *mut GenContext,
    cg: *mut CodeGen,
    t: *mut Tree,
    key: *const basic_string<i8>,
) -> *mut Expression {
    if !is_callable_property(<basic_string<i8>>::to_string_view(key)) {
        return CodeGen::value(cg, JsType::Unknown, 1);
    }
    let r = GenContext::rng(gen_);
    if Random::chance(r, Tunable::call(PROBING_REUSE_FUNCTION_CHANCE.p())) {
        let fn_ =
            CodeGen::variable(cg, if eq_str(key, c"constructor".as_ptr()) { JsType::Class } else { JsType::Function });
        if !fn_.is_null() {
            return fn_ as *mut Expression;
        }
    }
    rt::object!(nested = GenContext::nested(gen_, true, false, false, false));
    let mut icg = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut icg,
            nested,
            Random::small_count(r, Tunable::as_int(PROBING_METHOD_MAX_STATEMENTS.p()), 0.5)
        )
    );
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, CodeGen::value(&raw mut icg, JsType::Unknown, 1)) as *mut Statement,
    );
    function(
        t,
        basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        false,
        false,
    ) as *mut Expression
}

impl ProbingMutator {
    pub unsafe fn apply(
        this: *mut Self,
        b: *mut Builder,
        probes: *const VectorExploreProbe,
        fuzzout: *const basic_string<i8>,
        ctx: *mut MutationContext,
        detail: *mut basic_string<i8>,
    ) -> i32 {
        rt::object!(hits = MapHit::construct());
        let mut start: usize = 0;
        while start < <basic_string<i8>>::size(fuzzout) {
            let mut nl = <basic_string<i8>>::find_2(fuzzout, b'\n' as i8, start);
            if nl == usize::MAX {
                nl = <basic_string<i8>>::size(fuzzout);
            }
            let line = basic_string_view::<i8, CharTraitsI8>::with_s(
                <basic_string<i8>>::data(fuzzout).add(start),
                nl.wrapping_sub(start),
            );
            start = nl.wrapping_add(1);
            if !line.starts_with_2(*APPLY_HIT.p()) {
                continue;
            }
            rt::object!(json = JsonValue::construct());
            rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
            if !JsonValue::parse(line.substr_i8(11, usize::MAX), json, error) {
                continue;
            }
            if !JsonValue::is_object(json) {
                continue;
            }
            rt::object!(
                basic_string<i8>,
                id = JsonValue::get_string(
                    json,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"id".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData
                    }
                )
            );
            let mut hit = rt::room!(Hit);
            JsonValue::get_string(
                &raw mut hit.kind,
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"kind".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"get".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            );
            JsonValue::get_string(
                &raw mut hit.key,
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"key".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
            );
            let _hit = rt::guard(&raw mut hit);
            if <basic_string<i8>>::empty(id) || <basic_string<i8>>::empty(&raw const hit.key) {
                continue;
            }
            VectorHit::push_back_move_move_3(MapHit::index(hits, id), &raw mut hit);
        }
        let r = Builder::rng(b);
        let t = Builder::tree(b);
        let mut applied: i32 = 0;
        rt::object!(basic_string<i8>, description = <basic_string<i8>>::construct());
        for probe in rt::each(VectorExploreProbe::begin_const(probes).__i, VectorExploreProbe::end_const(probes).__i) {
            let statement = RuntimeAssistedMutator::find_probe(b, *PROBE_FUNCTION.p(), &raw const (*probe).id);
            if statement.is_null() {
                continue;
            }
            let slot = Builder::slot_of(b, statement);
            if !BuilderSlot::valid(&raw const slot) {
                continue;
            }
            rt::scoped!(VectorStatementPtrAllocator, replacement = VectorStatementPtrAllocator::new());
            let it = MapHit::find(hits, &raw const (*probe).id);
            if ne::<basic_string<i8>, VectorHit, __tree_node<ValueTypeHit, PairStringBasicStringConstHit>>(
                it,
                MapHit::end(hits),
            ) && !VectorHit::empty(&raw const (*__map_iterator::<TreeIteratorHit>::arrow(&raw const it)).second)
            {
                rt::object!(GenContext, gen_ = make_gen_context(b, &raw const slot, (*ctx).generators, (*ctx).env));
                let mut cg = CodeGen::new(gen_);
                let found = &raw mut (*__map_iterator::<TreeIteratorHit>::arrow(&raw const it)).second;
                let install: i32 = 1 + if VectorHit::size(found) > 1
                    && Random::chance(r, Tunable::call(PROBING_SECOND_INSTALL_CHANCE.p()))
                {
                    1
                } else {
                    0
                };
                rt::object!(done = SetStringString::construct());
                for _ in 0..install {
                    let mut hit = VectorHit::index(found, Random::index(r, VectorHit::size(found))) as *const Hit;
                    if !SetStringString::insert::<
                        TreeNodeI8CharTraitsString,
                        basic_string<i8>,
                        (),
                        UniquePtrStringTreeNode,
                    >(done, &raw const (*hit).key)
                    .second
                    {
                        continue;
                    }
                    if <basic_string<i8>>::starts_with_str(&raw const (*hit).key, c"Symbol.".as_ptr()) {
                        VectorStatementPtrAllocator::push_back_move_move(
                            &raw mut replacement,
                            expr_stmt(
                                t,
                                assign(
                                    t,
                                    target(
                                        t,
                                        <basic_string<i8>>::to_string_view(&raw const (*probe).variable),
                                        &raw const (*hit).key,
                                    ),
                                    symbol_hook(&raw mut cg, t, &raw const (*hit).key),
                                    AssignOp::Assign,
                                ) as *mut Expression,
                            ) as *mut Statement,
                        );
                    } else if Random::chance(r, Tunable::call(PROBING_ACCESSOR_CHANCE.p())) {
                        // Object.defineProperty(v, "key", {get() {...}, set(x) {...},
                        // configurable: true})
                        rt::object!(
                            getter_body =
                                VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<
                                    *mut Statement,
                                > {
                                    __begin: &[return_(
                                        t,
                                        select_property_value(gen_, &raw mut cg, t, &raw const (*hit).key)
                                    ) as *mut Statement]
                                        as *const [*mut Statement; 1]
                                        as *const *mut Statement,
                                    __size: 1
                                })
                        );
                        rt::scoped!(VectorNodePtrAllocator, descriptor = VectorNodePtrAllocator::new());
                        VectorNodePtrAllocator::push_back_move_move(
                            &raw mut descriptor,
                            method(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"get".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                function(
                                    t,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: rt::EMPTY.as_ptr(),
                                        __size: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                                    &mut rt::scoped(VectorStatementPtrAllocator::new_move(getter_body)).0,
                                    false,
                                    false,
                                ),
                            ) as *mut Node,
                        );
                        if eq_str(&raw const (*hit).kind, c"set".as_ptr()) || Random::coin(r) {
                            let param = Builder::fresh_name(
                                b,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"x".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                            );
                            rt::scoped!(VectorStatementPtrAllocator, setter_body = VectorStatementPtrAllocator::new());
                            let sink = CodeGen::target(&raw mut cg);
                            if !sink.is_null() {
                                VectorStatementPtrAllocator::push_back_move_move(
                                    &raw mut setter_body,
                                    expr_stmt(
                                        t,
                                        assign(t, sink, ast_builder::id(t, param) as *mut Expression, AssignOp::Assign)
                                            as *mut Expression,
                                    ) as *mut Statement,
                                );
                            }
                            {
                                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                                rt::temp!(t_4, VectorStringViewAllocator);
                                rt::temp!(t_3, VectorStatementPtrAllocator);
                                VectorNodePtrAllocator::push_back_move_move(
                                    &raw mut descriptor,
                                    method(
                                        t,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"set".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        function(
                                            t,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: rt::EMPTY.as_ptr(),
                                                __size: 0,
                                                _of: std::marker::PhantomData,
                                            },
                                            {
                                                VectorStringViewAllocator::construct_from_initializer_list(
                                                    t_4.p(),
                                                    InitializerListStringView {
                                                        __begin: {
                                                            t_2 = [param];
                                                            &raw const t_2
                                                        }
                                                            as *const basic_string_view<i8, CharTraitsI8>,
                                                        __size: 1,
                                                    },
                                                );
                                                t_4.live()
                                            },
                                            {
                                                *t_3.p() = VectorStatementPtrAllocator::new_move(&raw mut setter_body);
                                                t_3.live()
                                            },
                                            false,
                                            false,
                                        ),
                                    ) as *mut Node,
                                );
                            }
                        }
                        VectorNodePtrAllocator::push_back_move_move(
                            &raw mut descriptor,
                            prop(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"configurable".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                bool_(t, true) as *mut Expression,
                            ) as *mut Node,
                        );
                        VectorNodePtrAllocator::push_back_move_move(
                            &raw mut descriptor,
                            prop(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"enumerable".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                bool_(t, Random::coin(r)) as *mut Expression,
                            ) as *mut Node,
                        );
                        {
                            rt::temp!(t_2, VectorNodePtrAllocator);
                            let mut t_3 = rt::room!([*mut Expression; 3]);
                            rt::temp!(t_4, VectorExpressionPtrAllocator);
                            VectorStatementPtrAllocator::push_back_move_move(
                                &raw mut replacement,
                                expr_stmt(
                                    t,
                                    call_method(
                                        t,
                                        ast_builder::id(
                                            t,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"Object".as_ptr(),
                                                __size: 6,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"defineProperty".as_ptr(),
                                            __size: 14,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                t_4.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin: {
                                                        t_3 = [
                                                            ast_builder::id(
                                                                t,
                                                                <basic_string<i8>>::to_string_view(
                                                                    &raw const (*probe).variable,
                                                                ),
                                                            )
                                                                as *mut Expression,
                                                            key_expression(t, &raw const (*hit).key),
                                                            object(t, {
                                                                *t_2.p() = VectorNodePtrAllocator::new_move(
                                                                    &raw mut descriptor,
                                                                );
                                                                t_2.live()
                                                            })
                                                                as *mut Expression,
                                                        ];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut Expression,
                                                    __size: 3,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ) as *mut Expression,
                                ) as *mut Statement,
                            );
                        }
                    } else {
                        VectorStatementPtrAllocator::push_back_move_move(
                            &raw mut replacement,
                            expr_stmt(
                                t,
                                assign(
                                    t,
                                    target(
                                        t,
                                        <basic_string<i8>>::to_string_view(&raw const (*probe).variable),
                                        &raw const (*hit).key,
                                    ),
                                    select_property_value(gen_, &raw mut cg, t, &raw const (*hit).key),
                                    AssignOp::Assign,
                                ) as *mut Expression,
                            ) as *mut Statement,
                        );
                    }
                    if !<basic_string<i8>>::empty(description) {
                        <basic_string<i8>>::add_assign_2(description, c"; ".as_ptr());
                    }
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_5, basic_string<i8>);
                        add_move(
                            t_5.p(),
                            {
                                add_move_str(
                                    t_4.p(),
                                    {
                                        add_move(
                                            t_3.p(),
                                            {
                                                add_str_string(t_2.p(), &raw const (*probe).variable, c" ".as_ptr());
                                                t_2.live()
                                            },
                                            &raw const (*hit).kind,
                                        );
                                        t_3.live()
                                    },
                                    c" ".as_ptr(),
                                );
                                t_4.live()
                            },
                            &raw const (*hit).key,
                        );
                        <basic_string<i8>>::add_assign(description, t_5.live());
                    }
                }
                if !VectorStatementPtrAllocator::empty(&raw const replacement) {
                    applied = applied.wrapping_add(1);
                }
            }
            Builder::remove(b, &raw const slot);
            if !VectorStatementPtrAllocator::empty(&raw const replacement) {
                Builder::insert_all(b, &raw const slot, &raw const replacement);
            }
        }
        if !detail.is_null() {
            {
                rt::temp!(t_2, basic_string<i8>);
                add_str(t_2.p(), c"installed ".as_ptr(), description);
                <basic_string<i8>>::assign_move(detail, t_2.live());
            }
        }
        applied
    }
}

pub static APPLY_HIT: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"PROBE_HIT: ".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    });
