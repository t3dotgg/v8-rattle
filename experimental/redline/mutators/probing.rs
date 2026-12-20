// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/probing.cc, experimental/redline/mutators/probing.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__algorithm::stable_sort::stable_sort_825a;
use crate::experimental::redline::core_::ast_builder::{
    Assign, Bool, CallMethod, ExprStmt, Function, Id, Index, Member, Method, Object, Prop, Return, Str, Yield,
};
use crate::experimental::redline::core_::builder::{Builder, Builder_Context, Builder_Slot, Variable, js_type};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{Expression, Identifier, Node, Statement, assign_op};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::generators::MakeGenContext;
use crate::experimental::redline::mutators::explore::{ExploreProbe, RuntimeAssistedMutator};
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter_pair_Slot_Statement_ptr_ptr};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_60b0, __tree_iterator_a6a2};
use crate::lib::__utility::pair::{
    __Cr_get_T_598_ee0ff, __Cr_get_T_598_fcd71, pair, pair_const_string_vector_Hit, pair_const_string_view_i32,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Slot_60d2d,
    __Cr_vector_Statement_ptr_35b77, vector_ExploreProbe, vector_Hit, vector_Variable, vector_const_Variable_ptr,
    vector_f64, vector_pair_Slot_Statement_ptr, vector_string, vector_string_view,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_string_vector_Hit, map_string_view_i32,
};
use crate::lib::set::set_string;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::opaque::{__value_type_string_vector_Hit, __value_type_string_view_i32};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_string_ptr_string;

/// Reports each missing property an object is asked for, once, as
/// "PROBE_HIT: {"id": ..., "kind": "get"|"set", "key": ...}". Well-known
/// symbols are reported by their description ("Symbol.toPrimitive").
pub static kProbeRuntime: rt::Const<[i8; 2430]> = rt::Const::new(rt::chars(b"const __redline_probe = (function() {\n  const ReflectGet = Reflect.get;\n  const ReflectSet = Reflect.set;\n  const ReflectHas = Reflect.has;\n  const ObjectGetPrototypeOf = Object.getPrototypeOf;\n  const ObjectSetPrototypeOf = Object.setPrototypeOf;\n  const ProxyConstructor = Proxy;\n  const JSONStringify = JSON.stringify;\n  const emit = typeof redline === 'function' ? function(s) { redline('REDLINE_PRINT', s); }\n                                              : function(s) {};\n  const seen = {__proto__: null};\n  let reporting = false;\n  function record(id, kind, target, key) {\n    if (reporting) return;\n    reporting = true;\n    try {\n      if (ReflectHas(target, key) &&\n          (kind !== 'get' ||\n           (key !== 'valueOf' && key !== 'toString' && key !== 'constructor'))) {\n        return;\n      }\n      let name = key;\n      if (typeof key === 'symbol') {\n        const d = key.description;\n        if (typeof d !== 'string' || d.length < 8 || d.substring(0, 7) !== 'Symbol.') return;\n        name = d;\n      } else if (typeof key !== 'string' || key.length === 0 || key.length > 40) {\n        return;\n      }\n      const token = id + '|' + kind + '|' + name;\n      if (seen[token]) return;\n      seen[token] = true;\n      emit('PROBE_HIT: ' + JSONStringify({id: id, kind: kind, key: name}));\n    } catch (e) {\n    } finally {\n      reporting = false;\n    }\n  }\n  function probe(id, v) {\n    if (v === null || (typeof v !== 'object' && typeof v !== 'function')) return;\n    let proto, newProto;\n    const handler = {\n      get(target, key, receiver) {\n        if (key === '__proto__' && receiver === v) return proto;\n        if (receiver === newProto) return ReflectGet(target, key);\n        record(id, 'get', target, key);\n        return ReflectGet(target, key, receiver);\n      },\n      set(target, key, value, receiver) {\n        if (receiver === newProto) return ReflectSet(target, key, value);\n        record(id, 'set', target, key);\n        return ReflectSet(target, key, value, receiver);\n      },\n      has(target, key) {\n        record(id, 'get', target, key);\n        return ReflectHas(target, key);\n      },\n    };\n    try {\n      proto = ObjectGetPrototypeOf(v);\n      newProto = new ProxyConstructor(proto === null ? {__proto__: null} : proto, handler);\n      ObjectSetPrototypeOf(v, newProto);\n    } catch (e) {}\n  }\n  return probe;\n})();\ntry { %NeverOptimizeFunction(__redline_probe); } catch (e) {}\n"));

