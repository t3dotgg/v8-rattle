// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/corpus.cc, experimental/redline/corpus/corpus.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::time_util::WallClockNowMs;
use crate::experimental::redline::copies::lib::__algorithm::find_if::find_if___wrap_iter_usize_ptr_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::stable_sort::stable_sort___wrap_iter_u32_ptr_Lambda;
use crate::experimental::redline::copies::lib::__memory::shared_ptr::make_shared_RarityState_Params_ref_0;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    ParamSpec, SelectionOutcome, Selector, SelectorRegistry, SelectorRegistry_Entry, Selector_vtable, kNoChoice,
    param_spec_type, selection_outcome_kind,
};
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::imports::log_f64;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__algorithm::unique::unique___wrap_iter_u32_ptr;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_Selector_const_Program};
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_BigO, vector_ElementOfImplCorpusType, vector_ParamSpec, vector_ProgramPtr, vector_const_Program_ptr,
    vector_u16,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::queue::priority_queue_Entry_vector_Entry_less_Entry;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, unordered_map_u32_u32, unordered_map_u32_vector_usize};

/// Every program is equally likely. The baseline every other strategy is
/// measured against.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformSeeds {
    pub base: Selector<Program>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformSeeds_vtable {
    pub destroy: unsafe fn(*mut UniformSeeds),
    pub delete: unsafe fn(*mut UniformSeeds),
    pub name: unsafe fn(*const UniformSeeds) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(*mut UniformSeeds, *const vector_const_Program_ptr, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut UniformSeeds, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut UniformSeeds,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut UniformSeeds,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut UniformSeeds, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const UniformSeeds) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut UniformSeeds, *mut Selector<Program>),
    pub OnCrashEdges: unsafe fn(*mut UniformSeeds, *const vector_BigO),
    pub WeightOf: unsafe fn(*const UniformSeeds, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut UniformSeeds, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const UniformSeeds),
}

pub static UniformSeeds_VTABLE: rt::Const<(rt::VTable<UniformSeeds_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UniformSeeds_vtable {
        destroy: UniformSeeds::dtor,
        delete: |p0| unsafe {
            UniformSeeds::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: UniformSeeds::name,
        Initialize: |p0, p1, p2| unsafe {
            Selector::<Program>::Initialize_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        OnAdded: |p0, p1, p2| unsafe {
            Selector::<Program>::OnAdded_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        Pick: UniformSeeds::Pick,
        PickRelated: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::PickRelated_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        OnOutcome: |p0, p1, p2| unsafe {
            Selector::<Program>::OnOutcome_Program_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        WantsHitEdges: |p0| unsafe {
            Selector::<Program>::redline_WantsHitEdges_const_d26d6(p0 as *const Selector<Program>)
        },
        AttachSeedStrategy: |p0, p1| unsafe {
            Selector::<Program>::AttachSeedStrategy_Selector_const_Program_ptr(p0 as *mut Selector<Program>, p1)
        },
        OnCrashEdges: |p0, p1| unsafe {
            Selector::<Program>::redline_OnCrashEdges_vector_u32_ref_e358b(p0 as *mut Selector<Program>, p1)
        },
        WeightOf: |p0, p1| unsafe { Selector::<Program>::WeightOf_Program_ref(p0 as *const Selector<Program>, p1) },
        SetWeight: |p0, p1, p2| unsafe {
            Selector::<Program>::redline_SetWeight_string_view_f64_9022e(p0 as *mut Selector<Program>, p1, p2)
        },
        Params: UniformSeeds::Params,
    },
},));

impl UniformSeeds {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Selector::<Program>::redline_new_2a1af() };
        this.base.vptr = &raw const UniformSeeds_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Selector::<Program>::redline_dtor_11644(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"uniform".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        p3: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        Random::Index(rng, vector_const_Program_ptr::size(candidates))
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) { JsonObject::ctor(ret); }
}

/// Part of the picks go to the newest programs (the coverage frontier), the
/// rest are uniform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecencySeeds {
    pub base: Selector<Program>,
    pub window_fraction_: f64,
    pub min_window_: usize,
    pub recent_share_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecencySeeds_vtable {
    pub destroy: unsafe fn(*mut RecencySeeds),
    pub delete: unsafe fn(*mut RecencySeeds),
    pub name: unsafe fn(*const RecencySeeds) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(*mut RecencySeeds, *const vector_const_Program_ptr, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut RecencySeeds, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut RecencySeeds,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut RecencySeeds,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut RecencySeeds, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const RecencySeeds) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut RecencySeeds, *mut Selector<Program>),
    pub OnCrashEdges: unsafe fn(*mut RecencySeeds, *const vector_BigO),
    pub WeightOf: unsafe fn(*const RecencySeeds, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut RecencySeeds, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const RecencySeeds),
}

pub static RecencySeeds_VTABLE: rt::Const<(rt::VTable<RecencySeeds_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecencySeeds_vtable {
        destroy: RecencySeeds::dtor,
        delete: |p0| unsafe {
            RecencySeeds::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: RecencySeeds::name,
        Initialize: |p0, p1, p2| unsafe {
            Selector::<Program>::Initialize_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        OnAdded: |p0, p1, p2| unsafe {
            Selector::<Program>::OnAdded_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        Pick: RecencySeeds::Pick,
        PickRelated: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::PickRelated_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        OnOutcome: |p0, p1, p2| unsafe {
            Selector::<Program>::OnOutcome_Program_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        WantsHitEdges: |p0| unsafe {
            Selector::<Program>::redline_WantsHitEdges_const_d26d6(p0 as *const Selector<Program>)
        },
        AttachSeedStrategy: |p0, p1| unsafe {
            Selector::<Program>::AttachSeedStrategy_Selector_const_Program_ptr(p0 as *mut Selector<Program>, p1)
        },
        OnCrashEdges: |p0, p1| unsafe {
            Selector::<Program>::redline_OnCrashEdges_vector_u32_ref_e358b(p0 as *mut Selector<Program>, p1)
        },
        WeightOf: |p0, p1| unsafe { Selector::<Program>::WeightOf_Program_ref(p0 as *const Selector<Program>, p1) },
        SetWeight: |p0, p1, p2| unsafe {
            Selector::<Program>::redline_SetWeight_string_view_f64_9022e(p0 as *mut Selector<Program>, p1, p2)
        },
        Params: RecencySeeds::Params,
    },
},));

impl RecencySeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Selector::<Program>::redline_dtor_11644(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::__Cr_ctor_T_494ed(
            ret,
            initializer_list::<ParamSpec> {
                __begin_: &[
                    ParamSpec {
                        name: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"window_fraction".as_ptr(),
                            __size_: 15,
                            _of: std::marker::PhantomData,
                        },
                        type_: param_spec_type::kNumber,
                        default_value: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"0.1".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                        doc: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"share of the corpus (newest first) that counts as recent".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                    },
                    ParamSpec {
                        name: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"min_window".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                        type_: param_spec_type::kNumber,
                        default_value: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"8".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                        doc: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"the recent window is at least this many programs".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                    },
                    ParamSpec {
                        name: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"recent_share".as_ptr(),
                            __size_: 12,
                            _of: std::marker::PhantomData,
                        },
                        type_: param_spec_type::kNumber,
                        default_value: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"0.5".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                        doc: basic_string_view::<i8, char_traits_i8> {
                            __data_: c"probability of picking from the recent window".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                    },
                ] as *const [ParamSpec; 3] as *const ParamSpec,
                __size_: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::redline_new_2a1af(),
            window_fraction_: JsonValue::GetNumber(
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"window_fraction".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                0.1,
            ),
            min_window_: JsonValue::GetInt(
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_window".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                8,
            ) as usize,
            recent_share_: JsonValue::GetNumber(
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"recent_share".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                0.5,
            ),
        };
        this.base.vptr = &raw const RecencySeeds_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"recency".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        p3: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        let n = vector_const_Program_ptr::size(candidates);
        let window = (*this).min_window_.max(rt::f64_to_usize(n as f64 * (*this).window_fraction_));
        // The historical draw for the default share is a coin flip (one RNG
        // word, low bit); other shares use the probability draw. Both consume
        // one word, so the sequence of later picks is the same either way.
        let recent: bool =
            if (*this).recent_share_ == 0.5 { Random::Coin(rng) } else { Random::Chance(rng, (*this).recent_share_) };
        if window < n && recent {
            return n.wrapping_sub(window).wrapping_add(Random::Index(rng, window));
        }
        Random::Index(rng, n)
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::ctor(ret);
        let _o = rt::guard(ret);
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"window_fraction".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*this).window_fraction_,
        );
        JsonObject::Add_usize(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min_window".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).min_window_,
        );
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"recent_share".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*this).recent_share_,
        );
        core::mem::forget(_o);
    }
}

/// Tournament selection on the number of times a program was already
/// mutated: of `size` random candidates, the least mutated one wins. Gives
/// every program a fair number of mutations (Fuzzilli's
/// minMutationsPerSample) without any bookkeeping beyond a counter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TournamentSeeds {
    pub base: Selector<Program>,
    pub size_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TournamentSeeds_vtable {
    pub destroy: unsafe fn(*mut TournamentSeeds),
    pub delete: unsafe fn(*mut TournamentSeeds),
    pub name: unsafe fn(*const TournamentSeeds) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(*mut TournamentSeeds, *const vector_const_Program_ptr, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut TournamentSeeds, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut TournamentSeeds,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut TournamentSeeds,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut TournamentSeeds, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const TournamentSeeds) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut TournamentSeeds, *mut Selector<Program>),
    pub OnCrashEdges: unsafe fn(*mut TournamentSeeds, *const vector_BigO),
    pub WeightOf: unsafe fn(*const TournamentSeeds, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut TournamentSeeds, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const TournamentSeeds),
}

