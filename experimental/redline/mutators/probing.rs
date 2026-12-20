// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/probing.cc, experimental/redline/mutators/probing.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::string_printf;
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
use crate::experimental::redline::mutators::explore::{ExploreProbe, RuntimeAssistedMutator};
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::map;
use crate::lib::algorithm::{CallWithOps, find_wrap_iter_2, stable_sort};
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapHit, MapI32StringView, MapIteratorHit, MapIteratorI32StringView, ne};
use crate::lib::memory::{Delete, allocator};
use crate::lib::set::SetStringString;
use crate::lib::string::{add_copy, add_copy_copy_str, add_str_copy, add_str_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::{TreeNodeI32StringView, __tree_node};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::utility::{PairStringBasicStringHit, pair};
use crate::lib::vector::{VectorBuilderSlot, vector};
use crate::opaque::ValueTypeHit;
use crate::src::base::lazy_instance::Construct;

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ProbingMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RuntimeAssistedMutator::destroy(this as *mut RuntimeAssistedMutator); }
}

rt::forward!(ProbingMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub static PROBE_FUNCTION: rt::Const<string_view> = rt::Const::new(string_view::of(c"__redline_probe"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutatorVtable {
    pub destroy: unsafe fn(*mut ProbingMutator),
    pub delete: unsafe fn(*mut ProbingMutator),
    pub description: unsafe fn(*const ProbingMutator) -> string_view,
    pub mutate: unsafe fn(*mut ProbingMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ProbingMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut ProbingMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const ProbingMutator) -> string_view,
    pub apply: unsafe fn(
        *mut ProbingMutator,
        *mut Builder,
        *const vector<ExploreProbe, allocator<ExploreProbe>>,
        *const string,
        *mut MutationContext,
        *mut string,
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
        _ => !eq((*v).name, string_view::of(c"arguments")) && !eq((*v).name, string_view::of(c"undefined")),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hit {
    /// "get" or "set"
    pub kind: string,
    pub key: string,
}

impl Hit {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { kind: string::new_move(&raw mut (*other).kind), key: string::new_move(&raw mut (*other).key) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).key);
        string::destroy(&raw mut (*this).kind);
    }
}

rt::forward!(Hit as NewWithZone<*mut Hit, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(Hit as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for Hit {
    #[inline(always)]
    unsafe fn destroy(this: *mut Hit) { Hit::destroy(this) }
}

/// `v.key = value`, `v["key"] = value`, or `v[Symbol.name] = value`.
pub unsafe fn target(t: *mut Tree, variable: string_view, key: *const string) -> *mut Expression {
    let object = id(t, variable) as *mut Expression;
    if string::starts_with_str(key, c"Symbol.".as_ptr()) {
        return {
            rt::temp!(t_2, string);
            index(
                t,
                object,
                member(
                    t,
                    id(t, string_view::of(c"Symbol")) as *mut Expression,
                    string::to_string_view({
                        string::substr(t_2.p(), key, 7, usize::MAX);
                        t_2.live()
                    }),
                ) as *mut Expression,
            ) as *mut Expression
        };
    }
    if is_identifier_name(string::to_string_view(key)) {
        return member(t, object, string::to_string_view(key)) as *mut Expression;
    }
    index(t, object, str_(t, string::to_string_view(key)) as *mut Expression) as *mut Expression
}

pub unsafe fn key_expression(t: *mut Tree, key: *const string) -> *mut Expression {
    if string::starts_with_str(key, c"Symbol.".as_ptr()) {
        return {
            rt::temp!(t_2, string);
            member(
                t,
                id(t, string_view::of(c"Symbol")) as *mut Expression,
                string::to_string_view({
                    string::substr(t_2.p(), key, 7, usize::MAX);
                    t_2.live()
                }),
            ) as *mut Expression
        };
    }
    str_(t, string::to_string_view(key)) as *mut Expression
}

/// A function suitable as the value of a well-known symbol property.
pub unsafe fn symbol_hook(cg: *mut CodeGen, t: *mut Tree, key: *const string) -> *mut Expression {
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    if eq_str(key, c"Symbol.iterator".as_ptr()) || eq_str(key, c"Symbol.asyncIterator".as_ptr()) {
        // function*() { yield <value>; yield <value>; }
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            expr_stmt(t, yield_(t, CodeGen::value(cg, JsType::Unknown, 1), false) as *mut Expression) as *mut Statement,
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            expr_stmt(t, yield_(t, CodeGen::value(cg, JsType::Unknown, 1), false) as *mut Expression) as *mut Statement,
        );
        return function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
            eq_str(key, c"Symbol.asyncIterator".as_ptr()),
            /* is_generator= */ true,
        ) as *mut Expression;
    }
    if eq_str(key, c"Symbol.hasInstance".as_ptr()) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            return_(t, CodeGen::boolean(cg)) as *mut Statement,
        );
        return function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[string_view::of(c"v")]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
            false,
            false,
        ) as *mut Expression;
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
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        return_(t, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Statement,
    );
    function(
        t,
        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[
            string_view::of(c"hint"),
        ])))
        .0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
        false,
        false,
    ) as *mut Expression
}