pub unsafe fn ProbeWorthy(v: *const Variable) -> bool {
    match (*v).type_ {
        js_type::kNumber
        | js_type::kString
        | js_type::kBoolean
        | js_type::kBigInt
        | js_type::kSymbol
        | js_type::kNullish => false,
        _ => {
            !op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) && !op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"undefined".as_ptr(),
                    __size_: 9,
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

impl rt::Destroy for Hit {
    #[inline(always)]
    unsafe fn destroy(this: *mut Hit) { Hit::dtor(this) }
}

impl Hit {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind, &raw mut (*p1).kind);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).key, &raw mut (*p1).key);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).key);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kind);
    }
}

/// `v.key = value`, `v["key"] = value`, or `v[Symbol.name] = value`.
pub unsafe fn Target(
    t: *mut Tree,
    variable: basic_string_view<i8, char_traits_i8>,
    key: *const basic_string<i8>,
) -> *mut Expression {
    let object = Id(t, variable) as *mut Expression;
    if <basic_string<i8>>::starts_with(key, c"Symbol.".as_ptr()) {
        return {
            rt::temp!(t_1, basic_string<i8>);
            Index(
                t,
                object,
                Member(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Symbol".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    <basic_string<i8>>::to_string_view({
                        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), key, 7, usize::MAX);
                        t_1.live()
                    }),
                ) as *mut Expression,
            ) as *mut Expression
        };
    }
    if IsIdentifierName(<basic_string<i8>>::to_string_view(key)) {
        return Member(t, object, <basic_string<i8>>::to_string_view(key)) as *mut Expression;
    }
    Index(t, object, Str(t, <basic_string<i8>>::to_string_view(key)) as *mut Expression) as *mut Expression
}

pub unsafe fn KeyExpression(t: *mut Tree, key: *const basic_string<i8>) -> *mut Expression {
    if <basic_string<i8>>::starts_with(key, c"Symbol.".as_ptr()) {
        return {
            rt::temp!(t_1, basic_string<i8>);
            Member(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                <basic_string<i8>>::to_string_view({
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), key, 7, usize::MAX);
                    t_1.live()
                }),
            ) as *mut Expression
        };
    }
    Str(t, <basic_string<i8>>::to_string_view(key)) as *mut Expression
}

/// A function suitable as the value of a well-known symbol property.
pub unsafe fn SymbolHook(cg: *mut CodeGen, t: *mut Tree, key: *const basic_string<i8>) -> *mut Expression {
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    if op_eq_i8_char_traits_i8_allocator_i8(key, c"Symbol.iterator".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(key, c"Symbol.asyncIterator".as_ptr())
    {
        // function*() { yield <value>; yield <value>; }
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            ExprStmt(t, Yield(t, CodeGen::Value(cg, js_type::kUnknown, 1), false) as *mut Expression) as *mut Statement,
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            ExprStmt(t, Yield(t, CodeGen::Value(cg, js_type::kUnknown, 1), false) as *mut Expression) as *mut Statement,
        );
        return Function(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
            op_eq_i8_char_traits_i8_allocator_i8(key, c"Symbol.asyncIterator".as_ptr()),
            /* is_generator= */ true,
        ) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(key, c"Symbol.hasInstance".as_ptr()) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            Return(t, CodeGen::Boolean(cg)) as *mut Statement,
        );
        return {
            let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_1, vector_string_view);
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            Function(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_2 = [basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"v".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                }];
                                &raw const t_2
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
                {
                    *t_3.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body);
                    t_3.live()
                },
                false,
                false,
            ) as *mut Expression
        };
    }
    if op_eq_i8_char_traits_i8_allocator_i8(key, c"Symbol.species".as_ptr()) {
        return CodeGen::Callable(cg);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(key, c"Symbol.toStringTag".as_ptr()) {
        return CodeGen::String_(cg);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(key, c"Symbol.isConcatSpreadable".as_ptr()) {
        return CodeGen::Boolean(cg);
    }
    // Symbol.toPrimitive and the string/regexp hooks: a function returning a
    // value.
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Return(t, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Statement,
    );
    {
        let mut t_5 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_4, vector_string_view);
        rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
        Function(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            {
                vector_string_view::__Cr_ctor_T_494ed(
                    t_4.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_5 = [basic_string_view::<i8, char_traits_i8> {
                                __data_: c"hint".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            }];
                            &raw const t_5
                        } as *const basic_string_view<i8, char_traits_i8>,
                        __size_: 1,
                    },
                );
                t_4.live()
            },
            {
                *t_6.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body);
                t_6.live()
            },
            false,
            false,
        ) as *mut Expression
    }
}