pub static TournamentSeeds_VTABLE: rt::Const<(rt::VTable<TournamentSeeds_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TournamentSeeds_vtable {
        destroy: TournamentSeeds::dtor,
        delete: |p0| unsafe {
            TournamentSeeds::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: TournamentSeeds::name,
        Initialize: |p0, p1, p2| unsafe {
            Selector::<Program>::Initialize_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        OnAdded: |p0, p1, p2| unsafe {
            Selector::<Program>::OnAdded_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        Pick: TournamentSeeds::Pick,
        PickRelated: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::PickRelated_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        OnOutcome: |p0, p1, p2| unsafe {
            Selector::<Program>::OnOutcome_Program_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        WantsHitEdges: |p0| unsafe {
            Selector::<Program>::redline_WantsHitEdges_const_d26d6(p0 as *const Selector<Program>)
        },
        AttachSeedStrategy: |p0, p1| unsafe {
            Selector::<Program>::AttachSeedStrategy_Selector_const_Program_ptr(p0 as *mut Selector<Program>, p1)
        },
        OnCrashEdges: |p0, p1| unsafe {
            Selector::<Program>::redline_OnCrashEdges_vector_u32_ref_e358b(p0 as *mut Selector<Program>, p1)
        },
        WeightOf: |p0, p1| unsafe { Selector::<Program>::WeightOf_Program_ref(p0 as *const Selector<Program>, p1) },
        SetWeight: |p0, p1, p2| unsafe {
            Selector::<Program>::redline_SetWeight_string_view_f64_9022e(p0 as *mut Selector<Program>, p1, p2)
        },
        Params: TournamentSeeds::Params,
    },
},));

impl TournamentSeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Selector::<Program>::redline_dtor_11644(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::__Cr_ctor_T_494ed(
            ret,
            initializer_list::<ParamSpec> {
                __begin_: &[ParamSpec {
                    name: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"size".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    type_: param_spec_type::kNumber,
                    default_value: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"3".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"candidates per tournament".as_ptr(),
                        __size_: 25,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::redline_new_2a1af(),
            size_: JsonValue::GetInt(
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"size".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                3,
            ) as i32,
        };
        this.base.vptr = &raw const TournamentSeeds_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"tournament".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        p3: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        let mut best = Random::Index(rng, vector_const_Program_ptr::size(candidates));
        let mut i: i32 = 1;
        while i < (*this).size_ {
            let candidate = Random::Index(rng, vector_const_Program_ptr::size(candidates));
            if <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*(*vector_const_Program_ptr::op_index_const(candidates, candidate) as *mut Program))
                    .picks
                    .base
                    .base,
                memory_order_relaxed,
            ) < <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*(*vector_const_Program_ptr::op_index_const(candidates, best) as *mut Program))
                    .picks
                    .base
                    .base,
                memory_order_relaxed,
            ) {
                best = candidate;
            }
            i = i.wrapping_add(1);
        }
        best
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::ctor(ret);
        let _o = rt::guard(ret);
        JsonObject::Add_i32(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"size".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            (*this).size_,
        );
        core::mem::forget(_o);
    }
}

/// Prefers programs whose mutations already produced new corpus programs:
/// of `size` random candidates, the one with most children wins (ties: least
/// mutated), so that it stays O(1).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProductiveSeeds {
    pub base: Selector<Program>,
    pub size_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProductiveSeeds_vtable {
    pub destroy: unsafe fn(*mut ProductiveSeeds),
    pub delete: unsafe fn(*mut ProductiveSeeds),
    pub name: unsafe fn(*const ProductiveSeeds) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(*mut ProductiveSeeds, *const vector_const_Program_ptr, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut ProductiveSeeds, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut ProductiveSeeds,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut ProductiveSeeds,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut ProductiveSeeds, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const ProductiveSeeds) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut ProductiveSeeds, *mut Selector<Program>),
    pub OnCrashEdges: unsafe fn(*mut ProductiveSeeds, *const vector_BigO),
    pub WeightOf: unsafe fn(*const ProductiveSeeds, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut ProductiveSeeds, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const ProductiveSeeds),
}

pub static ProductiveSeeds_VTABLE: rt::Const<(rt::VTable<ProductiveSeeds_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProductiveSeeds_vtable {
        destroy: ProductiveSeeds::dtor,
        delete: |p0| unsafe {
            ProductiveSeeds::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: ProductiveSeeds::name,
        Initialize: |p0, p1, p2| unsafe {
            Selector::<Program>::Initialize_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        OnAdded: |p0, p1, p2| unsafe {
            Selector::<Program>::OnAdded_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        Pick: ProductiveSeeds::Pick,
        PickRelated: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::PickRelated_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        OnOutcome: |p0, p1, p2| unsafe {
            Selector::<Program>::OnOutcome_Program_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        WantsHitEdges: |p0| unsafe {
            Selector::<Program>::redline_WantsHitEdges_const_d26d6(p0 as *const Selector<Program>)
        },
        AttachSeedStrategy: |p0, p1| unsafe {
            Selector::<Program>::AttachSeedStrategy_Selector_const_Program_ptr(p0 as *mut Selector<Program>, p1)
        },
        OnCrashEdges: |p0, p1| unsafe {
            Selector::<Program>::redline_OnCrashEdges_vector_u32_ref_e358b(p0 as *mut Selector<Program>, p1)
        },
        WeightOf: |p0, p1| unsafe { Selector::<Program>::WeightOf_Program_ref(p0 as *const Selector<Program>, p1) },
        SetWeight: |p0, p1, p2| unsafe {
            Selector::<Program>::redline_SetWeight_string_view_f64_9022e(p0 as *mut Selector<Program>, p1, p2)
        },
        Params: ProductiveSeeds::Params,
    },
},));

impl ProductiveSeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Selector::<Program>::redline_dtor_11644(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::__Cr_ctor_T_494ed(
            ret,
            initializer_list::<ParamSpec> {
                __begin_: &[ParamSpec {
                    name: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"size".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    type_: param_spec_type::kNumber,
                    default_value: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"3".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"candidates per tournament".as_ptr(),
                        __size_: 25,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::redline_new_2a1af(),
            size_: JsonValue::GetInt(
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"size".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                3,
            ) as i32,
        };
        this.base.vptr = &raw const ProductiveSeeds_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"productive".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        p3: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        let mut best = Random::Index(rng, vector_const_Program_ptr::size(candidates));
        let mut i: i32 = 1;
        while i < (*this).size_ {
            let candidate = Random::Index(rng, vector_const_Program_ptr::size(candidates));
            let bc = <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*(*vector_const_Program_ptr::op_index_const(candidates, best) as *mut Program))
                    .children
                    .base
                    .base,
                memory_order_relaxed,
            );
            let cc = <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*(*vector_const_Program_ptr::op_index_const(candidates, candidate) as *mut Program))
                    .children
                    .base
                    .base,
                memory_order_relaxed,
            );
            if cc > bc
                || (cc == bc
                    && <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*(*vector_const_Program_ptr::op_index_const(candidates, candidate)
                            as *mut Program))
                            .picks
                            .base
                            .base,
                        memory_order_relaxed,
                    ) < <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*(*vector_const_Program_ptr::op_index_const(candidates, best) as *mut Program))
                            .picks
                            .base
                            .base,
                        memory_order_relaxed,
                    ))
            {
                best = candidate;
            }
            i = i.wrapping_add(1);
        }
        best
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::ctor(ret);
        let _o = rt::guard(ret);
        JsonObject::Add_i32(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"size".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            (*this).size_,
        );
        core::mem::forget(_o);
    }
}

/// Partner strategy: a uniform pick that is not the anchor, in at most
/// `tries` attempts (none: no partner, the mutation is skipped).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformPartners {
    pub base: Selector<Program>,
    pub tries_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformPartners_vtable {
    pub destroy: unsafe fn(*mut UniformPartners),
    pub delete: unsafe fn(*mut UniformPartners),
    pub name: unsafe fn(*const UniformPartners) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(*mut UniformPartners, *const vector_const_Program_ptr, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut UniformPartners, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut UniformPartners,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut UniformPartners,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut UniformPartners, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const UniformPartners) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut UniformPartners, *mut Selector<Program>),
    pub OnCrashEdges: unsafe fn(*mut UniformPartners, *const vector_BigO),
    pub WeightOf: unsafe fn(*const UniformPartners, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut UniformPartners, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const UniformPartners),
}

