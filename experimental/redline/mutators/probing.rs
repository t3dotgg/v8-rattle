// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/probing.cc, experimental/redline/mutators/probing.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    assign, bool_, call_method, expr_stmt, function, id, index, member, method, object, prop, return_, str_, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, Variable, js_type};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{AssignOp, Expression, Identifier, Node, Statement};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::generators::make_gen_context;
use crate::experimental::redline::mutators::explore::{ExploreProbe, RuntimeAssistedMutator};
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::map;
use crate::lib::algorithm::{find_ptr_wrap_iter, stable_sort};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{MapHit, MapI32StringView, ne};
use crate::lib::memory::allocator;
use crate::lib::set::SetStringString;
use crate::lib::string::{add_str_copy, add_string, add_string_copy, add_string_string_copy, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBuilderSlot, vector};
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(ProbingMutator, base: RuntimeAssistedMutator);

impl ProbingMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProbingMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { RuntimeAssistedMutator::destroy(self); }
}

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
    type_info: ptr::null(),
    slots: ProbingMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut RuntimeAssistedMutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
        runtime: |p0| unsafe { (*p0).runtime() },
        apply: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).apply(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
        },
    },
},));

/// Reports each missing property an object is asked for, once, as
/// "PROBE_HIT: {"id": ..., "kind": "get"|"set", "key": ...}". Well-known
/// symbols are reported by their description ("Symbol.toPrimitive").
pub static PROBE_RUNTIME: rt::Const<[i8; 2430]> = rt::Const::new(rt::chars(b"const __redline_probe = (function() {\n  const ReflectGet = Reflect.get;\n  const ReflectSet = Reflect.set;\n  const ReflectHas = Reflect.has;\n  const ObjectGetPrototypeOf = Object.getPrototypeOf;\n  const ObjectSetPrototypeOf = Object.setPrototypeOf;\n  const ProxyConstructor = Proxy;\n  const JSONStringify = JSON.stringify;\n  const emit = typeof redline === 'function' ? function(s) { redline('REDLINE_PRINT', s); }\n                                              : function(s) {};\n  const seen = {__proto__: null};\n  let reporting = false;\n  function record(id, kind, target, key) {\n    if (reporting) return;\n    reporting = true;\n    try {\n      if (ReflectHas(target, key) &&\n          (kind !== 'get' ||\n           (key !== 'valueOf' && key !== 'toString' && key !== 'constructor'))) {\n        return;\n      }\n      let name = key;\n      if (typeof key === 'symbol') {\n        const d = key.description;\n        if (typeof d !== 'string' || d.length < 8 || d.substring(0, 7) !== 'Symbol.') return;\n        name = d;\n      } else if (typeof key !== 'string' || key.length === 0 || key.length > 40) {\n        return;\n      }\n      const token = id + '|' + kind + '|' + name;\n      if (seen[token]) return;\n      seen[token] = true;\n      emit('PROBE_HIT: ' + JSONStringify({id: id, kind: kind, key: name}));\n    } catch (e) {\n    } finally {\n      reporting = false;\n    }\n  }\n  function probe(id, v) {\n    if (v === null || (typeof v !== 'object' && typeof v !== 'function')) return;\n    let proto, newProto;\n    const handler = {\n      get(target, key, receiver) {\n        if (key === '__proto__' && receiver === v) return proto;\n        if (receiver === newProto) return ReflectGet(target, key);\n        record(id, 'get', target, key);\n        return ReflectGet(target, key, receiver);\n      },\n      set(target, key, value, receiver) {\n        if (receiver === newProto) return ReflectSet(target, key, value);\n        record(id, 'set', target, key);\n        return ReflectSet(target, key, value, receiver);\n      },\n      has(target, key) {\n        record(id, 'get', target, key);\n        return ReflectHas(target, key);\n      },\n    };\n    try {\n      proto = ObjectGetPrototypeOf(v);\n      newProto = new ProxyConstructor(proto === null ? {__proto__: null} : proto, handler);\n      ObjectSetPrototypeOf(v, newProto);\n    } catch (e) {}\n  }\n  return probe;\n})();\ntry { %NeverOptimizeFunction(__redline_probe); } catch (e) {}\n"));