impl ProbingMutator {
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Probing".as_ptr(), rt::zeroed!(allocator<i8>));
            RuntimeAssistedMutator::ctor(
                this as *mut RuntimeAssistedMutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"finds which missing properties a program asks an object for and installs them".as_ptr(),
                    __size_: 77,
                    _of: std::marker::PhantomData,
                },
                2.0,
                false,
                1,
            );
        }
        *(this as *mut *const rt::Table) = &raw const ProbingMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn runtime(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(kProbeRuntime.p() as *const i8)
    }
}

pub static kProbingMaxProbes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProbingMaxProbes() {
    Tunable::ctor(
        kProbingMaxProbes.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Probing.max_probes".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most variables probed per application".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProbingAttemptsPerProbe: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProbingAttemptsPerProbe() {
    Tunable::ctor(
        kProbingAttemptsPerProbe.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Probing.attempts_per_probe".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"slot draws per wanted probe before giving up".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProbingUnreferencedCandidateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProbingUnreferencedCandidateChance() {
    Tunable::ctor(
        kProbingUnreferencedCandidateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Probing.unreferenced_candidate_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a variable the program never references is still a probe candidate".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

impl ProbingMutator {
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        vector_ExploreProbe::__Cr_clear_a3dc7(&raw mut (*ctx).probes);
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Builder::InsertionSlots(slots, b);
        let _slots = rt::guard(slots);
        if __Cr_vector_Slot_60d2d::empty(slots) {
            return false;
        }
        // A probe only learns something if the program goes on to use the
        // object: weight candidates by how often they are referenced.
        rt::local!(references, map_string_view_i32);
        map_string_view_i32::ctor(references);
        let _references = rt::guard(references);
        let scopes = Builder::scopes(b);
        {
            rt::local!(range_1, __Cr_vector_Node_ptr_bfb49);
            {
                rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
                <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_fdee4(
                    t_1.p(),
                    ProbingMutator_Mutate_Lambda_197 { scopes },
                );
                Builder::Collect(range_1, b, t_1.live());
            }
            let _range_1 = rt::guard(range_1);
            for n in rt::values(
                __Cr_vector_Node_ptr_bfb49::begin(range_1).__i_,
                __Cr_vector_Node_ptr_bfb49::end(range_1).__i_,
            ) {
                let p_2 = map_string_view_i32::op_index_string_view_ref(
                    references,
                    &raw const (*Node::Cast::<Identifier>(n)).name,
                );
                *p_2 = (*p_2).wrapping_add(1);
            }
        }
        let wanted: i32 =
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kProbingMaxProbes.p()).wrapping_sub(1), 0.5));
        let mut insertions = vector_pair_Slot_Statement_ptr::new();
        let _insertions = rt::guard(&raw mut insertions);
        let mut probed = vector_string::new();
        let _probed = rt::guard(&raw mut probed);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kProbingAttemptsPerProbe.p()).wrapping_mul(wanted)
            && (vector_ExploreProbe::size(&raw const (*ctx).probes) as i32) < wanted
        {
            'next: {
                let slot =
                    __Cr_vector_Slot_60d2d::op_index(slots, Random::Index(r, __Cr_vector_Slot_60d2d::size(slots)))
                        as *const Builder_Slot;
                rt::local!(syntax, Builder_Context);
                Builder::ContextAtSlot(syntax, b, slot);
                let _syntax = rt::guard(syntax);
                if (*syntax).in_class_field {
                    break 'next;
                }
                rt::local!(visible, vector_Variable);
                Builder::VisibleAtSlot(visible, b, slot);
                let _visible = rt::guard(visible);
                let mut candidates = vector_const_Variable_ptr::new();
                let _candidates = rt::guard(&raw mut candidates);
                let mut weights = vector_f64::new();
                let _weights = rt::guard(&raw mut weights);
                for v in rt::each(vector_Variable::begin(visible).__i_, vector_Variable::end(visible).__i_) {
                    if !ProbeWorthy(v) {
                        continue;
                    }
                    if {
                        rt::temp!(t_3, basic_string<i8>);
                        !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                            find___wrap_iter_string_ptr_string(
                                vector_string::begin(&raw mut probed),
                                vector_string::end(&raw mut probed),
                                {
                                    <basic_string<i8>>::ctor_string_view_0(
                                        t_3.p(),
                                        (*v).name,
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            ),
                            vector_string::end(&raw mut probed),
                        )
                    } {
                        continue;
                    }
                    let it = map_string_view_i32::find_string_view_ref(references, &raw const (*v).name);
                    let uses: i32 = if __Cr_op_eq_T_T_414b9::<
                        basic_string_view<i8, char_traits_i8>,
                        i32,
                        __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
                    >(
                        it,
                        map_string_view_i32::end::<
                            __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
                        >(references),
                    ) {
                        0
                    } else {
                        (*__map_iterator::<__tree_iterator_a6a2>::__Cr_op_arrow_const_f7497(&raw const it)).second
                    };
                    if uses == 0 && !Random::Chance(r, Tunable::call(kProbingUnreferencedCandidateChance.p())) {
                        continue;
                    }
                    vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut candidates, v);
                    vector_f64::__Cr_push_back_T_780bf(&raw mut weights, 1.0 + uses as f64);
                }
                if vector_const_Variable_ptr::empty(&raw const candidates) {
                    break 'next;
                }
                let target =
                    *vector_const_Variable_ptr::op_index(&raw mut candidates, Random::Weighted(r, &raw const weights));
                rt::local!(probe, ExploreProbe);
                ExploreProbe::ctor(probe);
                let _probe = rt::guard(probe);
                {
                    rt::temp!(t_4, basic_string<i8>);
                    StringPrintf(t_4.p(), c"p%u".as_ptr(), rt::va!((Random::Next(r) % 100000) as u32));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*probe).id, t_4.live());
                }
                {
                    rt::temp!(t_5, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(t_5.p(), (*target).name, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*probe).variable, t_5.live());
                }
                vector_pair_Slot_Statement_ptr::emplace_back_Slot_ref(
                    &raw mut insertions,
                    slot,
                    RuntimeAssistedMutator::MakeProbe(
                        Builder::tree(b),
                        *ProbingMutator_kProbeFunction.p(),
                        probe,
                        &rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                    ),
                );
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut probed, &raw const (*probe).variable);
                vector_ExploreProbe::push_back_ExploreProbe_ref(&raw mut (*ctx).probes, probe);
            }
            attempt = attempt.wrapping_add(1);
        }
        if vector_ExploreProbe::empty(&raw const (*ctx).probes) {
            return false;
        }
        stable_sort_825a(
            vector_pair_Slot_Statement_ptr::begin(&raw mut insertions),
            vector_pair_Slot_Statement_ptr::end(&raw mut insertions),
            ProbingMutator_Mutate_Lambda_250 { _empty: 0 },
        );
        let mut begin_3 = vector_pair_Slot_Statement_ptr::begin(&raw mut insertions);
        let end_3 = vector_pair_Slot_Statement_ptr::end(&raw mut insertions);
        while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(begin_3, end_3) {
            let parts = begin_3.op_deref();
            let slot = __Cr_get_T_598_fcd71::<Builder_Slot, *mut Statement>(parts);
            let statement = __Cr_get_T_598_ee0ff::<Builder_Slot, *mut Statement>(parts);
            Builder::Insert(b, slot, *statement);
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut begin_3);
        }
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"probing".as_ptr());
        for p in rt::each(
            vector_ExploreProbe::begin(&raw mut (*ctx).probes).__i_,
            vector_ExploreProbe::end(&raw mut (*ctx).probes).__i_,
        ) {
            {
                rt::temp!(t_6, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c" ".as_ptr(), &raw const (*p).variable);
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*ctx).detail, t_6.live());
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutator_Mutate_Lambda_197 {
    pub scopes: *mut ScopeAnalysis,
}