pub static UniformPartners_VTABLE: rt::Const<(rt::VTable<UniformPartners_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UniformPartners_vtable {
        destroy: UniformPartners::dtor,
        delete: |p0| unsafe {
            UniformPartners::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: UniformPartners::name,
        Initialize: |p0, p1, p2| unsafe {
            Selector::<Program>::Initialize_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        OnAdded: |p0, p1, p2| unsafe {
            Selector::<Program>::OnAdded_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        Pick: UniformPartners::Pick,
        PickRelated: UniformPartners::PickRelated,
        OnOutcome: |p0, p1, p2| unsafe {
            Selector::<Program>::OnOutcome_Program_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        WantsHitEdges: |p0| unsafe {
            Selector::<Program>::redline_WantsHitEdges_const_d26d6(p0 as *const Selector<Program>)
        },
        AttachSeedStrategy: |p0, p1| unsafe {
            Selector::<Program>::AttachSeedStrategy_Selector_const_Program_ptr(p0 as *mut Selector<Program>, p1)
        },
        OnCrashEdges: |p0, p1| unsafe {
            Selector::<Program>::redline_OnCrashEdges_vector_u32_ref_e358b(p0 as *mut Selector<Program>, p1)
        },
        WeightOf: |p0, p1| unsafe { Selector::<Program>::WeightOf_Program_ref(p0 as *const Selector<Program>, p1) },
        SetWeight: |p0, p1, p2| unsafe {
            Selector::<Program>::redline_SetWeight_string_view_f64_9022e(p0 as *mut Selector<Program>, p1, p2)
        },
        Params: UniformPartners::Params,
    },
},));

impl UniformPartners {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Selector::<Program>::redline_dtor_11644(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::__Cr_ctor_T_494ed(
            ret,
            initializer_list::<ParamSpec> {
                __begin_: &[ParamSpec {
                    name: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"tries".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    type_: param_spec_type::kNumber,
                    default_value: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"4".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"attempts to draw a program other than the anchor".as_ptr(),
                        __size_: 48,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::redline_new_2a1af(),
            tries_: JsonValue::GetInt(
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"tries".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                4,
            ) as i32,
        };
        this.base.vptr = &raw const UniformPartners_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"uniform-partner".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        p3: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        Random::Index(rng, vector_const_Program_ptr::size(candidates))
    }

    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        anchor: usize,
        rng: *mut Random,
        p4: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        if vector_const_Program_ptr::size(candidates) < 2 {
            return kNoChoice;
        }
        let mut attempt: i32 = 0;
        while attempt < (*this).tries_ {
            let candidate = Random::Index(rng, vector_const_Program_ptr::size(candidates));
            if candidate != anchor {
                return candidate;
            }
            attempt = attempt.wrapping_add(1);
        }
        kNoChoice
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::ctor(ret);
        let _o = rt::guard(ret);
        JsonObject::Add_i32(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"tries".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            (*this).tries_,
        );
        core::mem::forget(_o);
    }
}

/// --- rarity -----------------------------------------------------------------
///
/// Fuzzilli's RarityCorpus (Sources/Fuzzilli/Corpus/RarityCorpus.swift), on
/// Redline's shared corpus (so it is also the --sharedCorpus variant):
///
///   energy(p) = rarity(p) / ((age(p) + 1)^age_exponent *
///                            (1 + ln(size(p))^size_exponent) *
///                            (1 + (exec_time_ms(p) /
///                            time_unit_ms)^time_exponent))
///   rarity(p) = sum over the tracked edges e of p with count(e) <
///   rare_edge_limit
///               (or IsTarget(e)) of w(e) / count(e)^rarity_exponent
///
/// count(e) is the number of corpus programs that reach e deterministically.
/// Non-target features saturate at rare_edge_limit. Target features saturate
/// at UINT16_MAX and stay active in rarity(p). A program tracks at most
/// max_tracked_edges of its features. Target features come first, followed by
/// the highest weighted rarity. The seed pick takes the program with the
/// highest energy and ages it by 1. The partner pick is a tournament of
/// partner_pool programs with non-zero energy and ages the winner by
/// partner_age_increment. Energies only decrease as counts and ages grow, so a
/// lazy max-heap is exact. A popped entry whose energy dropped is re-inserted
/// with its current value.
///
/// Change-based fuzzing: a share target_pick of the seed and partner picks
/// takes a program that reaches a target feature. Each target feature keeps its
/// target_favored cheapest programs (size times execution time, the "top
/// rated" entries of AFL). The pick takes the rarest of target_tournament
/// random reached target features, and its least used favored program. It
/// skips the common target features: those that more than
/// target_common_share of the imported seeds reach. They run in most
/// compilations and do not tell the programs apart. If only common target
/// features were reached, the pick is a normal one.
/// Thus the picks go to the rare parts of the change, and the picked programs
/// stay small. A tournament on energy prefers the large programs that reach
/// many targets, and the corpus then grows big and slow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityState {
    pub params_: RarityState_Params,
    pub counts_: vector_u16,
    pub heap_: priority_queue_Entry_vector_Entry_less_Entry,
    pub target_programs_: vector_ElementOfImplCorpusType,
    /// Change-based fuzzing: the favored programs of each reached target feature,
    /// and the reached target features in the order of their first program.
    pub favored_: unordered_map_u32_vector_usize,
    pub reached_targets_: vector_BigO,
    /// The imported seeds, and how many of them reach each target feature.
    pub imports_: usize,
    pub import_target_hits_: unordered_map_u32_u32,
}

impl RarityState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_u32_u32::__Cr_dtor_0fbf7(&raw mut (*this).import_target_hits_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).reached_targets_);
        unordered_map_u32_vector_usize::__Cr_dtor_9c003(&raw mut (*this).favored_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).target_programs_);
        priority_queue_Entry_vector_Entry_less_Entry::__Cr_dtor_ec3f5(&raw mut (*this).heap_);
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).counts_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityState_Params {
    pub age_exponent: f64,
    pub size_exponent: f64,
    pub rarity_exponent: f64,
    pub rare_edge_limit: i32,
    pub max_tracked_edges: i32,
    pub size_unit: f64,
    pub partner_pool: i32,
    pub partner_age_increment: f64,
    /// Change-based fuzzing (corpus/feature_weights.h): the probability that a
    /// seed or partner pick takes a program that reaches a target.
    pub target_pick: f64,
    pub target_tournament: i32,
    /// Change-based fuzzing: the number of cheapest programs that each target
    /// feature keeps for the target picks (0: a tournament on energy instead).
    pub target_favored: i32,
    /// Change-based fuzzing: a target feature that more than this share of the
    /// imported seeds reach is common, and the target picks skip it (0: off).
    pub target_common_share: f64,
    pub time_exponent: f64,
    pub time_unit_ms: f64,
}

impl RarityState_Params {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            age_exponent: 1.5,
            size_exponent: 2.0,
            rarity_exponent: 3.0,
            rare_edge_limit: 8,
            max_tracked_edges: 128,
            size_unit: 4.0,
            partner_pool: 3,
            partner_age_increment: 0.2,
            target_pick: 0.5,
            target_tournament: 4,
            target_favored: 4,
            target_common_share: 0.25,
            time_exponent: 0.5,
            time_unit_ms: 10.0,
        }
    }
}