impl ProbingMutator {
    pub unsafe fn construct(this: *mut Self) {
        RuntimeAssistedMutator::construct(
            this as *mut RuntimeAssistedMutator,
            &mut rt::scoped(string::with_s(c"Probing".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"finds which missing properties a program asks an object for and installs them"),
            2.0,
            false,
            1,
        );
        *(this as *mut *const rt::Table) = rt::table!(PROBING_MUTATOR_VTABLE);
    }
}

rt::forward!(ProbingMutator as Construct: construct(this: *mut Self) = Self::construct);

impl ProbingMutator {
    pub unsafe fn runtime(this: *const Self) -> string_view { string_view::from_s(PROBE_RUNTIME.p() as *const i8) }
}

pub static PROBING_MAX_PROBES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_max_probes() {
    Tunable::construct(
        PROBING_MAX_PROBES.p(),
        string_view::of(c"mutators.Probing.max_probes"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most variables probed per application"),
    );
}

pub static PROBING_ATTEMPTS_PER_PROBE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_attempts_per_probe() {
    Tunable::construct(
        PROBING_ATTEMPTS_PER_PROBE.p(),
        string_view::of(c"mutators.Probing.attempts_per_probe"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"slot draws per wanted probe before giving up"),
    );
}

pub static PROBING_UNREFERENCED_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_unreferenced_candidate_chance() {
    Tunable::construct(
        PROBING_UNREFERENCED_CANDIDATE_CHANCE.p(),
        string_view::of(c"mutators.Probing.unreferenced_candidate_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a variable the program never references is still a probe candidate"),
    );
}

impl ProbingMutator {
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        vector::<ExploreProbe, allocator<ExploreProbe>>::clear_2(&raw mut (*ctx).probes);
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Builder::insertion_slots(b));
        if vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots) {
            return false;
        }
        // A probe only learns something if the program goes on to use the
        // object: weight candidates by how often they are referenced.
        rt::object!(references = MapI32StringView::construct());
        let scopes = Builder::scopes(b);
        {
            rt::local!(range, vector<*mut Node, allocator<*mut Node>>);
            {
                rt::temp!(t, function_3<*mut Node>);
                <function_3<*mut Node>>::construct_2::<ProbingMutatorMutateClosure>(
                    t.p(),
                    ProbingMutatorMutateClosure { scopes },
                );
                Builder::collect(range, b, t.live());
            }
            let _range = rt::guard(range);
            for n in rt::values(
                vector::<*mut Node, allocator<*mut Node>>::begin_mut(range).__i,
                vector::<*mut Node, allocator<*mut Node>>::end_mut(range).__i,
            ) {
                let p = MapI32StringView::index_copy_2(references, &raw const (*Node::cast_mut::<Identifier>(n)).name);
                *p = (*p).wrapping_add(1);
            }
        }
        let wanted: i32 =
            1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROBING_MAX_PROBES.p()).wrapping_sub(1), 0.5));
        rt::scoped!(VectorBuilderSlot, insertions = VectorBuilderSlot::new());
        rt::scoped!(vector<string, allocator<string>>, probed = vector::<string, allocator<string>>::new());
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(PROBING_ATTEMPTS_PER_PROBE.p()).wrapping_mul(wanted)
            && (vector::<ExploreProbe, allocator<ExploreProbe>>::size(&raw const (*ctx).probes) as i32) < wanted
        {
            'next: {
                let slot = vector::<BuilderSlot, allocator<BuilderSlot>>::index_mut(
                    slots,
                    Random::index(r, vector::<BuilderSlot, allocator<BuilderSlot>>::size(slots)),
                ) as *const BuilderSlot;
                rt::object!(BuilderContext, syntax = Builder::context_at_slot(b, slot));
                if (*syntax).in_class_field {
                    break 'next;
                }
                rt::object!(vector<Variable, allocator<Variable>>, visible = Builder::visible_at_slot(b, slot));
                rt::scoped!(
                    vector<*const Variable, allocator<*const Variable>>,
                    candidates = vector::<*const Variable, allocator<*const Variable>>::new()
                );
                rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::new());
                for v in rt::each(
                    vector::<Variable, allocator<Variable>>::begin_mut(visible).__i,
                    vector::<Variable, allocator<Variable>>::end_mut(visible).__i,
                ) {
                    if !probe_worthy(v) {
                        continue;
                    }
                    if !eq_wrap_iter::<string>(
                        find_wrap_iter_2::<string, string>(
                            vector::<string, allocator<string>>::begin_mut(&raw mut probed),
                            vector::<string, allocator<string>>::end_mut(&raw mut probed),
                            &rt::scoped(string::with_t((*v).name, rt::zeroed!(allocator<i8>))).0,
                        ),
                        vector::<string, allocator<string>>::end_mut(&raw mut probed),
                    ) {
                        continue;
                    }
                    let it = MapI32StringView::find_mut_3(references, &raw const (*v).name);
                    let uses: i32 = if map::eq::<string_view, i32, TreeNodeI32StringView>(
                        it,
                        MapI32StringView::end_mut(references),
                    ) {
                        0
                    } else {
                        (*MapIteratorI32StringView::arrow(&raw const it)).second
                    };
                    if uses == 0 && !Random::chance(r, Tunable::call(PROBING_UNREFERENCED_CANDIDATE_CHANCE.p())) {
                        continue;
                    }
                    vector::<*const Variable, allocator<*const Variable>>::push_back_move(&raw mut candidates, v);
                    vector::<f64, allocator<f64>>::push_back_move(&raw mut weights, 1.0 + uses as f64);
                }
                if vector::<*const Variable, allocator<*const Variable>>::empty(&raw const candidates) {
                    break 'next;
                }
                let target = *vector::<*const Variable, allocator<*const Variable>>::index_mut(
                    &raw mut candidates,
                    Random::weighted(r, &raw const weights),
                );
                rt::scoped!(ExploreProbe, probe = ExploreProbe::new());
                {
                    rt::temp!(t, string);
                    string_printf(t.p(), c"p%u".as_ptr(), rt::va!((Random::next(r) % 100000) as u32));
                    string::assign_move(&raw mut probe.id, t.live());
                }
                string::assign_move(
                    &raw mut probe.variable,
                    &mut rt::scoped(string::with_t((*target).name, rt::zeroed!(allocator<i8>))).0,
                );
                VectorBuilderSlot::emplace_back::<*const BuilderSlot, *mut Statement, *const BuilderSlot, *mut Statement>(
                    &raw mut insertions,
                    slot,
                    RuntimeAssistedMutator::make_probe(
                        Builder::tree(b),
                        *PROBE_FUNCTION.p(),
                        &raw const probe,
                        &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                    ),
                );
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                    &raw mut probed,
                    &raw const probe.variable,
                );
                vector::<ExploreProbe, allocator<ExploreProbe>>::push_back_move_6(
                    &raw mut (*ctx).probes,
                    &raw mut probe,
                );
            }
            attempt += 1;
        }
        if vector::<ExploreProbe, allocator<ExploreProbe>>::empty(&raw const (*ctx).probes) {
            return false;
        }
        stable_sort::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, ProbingMutatorMutateClosure_2, 0>(
            VectorBuilderSlot::begin_mut(&raw mut insertions),
            VectorBuilderSlot::end_mut(&raw mut insertions),
            ProbingMutatorMutateClosure_2 { _empty: 0 },
        );
        let mut begin = VectorBuilderSlot::begin_mut(&raw mut insertions);
        let end = VectorBuilderSlot::end_mut(&raw mut insertions);
        while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(begin, end) {
            let parts = begin.deref();
            let slot = &raw mut (*parts).first;
            let statement = &raw mut (*parts).second;
            Builder::insert(b, slot, *statement);
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut begin);
        }
        string::assign_str_2(&raw mut (*ctx).detail, c"probing".as_ptr());
        for p in rt::each(
            vector::<ExploreProbe, allocator<ExploreProbe>>::begin_mut(&raw mut (*ctx).probes).__i,
            vector::<ExploreProbe, allocator<ExploreProbe>>::end_mut(&raw mut (*ctx).probes).__i,
        ) {
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), c" ".as_ptr(), &raw const (*p).variable);
                string::add_assign(&raw mut (*ctx).detail, t.live());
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
        let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(n);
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