impl ProbingMutator_Mutate_Lambda_197 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::As::<Identifier, { Identifier::kKind }>(n);
        !id.is_null() && ScopeAnalysis::IsReference((*this).scopes, id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutator_Mutate_Lambda_250 {
    pub _empty: u8,
}

impl ProbingMutator_Mutate_Lambda_250 {
    #[inline]
    pub unsafe fn call_d3ce(
        this: *const Self,
        x: *const pair<Builder_Slot, *mut Statement>,
        y: *const pair<Builder_Slot, *mut Statement>,
    ) -> bool {
        (*x).first.index > (*y).first.index
    }
}

pub static kProbingSecondInstallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProbingSecondInstallChance() {
    Tunable::ctor(
        kProbingSecondInstallChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Probing.second_install_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of installing a second missing property when several were asked for".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProbingAccessorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProbingAccessorChance() {
    Tunable::ctor(
        kProbingAccessorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Probing.accessor_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.35,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of installing a missing property as a getter/setter rather than a plain value"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProbingReuseFunctionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProbingReuseFunctionChance() {
    Tunable::ctor(
        kProbingReuseFunctionChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Probing.reuse_function_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that a callable property gets a visible function variable rather than a new function"
                    .as_ptr(),
            __size_: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProbingMethodMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProbingMethodMaxStatements() {
    Tunable::ctor(
        kProbingMethodMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Probing.method_max_statements".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in a new callable property".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
    );
}

/// Whether the engine or a builtin expects a function when it reads `key`.
pub unsafe fn IsCallableProperty(key: basic_string_view<i8, char_traits_i8>) -> bool {
    op_eq_i8_char_traits_i8_1(
        key,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"valueOf".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        key,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"toString".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        key,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"constructor".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        key,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"then".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        key,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"next".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        key,
        basic_string_view::<i8, char_traits_i8> { __data_: c"get".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        key,
        basic_string_view::<i8, char_traits_i8> { __data_: c"set".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    )
}

pub unsafe fn SelectPropertyValue(
    gen_: *mut GenContext,
    cg: *mut CodeGen,
    t: *mut Tree,
    key: *const basic_string<i8>,
) -> *mut Expression {
    if !IsCallableProperty(<basic_string<i8>>::to_string_view(key)) {
        return CodeGen::Value(cg, js_type::kUnknown, 1);
    }
    let r = GenContext::rng(gen_);
    if Random::Chance(r, Tunable::call(kProbingReuseFunctionChance.p())) {
        let fn_ = CodeGen::Variable(
            cg,
            if op_eq_i8_char_traits_i8_allocator_i8(key, c"constructor".as_ptr()) {
                js_type::kClass
            } else {
                js_type::kFunction
            },
        );
        if !fn_.is_null() {
            return fn_ as *mut Expression;
        }
    }
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, gen_, true, false, false, false);
    let _nested = rt::guard(nested);
    let mut icg = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kProbingMethodMaxStatements.p()), 0.5),
    );
    let _body = rt::guard(body);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Return(t, CodeGen::Value(&raw mut icg, js_type::kUnknown, 1)) as *mut Statement,
    );
    Function(
        t,
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        false,
        false,
    ) as *mut Expression
}

impl ProbingMutator {
    pub unsafe fn Apply(
        this: *mut Self,
        b: *mut Builder,
        probes: *const vector_ExploreProbe,
        fuzzout: *const basic_string<i8>,
        ctx: *mut MutationContext,
        detail: *mut basic_string<i8>,
    ) -> i32 {
        rt::local!(hits, map_string_vector_Hit);
        map_string_vector_Hit::ctor(hits);
        let _hits = rt::guard(hits);
        let mut start: usize = 0;
        while start < <basic_string<i8>>::__Cr_size_const_a6eef(fuzzout) {
            let mut nl = <basic_string<i8>>::find(fuzzout, b'\n' as i8, start);
            if nl == usize::MAX {
                nl = <basic_string<i8>>::__Cr_size_const_a6eef(fuzzout);
            }
            let line = basic_string_view::<i8, char_traits_i8>::new_T(
                <basic_string<i8>>::__Cr_data_const_40dc9(fuzzout).add(start),
                nl.wrapping_sub(start),
            );
            start = nl.wrapping_add(1);
            if !line.__Cr_starts_with_string_view_const_5617b(*ProbingMutator_Apply_kHit.p()) {
                continue;
            }
            rt::local!(json, JsonValue);
            JsonValue::ctor(json);
            let _json = rt::guard(json);
            rt::local!(error, basic_string<i8>);
            <basic_string<i8>>::ctor(error);
            let _error = rt::guard(error);
            if !JsonValue::Parse(line.__Cr_substr_usize_usize_const_620df(11, usize::MAX), json, error) {
                continue;
            }
            if !JsonValue::is_object(json) {
                continue;
            }
            rt::local!(id, basic_string<i8>);
            JsonValue::GetString(
                id,
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"id".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
            );
            let _id = rt::guard(id);
            let mut hit = rt::room!(Hit);
            JsonValue::GetString(
                &raw mut hit.kind,
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"kind".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"get".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
            );
            JsonValue::GetString(
                &raw mut hit.key,
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"key".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
            );
            let _hit = rt::guard(&raw mut hit);
            if <basic_string<i8>>::__Cr_empty_const_672c8(id)
                || <basic_string<i8>>::__Cr_empty_const_672c8(&raw const hit.key)
            {
                continue;
            }
            vector_Hit::push_back_Hit_ref(
                map_string_vector_Hit::__Cr_op_index_string_ref_9e5be(hits, id),
                &raw mut hit,
            );
        }
        let r = Builder::rng(b);
        let t = Builder::tree(b);
        let mut applied: i32 = 0;
        rt::local!(description, basic_string<i8>);
        <basic_string<i8>>::ctor(description);
        let _description = rt::guard(description);
        for probe in
            rt::each(vector_ExploreProbe::begin_const(probes).__i_, vector_ExploreProbe::end_const(probes).__i_)
        {
            let statement =
                RuntimeAssistedMutator::FindProbe(b, *ProbingMutator_kProbeFunction.p(), &raw const (*probe).id);
            if statement.is_null() {
                continue;
            }
            let slot = Builder::SlotOf(b, statement);
            if !Builder_Slot::valid(&raw const slot) {
                continue;
            }
            let mut replacement = __Cr_vector_Statement_ptr_35b77::new();
            let _replacement = rt::guard(&raw mut replacement);
            let it = map_string_vector_Hit::__Cr_find_string_ref_ad113(hits, &raw const (*probe).id);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                vector_Hit,
                __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
            >(
                it,
                map_string_vector_Hit::end::<
                    __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
                >(hits),
            ) && !vector_Hit::empty(
                &raw const (*__map_iterator::<__tree_iterator_60b0>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            ) {
                rt::local!(gen_, GenContext);
                MakeGenContext(gen_, b, &raw const slot, (*ctx).generators, (*ctx).env);
                let _gen = rt::guard(gen_);
                let mut cg = CodeGen::new(gen_);
                let found =
                    &raw mut (*__map_iterator::<__tree_iterator_60b0>::__Cr_op_arrow_const_f7497(&raw const it)).second;
                let install: i32 = 1i32.wrapping_add(
                    if vector_Hit::size(found) > 1 && Random::Chance(r, Tunable::call(kProbingSecondInstallChance.p()))
                    {
                        1
                    } else {
                        0
                    },
                );
                rt::local!(done, set_string);
                set_string::ctor(done);
                let _done = rt::guard(done);
                for _ in 0..install {
                    let mut hit = vector_Hit::op_index(found, Random::Index(r, vector_Hit::size(found))) as *const Hit;
                    if !set_string::__Cr_insert_string_ref_b454c(done, &raw const (*hit).key).second {
                        continue;
                    }
                    if <basic_string<i8>>::starts_with(&raw const (*hit).key, c"Symbol.".as_ptr()) {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            &raw mut replacement,
                            ExprStmt(
                                t,
                                Assign(
                                    t,
                                    Target(
                                        t,
                                        <basic_string<i8>>::to_string_view(&raw const (*probe).variable),
                                        &raw const (*hit).key,
                                    ),
                                    SymbolHook(&raw mut cg, t, &raw const (*hit).key),
                                    assign_op::kAssign,
                                ) as *mut Expression,
                            ) as *mut Statement,
                        );
                    } else if Random::Chance(r, Tunable::call(kProbingAccessorChance.p())) {
                        // Object.defineProperty(v, "key", {get() {...}, set(x) {...},
                        // configurable: true})
                        rt::local!(getter_body, __Cr_vector_Statement_ptr_35b77);
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            getter_body,
                            initializer_list::<*mut Statement> {
                                __begin_: &[Return(t, SelectPropertyValue(gen_, &raw mut cg, t, &raw const (*hit).key))
                                    as *mut Statement]
                                    as *const [*mut Statement; 1]
                                    as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        let _getter_body = rt::guard(getter_body);
                        let mut descriptor = __Cr_vector_Node_ptr_bfb49::new();
                        let _descriptor = rt::guard(&raw mut descriptor);
                        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                            &raw mut descriptor,
                            Method(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"get".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                Function(
                                    t,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: rt::EMPTY.as_ptr(),
                                        __size_: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    &mut rt::scoped(vector_string_view::new()).0,
                                    &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(getter_body)).0,
                                    false,
                                    false,
                                ),
                            ) as *mut Node,
                        );
                        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*hit).kind, c"set".as_ptr())
                            || Random::Coin(r)
                        {
                            let param = Builder::FreshName(
                                b,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"x".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                },
                            );
                            let mut setter_body = __Cr_vector_Statement_ptr_35b77::new();
                            let _setter_body = rt::guard(&raw mut setter_body);
                            let sink = CodeGen::Target(&raw mut cg);
                            if !sink.is_null() {
                                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                                    &raw mut setter_body,
                                    ExprStmt(
                                        t,
                                        Assign(t, sink, Id(t, param) as *mut Expression, assign_op::kAssign)
                                            as *mut Expression,
                                    ) as *mut Statement,
                                );
                            }
                            {
                                let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                                rt::temp!(t_1, vector_string_view);
                                rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                                    &raw mut descriptor,
                                    Method(
                                        t,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"set".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        Function(
                                            t,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: rt::EMPTY.as_ptr(),
                                                __size_: 0,
                                                _of: std::marker::PhantomData,
                                            },
                                            {
                                                vector_string_view::__Cr_ctor_T_494ed(
                                                    t_1.p(),
                                                    initializer_list_string_view {
                                                        __begin_: {
                                                            t_2 = [param];
                                                            &raw const t_2
                                                        }
                                                            as *const basic_string_view<i8, char_traits_i8>,
                                                        __size_: 1,
                                                    },
                                                );
                                                t_1.live()
                                            },
                                            {
                                                *t_3.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(
                                                    &raw mut setter_body,
                                                );
                                                t_3.live()
                                            },
                                            false,
                                            false,
                                        ),
                                    ) as *mut Node,
                                );
                            }
                        }
                        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                            &raw mut descriptor,
                            Prop(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"configurable".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                Bool(t, true) as *mut Expression,
                            ) as *mut Node,
                        );
                        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                            &raw mut descriptor,
                            Prop(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"enumerable".as_ptr(),
                                    __size_: 10,
                                    _of: std::marker::PhantomData,
                                },
                                Bool(t, Random::Coin(r)) as *mut Expression,
                            ) as *mut Node,
                        );
                        {
                            rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
                            let mut t_6 = rt::room!([*mut Expression; 3]);
                            rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                                &raw mut replacement,
                                ExprStmt(
                                    t,
                                    CallMethod(
                                        t,
                                        Id(
                                            t,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"Object".as_ptr(),
                                                __size_: 6,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"defineProperty".as_ptr(),
                                            __size_: 14,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                t_4.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_6 = [
                                                            Id(
                                                                t,
                                                                <basic_string<i8>>::to_string_view(
                                                                    &raw const (*probe).variable,
                                                                ),
                                                            )
                                                                as *mut Expression,
                                                            KeyExpression(t, &raw const (*hit).key),
                                                            Object(t, {
                                                                *t_5.p() = __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(
                                                                    &raw mut descriptor,
                                                                );
                                                                t_5.live()
                                                            })
                                                                as *mut Expression,
                                                        ];
                                                        &raw const t_6
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 3,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ) as *mut Expression,
                                ) as *mut Statement,
                            );
                        }
                    } else {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            &raw mut replacement,
                            ExprStmt(
                                t,
                                Assign(
                                    t,
                                    Target(
                                        t,
                                        <basic_string<i8>>::to_string_view(&raw const (*probe).variable),
                                        &raw const (*hit).key,
                                    ),
                                    SelectPropertyValue(gen_, &raw mut cg, t, &raw const (*hit).key),
                                    assign_op::kAssign,
                                ) as *mut Expression,
                            ) as *mut Statement,
                        );
                    }
                    if !<basic_string<i8>>::__Cr_empty_const_672c8(description) {
                        <basic_string<i8>>::op_add_assign_i8_ptr(description, c"; ".as_ptr());
                    }
                    {
                        rt::temp!(t_10, basic_string<i8>);
                        rt::temp!(t_9, basic_string<i8>);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_7.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_8.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                            t_9.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                                    t_10.p(),
                                                    &raw const (*probe).variable,
                                                    c" ".as_ptr(),
                                                );
                                                t_10.live()
                                            },
                                            &raw const (*hit).kind,
                                        );
                                        t_9.live()
                                    },
                                    c" ".as_ptr(),
                                );
                                t_8.live()
                            },
                            &raw const (*hit).key,
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(description, t_7.live());
                    }
                }
                if !__Cr_vector_Statement_ptr_35b77::empty(&raw const replacement) {
                    applied = applied.wrapping_add(1);
                }
            }
            Builder::Remove(b, &raw const slot);
            if !__Cr_vector_Statement_ptr_35b77::empty(&raw const replacement) {
                Builder::InsertAll(b, &raw const slot, &raw const replacement);
            }
        }
        if !detail.is_null() {
            {
                rt::temp!(t_11, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_11.p(), c"installed ".as_ptr(), description);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(detail, t_11.live());
            }
        }
        applied
    }
}