impl RarityState {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::__Cr_ctor_T_494ed(ret, initializer_list::<ParamSpec> { __begin_: &[ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"age_exponent".as_ptr(), __size_: 12, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"1.5".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"energy decay with uses: (age + 1)^-x".as_ptr(), __size_: 36, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"size_exponent".as_ptr(), __size_: 13, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"2.0".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"size penalty: 1 + ln(size)^x".as_ptr(), __size_: 28, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"rarity_exponent".as_ptr(), __size_: 15, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"3.0".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"edge weight 1 / count^x".as_ptr(), __size_: 23, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"rare_edge_limit".as_ptr(), __size_: 15, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"8".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"an edge reached by this many programs is common".as_ptr(), __size_: 47, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"max_tracked_edges".as_ptr(), __size_: 17, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"128".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"rare edges remembered per program".as_ptr(), __size_: 33, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"size_unit".as_ptr(), __size_: 9, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"4".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"AST nodes per size unit (Fuzzilli counts instructions)".as_ptr(), __size_: 54, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"partner_pool".as_ptr(), __size_: 12, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"3".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"tournament size of the partner pick".as_ptr(), __size_: 35, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"partner_age_increment".as_ptr(), __size_: 21, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0.2".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"age added to a program picked as partner".as_ptr(), __size_: 40, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"target_pick".as_ptr(), __size_: 11, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0.5".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"change-based fuzzing: share of picks among the programs that reach a target".as_ptr(), __size_: 75, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"target_tournament".as_ptr(), __size_: 17, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"4".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"change-based fuzzing: tournament size of a target pick".as_ptr(), __size_: 54, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"target_favored".as_ptr(), __size_: 14, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"4".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"change-based fuzzing: cheapest programs (size x time) kept per target feature; a target pick takes the rarest of target_tournament reached target features and its least used program (0: tournament on energy)".as_ptr(), __size_: 207, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"target_common_share".as_ptr(), __size_: 19, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0.25".as_ptr(), __size_: 4, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"change-based fuzzing: target picks skip a target feature that more than this share of the imported seeds reach (0: off)".as_ptr(), __size_: 119, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"time_exponent".as_ptr(), __size_: 13, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0.5".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"execution-time penalty exponent (0 disables)".as_ptr(), __size_: 44, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"time_unit_ms".as_ptr(), __size_: 12, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"10".as_ptr(), __size_: 2, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"execution time (ms) at which the time penalty doubles".as_ptr(), __size_: 53, _of: std::marker::PhantomData } }] as *const [ParamSpec; 14] as *const ParamSpec, __size_: 14 });
    }

    #[inline]
    pub unsafe fn ReadParams(params: *const JsonValue) -> RarityState_Params {
        let mut p = RarityState_Params::new();
        p.age_exponent = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"age_exponent".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            p.age_exponent,
        );
        p.size_exponent = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"size_exponent".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            p.size_exponent,
        );
        p.rarity_exponent = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"rarity_exponent".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            p.rarity_exponent,
        );
        p.rare_edge_limit = JsonValue::GetInt(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"rare_edge_limit".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            p.rare_edge_limit as isize,
        ) as i32;
        p.max_tracked_edges = JsonValue::GetInt(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_tracked_edges".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            p.max_tracked_edges as isize,
        ) as i32;
        p.size_unit = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"size_unit".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            p.size_unit,
        );
        p.partner_pool = JsonValue::GetInt(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"partner_pool".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            p.partner_pool as isize,
        ) as i32;
        p.partner_age_increment = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"partner_age_increment".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            p.partner_age_increment,
        );
        p.target_pick = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_pick".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            p.target_pick,
        );
        p.target_tournament = JsonValue::GetInt(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_tournament".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            p.target_tournament as isize,
        ) as i32;
        p.target_favored = JsonValue::GetInt(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_favored".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            p.target_favored as isize,
        ) as i32;
        p.target_common_share = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_common_share".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            p.target_common_share,
        );
        p.time_exponent = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"time_exponent".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            p.time_exponent,
        );
        p.time_unit_ms = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"time_unit_ms".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            p.time_unit_ms,
        );
        p
    }

    #[inline]
    pub unsafe fn Validate(p: *const RarityState_Params, error: *mut basic_string<i8>) -> bool {
        if (*p).rare_edge_limit < 1 || (*p).rare_edge_limit > 254 {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"rare_edge_limit must be in [1, 254]".as_ptr());
            return false;
        }
        if (*p).target_pick < 0.0
            || (*p).target_pick > 1.0
            || (*p).target_tournament < 1
            || (*p).target_favored < 0
            || (*p).target_common_share < 0.0
            || (*p).target_common_share > 1.0
        {
            <basic_string<i8>>::op_assign_i8_ptr(
                error,
                c"target_pick and target_common_share must be in [0, 1], target_tournament >= 1, target_favored >= 0"
                    .as_ptr(),
            );
            return false;
        }
        if (*p).max_tracked_edges < 1 || (*p).partner_pool < 1 || (*p).size_unit <= 0.0 || (*p).time_unit_ms <= 0.0 {
            <basic_string<i8>>::op_assign_i8_ptr(
                error,
                c"max_tracked_edges and partner_pool must be >= 1, size_unit and time_unit_ms > 0".as_ptr(),
            );
            return false;
        }
        {
            rt::local!(t_1, [f64; 5]);
            *(t_1 as *mut f64) = (*p).age_exponent;
            *(t_1 as *mut f64).add(1) = (*p).size_exponent;
            *(t_1 as *mut f64).add(2) = (*p).rarity_exponent;
            *(t_1 as *mut f64).add(3) = (*p).partner_age_increment;
            *(t_1 as *mut f64).add(4) = (*p).time_exponent;
            let range_1 = initializer_list::<f64> { __begin_: t_1 as *const f64, __size_: 5 };
            for x in rt::values(range_1.begin(), range_1.end()) {
                if !isfinite_f64(x) || x < 0.0 {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"exponents and partner_age_increment must be finite and >= 0".as_ptr(),
                    );
                    return false;
                }
            }
        }
        true
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, params: *const RarityState_Params) {
        (*this).params_ = *params;
        (*this).counts_ = vector_u16::new();
        (*this).heap_ = priority_queue_Entry_vector_Entry_less_Entry::new();
        (*this).target_programs_ = vector_ElementOfImplCorpusType::new();
        (*this).favored_ = unordered_map_u32_vector_usize::new();
        (*this).reached_targets_ = vector_BigO::new();
        (*this).imports_ = 0;
        (*this).import_target_hits_ = unordered_map_u32_u32::new();
    }

    #[inline]
    pub unsafe fn ParamsJson(ret: *mut JsonObject, this: *const Self) {
        JsonObject::ctor(ret);
        let _o = rt::guard(ret);
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"age_exponent".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.age_exponent,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"size_exponent".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params_.size_exponent,
        );
        JsonObject::Add_i32(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rarity_exponent".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.rarity_exponent,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"rare_edge_limit".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*this).params_.rare_edge_limit,
        );
        JsonObject::Add(
            JsonObject::Add_i32(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"max_tracked_edges".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.max_tracked_edges,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"size_unit".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*this).params_.size_unit,
        );
        JsonObject::Add(
            JsonObject::Add_i32(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"partner_pool".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.partner_pool,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"partner_age_increment".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            (*this).params_.partner_age_increment,
        );
        JsonObject::Add_i32(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"target_pick".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.target_pick,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_tournament".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*this).params_.target_tournament,
        );
        JsonObject::Add(
            JsonObject::Add_i32(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"target_favored".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.target_favored,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_common_share".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            (*this).params_.target_common_share,
        );
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"time_exponent".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.time_exponent,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"time_unit_ms".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*this).params_.time_unit_ms,
        );
        core::mem::forget(_o);
    }

    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_const_Program_ptr, index: usize) {
        let program = *vector_const_Program_ptr::op_index_const(candidates, index);
        // Without the full edge set (e.g. imports that were not re-run), fall
        // back to the program's new edges.
        rt::local!(edges, vector_BigO);
        vector_BigO::__Cr_ctor_T_b7b0f(
            edges,
            if vector_BigO::empty(&raw const (*(program as *mut Program)).hit_edges) {
                &raw const (*program).edges
            } else {
                &raw const (*(program as *mut Program)).hit_edges
            },
        );
        let _edges = rt::guard(edges);
        for edge in rt::values(
            vector_BigO::begin_const(&raw const (*program).edges).__i_,
            vector_BigO::end_const(&raw const (*program).edges).__i_,
        ) {
            vector_BigO::__Cr_push_back_T_7444b(edges, edge);
        }
        sort___wrap_iter_u32_ptr(vector_BigO::begin(edges), vector_BigO::end(edges));
        vector_BigO::__Cr_erase_T_T_dadc1(
            edges,
            __wrap_iter::<*const u32>::new_T_56(unique___wrap_iter_u32_ptr(
                vector_BigO::begin(edges),
                vector_BigO::end(edges),
            )),
            __wrap_iter::<*const u32>::new_T_56(vector_BigO::end(edges)),
        );
        let limit = (*this).params_.rare_edge_limit as u16;
        if !vector_BigO::empty(edges)
            && *vector_BigO::back(edges) as usize >= vector_u16::size(&raw const (*this).counts_)
        {
            vector_u16::resize_T(&raw mut (*this).counts_, (*vector_BigO::back(edges) as usize).wrapping_add(4096), &0);
        }
        let mut weights = FeatureWeights::Active();
        let mut rare = vector_BigO::new();
        let _rare = rt::guard(&raw mut rare);
        for edge in rt::values(vector_BigO::begin(edges).__i_, vector_BigO::end(edges).__i_) {
            let is_target = !weights.is_null() && FeatureWeights::IsTarget(weights, edge);
            let cap = if is_target { 65535i32 } else { limit as i32 } as u16;
            let count = vector_u16::op_index(&raw mut (*this).counts_, edge as usize);
            if *count < cap {
                *count = (*count).wrapping_add(1);
            }
            if is_target || *count < limit {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut rare, edge);
            }
        }
        // Keep target features first so max_tracked_edges never drops them, then
        // sort by highest weighted rarity (rarest first when all weights are 1).
        stable_sort___wrap_iter_u32_ptr_Lambda(
            vector_BigO::begin(&raw mut rare),
            vector_BigO::end(&raw mut rare),
            RarityState_OnAdded_Lambda { weights: &raw mut weights, this_: this },
        );
        if vector_BigO::size(&raw const rare) > (*this).params_.max_tracked_edges as usize {
            vector_BigO::__Cr_resize_usize_4583c(&raw mut rare, (*this).params_.max_tracked_edges as usize);
        }
        vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*(program as *mut Program)).rare_edges, &raw mut rare);
        priority_queue_Entry_vector_Entry_less_Entry::push(
            &raw mut (*this).heap_,
            RarityState_Entry { energy: Self::Energy(this, program), index },
        );
        if !weights.is_null() {
            let imported = op_eq_i8_char_traits_i8_allocator_i8(
                &raw const (*Program::lineage(program)).origin,
                c"import".as_ptr(),
            );
            if imported {
                (*this).imports_ = (*this).imports_.wrapping_add(1);
            }
            let mut reaches_target = false;
            for edge in rt::values(vector_BigO::begin(edges).__i_, vector_BigO::end(edges).__i_) {
                if FeatureWeights::IsTarget(weights, edge) {
                    reaches_target = true;
                    Self::AddFavored(this, candidates, edge, index);
                    if imported {
                        let p_1 = unordered_map_u32_u32::__Cr_op_index_u32_ref_8b1e1(
                            &raw mut (*this).import_target_hits_,
                            &raw const edge,
                        );
                        *p_1 = (*p_1).wrapping_add(1);
                    }
                }
            }
            if reaches_target {
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(
                    &raw mut (*this).target_programs_,
                    index,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityState_OnAdded_Lambda {
    pub weights: *mut *const FeatureWeights,
    pub this_: *mut RarityState,
}

impl RarityState_OnAdded_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32) -> bool {
        let ta = !(*(*this).weights).is_null() && FeatureWeights::IsTarget(*(*this).weights, a);
        let tb = !(*(*this).weights).is_null() && FeatureWeights::IsTarget(*(*this).weights, b);
        if ta != tb {
            return ta;
        }
        RarityState::Score((*this).this_, a, *(*this).weights) > RarityState::Score((*this).this_, b, *(*this).weights)
    }
}

impl RarityState {
    /// The cost of a program for the favored lists: its size times its
    /// execution time, like the "top rated" entries of AFL.
    #[inline]
    pub unsafe fn Cost(this: *const Self, program: *const Program) -> f64 {
        let ms = (*program).exec_time_us as f64 / 1000.0;
        rt::max(1.0f64, Program::node_count(program) as f64) * (1.0 + ms / (*this).params_.time_unit_ms)
    }

    /// Keeps the target_favored cheapest programs that reach `edge`, cheapest
    /// first.
    #[inline]
    pub unsafe fn AddFavored(this: *mut Self, candidates: *const vector_const_Program_ptr, edge: u32, index: usize) {
        if (*this).params_.target_favored <= 0 {
            return;
        }
        let favored =
            unordered_map_u32_vector_usize::__Cr_op_index_u32_ref_8cc31(&raw mut (*this).favored_, &raw const edge);
        if vector_ElementOfImplCorpusType::empty(favored) {
            vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).reached_targets_, edge);
        }
        let cost = Self::Cost(this, *vector_const_Program_ptr::op_index_const(candidates, index));
        let at = find_if___wrap_iter_usize_ptr_Lambda(
            vector_ElementOfImplCorpusType::begin(favored),
            vector_ElementOfImplCorpusType::end(favored),
            RarityState_AddFavored_Lambda { cost: &raw const cost, this_: this, candidates },
        );
        if __Cr_op_eq_T_T_bc68b::<usize>(at, vector_ElementOfImplCorpusType::end(favored))
            && vector_ElementOfImplCorpusType::size(favored) >= (*this).params_.target_favored as usize
        {
            return;
        }
        vector_ElementOfImplCorpusType::insert___wrap_iter_const_usize_ptr(
            favored,
            __wrap_iter::<*const usize>::new_T_56(at),
            &raw const index,
        );
        if vector_ElementOfImplCorpusType::size(favored) > (*this).params_.target_favored as usize {
            vector_ElementOfImplCorpusType::__Cr_pop_back_a6347(favored);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityState_AddFavored_Lambda {
    pub cost: *const f64,
    pub this_: *mut RarityState,
    pub candidates: *const vector_const_Program_ptr,
}

impl RarityState_AddFavored_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, other: usize) -> bool {
        *(*this).cost
            < RarityState::Cost((*this).this_, *vector_const_Program_ptr::op_index_const((*this).candidates, other))
    }
}