pub unsafe fn probe_worthy(v: Ptr<Variable>) -> bool {
    match v.type_ {
        js_type::NUMBER | js_type::STRING | js_type::BOOLEAN | js_type::BIGINT | js_type::SYMBOL | js_type::NULLISH => {
            false
        }
        _ => !eq(v.name, string_view::of(c"arguments")) && !eq(v.name, string_view::of(c"undefined")),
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { kind: string::new_move(other.kind.p()), key: string::new_move(other.key.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.key.destroy();
        self.kind.destroy();
    }
}

rt::forward!(Hit as NewWithZone<Ptr<Hit>, false, (), (), (), false>: new(other: Ptr<Hit>) -> Self = Self::new_move);

impl rt::Destroy for Hit {
    #[inline(always)]
    unsafe fn destroy(this: *mut Hit) { Hit::destroy(&*this) }
}

/// `v.key = value`, `v["key"] = value`, or `v[Symbol.name] = value`.
pub unsafe fn target(t: Ptr<Tree>, variable: string_view, key: Ptr<string>) -> Ptr<Expression> {
    let object = id(t, variable).cast::<Expression>();
    if key.starts_with_str(c"Symbol.".p()) {
        let a = id(t, string_view::of(c"Symbol")).cast::<Expression>();
        rt::object!(string, t_2 = key.substr(7, usize::MAX));
        return index(t, object, member(t, a, t_2.to_basic_string_view()).cast()).cast();
    }
    if is_identifier_name(key.to_basic_string_view()) {
        return member(t, object, key.to_basic_string_view()).cast();
    }
    index(t, object, str_(t, key.to_basic_string_view()).cast()).cast()
}

pub unsafe fn key_expression(t: Ptr<Tree>, key: Ptr<string>) -> Ptr<Expression> {
    if key.starts_with_str(c"Symbol.".p()) {
        let a = id(t, string_view::of(c"Symbol")).cast::<Expression>();
        rt::object!(string, t_2 = key.substr(7, usize::MAX));
        return member(t, a, t_2.to_basic_string_view()).cast();
    }
    str_(t, key.to_basic_string_view()).cast()
}

/// A function suitable as the value of a well-known symbol property.
pub unsafe fn symbol_hook(cg: Ptr<CodeGen>, t: Ptr<Tree>, key: Ptr<string>) -> Ptr<Expression> {
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if eq_str(key, c"Symbol.iterator".p()) || eq_str(key, c"Symbol.asyncIterator".p()) {
        // function*() { yield <value>; yield <value>; }
        body.push_back_move(expr_stmt(t, yield_(t, cg.value(js_type::UNKNOWN, 1), false).cast()).cast());
        body.push_back_move(expr_stmt(t, yield_(t, cg.value(js_type::UNKNOWN, 1), false).cast()).cast());
        return function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            eq_str(key, c"Symbol.asyncIterator".p()),
            /* is_generator= */ true,
        )
        .cast();
    }
    if eq_str(key, c"Symbol.hasInstance".p()) {
        body.push_back_move(return_(t, cg.boolean()).cast());
        return function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[string_view::of(c"v")]))).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            false,
            false,
        )
        .cast();
    }
    if eq_str(key, c"Symbol.species".p()) {
        return cg.callable();
    }
    if eq_str(key, c"Symbol.toStringTag".p()) {
        return cg.string();
    }
    if eq_str(key, c"Symbol.isConcatSpreadable".p()) {
        return cg.boolean();
    }
    // Symbol.toPrimitive and the string/regexp hooks: a function returning a
    // value.
    body.push_back_move(return_(t, cg.value(js_type::UNKNOWN, 1)).cast());
    function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[string_view::of(c"hint")]))).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
        false,
        false,
    )
    .cast()
}

impl ProbingMutator {
    pub unsafe fn construct(&self) {
        RuntimeAssistedMutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Probing".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"finds which missing properties a program asks an object for and installs them"),
            2.0,
            false,
            1,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PROBING_MUTATOR_VTABLE));
    }

    pub unsafe fn runtime(&self) -> string_view { string_view::from_value(PROBE_RUNTIME.p().cast()) }
}