pub static ProbingMutator_Apply_kHit: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"PROBE_HIT: ".as_ptr(),
        __size_: 11,
        _of: std::marker::PhantomData,
    });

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbingMutator_vtable {
    pub destroy: unsafe fn(*mut ProbingMutator),
    pub delete: unsafe fn(*mut ProbingMutator),
    pub description: unsafe fn(*const ProbingMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut ProbingMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ProbingMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut ProbingMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const ProbingMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Apply: unsafe fn(
        *mut ProbingMutator,
        *mut Builder,
        *const vector_ExploreProbe,
        *const basic_string<i8>,
        *mut MutationContext,
        *mut basic_string<i8>,
    ) -> i32,
}

pub static ProbingMutator_VTABLE: rt::Const<(rt::VTable<ProbingMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProbingMutator_vtable {
        destroy: ProbingMutator::dtor,
        delete: |p0| unsafe {
            ProbingMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: ProbingMutator::Mutate,
        runtime_assisted: |p0| unsafe { RuntimeAssistedMutator::runtime_assisted(p0 as *const RuntimeAssistedMutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
        runtime: ProbingMutator::runtime,
        Apply: ProbingMutator::Apply,
    },
},));

impl ProbingMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RuntimeAssistedMutator::dtor(this as *mut RuntimeAssistedMutator); }
}

pub static ProbingMutator_kProbeFunction: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"__redline_probe".as_ptr(),
        __size_: 15,
        _of: std::marker::PhantomData,
    });