impl RarityState {
    /// True if more than target_common_share of the imported seeds reach the
    /// target feature `edge`. Such a feature runs in most compilations, so it
    /// does not tell the programs apart. The seeds are a sample that the
    /// target picks did not bias.
    #[inline]
    pub unsafe fn CommonTarget(this: *const Self, edge: u32) -> bool {
        if (*this).imports_ == 0 || (*this).params_.target_common_share <= 0.0 {
            return false;
        }
        let it = unordered_map_u32_u32::__Cr_find_u32_ref_const_0d91d(
            &raw const (*this).import_target_hits_,
            &raw const edge,
        );
        !__Cr_op_eq_T_T_7a4cb::<u32, u32>(it, unordered_map_u32_u32::end_const(&raw const (*this).import_target_hits_))
            && (*it.op_arrow()).second as f64 > (*this).params_.target_common_share * (*this).imports_ as f64
    }

    /// A favored program of a reached target feature, other than `anchor`
    /// (kNoChoice if none). The feature is the rarest of target_tournament
    /// random reached target features that are not common (CommonTarget). The
    /// program is the least used one of the feature.
    #[inline]
    pub unsafe fn PickFavored(
        this: *const Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        anchor: usize,
    ) -> usize {
        let weights = FeatureWeights::Active();
        let mut best: u32 = 0;
        let mut best_score: f64 = -1.0;
        let mut i: i32 = 0;
        let mut tries: i32 = 0;
        while i < (*this).params_.target_tournament
            && tries < 4i32.wrapping_mul((*this).params_.target_tournament)
            && !vector_BigO::empty(&raw const (*this).reached_targets_)
        {
            'next: {
                let edge = *vector_BigO::op_index_const(
                    &raw const (*this).reached_targets_,
                    Random::Index(rng, vector_BigO::size(&raw const (*this).reached_targets_)),
                );
                if Self::CommonTarget(this, edge) {
                    break 'next;
                }
                i = i.wrapping_add(1);
                let score = Self::Score(this, edge, weights);
                if score > best_score {
                    best = edge;
                    best_score = score;
                }
            }
            tries = tries.wrapping_add(1);
        }
        if best_score < 0.0 {
            return kNoChoice;
        }
        let mut pick = kNoChoice;
        let range_1 = unordered_map_u32_vector_usize::at_u32_ref(&raw const (*this).favored_, &raw const best);
        for index in rt::values(
            vector_ElementOfImplCorpusType::begin_const(range_1).__i_,
            vector_ElementOfImplCorpusType::end_const(range_1).__i_,
        ) {
            if index != anchor
                && (pick == kNoChoice
                    || (*(*vector_const_Program_ptr::op_index_const(candidates, index) as *mut Program)).age
                        < (*(*vector_const_Program_ptr::op_index_const(candidates, pick) as *mut Program)).age)
            {
                pick = index;
            }
        }
        pick
    }

    /// Change-based fuzzing: with probability target_pick, a program that reaches
    /// a target (kNoChoice otherwise). With target_favored, a favored program of a
    /// rare reached target feature (PickFavored). Otherwise the best of
    /// target_tournament random programs that reach a target.
    #[inline]
    pub unsafe fn PickTarget(this: *mut Self, candidates: *const vector_const_Program_ptr, rng: *mut Random) -> usize {
        if vector_ElementOfImplCorpusType::empty(&raw const (*this).target_programs_)
            || !Random::Chance(rng, (*this).params_.target_pick)
        {
            return kNoChoice;
        }
        if (*this).params_.target_favored > 0 {
            let index = Self::PickFavored(this, candidates, rng, kNoChoice);
            if index != kNoChoice {
                (*(*vector_const_Program_ptr::op_index_const(candidates, index) as *mut Program)).age += 1.0;
            }
            return index;
        }
        let mut best = *vector_ElementOfImplCorpusType::op_index(
            &raw mut (*this).target_programs_,
            Random::Index(rng, vector_ElementOfImplCorpusType::size(&raw const (*this).target_programs_)),
        );
        let mut best_energy = Self::Energy(this, *vector_const_Program_ptr::op_index_const(candidates, best));
        let mut i: i32 = 1;
        while i < (*this).params_.target_tournament {
            let candidate = *vector_ElementOfImplCorpusType::op_index(
                &raw mut (*this).target_programs_,
                Random::Index(rng, vector_ElementOfImplCorpusType::size(&raw const (*this).target_programs_)),
            );
            let energy = Self::Energy(this, *vector_const_Program_ptr::op_index_const(candidates, candidate));
            if energy > best_energy {
                best = candidate;
                best_energy = energy;
            }
            i = i.wrapping_add(1);
        }
        (*(*vector_const_Program_ptr::op_index_const(candidates, best) as *mut Program)).age += 1.0;
        best
    }

    /// Fuzzilli's RarityCorpus counts the edges of a reproducible crash as
    /// seen once more, which lowers the energy of the programs leading there.
    #[inline]
    pub unsafe fn RecordCrashEdges(this: *mut Self, edges: *const vector_BigO) {
        let limit = (*this).params_.rare_edge_limit as u16;
        let weights = FeatureWeights::Active();
        for edge in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if edge as usize >= vector_u16::size(&raw const (*this).counts_) {
                vector_u16::resize_T(&raw mut (*this).counts_, (edge as usize).wrapping_add(4096), &0);
            }
            let is_target = !weights.is_null() && FeatureWeights::IsTarget(weights, edge);
            let cap = if is_target { 65535i32 } else { limit as i32 } as u16;
            if *vector_u16::op_index(&raw mut (*this).counts_, edge as usize) < cap {
                let p_1 = vector_u16::op_index(&raw mut (*this).counts_, edge as usize);
                *p_1 = (*p_1).wrapping_add(1);
            }
        }
    }

    /// The contribution of one feature to the rarity of a program: its weight
    /// (corpus/feature_weights.h) divided by count^rarity_exponent.
    #[inline]
    pub unsafe fn Score(this: *const Self, edge: u32, weights: *const FeatureWeights) -> f64 {
        let w: f64 = if !weights.is_null() { FeatureWeights::Of(weights, edge) } else { 1.0 };
        w / rt::math::pow(
            (*vector_u16::op_index_const(&raw const (*this).counts_, edge as usize)).max(1) as f64,
            (*this).params_.rarity_exponent,
        )
    }

    #[inline]
    pub unsafe fn Energy(this: *const Self, program: *const Program) -> f64 {
        let mut rarity: f64 = 0.0;
        let weights = FeatureWeights::Active();
        let limit = (*this).params_.rare_edge_limit as u16;
        for edge in rt::values(
            vector_BigO::begin(&raw mut (*(program as *mut Program)).rare_edges).__i_,
            vector_BigO::end(&raw mut (*(program as *mut Program)).rare_edges).__i_,
        ) {
            let is_target = !weights.is_null() && FeatureWeights::IsTarget(weights, edge);
            if is_target || *vector_u16::op_index_const(&raw const (*this).counts_, edge as usize) < limit {
                rarity += Self::Score(this, edge, weights);
            }
        }
        if rarity == 0.0 {
            return 0.0;
        }
        let size: f64 = rt::max(1.0f64, Program::node_count(program) as f64 / (*this).params_.size_unit);
        let ln_size = log_f64(size);
        let size_pen: f64 = 1.0 + rt::math::pow(ln_size, (*this).params_.size_exponent);
        let mut time_pen: f64 = 1.0;
        if (*program).exec_time_us > 0 && (*this).params_.time_exponent > 0.0 {
            let time_units = (*program).exec_time_us as f64 / ((*this).params_.time_unit_ms * 1000.0);
            time_pen += rt::math::pow(time_units, (*this).params_.time_exponent);
        }
        rarity
            / (rt::math::pow((*(program as *mut Program)).age + 1.0, (*this).params_.age_exponent)
                * size_pen
                * time_pen)
    }

    /// The seed pick: highest current energy (kNoChoice if every program's
    /// energy is 0; the caller then picks uniformly).
    #[inline]
    pub unsafe fn PickSeed(this: *mut Self, candidates: *const vector_const_Program_ptr) -> usize {
        while !priority_queue_Entry_vector_Entry_less_Entry::__Cr_empty_const_b9449(&raw const (*this).heap_) {
            let top = *priority_queue_Entry_vector_Entry_less_Entry::__Cr_top_const_44901(&raw const (*this).heap_);
            priority_queue_Entry_vector_Entry_less_Entry::__Cr_pop_1a988(&raw mut (*this).heap_);
            let current = Self::Energy(this, *vector_const_Program_ptr::op_index_const(candidates, top.index));
            if current <= 0.0 {
                // never schedulable again: drop it from the heap
                continue;
            }
            if current < top.energy * (1.0 - 1e-9) {
                priority_queue_Entry_vector_Entry_less_Entry::push(
                    &raw mut (*this).heap_,
                    RarityState_Entry { energy: current, index: top.index },
                );
                continue;
            }
            let program = *vector_const_Program_ptr::op_index_const(candidates, top.index);
            (*(program as *mut Program)).age += 1.0;
            priority_queue_Entry_vector_Entry_less_Entry::push(
                &raw mut (*this).heap_,
                RarityState_Entry { energy: Self::Energy(this, program), index: top.index },
            );
            return top.index;
        }
        kNoChoice
    }

    /// The partner pick: the best of `partner_pool` random programs with
    /// energy (uniform among all if none has energy left).
    #[inline]
    pub unsafe fn PickPartner(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        anchor: usize,
        rng: *mut Random,
    ) -> usize {
        let n = vector_const_Program_ptr::size(candidates);
        if n < 2 {
            return kNoChoice;
        }
        let has_other_target = vector_ElementOfImplCorpusType::size(&raw const (*this).target_programs_) > 1
            || (vector_ElementOfImplCorpusType::size(&raw const (*this).target_programs_) == 1
                && *vector_ElementOfImplCorpusType::op_index(&raw mut (*this).target_programs_, 0) != anchor);
        let mut use_targets = has_other_target && Random::Chance(rng, (*this).params_.target_pick);
        if use_targets && (*this).params_.target_favored > 0 {
            let index = Self::PickFavored(this, candidates, rng, anchor);
            if index != kNoChoice {
                (*(*vector_const_Program_ptr::op_index_const(candidates, index) as *mut Program)).age +=
                    (*this).params_.partner_age_increment;
                return index;
            }
            // No rare target feature: a normal partner pick.
            use_targets = false;
        }
        let mut best = kNoChoice;
        let mut best_energy: f64 = 0.0;
        let mut i: i32 = 0;
        let mut attempts: i32 = 0;
        while i < (*this).params_.partner_pool && attempts < 4i32.wrapping_mul((*this).params_.partner_pool) {
            'next: {
                let candidate: usize = if use_targets {
                    *vector_ElementOfImplCorpusType::op_index(
                        &raw mut (*this).target_programs_,
                        Random::Index(rng, vector_ElementOfImplCorpusType::size(&raw const (*this).target_programs_)),
                    )
                } else {
                    Random::Index(rng, n)
                };
                if candidate == anchor {
                    break 'next;
                }
                let energy = Self::Energy(this, *vector_const_Program_ptr::op_index_const(candidates, candidate));
                if energy <= 0.0 {
                    break 'next;
                }
                i = i.wrapping_add(1);
                if best == kNoChoice || energy > best_energy {
                    best = candidate;
                    best_energy = energy;
                }
            }
            attempts = attempts.wrapping_add(1);
        }
        if best == kNoChoice {
            let mut attempt: i32 = 0;
            while attempt < 4 && best == kNoChoice {
                let candidate = Random::Index(rng, n);
                if candidate != anchor {
                    best = candidate;
                }
                attempt = attempt.wrapping_add(1);
            }
            return best;
        }
        (*(*vector_const_Program_ptr::op_index_const(candidates, best) as *mut Program)).age +=
            (*this).params_.partner_age_increment;
        best
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityState_Entry {
    pub energy: f64,
    pub index: usize,
}