rt::forward!(ProbingMutatorMutateClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);
rt::forward!(ProbingMutatorMutateClosure_2 as CallWithOps<*const pair<BuilderSlot, *mut Statement>, *const pair<BuilderSlot, *mut Statement>, bool, pair<BuilderSlot, *mut Statement>, pair<BuilderSlot, *mut Statement>, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, x: *const pair<BuilderSlot, *mut Statement>, y: *const pair<BuilderSlot, *mut Statement>) -> bool = Self::call);

pub static PROBING_SECOND_INSTALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_second_install_chance() {
    Tunable::construct(
        PROBING_SECOND_INSTALL_CHANCE.p(),
        string_view::of(c"mutators.Probing.second_install_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of installing a second missing property when several were asked for"),
    );
}

pub static PROBING_ACCESSOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_accessor_chance() {
    Tunable::construct(
        PROBING_ACCESSOR_CHANCE.p(),
        string_view::of(c"mutators.Probing.accessor_chance"),
        0.35,
        0.0,
        1.0,
        string_view::of(c"probability of installing a missing property as a getter/setter rather than a plain value"),
    );
}

pub static PROBING_REUSE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_reuse_function_chance() {
    Tunable::construct(
        PROBING_REUSE_FUNCTION_CHANCE.p(),
        string_view::of(c"mutators.Probing.reuse_function_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that a callable property gets a visible function variable rather than a new function",
        ),
    );
}