pub static PROBING_MAX_PROBES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_max_probes() {
    PROBING_MAX_PROBES.p().construct(
        string_view::of(c"mutators.Probing.max_probes"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most variables probed per application"),
    );
}

pub static PROBING_ATTEMPTS_PER_PROBE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_attempts_per_probe() {
    PROBING_ATTEMPTS_PER_PROBE.p().construct(
        string_view::of(c"mutators.Probing.attempts_per_probe"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"slot draws per wanted probe before giving up"),
    );
}

pub static PROBING_UNREFERENCED_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_unreferenced_candidate_chance() {
    PROBING_UNREFERENCED_CANDIDATE_CHANCE.p().construct(
        string_view::of(c"mutators.Probing.unreferenced_candidate_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a variable the program never references is still a probe candidate"),
    );
}

impl ProbingMutator {
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        ctx.probes.clear_2();
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = b.insertion_slots());
        if slots.empty() {
            return false;
        }
        // A probe only learns something if the program goes on to use the
        // object: weight candidates by how often they are referenced.
        rt::object!(references = MapI32StringView::construct());
        {
            let scopes = b.scopes();
            rt::object!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                range = b.collect(Ptr::to(
                    &mut rt::scoped::<function_2<*mut Node>>(rt::function!(move |n: Ptr<Node>| -> bool {
                        let id = n.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                        !id.is_null() && scopes.is_reference(id)
                    }))
                    .0
                ))
            );
            for n in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let p = references.index_copy_3((*n).cast_mut::<Identifier>().name.p());
                *p.m() = (*p).wrapping_add(1);
            }
        }
        let wanted: i32 = 1i32.wrapping_add(r.small_count(PROBING_MAX_PROBES.p().as_int().wrapping_sub(1), 0.5));
        rt::scoped!(VectorBuilderSlot, insertions = VectorBuilderSlot::new());
        rt::scoped!(vector<string, allocator<string>>, probed = vector::<string, allocator<string>>::new());
        let mut attempt: i32 = 0;
        while attempt < PROBING_ATTEMPTS_PER_PROBE.p().as_int().wrapping_mul(wanted)
            && (ctx.probes.size() as i32) < wanted
        {
            'next: {
                let slot = slots.index_mut(r.index(slots.size()));
                rt::object!(BuilderContext, syntax = b.context_at_slot(slot));
                if syntax.in_class_field {
                    break 'next;
                }
                rt::object!(vector<Variable, allocator<Variable>>, visible = b.visible_at_slot(slot));
                rt::scoped!(
                    vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
                    candidates = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
                );
                rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::new());
                for v in rt::each(visible.begin_mut().__i, visible.end_mut().__i) {
                    if !probe_worthy(v) {
                        continue;
                    }
                    if !eq_wrap_iter(
                        find_ptr_wrap_iter(
                            probed.begin_mut(),
                            probed.end_mut(),
                            Ptr::to(&mut rt::scoped(string::with_string_view(v.name, rt::zeroed!(allocator<i8>))).0),
                        ),
                        probed.end_mut(),
                    ) {
                        continue;
                    }
                    let it = references.find_mut(v.name.p());
                    let uses: i32 = if map::eq(it, references.end_mut()) { 0 } else { it.arrow().second };
                    if uses == 0 && !r.chance(PROBING_UNREFERENCED_CANDIDATE_CHANCE.p().call()) {
                        continue;
                    }
                    candidates.push_back_move(v);
                    weights.push_back_move(1.0 + uses as f64);
                }
                if candidates.empty() {
                    break 'next;
                }
                let target = *candidates.index_mut(r.weighted(weights.p()));
                rt::scoped!(ExploreProbe, probe = ExploreProbe::new());
                {
                    rt::object!(string, t = string_printf(c"p%u".p(), rt::va!((r.next() % 100000) as u32)));
                    probe.id.assign_move(t);
                }
                probe.variable.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_string_view(target.name, rt::zeroed!(allocator<i8>))).0,
                ));
                insertions.emplace_back_with_2_args::<Ptr<BuilderSlot>, Ptr<Statement>, _, _>(
                    slot,
                    RuntimeAssistedMutator::make_probe(
                        b.tree(),
                        *PROBE_FUNCTION.p(),
                        probe.p(),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    ),
                );
                probed.push_back_copy_3(probe.variable.p());
                ctx.probes.push_back_move_2(probe.p());
            }
            attempt += 1;
        }
        if ctx.probes.empty() {
            return false;
        }
        stable_sort::<_, _, 0>(insertions.begin_mut(), insertions.end_mut(), ProbingMutatorMutateClosure { _empty: 0 });
        let begin = insertions.begin_mut();
        let end = insertions.end_mut();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let slot = parts.first.p();
            let statement = parts.second.p();
            b.insert(slot, *statement);
            begin.inc();
        }
        ctx.detail.assign_str_2(c"probing".p());
        for p in rt::each(ctx.probes.begin_mut().__i, ctx.probes.end_mut().__i) {
            rt::object!(string, t = add_str_copy(c" ".p(), p.variable.p()));
            ctx.detail.add_assign(t);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutatorMutateClosure {
    pub _empty: u8,
}

impl ProbingMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        x: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        y: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    ) -> bool {
        x.first.index > y.first.index
    }
}