impl RarityState_Entry {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool {
        if self.energy != other.energy { self.energy < other.energy } else { self.index > other.index }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaritySeeds {
    pub base: Selector<Program>,
    pub state_: shared_ptr<RarityState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaritySeeds_vtable {
    pub destroy: unsafe fn(*mut RaritySeeds),
    pub delete: unsafe fn(*mut RaritySeeds),
    pub name: unsafe fn(*const RaritySeeds) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(*mut RaritySeeds, *const vector_const_Program_ptr, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut RaritySeeds, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut RaritySeeds,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut RaritySeeds,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut RaritySeeds, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const RaritySeeds) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut RaritySeeds, *mut Selector<Program>),
    pub OnCrashEdges: unsafe fn(*mut RaritySeeds, *const vector_BigO),
    pub WeightOf: unsafe fn(*const RaritySeeds, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut RaritySeeds, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const RaritySeeds),
}

pub static RaritySeeds_VTABLE: rt::Const<(rt::VTable<RaritySeeds_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RaritySeeds_vtable {
        destroy: RaritySeeds::dtor,
        delete: |p0| unsafe {
            RaritySeeds::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: RaritySeeds::name,
        Initialize: |p0, p1, p2| unsafe {
            Selector::<Program>::Initialize_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        OnAdded: RaritySeeds::OnAdded,
        Pick: RaritySeeds::Pick,
        PickRelated: RaritySeeds::PickRelated,
        OnOutcome: |p0, p1, p2| unsafe {
            Selector::<Program>::OnOutcome_Program_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        WantsHitEdges: RaritySeeds::WantsHitEdges,
        AttachSeedStrategy: |p0, p1| unsafe {
            Selector::<Program>::AttachSeedStrategy_Selector_const_Program_ptr(p0 as *mut Selector<Program>, p1)
        },
        OnCrashEdges: RaritySeeds::OnCrashEdges,
        WeightOf: |p0, p1| unsafe { Selector::<Program>::WeightOf_Program_ref(p0 as *const Selector<Program>, p1) },
        SetWeight: |p0, p1, p2| unsafe {
            Selector::<Program>::redline_SetWeight_string_view_f64_9022e(p0 as *mut Selector<Program>, p1, p2)
        },
        Params: RaritySeeds::Params,
    },
},));

impl RaritySeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <shared_ptr<RarityState>>::dtor(&raw mut (*this).state_);
        Selector::<Program>::redline_dtor_11644(this as *mut Selector<Program>);
    }

    #[inline]
    pub unsafe fn new(params: *const RarityState_Params) -> Self {
        let mut this = Self {
            base: Selector::<Program>::redline_new_2a1af(),
            state_: make_shared_RarityState_Params_ref_0(params),
        };
        this.base.vptr = &raw const RaritySeeds_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"rarity".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn WantsHitEdges(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_const_Program_ptr, index: usize) {
        RarityState::OnAdded((*this).state_.op_arrow(), candidates, index);
    }

    #[inline]
    pub unsafe fn OnCrashEdges(this: *mut Self, edges: *const vector_BigO) {
        RarityState::RecordCrashEdges((*this).state_.op_arrow(), edges);
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        p3: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        let mut index = RarityState::PickTarget((*this).state_.op_arrow(), candidates, rng);
        if index == kNoChoice {
            index = RarityState::PickSeed((*this).state_.op_arrow(), candidates);
        }
        if index != kNoChoice { index } else { Random::Index(rng, vector_const_Program_ptr::size(candidates)) }
    }

    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        anchor: usize,
        rng: *mut Random,
        p4: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        RarityState::PickPartner((*this).state_.op_arrow(), candidates, anchor, rng)
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        RarityState::ParamsJson(ret, (*this).state_.op_arrow());
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> shared_ptr<RarityState> {
        <shared_ptr<RarityState>>::__Cr_new_T_d58d3((*this).state_)
    }
}

/// The partner side of "rarity": shares the seed strategy's state (counts and
/// ages) when the seeds use "rarity" too, otherwise keeps its own.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityPartners {
    pub base: Selector<Program>,
    pub own_: shared_ptr<RarityState>,
    pub shared_: shared_ptr<RarityState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityPartners_vtable {
    pub destroy: unsafe fn(*mut RarityPartners),
    pub delete: unsafe fn(*mut RarityPartners),
    pub name: unsafe fn(*const RarityPartners) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(*mut RarityPartners, *const vector_const_Program_ptr, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut RarityPartners, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut RarityPartners,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut RarityPartners,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const Program>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut RarityPartners, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const RarityPartners) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut RarityPartners, *mut Selector<Program>),
    pub OnCrashEdges: unsafe fn(*mut RarityPartners, *const vector_BigO),
    pub WeightOf: unsafe fn(*const RarityPartners, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut RarityPartners, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const RarityPartners),
}

pub static RarityPartners_VTABLE: rt::Const<(rt::VTable<RarityPartners_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RarityPartners_vtable {
        destroy: RarityPartners::dtor,
        delete: |p0| unsafe {
            RarityPartners::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: RarityPartners::name,
        Initialize: |p0, p1, p2| unsafe {
            Selector::<Program>::Initialize_vector_const_Program_ptr_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        OnAdded: RarityPartners::OnAdded,
        Pick: RarityPartners::Pick,
        PickRelated: RarityPartners::PickRelated,
        OnOutcome: |p0, p1, p2| unsafe {
            Selector::<Program>::OnOutcome_Program_ref(p0 as *mut Selector<Program>, p1, p2)
        },
        WantsHitEdges: RarityPartners::WantsHitEdges,
        AttachSeedStrategy: RarityPartners::AttachSeedStrategy,
        OnCrashEdges: RarityPartners::OnCrashEdges,
        WeightOf: |p0, p1| unsafe { Selector::<Program>::WeightOf_Program_ref(p0 as *const Selector<Program>, p1) },
        SetWeight: |p0, p1, p2| unsafe {
            Selector::<Program>::redline_SetWeight_string_view_f64_9022e(p0 as *mut Selector<Program>, p1, p2)
        },
        Params: RarityPartners::Params,
    },
},));

impl RarityPartners {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <shared_ptr<RarityState>>::dtor(&raw mut (*this).shared_);
        <shared_ptr<RarityState>>::dtor(&raw mut (*this).own_);
        Selector::<Program>::redline_dtor_11644(this as *mut Selector<Program>);
    }

    #[inline]
    pub unsafe fn new(params: *const RarityState_Params) -> Self {
        let mut this = Self {
            base: Selector::<Program>::redline_new_2a1af(),
            own_: make_shared_RarityState_Params_ref_0(params),
            shared_: <shared_ptr<RarityState>>::__Cr_new_2f63b(),
        };
        this.base.vptr = &raw const RarityPartners_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"rarity-partner".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn WantsHitEdges(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn AttachSeedStrategy(this: *mut Self, seeds: *mut Selector<Program>) {
        // No RTTI in V8 builds: the name identifies the class.
        if !seeds.is_null()
            && op_eq_i8_char_traits_i8_1(
                ((**(seeds as *const *const Selector_vtable<Program, *const Program>)).name)(seeds),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rarity".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            )
        {
            <shared_ptr<RarityState>>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).shared_,
                &mut rt::scoped(RaritySeeds::state(seeds as *const RaritySeeds)).0,
            );
        } else if !seeds.is_null()
            && op_eq_i8_char_traits_i8_1(
                ((**(seeds as *const *const Selector_vtable<Program, *const Program>)).name)(seeds),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rarity-partner".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
            )
        {
            <shared_ptr<RarityState>>::__Cr_op_assign_T_ad9e7(&raw mut (*this).shared_, (*(seeds as *mut Self)).own_);
        }
    }

    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_const_Program_ptr, index: usize) {
        if __Cr_op_eq_T_mutrtcvoid_1005_5d793::<RarityState>((*this).shared_, std::ptr::null_mut::<rt::c_void>()) {
            RarityState::OnAdded((*this).own_.op_arrow(), candidates, index);
        }
    }