pub static PROBING_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_method_max_statements() {
    Tunable::construct(
        PROBING_METHOD_MAX_STATEMENTS.p(),
        string_view::of(c"mutators.Probing.method_max_statements"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in a new callable property"),
    );
}

/// Whether the engine or a builtin expects a function when it reads `key`.
pub unsafe fn is_callable_property(key: string_view) -> bool {
    eq(key, string_view::of(c"valueOf"))
        || eq(key, string_view::of(c"toString"))
        || eq(key, string_view::of(c"constructor"))
        || eq(key, string_view::of(c"then"))
        || eq(key, string_view::of(c"next"))
        || eq(key, string_view::of(c"get"))
        || eq(key, string_view::of(c"set"))
}

pub unsafe fn select_property_value(
    gen_: *mut GenContext,
    cg: *mut CodeGen,
    t: *mut Tree,
    key: *const string,
) -> *mut Expression {
    if !is_callable_property(string::to_string_view(key)) {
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
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut icg,
            nested,
            Random::small_count(r, Tunable::as_int(PROBING_METHOD_MAX_STATEMENTS.p()), 0.5)
        )
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, CodeGen::value(&raw mut icg, JsType::Unknown, 1)) as *mut Statement,
    );
    function(
        t,
        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
        false,
    ) as *mut Expression
}