pub static PROBING_SECOND_INSTALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_second_install_chance() {
    PROBING_SECOND_INSTALL_CHANCE.p().construct(
        string_view::of(c"mutators.Probing.second_install_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of installing a second missing property when several were asked for"),
    );
}

pub static PROBING_ACCESSOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_accessor_chance() {
    PROBING_ACCESSOR_CHANCE.p().construct(
        string_view::of(c"mutators.Probing.accessor_chance"),
        0.35,
        0.0,
        1.0,
        string_view::of(c"probability of installing a missing property as a getter/setter rather than a plain value"),
    );
}

pub static PROBING_REUSE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_probing_reuse_function_chance() {
    PROBING_REUSE_FUNCTION_CHANCE.p().construct(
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
    PROBING_METHOD_MAX_STATEMENTS.p().construct(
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
    gen_: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    t: Ptr<Tree>,
    key: Ptr<string>,
) -> Ptr<Expression> {
    if !is_callable_property(key.to_basic_string_view()) {
        return cg.value(js_type::UNKNOWN, 1);
    }
    let r = gen_.rng();
    if r.chance(PROBING_REUSE_FUNCTION_CHANCE.p().call()) {
        let fn_ = cg.variable(if eq_str(key, c"constructor".p()) { js_type::CLASS } else { js_type::FUNCTION });
        if !fn_.is_null() {
            return fn_.cast();
        }
    }
    rt::object!(GenContext, nested = gen_.nested(true, false, false, false));
    let icg = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = icg.body(nested, r.small_count(PROBING_METHOD_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    body.push_back_move(return_(t, icg.value(js_type::UNKNOWN, 1)).cast());
    function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
        false,
    )
    .cast()
}

impl ProbingMutator {
    pub unsafe fn apply(
        &self,
        b: Ptr<Builder>,
        probes: Ptr<vector<ExploreProbe, allocator<ExploreProbe>>>,
        fuzzout: Ptr<string>,
        ctx: Ptr<MutationContext>,
        detail: Ptr<string>,
    ) -> i32 {
        rt::object!(hits = MapHit::construct());
        let mut start: usize = 0;
        while start < fuzzout.size() {
            let mut nl = fuzzout.find_2(b'\n' as i8, start);
            if nl == usize::MAX {
                nl = fuzzout.size();
            }
            let line = string_view::with_value(fuzzout.data().add(start), nl.wrapping_sub(start));
            start = nl.wrapping_add(1);
            if !line.starts_with_2(*APPLY_HIT.p()) {
                continue;
            }
            rt::scoped!(JsonValue, json = JsonValue::new());
            rt::scoped!(string, error = string::new());
            if !JsonValue::parse(line.substr_i8(11, usize::MAX), json.p(), error.p()) {
                continue;
            }
            if !json.is_object() {
                continue;
            }
            rt::object!(
                string,
                id = json.get_string(
                    string_view::of(c"id"),
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
                )
            );
            let mut hit = rt::room!(Hit);
            json.get_string(hit.kind.p(), string_view::of(c"kind"), string_view::of(c"get"));
            json.get_string(
                hit.key.p(),
                string_view::of(c"key"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            );
            let _hit = rt::guard(hit.p());
            if id.empty() || hit.key.empty() {
                continue;
            }
            hits.index_copy_string_2(id).push_back_move_2(hit.p());
        }
        let r = b.rng();
        let t = b.tree();
        let mut applied: i32 = 0;
        rt::scoped!(string, description = string::new());
        for probe in rt::each(probes.begin().__i, probes.end().__i) {
            let statement = RuntimeAssistedMutator::find_probe(b, *PROBE_FUNCTION.p(), probe.id.p());
            if statement.is_null() {
                continue;
            }
            let slot = b.slot_of(statement);
            if !slot.valid() {
                continue;
            }
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                replacement = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            let it = hits.find_mut(probe.id.p());
            if ne(it, hits.end_mut()) && !it.arrow().second.empty() {
                rt::object!(GenContext, gen_ = make_gen_context(b, slot.p(), ctx.generators, ctx.env));
                let mut cg = CodeGen::new(gen_);
                let found = it.arrow().second.p();
                let install: i32 =
                    1 + if found.size() > 1 && r.chance(PROBING_SECOND_INSTALL_CHANCE.p().call()) { 1 } else { 0 };
                rt::object!(done = SetStringString::construct());
                for _ in 0..install {
                    let mut hit = found.index_mut(r.index(found.size()));
                    if !done.insert_copy_3(hit.key.p()).second {
                        continue;
                    }
                    if hit.key.starts_with_str(c"Symbol.".p()) {
                        replacement.push_back_move(
                            expr_stmt(
                                t,
                                assign(
                                    t,
                                    target(t, probe.variable.to_basic_string_view(), hit.key.p()),
                                    symbol_hook(cg.p(), t, hit.key.p()),
                                    AssignOp::Assign,
                                )
                                .cast(),
                            )
                            .cast(),
                        );
                    } else if r.chance(PROBING_ACCESSOR_CHANCE.p().call()) {
                        // Object.defineProperty(v, "key", {get() {...}, set(x) {...},
                        // configurable: true})
                        rt::scoped!(
                            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                            getter_body = vector::from_initializer_list(initializer_list::of(&[return_(
                                t,
                                select_property_value(gen_, cg.p(), t, hit.key.p())
                            )
                            .cast()]))
                        );
                        rt::scoped!(
                            vector<Ptr<Node>, allocator<Ptr<Node>>>,
                            descriptor = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
                        );
                        descriptor.push_back_move(
                            method(
                                t,
                                string_view::of(c"get"),
                                function(
                                    t,
                                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                                    Ptr::to(&mut rt::scoped(vector::new_move(getter_body.p())).0),
                                    false,
                                    false,
                                ),
                            )
                            .cast(),
                        );
                        if eq_str(hit.kind.p(), c"set".p()) || r.coin() {
                            let param = b.fresh_name(string_view::of(c"x"));
                            rt::scoped!(
                                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                                setter_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
                            );
                            let sink = cg.target();
                            if !sink.is_null() {
                                setter_body.push_back_move(
                                    expr_stmt(
                                        t,
                                        assign(t, sink, ast_builder::id(t, param).cast(), AssignOp::Assign).cast(),
                                    )
                                    .cast(),
                                );
                            }
                            descriptor.push_back_move(
                                method(
                                    t,
                                    string_view::of(c"set"),
                                    function(
                                        t,
                                        string_view {
                                            __data: Ptr::new(rt::EMPTY.as_ptr()),
                                            __size: 0,
                                            _of: PhantomData,
                                        },
                                        Ptr::to(
                                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                                param,
                                            ])))
                                            .0,
                                        ),
                                        Ptr::to(&mut rt::scoped(vector::new_move(setter_body.p())).0),
                                        false,
                                        false,
                                    ),
                                )
                                .cast(),
                            );
                        }
                        descriptor
                            .push_back_move(prop(t, string_view::of(c"configurable"), bool_(t, true).cast()).cast());
                        descriptor
                            .push_back_move(prop(t, string_view::of(c"enumerable"), bool_(t, r.coin()).cast()).cast());
                        replacement.push_back_move(
                            expr_stmt(
                                t,
                                call_method(
                                    t,
                                    ast_builder::id(t, string_view::of(c"Object")).cast(),
                                    string_view::of(c"defineProperty"),
                                    Ptr::to(
                                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                            ast_builder::id(t, probe.variable.to_basic_string_view()).cast(),
                                            key_expression(t, hit.key.p()),
                                            object(t, Ptr::to(&mut rt::scoped(vector::new_move(descriptor.p())).0))
                                                .cast(),
                                        ])))
                                        .0,
                                    ),
                                )
                                .cast(),
                            )
                            .cast(),
                        );
                    } else {
                        replacement.push_back_move(
                            expr_stmt(
                                t,
                                assign(
                                    t,
                                    target(t, probe.variable.to_basic_string_view(), hit.key.p()),
                                    select_property_value(gen_, cg.p(), t, hit.key.p()),
                                    AssignOp::Assign,
                                )
                                .cast(),
                            )
                            .cast(),
                        );
                    }
                    if !description.empty() {
                        description.add_assign_2(c"; ".p());
                    }
                    rt::object!(string, t_4 = add_string_copy(probe.variable.p(), c" ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_4, hit.kind.p()));
                    rt::object!(string, t_2 = add_string(t_3, c" ".p()));
                    rt::object!(string, t_5 = add_string_string_copy(t_2, hit.key.p()));
                    description.add_assign(t_5);
                }
                if !replacement.empty() {
                    applied = applied.wrapping_add(1);
                }
            }
            b.remove(slot.p());
            if !replacement.empty() {
                b.insert_all(slot.p(), replacement.p());
            }
        }
        if !detail.is_null() {
            rt::object!(string, t_5 = add_str_copy(c"installed ".p(), description.p()));
            detail.assign_move(t_5);
        }
        applied
    }
}

pub static APPLY_HIT: rt::Const<string_view> = rt::Const::new(string_view::of(c"PROBE_HIT: "));