    #[inline]
    pub unsafe fn OnCrashEdges(this: *mut Self, edges: *const vector_BigO) {
        if __Cr_op_eq_T_mutrtcvoid_1005_5d793::<RarityState>((*this).shared_, std::ptr::null_mut::<rt::c_void>()) {
            RarityState::RecordCrashEdges((*this).own_.op_arrow(), edges);
        }
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        rng: *mut Random,
        p3: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        Random::Index(rng, vector_const_Program_ptr::size(candidates))
    }

    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        anchor: usize,
        rng: *mut Random,
        p4: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        RarityState::PickPartner((*if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<RarityState>((*this).shared_, std::ptr::null_mut::<rt::c_void>()) { &raw mut (*this).shared_ } else { &raw mut (*this).own_ }).op_arrow(), candidates, anchor, rng)
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        RarityState::ParamsJson(ret, (*this).own_.op_arrow());
        let _o = rt::guard(ret);
        JsonObject::Add_bool(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"shares_seed_state".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<RarityState>((*this).shared_, std::ptr::null_mut::<rt::c_void>()),
        );
        core::mem::forget(_o);
    }
}

/// Seeds and partners share one registry (both pick corpus programs); the
/// seed strategies ignore the anchor and the partner strategy has a plain
/// Pick() too, so either can be configured at either point.
pub unsafe fn RegisterBuiltinSelectors_const_Program(registry: *mut SelectorRegistry<Program>) {
    {
        rt::temp!(t_1, SelectorRegistry_Entry<Program>);
        let v_2 = t_1.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_2).name, c"uniform".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_2).doc,
            c"every program equally likely".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*v_2).params = vector_ParamSpec::new();
        let t_3 = RegisterBuiltinSelectors_const_Program_Lambda_804 { _empty: 0 };
        (*v_2).factory = RegisterBuiltinSelectors_const_Program_Lambda_804::to_fn(&raw const t_3);
        SelectorRegistry::<Program>::Register(registry, t_1.live());
    }
    {
        rt::temp!(t_4, SelectorRegistry_Entry<Program>);
        let v_5 = t_4.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_5).name, c"recency".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_5).doc,
            c"some picks from the newest part of the corpus, the rest uniform".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        RecencySeeds::Specs(&raw mut (*v_5).params);
        let t_6 = RegisterBuiltinSelectors_const_Program_Lambda_811 { _empty: 0 };
        (*v_5).factory = RegisterBuiltinSelectors_const_Program_Lambda_811::to_fn(&raw const t_6);
        SelectorRegistry::<Program>::Register(registry, t_4.live());
    }
    {
        rt::temp!(t_7, SelectorRegistry_Entry<Program>);
        let v_8 = t_7.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_8).name, c"tournament".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_8).doc,
            c"least mutated of a few random candidates".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        TournamentSeeds::Specs(&raw mut (*v_8).params);
        let t_9 = RegisterBuiltinSelectors_const_Program_Lambda_818 { _empty: 0 };
        (*v_8).factory = RegisterBuiltinSelectors_const_Program_Lambda_818::to_fn(&raw const t_9);
        SelectorRegistry::<Program>::Register(registry, t_7.live());
    }
    {
        rt::temp!(t_10, SelectorRegistry_Entry<Program>);
        let v_11 = t_10.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_11).name, c"productive".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_11).doc,
            c"most productive of a few random candidates (ties: least mutated)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        ProductiveSeeds::Specs(&raw mut (*v_11).params);
        let t_12 = RegisterBuiltinSelectors_const_Program_Lambda_826 { _empty: 0 };
        (*v_11).factory = RegisterBuiltinSelectors_const_Program_Lambda_826::to_fn(&raw const t_12);
        SelectorRegistry::<Program>::Register(registry, t_10.live());
    }
    {
        rt::temp!(t_13, SelectorRegistry_Entry<Program>);
        let v_14 = t_13.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_14).name, c"uniform-partner".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_14).doc,
            c"a uniform pick other than the anchor (the partner strategy)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        UniformPartners::Specs(&raw mut (*v_14).params);
        let t_15 = RegisterBuiltinSelectors_const_Program_Lambda_834 { _empty: 0 };
        (*v_14).factory = RegisterBuiltinSelectors_const_Program_Lambda_834::to_fn(&raw const t_15);
        SelectorRegistry::<Program>::Register(registry, t_13.live());
    }
    {
        rt::temp!(t_16, SelectorRegistry_Entry<Program>);
        let v_17 = t_16.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_17).name, c"rarity".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_17).doc,
            c"Fuzzilli's RarityCorpus: highest energy (rare edges, age, size) as seed, tournament as partner".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        RarityState::Specs(&raw mut (*v_17).params);
        let t_18 = RegisterBuiltinSelectors_const_Program_Lambda_843 { _empty: 0 };
        (*v_17).factory = RegisterBuiltinSelectors_const_Program_Lambda_843::to_fn(&raw const t_18);
        SelectorRegistry::<Program>::Register(registry, t_16.live());
    }
    {
        rt::temp!(t_19, SelectorRegistry_Entry<Program>);
        let v_20 = t_19.p();
        <basic_string<i8>>::ctor_0(&raw mut (*v_20).name, c"rarity-partner".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_20).doc,
            c"partner strategy of \"rarity\": best of a few random programs by energy (shares the seed state)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        RarityState::Specs(&raw mut (*v_20).params);
        let t_21 = RegisterBuiltinSelectors_const_Program_Lambda_856 { _empty: 0 };
        (*v_20).factory = RegisterBuiltinSelectors_const_Program_Lambda_856::to_fn(&raw const t_21);
        SelectorRegistry::<Program>::Register(registry, t_19.live());
    }
    SelectorRegistry::<Program>::SetDefault(
        registry,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"uniform".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_const_Program_Lambda_804 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_const_Program_Lambda_804 {
    #[inline]
    pub unsafe fn __invoke(p1: *const JsonValue, p2: *mut basic_string<i8>) -> unique_ptr_Selector_const_Program {
        Self::call(std::ptr::null::<Self>(), p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_const_Program> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        unique_ptr_Selector_const_Program::__Cr_new_T_192_5224d::<UniformSeeds>(
            &mut rt::scoped(make_unique_T_712::<UniformSeeds>(UniformSeeds::new())).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_const_Program_Lambda_811 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_const_Program_Lambda_811 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> unique_ptr_Selector_const_Program {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_const_Program> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        unique_ptr_Selector_const_Program::__Cr_new_T_192_5224d::<RecencySeeds>(
            &mut rt::scoped(make_unique_T_712::<RecencySeeds>(RecencySeeds::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_const_Program_Lambda_818 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_const_Program_Lambda_818 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> unique_ptr_Selector_const_Program {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_const_Program> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        unique_ptr_Selector_const_Program::__Cr_new_T_192_5224d::<TournamentSeeds>(
            &mut rt::scoped(make_unique_T_712::<TournamentSeeds>(TournamentSeeds::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_const_Program_Lambda_826 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_const_Program_Lambda_826 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> unique_ptr_Selector_const_Program {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_const_Program> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        unique_ptr_Selector_const_Program::__Cr_new_T_192_5224d::<ProductiveSeeds>(
            &mut rt::scoped(make_unique_T_712::<ProductiveSeeds>(ProductiveSeeds::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_const_Program_Lambda_834 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_const_Program_Lambda_834 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> unique_ptr_Selector_const_Program {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_const_Program> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        unique_ptr_Selector_const_Program::__Cr_new_T_192_5224d::<UniformPartners>(
            &mut rt::scoped(make_unique_T_712::<UniformPartners>(UniformPartners::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_const_Program_Lambda_843 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_const_Program_Lambda_843 {
    #[inline]
    pub unsafe fn __invoke(
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_const_Program> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        let p = RarityState::ReadParams(params);
        if !RarityState::Validate(&raw const p, error) {
            return unique_ptr_Selector_const_Program::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_Selector_const_Program::__Cr_new_T_192_5224d::<RaritySeeds>(
            &mut rt::scoped(make_unique_T_712::<RaritySeeds>(RaritySeeds::new(&raw const p))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_const_Program_Lambda_856 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_const_Program_Lambda_856 {
    #[inline]
    pub unsafe fn __invoke(
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_const_Program> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_const_Program {
        let p = RarityState::ReadParams(params);
        if !RarityState::Validate(&raw const p, error) {
            return unique_ptr_Selector_const_Program::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_Selector_const_Program::__Cr_new_T_192_5224d::<RarityPartners>(
            &mut rt::scoped(make_unique_T_712::<RarityPartners>(RarityPartners::new(&raw const p))).0,
        )
    }
}

impl Corpus {
    // ---------------------------------------------------------------------------
    // Corpus

    pub unsafe fn ctor(
        this: *mut Self,
        mut seeds: unique_ptr_Selector_const_Program,
        mut partners: unique_ptr_Selector_const_Program,
    ) {
        let _seeds = rt::guard(&raw mut seeds);
        let _partners = rt::guard(&raw mut partners);
        (*this).mutex_ = mutex::new();
        (*this).programs_ = vector_ProgramPtr::new();
        (*this).candidates_ = vector_const_Program_ptr::new();
        (*this).seeds_ = unique_ptr_Selector_const_Program::new(&raw mut seeds);
        (*this).partners_ = unique_ptr_Selector_const_Program::new(&raw mut partners);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(
                t_1.p(),
                {
                    let this_2 = (*this).seeds_.op_arrow() as *const Selector<Program>;
                    ((**(this_2 as *const *const Selector_vtable<Program, *const Program>)).name)(this_2)
                },
                rt::zeroed!(allocator<i8>),
            );
            Component::ctor(&raw mut (*this).seed_stats_, t_1.live());
        }
        (*this).total_nodes_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).total_edges_ = atomic_usize::__Cr_new_T_c444d(0);
        let this_3 = (*this).partners_.op_arrow();
        ((**(this_3 as *const *const Selector_vtable<Program, *const Program>)).AttachSeedStrategy)(
            this_3,
            (*this).seeds_.get(),
        );
    }

    /// True if a strategy needs Program::hit_edges filled before Add().
    pub unsafe fn WantsHitEdges(this: *const Self) -> bool {
        let this_1 = (*this).seeds_.op_arrow() as *const Selector<Program>;
        ((**(this_1 as *const *const Selector_vtable<Program, *const Program>)).WantsHitEdges)(this_1) || {
            let this_2 = (*this).partners_.op_arrow() as *const Selector<Program>;
            ((**(this_2 as *const *const Selector_vtable<Program, *const Program>)).WantsHitEdges)(this_2)
        }
    }

    /// The edges of a crash that reproduces (see Selector::OnCrashEdges).
    pub unsafe fn RecordCrashEdges(this: *mut Self, edges: *const vector_BigO) {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        let this_1 = (*this).seeds_.op_arrow();
        ((**(this_1 as *const *const Selector_vtable<Program, *const Program>)).OnCrashEdges)(this_1, edges);
        let this_2 = (*this).partners_.op_arrow();
        ((**(this_2 as *const *const Selector_vtable<Program, *const Program>)).OnCrashEdges)(this_2, edges);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Component::dtor(&raw mut (*this).seed_stats_);
        unique_ptr_Selector_const_Program::__Cr_dtor_29149::<*const Program>(&raw mut (*this).partners_);
        unique_ptr_Selector_const_Program::__Cr_dtor_29149::<*const Program>(&raw mut (*this).seeds_);
        vector_const_Program_ptr::__Cr_dtor_6810b(&raw mut (*this).candidates_);
        vector_ProgramPtr::__Cr_dtor_9a447(&raw mut (*this).programs_);
    }

    /// Assigns an id and publishes the program. Returns the published pointer.
    pub unsafe fn Add(this: *mut Self, mut program: shared_ptr<Program>) -> shared_ptr<Program, *const Program> {
        let _program = rt::guard(&raw mut program);
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        (*program.op_arrow()).id = vector_ProgramPtr::size(&raw const (*this).programs_).wrapping_add(1) as u32;
        if (*program.op_arrow()).added_at_ms == 0 {
            (*program.op_arrow()).added_at_ms = WallClockNowMs();
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).total_nodes_.base,
            Program::node_count(program.op_arrow()),
            memory_order_relaxed,
        );
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).total_edges_.base,
            vector_BigO::size(&raw const (*program.op_arrow()).edges),
            memory_order_relaxed,
        );
        let mut published = shared_ptr::<Program, *const Program>::__Cr_new_T_418_96f2b(&raw mut program);
        let _published = rt::guard(&raw mut published);
        vector_ProgramPtr::__Cr_push_back_T_83bbd(&raw mut (*this).programs_, &raw const published);
        vector_const_Program_ptr::__Cr_push_back_T_780bf(&raw mut (*this).candidates_, published.get());
        let this_1 = (*this).seeds_.op_arrow();
        ((**(this_1 as *const *const Selector_vtable<Program, *const Program>)).OnAdded)(
            this_1,
            &raw const (*this).candidates_,
            vector_const_Program_ptr::size(&raw const (*this).candidates_).wrapping_sub(1),
        );
        let this_2 = (*this).partners_.op_arrow();
        ((**(this_2 as *const *const Selector_vtable<Program, *const Program>)).OnAdded)(
            this_2,
            &raw const (*this).candidates_,
            vector_const_Program_ptr::size(&raw const (*this).candidates_).wrapping_sub(1),
        );
        vector_BigO::swap(
            &mut rt::scoped(vector_BigO::new()).0,
            &raw mut (*(published.op_arrow() as *mut Program)).hit_edges,
        );
        core::mem::forget(_published);
        published
    }

    /// Picks a parent for mutation (nullptr if the corpus is empty) and counts
    /// the pick on the program.
    pub unsafe fn Pick(this: *mut Self, rng: *mut Random) -> shared_ptr<Program, *const Program> {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        if vector_ProgramPtr::empty(&raw const (*this).programs_) {
            return shared_ptr::<Program, *const Program>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<rt::c_void>());
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Component::stats(&raw mut (*this).seed_stats_)).invocations.base,
            0,
        );
        let index: usize = {
            rt::temp!(t_2, __Cr_function_8eaa9<*const Program>);
            let this_1 = (*this).seeds_.op_arrow();
            ((**(this_1 as *const *const Selector_vtable<Program, *const Program>)).Pick)(
                this_1,
                &raw const (*this).candidates_,
                rng,
                {
                    <__Cr_function_8eaa9<*const Program>>::__Cr_ctor_Lambda_void_Lambda_647_be25e(
                        t_2.p(),
                        Corpus_Pick_Lambda { _empty: 0 },
                    );
                    t_2.live()
                },
            )
        };
        if index == kNoChoice {
            return shared_ptr::<Program, *const Program>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<rt::c_void>());
        }
        let picked = vector_ProgramPtr::op_index(&raw mut (*this).programs_, index)
            as *const shared_ptr<Program, *const Program>;
        __Cr___atomic_base_b8bb1::<u32>::fetch_add_u32(
            &raw mut (*((*picked).op_arrow() as *mut Program)).picks.base,
            1,
            memory_order_relaxed,
        );
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Component::stats(&raw mut (*this).seed_stats_)).produced.base,
            0,
        );
        shared_ptr::<Program, *const Program>::__Cr_new_T_d58d3(*picked)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Corpus_Pick_Lambda {
    pub _empty: u8,
}

impl Corpus_Pick_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const Program) -> bool { true }
}

impl Corpus {
    /// Picks a partner for `parent` (nullptr if there is no other program).
    pub unsafe fn PickPartner(
        this: *mut Self,
        parent: *const Program,
        rng: *mut Random,
    ) -> shared_ptr<Program, *const Program> {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        // The anchor is the parent's position in the corpus; an intermediate
        // program of a mutation chain is not in the corpus, so nothing is
        // excluded for it (anchor past the end).
        let mut anchor = vector_const_Program_ptr::size(&raw const (*this).candidates_);
        if (*parent).id != 0
            && (*parent).id as usize <= vector_ProgramPtr::size(&raw const (*this).programs_)
            && (*vector_ProgramPtr::op_index(&raw mut (*this).programs_, (*parent).id.wrapping_sub(1) as usize)).get()
                == parent
        {
            anchor = (*parent).id.wrapping_sub(1) as usize;
        }
        let index: usize = {
            rt::temp!(t_2, __Cr_function_8eaa9<*const Program>);
            let this_1 = (*this).partners_.op_arrow();
            ((**(this_1 as *const *const Selector_vtable<Program, *const Program>)).PickRelated)(
                this_1,
                &raw const (*this).candidates_,
                anchor,
                rng,
                {
                    <__Cr_function_8eaa9<*const Program>>::__Cr_ctor_Lambda_void_Lambda_647_1dd56(
                        t_2.p(),
                        Corpus_PickPartner_Lambda { _empty: 0 },
                    );
                    t_2.live()
                },
            )
        };
        if index == kNoChoice {
            shared_ptr::<Program, *const Program>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<rt::c_void>())
        } else {
            shared_ptr::<Program, *const Program>::__Cr_new_T_d58d3(*vector_ProgramPtr::op_index(
                &raw mut (*this).programs_,
                index,
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Corpus_PickPartner_Lambda {
    pub _empty: u8,
}

impl Corpus_PickPartner_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const Program) -> bool { true }
}

impl Corpus {
    /// Reports the outcome of a mutation of `parent` back to the strategies.
    pub unsafe fn OnResult(this: *mut Self, parent: *const Program, interesting: bool) {
        if interesting {
            __Cr___atomic_base_b8bb1::<u32>::fetch_add_u32(
                &raw mut (*(parent as *mut Program)).children.base,
                1,
                memory_order_relaxed,
            );
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Component::stats(&raw mut (*this).seed_stats_)).interesting.base,
                0,
            );
        }
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        let mut outcome = SelectionOutcome::new();
        outcome.kind = selection_outcome_kind::kSucceeded;
        outcome.interesting = interesting;
        let this_1 = (*this).seeds_.op_arrow();
        Selector::<Program>::OnOutcome_Program_ref(this_1, parent, &raw const outcome);
    }

    pub unsafe fn size(this: *const Self) -> usize {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        vector_ProgramPtr::size(&raw const (*this).programs_)
    }

    pub unsafe fn Get(this: *const Self, id: u32) -> shared_ptr<Program, *const Program> {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        if id == 0 || id as usize > vector_ProgramPtr::size(&raw const (*this).programs_) {
            return shared_ptr::<Program, *const Program>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<rt::c_void>());
        }
        shared_ptr::<Program, *const Program>::__Cr_new_T_d58d3(*vector_ProgramPtr::op_index_const(
            &raw const (*this).programs_,
            id.wrapping_sub(1) as usize,
        ))
    }

    pub unsafe fn Snapshot(ret: *mut vector_ProgramPtr, this: *const Self) {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        vector_ProgramPtr::__Cr_ctor_T_0fc73(ret, &raw const (*this).programs_);
    }
}

/// The set of programs known to reach new coverage. Append-only and shared
/// between all workers; programs are immutable so readers only need the lock
/// for the vector itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Corpus {
    pub mutex_: mutex,
    pub programs_: vector_ProgramPtr,
    /// programs_ as the selectors see them
    pub candidates_: vector_const_Program_ptr,
    pub seeds_: unique_ptr_Selector_const_Program,
    pub partners_: unique_ptr_Selector_const_Program,
    pub seed_stats_: Component,
    pub total_nodes_: atomic_usize,
    pub total_edges_: atomic_usize,
}

impl rt::Destroy for Corpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut Corpus) { Corpus::dtor(this) }
}

impl Corpus {
    #[inline]
    pub unsafe fn seeds(this: *const Self) -> *const Selector<Program> { (*this).seeds_.op_deref() }

    #[inline]
    pub unsafe fn partners(this: *const Self) -> *const Selector<Program> { (*this).partners_.op_deref() }

    /// Statistics of the seed picks, named after the strategy, for the stats
    /// tables (invocations = picks, interesting = picks whose mutation
    /// produced a new corpus program).
    #[inline]
    pub unsafe fn seed_stats(this: *const Self) -> *const Component { &raw const (*this).seed_stats_ }
}