impl ProbingMutator {
    pub unsafe fn apply(
        this: *mut Self,
        b: *mut Builder,
        probes: *const vector<ExploreProbe, allocator<ExploreProbe>>,
        fuzzout: *const string,
        ctx: *mut MutationContext,
        detail: *mut string,
    ) -> i32 {
        rt::object!(hits = MapHit::construct());
        let mut start: usize = 0;
        while start < string::size(fuzzout) {
            let mut nl = string::find_2(fuzzout, b'\n' as i8, start);
            if nl == usize::MAX {
                nl = string::size(fuzzout);
            }
            let line = string_view::with_s(string::data(fuzzout).add(start), nl.wrapping_sub(start));
            start = nl.wrapping_add(1);
            if !line.starts_with_2(*APPLY_HIT.p()) {
                continue;
            }
            rt::scoped!(JsonValue, json = JsonValue::new());
            rt::scoped!(string, error = string::new());
            if !JsonValue::parse(line.substr_i8(11, usize::MAX), &raw mut json, &raw mut error) {
                continue;
            }
            if !JsonValue::is_object(&raw const json) {
                continue;
            }
            rt::object!(
                string,
                id = JsonValue::get_string(
                    &raw const json,
                    string_view::of(c"id"),
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
                )
            );
            let mut hit = rt::room!(Hit);
            JsonValue::get_string(
                &raw mut hit.kind,
                &raw const json,
                string_view::of(c"kind"),
                string_view::of(c"get"),
            );
            JsonValue::get_string(
                &raw mut hit.key,
                &raw const json,
                string_view::of(c"key"),
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            );
            let _hit = rt::guard(&raw mut hit);
            if string::empty(id) || string::empty(&raw const hit.key) {
                continue;
            }
            vector::<Hit, allocator<Hit>>::push_back_move_6(MapHit::index_copy_hit(hits, id), &raw mut hit);
        }
        let r = Builder::rng(b);
        let t = Builder::tree(b);
        let mut applied: i32 = 0;
        rt::scoped!(string, description = string::new());
        for probe in rt::each(
            vector::<ExploreProbe, allocator<ExploreProbe>>::begin(probes).__i,
            vector::<ExploreProbe, allocator<ExploreProbe>>::end(probes).__i,
        ) {
            let statement = RuntimeAssistedMutator::find_probe(b, *PROBE_FUNCTION.p(), &raw const (*probe).id);
            if statement.is_null() {
                continue;
            }
            let slot = Builder::slot_of(b, statement);
            if !BuilderSlot::valid(&raw const slot) {
                continue;
            }
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                replacement = vector::<*mut Statement, allocator<*mut Statement>>::new()
            );
            let it = MapHit::find_mut_string(hits, &raw const (*probe).id);
            if ne::<string, vector<Hit, allocator<Hit>>, __tree_node<ValueTypeHit, PairStringBasicStringHit>>(
                it,
                MapHit::end_mut(hits),
            ) && !vector::<Hit, allocator<Hit>>::empty(&raw const (*MapIteratorHit::arrow(&raw const it)).second)
            {
                rt::object!(GenContext, gen_ = make_gen_context(b, &raw const slot, (*ctx).generators, (*ctx).env));
                let mut cg = CodeGen::new(gen_);
                let found = &raw mut (*MapIteratorHit::arrow(&raw const it)).second;
                let install: i32 = 1 + if vector::<Hit, allocator<Hit>>::size(found) > 1
                    && Random::chance(r, Tunable::call(PROBING_SECOND_INSTALL_CHANCE.p()))
                {
                    1
                } else {
                    0
                };
                rt::object!(done = SetStringString::construct());
                for _ in 0..install {
                    let mut hit = vector::<Hit, allocator<Hit>>::index_mut(
                        found,
                        Random::index(r, vector::<Hit, allocator<Hit>>::size(found)),
                    ) as *const Hit;
                    if !SetStringString::insert_copy_string(done, &raw const (*hit).key).second {
                        continue;
                    }
                    if string::starts_with_str(&raw const (*hit).key, c"Symbol.".as_ptr()) {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            &raw mut replacement,
                            expr_stmt(
                                t,
                                assign(
                                    t,
                                    target(
                                        t,
                                        string::to_string_view(&raw const (*probe).variable),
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
                        rt::scoped!(
                            vector<*mut Statement, allocator<*mut Statement>>,
                            getter_body = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                                initializer_list::of(&[return_(
                                    t,
                                    select_property_value(gen_, &raw mut cg, t, &raw const (*hit).key)
                                ) as *mut Statement])
                            )
                        );
                        rt::scoped!(
                            vector<*mut Node, allocator<*mut Node>>,
                            descriptor = vector::<*mut Node, allocator<*mut Node>>::new()
                        );
                        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                            &raw mut descriptor,
                            method(
                                t,
                                string_view::of(c"get"),
                                function(
                                    t,
                                    string_view {
                                        __data: rt::EMPTY.as_ptr(),
                                        __size: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(
                                        &raw mut getter_body,
                                    ))
                                    .0,
                                    false,
                                    false,
                                ),
                            ) as *mut Node,
                        );
                        if eq_str(&raw const (*hit).kind, c"set".as_ptr()) || Random::coin(r) {
                            let param = Builder::fresh_name(b, string_view::of(c"x"));
                            rt::scoped!(
                                vector<*mut Statement, allocator<*mut Statement>>,
                                setter_body = vector::<*mut Statement, allocator<*mut Statement>>::new()
                            );
                            let sink = CodeGen::target(&raw mut cg);
                            if !sink.is_null() {
                                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                                    &raw mut setter_body,
                                    expr_stmt(
                                        t,
                                        assign(t, sink, ast_builder::id(t, param) as *mut Expression, AssignOp::Assign)
                                            as *mut Expression,
                                    ) as *mut Statement,
                                );
                            }
                            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                                &raw mut descriptor,
                                method(
                                    t,
                                    string_view::of(c"set"),
                                    function(
                                        t,
                                        string_view {
                                            __data: rt::EMPTY.as_ptr(),
                                            __size: 0,
                                            _of: std::marker::PhantomData,
                                        },
                                        &mut rt::scoped(
                                            vector::<string_view, allocator<string_view>>::from_initializer_list(
                                                initializer_list::of(&[param]),
                                            ),
                                        )
                                        .0,
                                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(
                                            &raw mut setter_body,
                                        ))
                                        .0,
                                        false,
                                        false,
                                    ),
                                ) as *mut Node,
                            );
                        }
                        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                            &raw mut descriptor,
                            prop(t, string_view::of(c"configurable"), bool_(t, true) as *mut Expression) as *mut Node,
                        );
                        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                            &raw mut descriptor,
                            prop(t, string_view::of(c"enumerable"), bool_(t, Random::coin(r)) as *mut Expression)
                                as *mut Node,
                        );
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            &raw mut replacement,
                            expr_stmt(
                                t,
                                call_method(
                                    t,
                                    ast_builder::id(t, string_view::of(c"Object")) as *mut Expression,
                                    string_view::of(c"defineProperty"),
                                    &mut rt::scoped(
                                        vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                            initializer_list::of(&[
                                                ast_builder::id(t, string::to_string_view(&raw const (*probe).variable))
                                                    as *mut Expression,
                                                key_expression(t, &raw const (*hit).key),
                                                object(
                                                    t,
                                                    &mut rt::scoped(
                                                        vector::<*mut Node, allocator<*mut Node>>::new_move(
                                                            &raw mut descriptor,
                                                        ),
                                                    )
                                                    .0,
                                                ) as *mut Expression,
                                            ]),
                                        ),
                                    )
                                    .0,
                                ) as *mut Expression,
                            ) as *mut Statement,
                        );
                    } else {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            &raw mut replacement,
                            expr_stmt(
                                t,
                                assign(
                                    t,
                                    target(
                                        t,
                                        string::to_string_view(&raw const (*probe).variable),
                                        &raw const (*hit).key,
                                    ),
                                    select_property_value(gen_, &raw mut cg, t, &raw const (*hit).key),
                                    AssignOp::Assign,
                                ) as *mut Expression,
                            ) as *mut Statement,
                        );
                    }
                    if !string::empty(&raw const description) {
                        string::add_assign_2(&raw mut description, c"; ".as_ptr());
                    }
                    {
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_5, string);
                        add_copy(
                            t_5.p(),
                            {
                                add_str_string(
                                    t_2.p(),
                                    {
                                        add_copy(
                                            t_3.p(),
                                            {
                                                add_copy_copy_str(t_4.p(), &raw const (*probe).variable, c" ".as_ptr());
                                                t_4.live()
                                            },
                                            &raw const (*hit).kind,
                                        );
                                        t_3.live()
                                    },
                                    c" ".as_ptr(),
                                );
                                t_2.live()
                            },
                            &raw const (*hit).key,
                        );
                        string::add_assign(&raw mut description, t_5.live());
                    }
                }
                if !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const replacement) {
                    applied = applied.wrapping_add(1);
                }
            }
            Builder::remove(b, &raw const slot);
            if !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const replacement) {
                Builder::insert_all(b, &raw const slot, &raw const replacement);
            }
        }
        if !detail.is_null() {
            {
                rt::temp!(t_5, string);
                add_str_copy(t_5.p(), c"installed ".as_ptr(), &raw const description);
                string::assign_move(detail, t_5.live());
            }
        }
        applied
    }
}

pub static APPLY_HIT: rt::Const<string_view> = rt::Const::new(string_view::of(c"PROBE_HIT: "));
