// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/corpus.cc, experimental/redline/corpus/corpus.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::time_util::wall_clock_now_ms;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, ParamSpec, ParamSpecType, SelectionOutcome, SelectionOutcomeKind, Selector, SelectorRegistry,
    SelectorRegistryEntry, Selector_2,
};
use crate::experimental::redline::core_::tunable::Call;
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::imports::log_with_x;
use crate::lib::algorithm::{find_if, sort_ptr___wrap_iter, stable_sort, unique};
use crate::lib::atomic::{AtomicBasePerThreadSynchState, AtomicBaseTrue, AtomicUsize, MEMORY_ORDER_RELAXED};
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{
    UniquePtrProductiveSeeds, UniquePtrProgramSelector, UniquePtrRarityPartners, UniquePtrRaritySeeds,
    UniquePtrRecencySeeds, UniquePtrTournamentSeeds, UniquePtrUniformPartners, UniquePtrUniformSeeds, allocator, eq_x,
    make_shared, make_unique, shared_ptr,
};
use crate::lib::mutex::mutex;
use crate::lib::queue::PriorityQueueRarityStateEntry;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::unordered_map::{UnorderedMapU32U32, UnorderedMapUsizeVectorU32, eq_hash_const_iterator};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorParamSpec, VectorProgram, VectorProgramPtr, VectorU16Allocator,
    VectorU32Allocator,
};

/// The set of programs known to reach new coverage. Append-only and shared
/// between all workers; programs are immutable so readers only need the lock
/// for the vector itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Corpus {
    pub mutex: mutex,
    pub programs: VectorProgramPtr,
    /// programs as the selectors see them
    pub candidates: VectorProgram,
    pub seeds: UniquePtrProgramSelector,
    pub partners: UniquePtrProgramSelector,
    pub seed_stats: Component,
    pub total_nodes: AtomicUsize,
    pub total_edges: AtomicUsize,
}

impl Corpus {
    #[inline]
    pub unsafe fn seeds(this: *const Self) -> *const Selector<Program> { (*this).seeds.deref() }

    #[inline]
    pub unsafe fn partners(this: *const Self) -> *const Selector<Program> { (*this).partners.deref() }

    /// Statistics of the seed picks, named after the strategy, for the stats
    /// tables (invocations = picks, interesting = picks whose mutation
    /// produced a new corpus program).
    #[inline]
    pub unsafe fn seed_stats(this: *const Self) -> *const Component { &raw const (*this).seed_stats }
}

impl rt::Destroy for Corpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut Corpus) { Corpus::destroy(this) }
}

/// Every program is equally likely. The baseline every other strategy is
/// measured against.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformSeeds {
    pub base: Selector<Program>,
}

impl UniformSeeds {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Selector::<Program>::new() };
        this.base.vptr = &raw const UNIFORM_SEEDS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Selector::<Program>::destroy(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> { __data: c"uniform".as_ptr(), __size: 7, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        p3: *const function_3<*const Program>,
    ) -> usize {
        Random::index(rng, VectorProgram::size(candidates))
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) { JsonObject::construct(ret); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformSeedsVtable {
    pub destroy: unsafe fn(*mut UniformSeeds),
    pub delete: unsafe fn(*mut UniformSeeds),
    pub name: unsafe fn(*const UniformSeeds) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut UniformSeeds, *const VectorProgram, *mut basic_string<i8>) -> bool,
    pub on_added: unsafe fn(*mut UniformSeeds, *const VectorProgram, usize),
    pub pick:
        unsafe fn(*mut UniformSeeds, *const VectorProgram, *mut Random, *const function_3<*const Program>) -> usize,
    pub pick_related: unsafe fn(
        *mut UniformSeeds,
        *const VectorProgram,
        usize,
        *mut Random,
        *const function_3<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut UniformSeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const UniformSeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut UniformSeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut UniformSeeds, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const UniformSeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut UniformSeeds, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const UniformSeeds),
}

pub static UNIFORM_SEEDS_VTABLE: rt::Const<(rt::VTable<UniformSeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UniformSeedsVtable {
        destroy: UniformSeeds::destroy,
        delete: |p0| unsafe {
            UniformSeeds::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: UniformSeeds::name,
        initialize: |p0, p1, p2| unsafe { Selector::<Program>::initialize(p0 as *mut Selector<Program>, p1, p2) },
        on_added: |p0, p1, p2| unsafe { Selector::<Program>::on_added(p0 as *mut Selector<Program>, p1, p2) },
        pick: UniformSeeds::pick,
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::pick_related(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        on_outcome: |p0, p1, p2| unsafe { Selector::<Program>::on_outcome(p0 as *mut Selector<Program>, p1, p2) },
        wants_hit_edges: |p0| unsafe { Selector::<Program>::wants_hit_edges(p0 as *const Selector<Program>) },
        attach_seed_strategy: |p0, p1| unsafe {
            Selector::<Program>::attach_seed_strategy(p0 as *mut Selector<Program>, p1)
        },
        on_crash_edges: |p0, p1| unsafe { Selector::<Program>::on_crash_edges(p0 as *mut Selector<Program>, p1) },
        weight_of: |p0, p1| unsafe { Selector::<Program>::weight_of(p0 as *const Selector<Program>, p1) },
        set_weight: |p0, p1, p2| unsafe { Selector::<Program>::set_weight(p0 as *mut Selector<Program>, p1, p2) },
        params: UniformSeeds::params,
    },
},));

/// Part of the picks go to the newest programs (the coverage frontier), the
/// rest are uniform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecencySeeds {
    pub base: Selector<Program>,
    pub window_fraction: f64,
    pub min_window: usize,
    pub recent_share: f64,
}

impl RecencySeeds {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Selector::<Program>::destroy(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(
            ret,
            initializer_list::<ParamSpec> {
                __begin: &[
                    ParamSpec {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"window_fraction".as_ptr(),
                            __size: 15,
                            _of: std::marker::PhantomData,
                        },
                        type_: ParamSpecType::Number,
                        default_value: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"0.1".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                        doc: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"share of the corpus (newest first) that counts as recent".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                    },
                    ParamSpec {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"min_window".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                        type_: ParamSpecType::Number,
                        default_value: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"8".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                        doc: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"the recent window is at least this many programs".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                    },
                    ParamSpec {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"recent_share".as_ptr(),
                            __size: 12,
                            _of: std::marker::PhantomData,
                        },
                        type_: ParamSpecType::Number,
                        default_value: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"0.5".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                        doc: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"probability of picking from the recent window".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                    },
                ] as *const [ParamSpec; 3] as *const ParamSpec,
                __size: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::new(),
            window_fraction: JsonValue::get_number(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"window_fraction".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                0.1,
            ),
            min_window: JsonValue::get_int(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_window".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                8,
            ) as usize,
            recent_share: JsonValue::get_number(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"recent_share".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                0.5,
            ),
        };
        this.base.vptr = &raw const RECENCY_SEEDS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> { __data: c"recency".as_ptr(), __size: 7, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        p3: *const function_3<*const Program>,
    ) -> usize {
        let n = VectorProgram::size(candidates);
        let window = (*this).min_window.max(rt::f64_to_usize(n as f64 * (*this).window_fraction));
        // The historical draw for the default share is a coin flip (one RNG
        // word, low bit); other shares use the probability draw. Both consume
        // one word, so the sequence of later picks is the same either way.
        let recent: bool =
            if (*this).recent_share == 0.5 { Random::coin(rng) } else { Random::chance(rng, (*this).recent_share) };
        if window < n && recent {
            return n.wrapping_sub(window).wrapping_add(Random::index(rng, window));
        }
        Random::index(rng, n)
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::construct(ret);
        let _o = rt::guard(ret);
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"window_fraction".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*this).window_fraction,
        );
        JsonObject::add_usize(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_window".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).min_window,
        );
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"recent_share".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*this).recent_share,
        );
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecencySeedsVtable {
    pub destroy: unsafe fn(*mut RecencySeeds),
    pub delete: unsafe fn(*mut RecencySeeds),
    pub name: unsafe fn(*const RecencySeeds) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut RecencySeeds, *const VectorProgram, *mut basic_string<i8>) -> bool,
    pub on_added: unsafe fn(*mut RecencySeeds, *const VectorProgram, usize),
    pub pick:
        unsafe fn(*mut RecencySeeds, *const VectorProgram, *mut Random, *const function_3<*const Program>) -> usize,
    pub pick_related: unsafe fn(
        *mut RecencySeeds,
        *const VectorProgram,
        usize,
        *mut Random,
        *const function_3<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut RecencySeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const RecencySeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut RecencySeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut RecencySeeds, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const RecencySeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut RecencySeeds, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const RecencySeeds),
}

pub static RECENCY_SEEDS_VTABLE: rt::Const<(rt::VTable<RecencySeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecencySeedsVtable {
        destroy: RecencySeeds::destroy,
        delete: |p0| unsafe {
            RecencySeeds::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: RecencySeeds::name,
        initialize: |p0, p1, p2| unsafe { Selector::<Program>::initialize(p0 as *mut Selector<Program>, p1, p2) },
        on_added: |p0, p1, p2| unsafe { Selector::<Program>::on_added(p0 as *mut Selector<Program>, p1, p2) },
        pick: RecencySeeds::pick,
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::pick_related(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        on_outcome: |p0, p1, p2| unsafe { Selector::<Program>::on_outcome(p0 as *mut Selector<Program>, p1, p2) },
        wants_hit_edges: |p0| unsafe { Selector::<Program>::wants_hit_edges(p0 as *const Selector<Program>) },
        attach_seed_strategy: |p0, p1| unsafe {
            Selector::<Program>::attach_seed_strategy(p0 as *mut Selector<Program>, p1)
        },
        on_crash_edges: |p0, p1| unsafe { Selector::<Program>::on_crash_edges(p0 as *mut Selector<Program>, p1) },
        weight_of: |p0, p1| unsafe { Selector::<Program>::weight_of(p0 as *const Selector<Program>, p1) },
        set_weight: |p0, p1, p2| unsafe { Selector::<Program>::set_weight(p0 as *mut Selector<Program>, p1, p2) },
        params: RecencySeeds::params,
    },
},));

/// Tournament selection on the number of times a program was already
/// mutated: of `size` random candidates, the least mutated one wins. Gives
/// every program a fair number of mutations (Fuzzilli's
/// minMutationsPerSample) without any bookkeeping beyond a counter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TournamentSeeds {
    pub base: Selector<Program>,
    pub size: i32,
}

impl TournamentSeeds {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Selector::<Program>::destroy(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(
            ret,
            initializer_list::<ParamSpec> {
                __begin: &[ParamSpec {
                    name: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"size".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    type_: ParamSpecType::Number,
                    default_value: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"3".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"candidates per tournament".as_ptr(),
                        __size: 25,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::new(),
            size: JsonValue::get_int(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"size".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                3,
            ) as i32,
        };
        this.base.vptr = &raw const TOURNAMENT_SEEDS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"tournament".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        p3: *const function_3<*const Program>,
    ) -> usize {
        let mut best = Random::index(rng, VectorProgram::size(candidates));
        let mut i: i32 = 1;
        while i < (*this).size {
            let candidate = Random::index(rng, VectorProgram::size(candidates));
            if AtomicBasePerThreadSynchState::load(
                &raw const (*(*VectorProgram::index_const(candidates, candidate) as *mut Program)).picks.base.base,
                MEMORY_ORDER_RELAXED,
            ) < AtomicBasePerThreadSynchState::load(
                &raw const (*(*VectorProgram::index_const(candidates, best) as *mut Program)).picks.base.base,
                MEMORY_ORDER_RELAXED,
            ) {
                best = candidate;
            }
            i += 1;
        }
        best
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::construct(ret);
        let _o = rt::guard(ret);
        JsonObject::add_i32(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"size".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*this).size,
        );
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TournamentSeedsVtable {
    pub destroy: unsafe fn(*mut TournamentSeeds),
    pub delete: unsafe fn(*mut TournamentSeeds),
    pub name: unsafe fn(*const TournamentSeeds) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut TournamentSeeds, *const VectorProgram, *mut basic_string<i8>) -> bool,
    pub on_added: unsafe fn(*mut TournamentSeeds, *const VectorProgram, usize),
    pub pick:
        unsafe fn(*mut TournamentSeeds, *const VectorProgram, *mut Random, *const function_3<*const Program>) -> usize,
    pub pick_related: unsafe fn(
        *mut TournamentSeeds,
        *const VectorProgram,
        usize,
        *mut Random,
        *const function_3<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut TournamentSeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const TournamentSeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut TournamentSeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut TournamentSeeds, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const TournamentSeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut TournamentSeeds, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const TournamentSeeds),
}

pub static TOURNAMENT_SEEDS_VTABLE: rt::Const<(rt::VTable<TournamentSeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TournamentSeedsVtable {
        destroy: TournamentSeeds::destroy,
        delete: |p0| unsafe {
            TournamentSeeds::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: TournamentSeeds::name,
        initialize: |p0, p1, p2| unsafe { Selector::<Program>::initialize(p0 as *mut Selector<Program>, p1, p2) },
        on_added: |p0, p1, p2| unsafe { Selector::<Program>::on_added(p0 as *mut Selector<Program>, p1, p2) },
        pick: TournamentSeeds::pick,
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::pick_related(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        on_outcome: |p0, p1, p2| unsafe { Selector::<Program>::on_outcome(p0 as *mut Selector<Program>, p1, p2) },
        wants_hit_edges: |p0| unsafe { Selector::<Program>::wants_hit_edges(p0 as *const Selector<Program>) },
        attach_seed_strategy: |p0, p1| unsafe {
            Selector::<Program>::attach_seed_strategy(p0 as *mut Selector<Program>, p1)
        },
        on_crash_edges: |p0, p1| unsafe { Selector::<Program>::on_crash_edges(p0 as *mut Selector<Program>, p1) },
        weight_of: |p0, p1| unsafe { Selector::<Program>::weight_of(p0 as *const Selector<Program>, p1) },
        set_weight: |p0, p1, p2| unsafe { Selector::<Program>::set_weight(p0 as *mut Selector<Program>, p1, p2) },
        params: TournamentSeeds::params,
    },
},));

/// Prefers programs whose mutations already produced new corpus programs:
/// of `size` random candidates, the one with most children wins (ties: least
/// mutated), so that it stays O(1).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProductiveSeeds {
    pub base: Selector<Program>,
    pub size: i32,
}

impl ProductiveSeeds {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Selector::<Program>::destroy(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(
            ret,
            initializer_list::<ParamSpec> {
                __begin: &[ParamSpec {
                    name: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"size".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    type_: ParamSpecType::Number,
                    default_value: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"3".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"candidates per tournament".as_ptr(),
                        __size: 25,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::new(),
            size: JsonValue::get_int(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"size".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                3,
            ) as i32,
        };
        this.base.vptr = &raw const PRODUCTIVE_SEEDS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"productive".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        p3: *const function_3<*const Program>,
    ) -> usize {
        let mut best = Random::index(rng, VectorProgram::size(candidates));
        let mut i: i32 = 1;
        while i < (*this).size {
            let candidate = Random::index(rng, VectorProgram::size(candidates));
            let bc = AtomicBasePerThreadSynchState::load(
                &raw const (*(*VectorProgram::index_const(candidates, best) as *mut Program)).children.base.base,
                MEMORY_ORDER_RELAXED,
            );
            let cc = AtomicBasePerThreadSynchState::load(
                &raw const (*(*VectorProgram::index_const(candidates, candidate) as *mut Program)).children.base.base,
                MEMORY_ORDER_RELAXED,
            );
            if cc > bc
                || (cc == bc
                    && AtomicBasePerThreadSynchState::load(
                        &raw const (*(*VectorProgram::index_const(candidates, candidate) as *mut Program))
                            .picks
                            .base
                            .base,
                        MEMORY_ORDER_RELAXED,
                    ) < AtomicBasePerThreadSynchState::load(
                        &raw const (*(*VectorProgram::index_const(candidates, best) as *mut Program)).picks.base.base,
                        MEMORY_ORDER_RELAXED,
                    ))
            {
                best = candidate;
            }
            i += 1;
        }
        best
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::construct(ret);
        let _o = rt::guard(ret);
        JsonObject::add_i32(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"size".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*this).size,
        );
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProductiveSeedsVtable {
    pub destroy: unsafe fn(*mut ProductiveSeeds),
    pub delete: unsafe fn(*mut ProductiveSeeds),
    pub name: unsafe fn(*const ProductiveSeeds) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut ProductiveSeeds, *const VectorProgram, *mut basic_string<i8>) -> bool,
    pub on_added: unsafe fn(*mut ProductiveSeeds, *const VectorProgram, usize),
    pub pick:
        unsafe fn(*mut ProductiveSeeds, *const VectorProgram, *mut Random, *const function_3<*const Program>) -> usize,
    pub pick_related: unsafe fn(
        *mut ProductiveSeeds,
        *const VectorProgram,
        usize,
        *mut Random,
        *const function_3<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut ProductiveSeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const ProductiveSeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut ProductiveSeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut ProductiveSeeds, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const ProductiveSeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut ProductiveSeeds, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const ProductiveSeeds),
}

pub static PRODUCTIVE_SEEDS_VTABLE: rt::Const<(rt::VTable<ProductiveSeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProductiveSeedsVtable {
        destroy: ProductiveSeeds::destroy,
        delete: |p0| unsafe {
            ProductiveSeeds::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: ProductiveSeeds::name,
        initialize: |p0, p1, p2| unsafe { Selector::<Program>::initialize(p0 as *mut Selector<Program>, p1, p2) },
        on_added: |p0, p1, p2| unsafe { Selector::<Program>::on_added(p0 as *mut Selector<Program>, p1, p2) },
        pick: ProductiveSeeds::pick,
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Selector::<Program>::pick_related(p0 as *mut Selector<Program>, p1, p2, p3, p4)
        },
        on_outcome: |p0, p1, p2| unsafe { Selector::<Program>::on_outcome(p0 as *mut Selector<Program>, p1, p2) },
        wants_hit_edges: |p0| unsafe { Selector::<Program>::wants_hit_edges(p0 as *const Selector<Program>) },
        attach_seed_strategy: |p0, p1| unsafe {
            Selector::<Program>::attach_seed_strategy(p0 as *mut Selector<Program>, p1)
        },
        on_crash_edges: |p0, p1| unsafe { Selector::<Program>::on_crash_edges(p0 as *mut Selector<Program>, p1) },
        weight_of: |p0, p1| unsafe { Selector::<Program>::weight_of(p0 as *const Selector<Program>, p1) },
        set_weight: |p0, p1, p2| unsafe { Selector::<Program>::set_weight(p0 as *mut Selector<Program>, p1, p2) },
        params: ProductiveSeeds::params,
    },
},));

/// Partner strategy: a uniform pick that is not the anchor, in at most
/// `tries` attempts (none: no partner, the mutation is skipped).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformPartners {
    pub base: Selector<Program>,
    pub tries: i32,
}

impl UniformPartners {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Selector::<Program>::destroy(this as *mut Selector<Program>); }

    #[inline]
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(
            ret,
            initializer_list::<ParamSpec> {
                __begin: &[ParamSpec {
                    name: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"tries".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    type_: ParamSpecType::Number,
                    default_value: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"4".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"attempts to draw a program other than the anchor".as_ptr(),
                        __size: 48,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn new(params: *const JsonValue) -> Self {
        let mut this = Self {
            base: Selector::<Program>::new(),
            tries: JsonValue::get_int(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"tries".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                4,
            ) as i32,
        };
        this.base.vptr = &raw const UNIFORM_PARTNERS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"uniform-partner".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        p3: *const function_3<*const Program>,
    ) -> usize {
        Random::index(rng, VectorProgram::size(candidates))
    }

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const VectorProgram,
        anchor: usize,
        rng: *mut Random,
        p4: *const function_3<*const Program>,
    ) -> usize {
        if VectorProgram::size(candidates) < 2 {
            return NO_CHOICE;
        }
        let mut attempt: i32 = 0;
        while attempt < (*this).tries {
            let candidate = Random::index(rng, VectorProgram::size(candidates));
            if candidate != anchor {
                return candidate;
            }
            attempt += 1;
        }
        NO_CHOICE
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::construct(ret);
        let _o = rt::guard(ret);
        JsonObject::add_i32(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"tries".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            (*this).tries,
        );
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformPartnersVtable {
    pub destroy: unsafe fn(*mut UniformPartners),
    pub delete: unsafe fn(*mut UniformPartners),
    pub name: unsafe fn(*const UniformPartners) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut UniformPartners, *const VectorProgram, *mut basic_string<i8>) -> bool,
    pub on_added: unsafe fn(*mut UniformPartners, *const VectorProgram, usize),
    pub pick:
        unsafe fn(*mut UniformPartners, *const VectorProgram, *mut Random, *const function_3<*const Program>) -> usize,
    pub pick_related: unsafe fn(
        *mut UniformPartners,
        *const VectorProgram,
        usize,
        *mut Random,
        *const function_3<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut UniformPartners, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const UniformPartners) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut UniformPartners, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut UniformPartners, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const UniformPartners, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut UniformPartners, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const UniformPartners),
}

pub static UNIFORM_PARTNERS_VTABLE: rt::Const<(rt::VTable<UniformPartnersVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UniformPartnersVtable {
        destroy: UniformPartners::destroy,
        delete: |p0| unsafe {
            UniformPartners::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: UniformPartners::name,
        initialize: |p0, p1, p2| unsafe { Selector::<Program>::initialize(p0 as *mut Selector<Program>, p1, p2) },
        on_added: |p0, p1, p2| unsafe { Selector::<Program>::on_added(p0 as *mut Selector<Program>, p1, p2) },
        pick: UniformPartners::pick,
        pick_related: UniformPartners::pick_related,
        on_outcome: |p0, p1, p2| unsafe { Selector::<Program>::on_outcome(p0 as *mut Selector<Program>, p1, p2) },
        wants_hit_edges: |p0| unsafe { Selector::<Program>::wants_hit_edges(p0 as *const Selector<Program>) },
        attach_seed_strategy: |p0, p1| unsafe {
            Selector::<Program>::attach_seed_strategy(p0 as *mut Selector<Program>, p1)
        },
        on_crash_edges: |p0, p1| unsafe { Selector::<Program>::on_crash_edges(p0 as *mut Selector<Program>, p1) },
        weight_of: |p0, p1| unsafe { Selector::<Program>::weight_of(p0 as *const Selector<Program>, p1) },
        set_weight: |p0, p1, p2| unsafe { Selector::<Program>::set_weight(p0 as *mut Selector<Program>, p1, p2) },
        params: UniformPartners::params,
    },
},));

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
///               (or is_target(e)) of w(e) / count(e)^rarity_exponent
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
    pub params: RarityStateParams,
    pub counts: VectorU16Allocator,
    pub heap: PriorityQueueRarityStateEntry,
    pub target_programs: VectorElementOfImplCorpusTypeAllocator,
    /// Change-based fuzzing: the favored programs of each reached target feature,
    /// and the reached target features in the order of their first program.
    pub favored: UnorderedMapUsizeVectorU32,
    pub reached_targets: VectorU32Allocator,
    /// The imported seeds, and how many of them reach each target feature.
    pub imports: usize,
    pub import_target_hits: UnorderedMapU32U32,
}

impl RarityState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapU32U32::destroy(&raw mut (*this).import_target_hits);
        VectorU32Allocator::destroy(&raw mut (*this).reached_targets);
        UnorderedMapUsizeVectorU32::destroy_2(&raw mut (*this).favored);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).target_programs);
        PriorityQueueRarityStateEntry::destroy(&raw mut (*this).heap);
        VectorU16Allocator::destroy(&raw mut (*this).counts);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for RarityState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RarityState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityStateParams {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityStateEntry {
    pub energy: f64,
    pub index: usize,
}

impl RarityStateEntry {
    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool {
        if self.energy != other.energy { self.energy < other.energy } else { self.index > other.index }
    }
}

impl RarityStateParams {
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
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(ret, initializer_list::<ParamSpec> { __begin: &[ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"age_exponent".as_ptr(), __size: 12, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"1.5".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"energy decay with uses: (age + 1)^-x".as_ptr(), __size: 36, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"size_exponent".as_ptr(), __size: 13, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"2.0".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"size penalty: 1 + ln(size)^x".as_ptr(), __size: 28, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"rarity_exponent".as_ptr(), __size: 15, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"3.0".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"edge weight 1 / count^x".as_ptr(), __size: 23, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"rare_edge_limit".as_ptr(), __size: 15, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"8".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"an edge reached by this many programs is common".as_ptr(), __size: 47, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"max_tracked_edges".as_ptr(), __size: 17, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"128".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"rare edges remembered per program".as_ptr(), __size: 33, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"size_unit".as_ptr(), __size: 9, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"4".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"AST nodes per size unit (Fuzzilli counts instructions)".as_ptr(), __size: 54, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"partner_pool".as_ptr(), __size: 12, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"3".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"tournament size of the partner pick".as_ptr(), __size: 35, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"partner_age_increment".as_ptr(), __size: 21, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0.2".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"age added to a program picked as partner".as_ptr(), __size: 40, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"target_pick".as_ptr(), __size: 11, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0.5".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"change-based fuzzing: share of picks among the programs that reach a target".as_ptr(), __size: 75, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"target_tournament".as_ptr(), __size: 17, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"4".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"change-based fuzzing: tournament size of a target pick".as_ptr(), __size: 54, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"target_favored".as_ptr(), __size: 14, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"4".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"change-based fuzzing: cheapest programs (size x time) kept per target feature; a target pick takes the rarest of target_tournament reached target features and its least used program (0: tournament on energy)".as_ptr(), __size: 207, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"target_common_share".as_ptr(), __size: 19, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0.25".as_ptr(), __size: 4, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"change-based fuzzing: target picks skip a target feature that more than this share of the imported seeds reach (0: off)".as_ptr(), __size: 119, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"time_exponent".as_ptr(), __size: 13, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0.5".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"execution-time penalty exponent (0 disables)".as_ptr(), __size: 44, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"time_unit_ms".as_ptr(), __size: 12, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"10".as_ptr(), __size: 2, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"execution time (ms) at which the time penalty doubles".as_ptr(), __size: 53, _of: std::marker::PhantomData } }] as *const [ParamSpec; 14] as *const ParamSpec, __size: 14 });
    }

    #[inline]
    pub unsafe fn read_params(params: *const JsonValue) -> RarityStateParams {
        let mut p = RarityStateParams::new();
        p.age_exponent = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"age_exponent".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            p.age_exponent,
        );
        p.size_exponent = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"size_exponent".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            p.size_exponent,
        );
        p.rarity_exponent = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"rarity_exponent".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            p.rarity_exponent,
        );
        p.rare_edge_limit = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"rare_edge_limit".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            p.rare_edge_limit as isize,
        ) as i32;
        p.max_tracked_edges = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_tracked_edges".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            p.max_tracked_edges as isize,
        ) as i32;
        p.size_unit = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"size_unit".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            p.size_unit,
        );
        p.partner_pool = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"partner_pool".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            p.partner_pool as isize,
        ) as i32;
        p.partner_age_increment = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"partner_age_increment".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            p.partner_age_increment,
        );
        p.target_pick = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_pick".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            p.target_pick,
        );
        p.target_tournament = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_tournament".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            p.target_tournament as isize,
        ) as i32;
        p.target_favored = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_favored".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            p.target_favored as isize,
        ) as i32;
        p.target_common_share = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_common_share".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            p.target_common_share,
        );
        p.time_exponent = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"time_exponent".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            p.time_exponent,
        );
        p.time_unit_ms = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"time_unit_ms".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            p.time_unit_ms,
        );
        p
    }

    #[inline]
    pub unsafe fn validate(p: *const RarityStateParams, error: *mut basic_string<i8>) -> bool {
        if (*p).rare_edge_limit < 1 || (*p).rare_edge_limit > 254 {
            <basic_string<i8>>::assign_str_2(error, c"rare_edge_limit must be in [1, 254]".as_ptr());
            return false;
        }
        if (*p).target_pick < 0.0
            || (*p).target_pick > 1.0
            || (*p).target_tournament < 1
            || (*p).target_favored < 0
            || (*p).target_common_share < 0.0
            || (*p).target_common_share > 1.0
        {
            <basic_string<i8>>::assign_str_2(
                error,
                c"target_pick and target_common_share must be in [0, 1], target_tournament >= 1, target_favored >= 0"
                    .as_ptr(),
            );
            return false;
        }
        if (*p).max_tracked_edges < 1 || (*p).partner_pool < 1 || (*p).size_unit <= 0.0 || (*p).time_unit_ms <= 0.0 {
            <basic_string<i8>>::assign_str_2(
                error,
                c"max_tracked_edges and partner_pool must be >= 1, size_unit and time_unit_ms > 0".as_ptr(),
            );
            return false;
        }
        {
            rt::local!(t, [f64; 5]);
            *(t as *mut f64) = (*p).age_exponent;
            *(t as *mut f64).add(1) = (*p).size_exponent;
            *(t as *mut f64).add(2) = (*p).rarity_exponent;
            *(t as *mut f64).add(3) = (*p).partner_age_increment;
            *(t as *mut f64).add(4) = (*p).time_exponent;
            let range = initializer_list::<f64> { __begin: t as *const f64, __size: 5 };
            for x in rt::values(range.begin(), range.end()) {
                if !isfinite_f64(x) || x < 0.0 {
                    <basic_string<i8>>::assign_str_2(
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
    pub unsafe fn construct(this: *mut Self, params: *const RarityStateParams) {
        (*this).params = *params;
        (*this).counts = VectorU16Allocator::new();
        (*this).heap = PriorityQueueRarityStateEntry::new();
        (*this).target_programs = VectorElementOfImplCorpusTypeAllocator::new();
        (*this).favored = UnorderedMapUsizeVectorU32::new();
        (*this).reached_targets = VectorU32Allocator::new();
        (*this).imports = 0;
        (*this).import_target_hits = UnorderedMapU32U32::new();
    }

    #[inline]
    pub unsafe fn params_json(ret: *mut JsonObject, this: *const Self) {
        JsonObject::construct(ret);
        let _o = rt::guard(ret);
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"age_exponent".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                (*this).params.age_exponent,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"size_exponent".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params.size_exponent,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rarity_exponent".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                (*this).params.rarity_exponent,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"rare_edge_limit".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*this).params.rare_edge_limit,
        );
        JsonObject::add_f64(
            JsonObject::add_i32(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"max_tracked_edges".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                (*this).params.max_tracked_edges,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"size_unit".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*this).params.size_unit,
        );
        JsonObject::add_f64(
            JsonObject::add_i32(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"partner_pool".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                (*this).params.partner_pool,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"partner_age_increment".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            (*this).params.partner_age_increment,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"target_pick".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                (*this).params.target_pick,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_tournament".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*this).params.target_tournament,
        );
        JsonObject::add_f64(
            JsonObject::add_i32(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"target_favored".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                (*this).params.target_favored,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_common_share".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            (*this).params.target_common_share,
        );
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"time_exponent".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                (*this).params.time_exponent,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"time_unit_ms".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*this).params.time_unit_ms,
        );
        core::mem::forget(_o);
    }

    #[inline]
    pub unsafe fn on_added(this: *mut Self, candidates: *const VectorProgram, index: usize) {
        let program = *VectorProgram::index_const(candidates, index);
        // Without the full edge set (e.g. imports that were not re-run), fall
        // back to the program's new edges.
        rt::object!(
            edges = VectorU32Allocator::construct_copy(
                if VectorU32Allocator::empty(&raw const (*(program as *mut Program)).hit_edges) {
                    &raw const (*program).edges
                } else {
                    &raw const (*(program as *mut Program)).hit_edges
                }
            )
        );
        for edge in rt::values(
            VectorU32Allocator::begin_const(&raw const (*program).edges).__i,
            VectorU32Allocator::end_const(&raw const (*program).edges).__i,
        ) {
            VectorU32Allocator::push_back(edges, edge);
        }
        sort_ptr___wrap_iter::<u32>(VectorU32Allocator::begin(edges), VectorU32Allocator::end(edges));
        VectorU32Allocator::erase_wrap_iter(
            edges,
            __wrap_iter::<*const u32>::from_ptr(unique::<__wrap_iter<*mut u32>>(
                VectorU32Allocator::begin(edges),
                VectorU32Allocator::end(edges),
            )),
            __wrap_iter::<*const u32>::from_ptr(VectorU32Allocator::end(edges)),
        );
        let limit = (*this).params.rare_edge_limit as u16;
        if !VectorU32Allocator::empty(edges)
            && *VectorU32Allocator::back(edges) as usize >= VectorU16Allocator::size(&raw const (*this).counts)
        {
            VectorU16Allocator::resize_with_x(
                &raw mut (*this).counts,
                *VectorU32Allocator::back(edges) as usize + 4096,
                &0,
            );
        }
        let mut weights = FeatureWeights::active();
        rt::scoped!(VectorU32Allocator, rare = VectorU32Allocator::new());
        for edge in rt::values(VectorU32Allocator::begin(edges).__i, VectorU32Allocator::end(edges).__i) {
            let is_target = !weights.is_null() && FeatureWeights::is_target(weights, edge);
            let cap = if is_target { 65535i32 } else { limit as i32 } as u16;
            let count = VectorU16Allocator::index(&raw mut (*this).counts, edge as usize);
            if *count < cap {
                *count = (*count).wrapping_add(1);
            }
            if is_target || *count < limit {
                VectorU32Allocator::push_back(&raw mut rare, edge);
            }
        }
        // Keep target features first so max_tracked_edges never drops them, then
        // sort by highest weighted rarity (rarest first when all weights are 1).
        stable_sort::<__wrap_iter<*mut u32>, OnAddedClosure, 128>(
            VectorU32Allocator::begin(&raw mut rare),
            VectorU32Allocator::end(&raw mut rare),
            OnAddedClosure { weights: &raw mut weights, this_: this },
        );
        if VectorU32Allocator::size(&raw const rare) > (*this).params.max_tracked_edges as usize {
            VectorU32Allocator::resize(&raw mut rare, (*this).params.max_tracked_edges as usize);
        }
        VectorU32Allocator::assign_move(&raw mut (*(program as *mut Program)).rare_edges, &raw mut rare);
        PriorityQueueRarityStateEntry::push_move(
            &raw mut (*this).heap,
            RarityStateEntry { energy: Self::energy(this, program), index },
        );
        if !weights.is_null() {
            let imported = eq_str(&raw const (*Program::lineage(program)).origin, c"import".as_ptr());
            if imported {
                (*this).imports = (*this).imports.wrapping_add(1);
            }
            let mut reaches_target = false;
            for edge in rt::values(VectorU32Allocator::begin(edges).__i, VectorU32Allocator::end(edges).__i) {
                if FeatureWeights::is_target(weights, edge) {
                    reaches_target = true;
                    Self::add_favored(this, candidates, edge, index);
                    if imported {
                        let p = UnorderedMapU32U32::index_u32(&raw mut (*this).import_target_hits, &raw const edge);
                        *p = (*p).wrapping_add(1);
                    }
                }
            }
            if reaches_target {
                VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut (*this).target_programs, index);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnAddedClosure {
    pub weights: *mut *const FeatureWeights,
    pub this_: *mut RarityState,
}

impl OnAddedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32) -> bool {
        let ta = !(*(*this).weights).is_null() && FeatureWeights::is_target(*(*this).weights, a);
        let tb = !(*(*this).weights).is_null() && FeatureWeights::is_target(*(*this).weights, b);
        if ta != tb {
            return ta;
        }
        RarityState::score((*this).this_, a, *(*this).weights) > RarityState::score((*this).this_, b, *(*this).weights)
    }
}

impl RarityState {
    /// The cost of a program for the favored lists: its size times its
    /// execution time, like the "top rated" entries of AFL.
    #[inline]
    pub unsafe fn cost(this: *const Self, program: *const Program) -> f64 {
        let ms = (*program).exec_time_us as f64 / 1000.0;
        rt::max(1.0f64, Program::node_count(program) as f64) * (1.0 + ms / (*this).params.time_unit_ms)
    }

    /// Keeps the target_favored cheapest programs that reach `edge`, cheapest
    /// first.
    #[inline]
    pub unsafe fn add_favored(this: *mut Self, candidates: *const VectorProgram, edge: u32, index: usize) {
        if (*this).params.target_favored <= 0 {
            return;
        }
        let favored = UnorderedMapUsizeVectorU32::index(&raw mut (*this).favored, &raw const edge);
        if VectorElementOfImplCorpusTypeAllocator::empty(favored) {
            VectorU32Allocator::push_back(&raw mut (*this).reached_targets, edge);
        }
        let cost = Self::cost(this, *VectorProgram::index_const(candidates, index));
        let at = find_if::<__wrap_iter<*mut usize>, AddFavoredClosure, 0>(
            VectorElementOfImplCorpusTypeAllocator::begin(favored),
            VectorElementOfImplCorpusTypeAllocator::end(favored),
            AddFavoredClosure { cost: &raw const cost, this_: this, candidates },
        );
        if eq_wrap_iter::<usize>(at, VectorElementOfImplCorpusTypeAllocator::end(favored))
            && VectorElementOfImplCorpusTypeAllocator::size(favored) >= (*this).params.target_favored as usize
        {
            return;
        }
        VectorElementOfImplCorpusTypeAllocator::insert_usize(
            favored,
            __wrap_iter::<*const usize>::from_ptr(at),
            &raw const index,
        );
        if VectorElementOfImplCorpusTypeAllocator::size(favored) > (*this).params.target_favored as usize {
            VectorElementOfImplCorpusTypeAllocator::pop_back(favored);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddFavoredClosure {
    pub cost: *const f64,
    pub this_: *mut RarityState,
    pub candidates: *const VectorProgram,
}

impl AddFavoredClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, other: usize) -> bool {
        *(*this).cost < RarityState::cost((*this).this_, *VectorProgram::index_const((*this).candidates, other))
    }
}

impl RarityState {
    /// True if more than target_common_share of the imported seeds reach the
    /// target feature `edge`. Such a feature runs in most compilations, so it
    /// does not tell the programs apart. The seeds are a sample that the
    /// target picks did not bias.
    #[inline]
    pub unsafe fn common_target(this: *const Self, edge: u32) -> bool {
        if (*this).imports == 0 || (*this).params.target_common_share <= 0.0 {
            return false;
        }
        let it = UnorderedMapU32U32::find_const(&raw const (*this).import_target_hits, &raw const edge);
        !eq_hash_const_iterator::<u32, u32>(it, UnorderedMapU32U32::end_const(&raw const (*this).import_target_hits))
            && (*it.arrow()).second as f64 > (*this).params.target_common_share * (*this).imports as f64
    }

    /// A favored program of a reached target feature, other than `anchor`
    /// (NO_CHOICE if none). The feature is the rarest of target_tournament
    /// random reached target features that are not common (common_target). The
    /// program is the least used one of the feature.
    #[inline]
    pub unsafe fn pick_favored(
        this: *const Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        anchor: usize,
    ) -> usize {
        let weights = FeatureWeights::active();
        let mut best: u32 = 0;
        let mut best_score: f64 = -1.0;
        let mut i: i32 = 0;
        let mut tries: i32 = 0;
        while i < (*this).params.target_tournament
            && tries < 4i32.wrapping_mul((*this).params.target_tournament)
            && !VectorU32Allocator::empty(&raw const (*this).reached_targets)
        {
            'next: {
                let edge = *VectorU32Allocator::index_const(
                    &raw const (*this).reached_targets,
                    Random::index(rng, VectorU32Allocator::size(&raw const (*this).reached_targets)),
                );
                if Self::common_target(this, edge) {
                    break 'next;
                }
                i += 1;
                let score = Self::score(this, edge, weights);
                if score > best_score {
                    best = edge;
                    best_score = score;
                }
            }
            tries += 1;
        }
        if best_score < 0.0 {
            return NO_CHOICE;
        }
        let mut pick = NO_CHOICE;
        let range = UnorderedMapUsizeVectorU32::at_const_u32(&raw const (*this).favored, &raw const best);
        for index in rt::values(
            VectorElementOfImplCorpusTypeAllocator::begin_const(range).__i,
            VectorElementOfImplCorpusTypeAllocator::end_const(range).__i,
        ) {
            if index != anchor
                && (pick == NO_CHOICE
                    || (*(*VectorProgram::index_const(candidates, index) as *mut Program)).age
                        < (*(*VectorProgram::index_const(candidates, pick) as *mut Program)).age)
            {
                pick = index;
            }
        }
        pick
    }

    /// Change-based fuzzing: with probability target_pick, a program that reaches
    /// a target (NO_CHOICE otherwise). With target_favored, a favored program of a
    /// rare reached target feature (pick_favored). Otherwise the best of
    /// target_tournament random programs that reach a target.
    #[inline]
    pub unsafe fn pick_target(this: *mut Self, candidates: *const VectorProgram, rng: *mut Random) -> usize {
        if VectorElementOfImplCorpusTypeAllocator::empty(&raw const (*this).target_programs)
            || !Random::chance(rng, (*this).params.target_pick)
        {
            return NO_CHOICE;
        }
        if (*this).params.target_favored > 0 {
            let index = Self::pick_favored(this, candidates, rng, NO_CHOICE);
            if index != NO_CHOICE {
                (*(*VectorProgram::index_const(candidates, index) as *mut Program)).age += 1.0;
            }
            return index;
        }
        let mut best = *VectorElementOfImplCorpusTypeAllocator::index(
            &raw mut (*this).target_programs,
            Random::index(rng, VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).target_programs)),
        );
        let mut best_energy = Self::energy(this, *VectorProgram::index_const(candidates, best));
        let mut i: i32 = 1;
        while i < (*this).params.target_tournament {
            let candidate = *VectorElementOfImplCorpusTypeAllocator::index(
                &raw mut (*this).target_programs,
                Random::index(rng, VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).target_programs)),
            );
            let energy = Self::energy(this, *VectorProgram::index_const(candidates, candidate));
            if energy > best_energy {
                best = candidate;
                best_energy = energy;
            }
            i += 1;
        }
        (*(*VectorProgram::index_const(candidates, best) as *mut Program)).age += 1.0;
        best
    }

    /// Fuzzilli's RarityCorpus counts the edges of a reproducible crash as
    /// seen once more, which lowers the energy of the programs leading there.
    #[inline]
    pub unsafe fn record_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {
        let limit = (*this).params.rare_edge_limit as u16;
        let weights = FeatureWeights::active();
        for edge in rt::values(VectorU32Allocator::begin_const(edges).__i, VectorU32Allocator::end_const(edges).__i) {
            if edge as usize >= VectorU16Allocator::size(&raw const (*this).counts) {
                VectorU16Allocator::resize_with_x(&raw mut (*this).counts, edge as usize + 4096, &0);
            }
            let is_target = !weights.is_null() && FeatureWeights::is_target(weights, edge);
            let cap = if is_target { 65535i32 } else { limit as i32 } as u16;
            if *VectorU16Allocator::index(&raw mut (*this).counts, edge as usize) < cap {
                let p = VectorU16Allocator::index(&raw mut (*this).counts, edge as usize);
                *p = (*p).wrapping_add(1);
            }
        }
    }

    /// The contribution of one feature to the rarity of a program: its weight
    /// (corpus/feature_weights.h) divided by count^rarity_exponent.
    #[inline]
    pub unsafe fn score(this: *const Self, edge: u32, weights: *const FeatureWeights) -> f64 {
        let w: f64 = if !weights.is_null() { FeatureWeights::of(weights, edge) } else { 1.0 };
        w / rt::math::pow(
            (*VectorU16Allocator::index_const(&raw const (*this).counts, edge as usize)).max(1) as f64,
            (*this).params.rarity_exponent,
        )
    }

    #[inline]
    pub unsafe fn energy(this: *const Self, program: *const Program) -> f64 {
        let mut rarity: f64 = 0.0;
        let weights = FeatureWeights::active();
        let limit = (*this).params.rare_edge_limit as u16;
        for edge in rt::values(
            VectorU32Allocator::begin(&raw mut (*(program as *mut Program)).rare_edges).__i,
            VectorU32Allocator::end(&raw mut (*(program as *mut Program)).rare_edges).__i,
        ) {
            let is_target = !weights.is_null() && FeatureWeights::is_target(weights, edge);
            if is_target || *VectorU16Allocator::index_const(&raw const (*this).counts, edge as usize) < limit {
                rarity += Self::score(this, edge, weights);
            }
        }
        if rarity == 0.0 {
            return 0.0;
        }
        let size: f64 = rt::max(1.0f64, Program::node_count(program) as f64 / (*this).params.size_unit);
        let ln_size = log_with_x(size);
        let size_pen: f64 = 1.0 + rt::math::pow(ln_size, (*this).params.size_exponent);
        let mut time_pen: f64 = 1.0;
        if (*program).exec_time_us > 0 && (*this).params.time_exponent > 0.0 {
            let time_units = (*program).exec_time_us as f64 / ((*this).params.time_unit_ms * 1000.0);
            time_pen += rt::math::pow(time_units, (*this).params.time_exponent);
        }
        rarity
            / (rt::math::pow((*(program as *mut Program)).age + 1.0, (*this).params.age_exponent) * size_pen * time_pen)
    }

    /// The seed pick: highest current energy (NO_CHOICE if every program's
    /// energy is 0; the caller then picks uniformly).
    #[inline]
    pub unsafe fn pick_seed(this: *mut Self, candidates: *const VectorProgram) -> usize {
        while !PriorityQueueRarityStateEntry::empty(&raw const (*this).heap) {
            let top = *PriorityQueueRarityStateEntry::top(&raw const (*this).heap);
            PriorityQueueRarityStateEntry::pop::<__wrap_iter<*mut RarityStateEntry>>(&raw mut (*this).heap);
            let current = Self::energy(this, *VectorProgram::index_const(candidates, top.index));
            if current <= 0.0 {
                // never schedulable again: drop it from the heap
                continue;
            }
            if current < top.energy * (1.0 - 1e-9) {
                PriorityQueueRarityStateEntry::push_move(
                    &raw mut (*this).heap,
                    RarityStateEntry { energy: current, index: top.index },
                );
                continue;
            }
            let program = *VectorProgram::index_const(candidates, top.index);
            (*(program as *mut Program)).age += 1.0;
            PriorityQueueRarityStateEntry::push_move(
                &raw mut (*this).heap,
                RarityStateEntry { energy: Self::energy(this, program), index: top.index },
            );
            return top.index;
        }
        NO_CHOICE
    }

    /// The partner pick: the best of `partner_pool` random programs with
    /// energy (uniform among all if none has energy left).
    #[inline]
    pub unsafe fn pick_partner(
        this: *mut Self,
        candidates: *const VectorProgram,
        anchor: usize,
        rng: *mut Random,
    ) -> usize {
        let n = VectorProgram::size(candidates);
        if n < 2 {
            return NO_CHOICE;
        }
        let has_other_target = VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).target_programs) > 1
            || (VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).target_programs) == 1
                && *VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).target_programs, 0) != anchor);
        let mut use_targets = has_other_target && Random::chance(rng, (*this).params.target_pick);
        if use_targets && (*this).params.target_favored > 0 {
            let index = Self::pick_favored(this, candidates, rng, anchor);
            if index != NO_CHOICE {
                (*(*VectorProgram::index_const(candidates, index) as *mut Program)).age +=
                    (*this).params.partner_age_increment;
                return index;
            }
            // No rare target feature: a normal partner pick.
            use_targets = false;
        }
        let mut best = NO_CHOICE;
        let mut best_energy: f64 = 0.0;
        let mut i: i32 = 0;
        let mut attempts: i32 = 0;
        while i < (*this).params.partner_pool && attempts < 4i32.wrapping_mul((*this).params.partner_pool) {
            'next: {
                let candidate: usize = if use_targets {
                    *VectorElementOfImplCorpusTypeAllocator::index(
                        &raw mut (*this).target_programs,
                        Random::index(
                            rng,
                            VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).target_programs),
                        ),
                    )
                } else {
                    Random::index(rng, n)
                };
                if candidate == anchor {
                    break 'next;
                }
                let energy = Self::energy(this, *VectorProgram::index_const(candidates, candidate));
                if energy <= 0.0 {
                    break 'next;
                }
                i += 1;
                if best == NO_CHOICE || energy > best_energy {
                    best = candidate;
                    best_energy = energy;
                }
            }
            attempts += 1;
        }
        if best == NO_CHOICE {
            let mut attempt: i32 = 0;
            while attempt < 4 && best == NO_CHOICE {
                let candidate = Random::index(rng, n);
                if candidate != anchor {
                    best = candidate;
                }
                attempt += 1;
            }
            return best;
        }
        (*(*VectorProgram::index_const(candidates, best) as *mut Program)).age += (*this).params.partner_age_increment;
        best
    }
}

impl Call<u32, u32, bool> for OnAddedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: u32, b: u32) -> bool { OnAddedClosure::call(this, a, b) }
}

impl minimize_command::Call<usize, bool, 0, (), 0> for AddFavoredClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, other: usize) -> bool { AddFavoredClosure::call(this, other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaritySeeds {
    pub base: Selector<Program>,
    pub state: shared_ptr<RarityState>,
}

impl RaritySeeds {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<RarityState>>::destroy(&raw mut (*this).state);
        Selector::<Program>::destroy(this as *mut Selector<Program>);
    }

    #[inline]
    pub unsafe fn new(params: *const RarityStateParams) -> Self {
        let mut this = Self {
            base: Selector::<Program>::new(),
            state: make_shared::<*const RarityStateParams, RarityState, *const RarityStateParams>(params),
        };
        this.base.vptr = &raw const RARITY_SEEDS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> { __data: c"rarity".as_ptr(), __size: 6, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn on_added(this: *mut Self, candidates: *const VectorProgram, index: usize) {
        RarityState::on_added((*this).state.arrow(), candidates, index);
    }

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {
        RarityState::record_crash_edges((*this).state.arrow(), edges);
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        p3: *const function_3<*const Program>,
    ) -> usize {
        let mut index = RarityState::pick_target((*this).state.arrow(), candidates, rng);
        if index == NO_CHOICE {
            index = RarityState::pick_seed((*this).state.arrow(), candidates);
        }
        if index != NO_CHOICE { index } else { Random::index(rng, VectorProgram::size(candidates)) }
    }

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const VectorProgram,
        anchor: usize,
        rng: *mut Random,
        p4: *const function_3<*const Program>,
    ) -> usize {
        RarityState::pick_partner((*this).state.arrow(), candidates, anchor, rng)
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        RarityState::params_json(ret, (*this).state.arrow());
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> shared_ptr<RarityState> {
        <shared_ptr<RarityState>>::new_copy((*this).state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaritySeedsVtable {
    pub destroy: unsafe fn(*mut RaritySeeds),
    pub delete: unsafe fn(*mut RaritySeeds),
    pub name: unsafe fn(*const RaritySeeds) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut RaritySeeds, *const VectorProgram, *mut basic_string<i8>) -> bool,
    pub on_added: unsafe fn(*mut RaritySeeds, *const VectorProgram, usize),
    pub pick:
        unsafe fn(*mut RaritySeeds, *const VectorProgram, *mut Random, *const function_3<*const Program>) -> usize,
    pub pick_related: unsafe fn(
        *mut RaritySeeds,
        *const VectorProgram,
        usize,
        *mut Random,
        *const function_3<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut RaritySeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const RaritySeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut RaritySeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut RaritySeeds, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const RaritySeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut RaritySeeds, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const RaritySeeds),
}

pub static RARITY_SEEDS_VTABLE: rt::Const<(rt::VTable<RaritySeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RaritySeedsVtable {
        destroy: RaritySeeds::destroy,
        delete: |p0| unsafe {
            RaritySeeds::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: RaritySeeds::name,
        initialize: |p0, p1, p2| unsafe { Selector::<Program>::initialize(p0 as *mut Selector<Program>, p1, p2) },
        on_added: RaritySeeds::on_added,
        pick: RaritySeeds::pick,
        pick_related: RaritySeeds::pick_related,
        on_outcome: |p0, p1, p2| unsafe { Selector::<Program>::on_outcome(p0 as *mut Selector<Program>, p1, p2) },
        wants_hit_edges: RaritySeeds::wants_hit_edges,
        attach_seed_strategy: |p0, p1| unsafe {
            Selector::<Program>::attach_seed_strategy(p0 as *mut Selector<Program>, p1)
        },
        on_crash_edges: RaritySeeds::on_crash_edges,
        weight_of: |p0, p1| unsafe { Selector::<Program>::weight_of(p0 as *const Selector<Program>, p1) },
        set_weight: |p0, p1, p2| unsafe { Selector::<Program>::set_weight(p0 as *mut Selector<Program>, p1, p2) },
        params: RaritySeeds::params,
    },
},));

/// The partner side of "rarity": shares the seed strategy's state (counts and
/// ages) when the seeds use "rarity" too, otherwise keeps its own.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityPartners {
    pub base: Selector<Program>,
    pub own: shared_ptr<RarityState>,
    pub shared: shared_ptr<RarityState>,
}

impl RarityPartners {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<RarityState>>::destroy(&raw mut (*this).shared);
        <shared_ptr<RarityState>>::destroy(&raw mut (*this).own);
        Selector::<Program>::destroy(this as *mut Selector<Program>);
    }

    #[inline]
    pub unsafe fn new(params: *const RarityStateParams) -> Self {
        let mut this = Self {
            base: Selector::<Program>::new(),
            own: make_shared::<*const RarityStateParams, RarityState, *const RarityStateParams>(params),
            shared: <shared_ptr<RarityState>>::new(),
        };
        this.base.vptr = &raw const RARITY_PARTNERS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"rarity-partner".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Selector<Program>) {
        // No RTTI in V8 builds: the name identifies the class.
        if !seeds.is_null()
            && eq(
                ((**(seeds as *const *const Selector_2<Program, *const Program>)).name)(seeds),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rarity".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            )
        {
            <shared_ptr<RarityState>>::assign_move(
                &raw mut (*this).shared,
                &mut rt::scoped(RaritySeeds::state(seeds as *const RaritySeeds)).0,
            );
        } else if !seeds.is_null()
            && eq(
                ((**(seeds as *const *const Selector_2<Program, *const Program>)).name)(seeds),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rarity-partner".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            )
        {
            <shared_ptr<RarityState>>::assign(&raw mut (*this).shared, (*(seeds as *mut Self)).own);
        }
    }

    #[inline]
    pub unsafe fn on_added(this: *mut Self, candidates: *const VectorProgram, index: usize) {
        if eq_x::<RarityState>((*this).shared, std::ptr::null_mut::<rt::c_void>()) {
            RarityState::on_added((*this).own.arrow(), candidates, index);
        }
    }

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {
        if eq_x::<RarityState>((*this).shared, std::ptr::null_mut::<rt::c_void>()) {
            RarityState::record_crash_edges((*this).own.arrow(), edges);
        }
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorProgram,
        rng: *mut Random,
        p3: *const function_3<*const Program>,
    ) -> usize {
        Random::index(rng, VectorProgram::size(candidates))
    }

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const VectorProgram,
        anchor: usize,
        rng: *mut Random,
        p4: *const function_3<*const Program>,
    ) -> usize {
        RarityState::pick_partner(
            (*if !eq_x::<RarityState>((*this).shared, std::ptr::null_mut::<rt::c_void>()) {
                &raw mut (*this).shared
            } else {
                &raw mut (*this).own
            })
            .arrow(),
            candidates,
            anchor,
            rng,
        )
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        RarityState::params_json(ret, (*this).own.arrow());
        let _o = rt::guard(ret);
        JsonObject::add_bool(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"shares_seed_state".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            !eq_x::<RarityState>((*this).shared, std::ptr::null_mut::<rt::c_void>()),
        );
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityPartnersVtable {
    pub destroy: unsafe fn(*mut RarityPartners),
    pub delete: unsafe fn(*mut RarityPartners),
    pub name: unsafe fn(*const RarityPartners) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut RarityPartners, *const VectorProgram, *mut basic_string<i8>) -> bool,
    pub on_added: unsafe fn(*mut RarityPartners, *const VectorProgram, usize),
    pub pick:
        unsafe fn(*mut RarityPartners, *const VectorProgram, *mut Random, *const function_3<*const Program>) -> usize,
    pub pick_related: unsafe fn(
        *mut RarityPartners,
        *const VectorProgram,
        usize,
        *mut Random,
        *const function_3<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut RarityPartners, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const RarityPartners) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut RarityPartners, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut RarityPartners, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const RarityPartners, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut RarityPartners, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const RarityPartners),
}

pub static RARITY_PARTNERS_VTABLE: rt::Const<(rt::VTable<RarityPartnersVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RarityPartnersVtable {
        destroy: RarityPartners::destroy,
        delete: |p0| unsafe {
            RarityPartners::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: RarityPartners::name,
        initialize: |p0, p1, p2| unsafe { Selector::<Program>::initialize(p0 as *mut Selector<Program>, p1, p2) },
        on_added: RarityPartners::on_added,
        pick: RarityPartners::pick,
        pick_related: RarityPartners::pick_related,
        on_outcome: |p0, p1, p2| unsafe { Selector::<Program>::on_outcome(p0 as *mut Selector<Program>, p1, p2) },
        wants_hit_edges: RarityPartners::wants_hit_edges,
        attach_seed_strategy: RarityPartners::attach_seed_strategy,
        on_crash_edges: RarityPartners::on_crash_edges,
        weight_of: |p0, p1| unsafe { Selector::<Program>::weight_of(p0 as *const Selector<Program>, p1) },
        set_weight: |p0, p1, p2| unsafe { Selector::<Program>::set_weight(p0 as *mut Selector<Program>, p1, p2) },
        params: RarityPartners::params,
    },
},));

pub trait RegisterBuiltinSelectors: Sized {
    unsafe fn register_builtin_selectors(registry: Self);
}

/// Seeds and partners share one registry (both pick corpus programs); the
/// seed strategies ignore the anchor and the partner strategy has a plain
/// pick() too, so either can be configured at either point.
pub unsafe fn register_builtin_selectors(registry: *mut SelectorRegistry<Program>) {
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        let v = t.p();
        <basic_string<i8>>::construct_with_s(&raw mut (*v).name, c"uniform".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"every program equally likely".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*v).params = VectorParamSpec::new();
        let t_2 = RegisterBuiltinSelectorsClosure { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure::to_fn(&raw const t_2);
        SelectorRegistry::<Program>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        let v = t.p();
        <basic_string<i8>>::construct_with_s(&raw mut (*v).name, c"recency".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"some picks from the newest part of the corpus, the rest uniform".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        RecencySeeds::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_2 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_2::to_fn(&raw const t_2);
        SelectorRegistry::<Program>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        let v = t.p();
        <basic_string<i8>>::construct_with_s(&raw mut (*v).name, c"tournament".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"least mutated of a few random candidates".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        TournamentSeeds::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_3 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_3::to_fn(&raw const t_2);
        SelectorRegistry::<Program>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        let v = t.p();
        <basic_string<i8>>::construct_with_s(&raw mut (*v).name, c"productive".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"most productive of a few random candidates (ties: least mutated)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        ProductiveSeeds::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_4 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_4::to_fn(&raw const t_2);
        SelectorRegistry::<Program>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        let v = t.p();
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).name,
            c"uniform-partner".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"a uniform pick other than the anchor (the partner strategy)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        UniformPartners::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_5 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_5::to_fn(&raw const t_2);
        SelectorRegistry::<Program>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        let v = t.p();
        <basic_string<i8>>::construct_with_s(&raw mut (*v).name, c"rarity".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"Fuzzilli's RarityCorpus: highest energy (rare edges, age, size) as seed, tournament as partner".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        RarityState::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_6 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_6::to_fn(&raw const t_2);
        SelectorRegistry::<Program>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        let v = t.p();
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).name,
            c"rarity-partner".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"partner strategy of \"rarity\": best of a few random programs by energy (shares the seed state)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        RarityState::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_7 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_7::to_fn(&raw const t_2);
        SelectorRegistry::<Program>::register(registry, t.live());
    }
    SelectorRegistry::<Program>::set_default(
        registry,
        basic_string_view::<i8, CharTraitsI8> { __data: c"uniform".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    );
}

impl RegisterBuiltinSelectors for *mut SelectorRegistry<Program> {
    #[inline(always)]
    unsafe fn register_builtin_selectors(registry: Self) { register_builtin_selectors(registry) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *const JsonValue, p2: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        Self::call(std::ptr::null::<Self>(), p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrProgramSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const JsonValue, p2: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        UniquePtrProgramSelector::from_unique_ptr::<UniquePtrUniformSeeds, UniformSeeds>(
            &mut rt::scoped(make_unique::<UniformSeeds>(UniformSeeds::new())).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_2 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_2 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrProgramSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> UniquePtrProgramSelector {
        UniquePtrProgramSelector::from_unique_ptr::<UniquePtrRecencySeeds, RecencySeeds>(
            &mut rt::scoped(make_unique::<RecencySeeds>(RecencySeeds::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_3 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_3 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrProgramSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> UniquePtrProgramSelector {
        UniquePtrProgramSelector::from_unique_ptr::<UniquePtrTournamentSeeds, TournamentSeeds>(
            &mut rt::scoped(make_unique::<TournamentSeeds>(TournamentSeeds::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_4 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_4 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrProgramSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> UniquePtrProgramSelector {
        UniquePtrProgramSelector::from_unique_ptr::<UniquePtrProductiveSeeds, ProductiveSeeds>(
            &mut rt::scoped(make_unique::<ProductiveSeeds>(ProductiveSeeds::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_5 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_5 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, p2: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        Self::call(std::ptr::null::<Self>(), params, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrProgramSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        p2: *mut basic_string<i8>,
    ) -> UniquePtrProgramSelector {
        UniquePtrProgramSelector::from_unique_ptr::<UniquePtrUniformPartners, UniformPartners>(
            &mut rt::scoped(make_unique::<UniformPartners>(UniformPartners::new(params))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_6 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_6 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrProgramSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> UniquePtrProgramSelector {
        let p = RarityState::read_params(params);
        if !RarityState::validate(&raw const p, error) {
            return UniquePtrProgramSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrProgramSelector::from_unique_ptr::<UniquePtrRaritySeeds, RaritySeeds>(
            &mut rt::scoped(make_unique::<RaritySeeds>(RaritySeeds::new(&raw const p))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_7 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_7 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> UniquePtrProgramSelector {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrProgramSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> UniquePtrProgramSelector {
        let p = RarityState::read_params(params);
        if !RarityState::validate(&raw const p, error) {
            return UniquePtrProgramSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrProgramSelector::from_unique_ptr::<UniquePtrRarityPartners, RarityPartners>(
            &mut rt::scoped(make_unique::<RarityPartners>(RarityPartners::new(&raw const p))).0,
        )
    }
}

impl Corpus {
    // ---------------------------------------------------------------------------
    // Corpus

    pub unsafe fn construct(
        this: *mut Self,
        mut seeds: UniquePtrProgramSelector,
        mut partners: UniquePtrProgramSelector,
    ) {
        let _seeds = rt::guard(&raw mut seeds);
        let _partners = rt::guard(&raw mut partners);
        (*this).mutex = mutex::new();
        (*this).programs = VectorProgramPtr::new();
        (*this).candidates = VectorProgram::new();
        (*this).seeds = UniquePtrProgramSelector::new_move(&raw mut seeds);
        (*this).partners = UniquePtrProgramSelector::new_move(&raw mut partners);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(
                t.p(),
                {
                    let object = (*this).seeds.arrow() as *const Selector<Program>;
                    ((**(object as *const *const Selector_2<Program, *const Program>)).name)(object)
                },
                rt::zeroed!(allocator<i8>),
            );
            Component::construct(&raw mut (*this).seed_stats, t.live());
        }
        (*this).total_nodes = AtomicUsize::from_d(0);
        (*this).total_edges = AtomicUsize::from_d(0);
        let object = (*this).partners.arrow();
        ((**(object as *const *const Selector_2<Program, *const Program>)).attach_seed_strategy)(
            object,
            (*this).seeds.get(),
        );
    }

    /// True if a strategy needs Program::hit_edges filled before Add().
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool {
        let object = (*this).seeds.arrow() as *const Selector<Program>;
        ((**(object as *const *const Selector_2<Program, *const Program>)).wants_hit_edges)(object) || {
            let object_2 = (*this).partners.arrow() as *const Selector<Program>;
            ((**(object_2 as *const *const Selector_2<Program, *const Program>)).wants_hit_edges)(object_2)
        }
    }

    /// The edges of a crash that reproduces (see Selector::on_crash_edges).
    pub unsafe fn record_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        let object = (*this).seeds.arrow();
        ((**(object as *const *const Selector_2<Program, *const Program>)).on_crash_edges)(object, edges);
        let object_2 = (*this).partners.arrow();
        ((**(object_2 as *const *const Selector_2<Program, *const Program>)).on_crash_edges)(object_2, edges);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Component::destroy(&raw mut (*this).seed_stats);
        UniquePtrProgramSelector::destroy::<*const Program, (), ()>(&raw mut (*this).partners);
        UniquePtrProgramSelector::destroy::<*const Program, (), ()>(&raw mut (*this).seeds);
        VectorProgram::destroy(&raw mut (*this).candidates);
        VectorProgramPtr::destroy_2(&raw mut (*this).programs);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Corpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Corpus::destroy(this) }
}

impl Corpus {
    /// Assigns an id and publishes the program. Returns the published pointer.
    pub unsafe fn add(this: *mut Self, mut program: shared_ptr<Program>) -> shared_ptr<Program, *const Program> {
        let _program = rt::guard(&raw mut program);
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        (*program.arrow()).id = VectorProgramPtr::size(&raw const (*this).programs).wrapping_add(1) as u32;
        if (*program.arrow()).added_at_ms == 0 {
            (*program.arrow()).added_at_ms = wall_clock_now_ms();
        }
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).total_nodes.base,
            Program::node_count(program.arrow()),
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).total_edges.base,
            VectorU32Allocator::size(&raw const (*program.arrow()).edges),
            MEMORY_ORDER_RELAXED,
        );
        let mut published = shared_ptr::<Program, *const Program>::from_shared_ptr_move(&raw mut program);
        let _published = rt::guard(&raw mut published);
        VectorProgramPtr::push_back_7(&raw mut (*this).programs, &raw const published);
        VectorProgram::push_back_move_move(&raw mut (*this).candidates, published.get());
        let object = (*this).seeds.arrow();
        ((**(object as *const *const Selector_2<Program, *const Program>)).on_added)(
            object,
            &raw const (*this).candidates,
            VectorProgram::size(&raw const (*this).candidates).wrapping_sub(1),
        );
        let object_2 = (*this).partners.arrow();
        ((**(object_2 as *const *const Selector_2<Program, *const Program>)).on_added)(
            object_2,
            &raw const (*this).candidates,
            VectorProgram::size(&raw const (*this).candidates).wrapping_sub(1),
        );
        VectorU32Allocator::swap(
            &mut rt::scoped(VectorU32Allocator::new()).0,
            &raw mut (*(published.arrow() as *mut Program)).hit_edges,
        );
        core::mem::forget(_published);
        published
    }

    /// Picks a parent for mutation (nullptr if the corpus is empty) and counts
    /// the pick on the program.
    pub unsafe fn pick(this: *mut Self, rng: *mut Random) -> shared_ptr<Program, *const Program> {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        if VectorProgramPtr::empty(&raw const (*this).programs) {
            return shared_ptr::from_mutrtcvoid_2(std::ptr::null_mut::<rt::c_void>());
        }
        AtomicBaseTrue::<usize>::post_inc(
            &raw mut (*Component::stats(&raw mut (*this).seed_stats)).invocations.base,
            0,
        );
        let index: usize = {
            rt::temp!(t, function_3<*const Program>);
            let object = (*this).seeds.arrow();
            ((**(object as *const *const Selector_2<Program, *const Program>)).pick)(
                object,
                &raw const (*this).candidates,
                rng,
                {
                    <function_3<*const Program>>::construct_2::<CorpusPickClosure>(
                        t.p(),
                        CorpusPickClosure { _empty: 0 },
                    );
                    t.live()
                },
            )
        };
        if index == NO_CHOICE {
            return shared_ptr::from_mutrtcvoid_2(std::ptr::null_mut::<rt::c_void>());
        }
        let picked =
            VectorProgramPtr::index(&raw mut (*this).programs, index) as *const shared_ptr<Program, *const Program>;
        AtomicBaseTrue::<u32>::fetch_add(
            &raw mut (*((*picked).arrow() as *mut Program)).picks.base,
            1,
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(&raw mut (*this).seed_stats)).produced.base, 0);
        shared_ptr::new_copy(*picked)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CorpusPickClosure {
    pub _empty: u8,
}

impl CorpusPickClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const Program) -> bool { true }
}

impl minimize_command::Call<*const Program, bool, 0, (), 0> for CorpusPickClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const Program) -> bool { CorpusPickClosure::call(this, p1) }
}

impl Corpus {
    /// Picks a partner for `parent` (nullptr if there is no other program).
    pub unsafe fn pick_partner(
        this: *mut Self,
        parent: *const Program,
        rng: *mut Random,
    ) -> shared_ptr<Program, *const Program> {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        // The anchor is the parent's position in the corpus; an intermediate
        // program of a mutation chain is not in the corpus, so nothing is
        // excluded for it (anchor past the end).
        let mut anchor = VectorProgram::size(&raw const (*this).candidates);
        if (*parent).id != 0
            && (*parent).id as usize <= VectorProgramPtr::size(&raw const (*this).programs)
            && (*VectorProgramPtr::index(&raw mut (*this).programs, (*parent).id.wrapping_sub(1) as usize)).get()
                == parent
        {
            anchor = (*parent).id.wrapping_sub(1) as usize;
        }
        let index: usize = {
            rt::temp!(t, function_3<*const Program>);
            let object = (*this).partners.arrow();
            ((**(object as *const *const Selector_2<Program, *const Program>)).pick_related)(
                object,
                &raw const (*this).candidates,
                anchor,
                rng,
                {
                    <function_3<*const Program>>::construct_2::<PickPartnerClosure>(
                        t.p(),
                        PickPartnerClosure { _empty: 0 },
                    );
                    t.live()
                },
            )
        };
        if index == NO_CHOICE {
            shared_ptr::<Program, *const Program>::from_mutrtcvoid_2(std::ptr::null_mut::<rt::c_void>())
        } else {
            shared_ptr::<Program, *const Program>::new_copy(*VectorProgramPtr::index(&raw mut (*this).programs, index))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PickPartnerClosure {
    pub _empty: u8,
}

impl PickPartnerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const Program) -> bool { true }
}

impl minimize_command::Call<*const Program, bool, 0, (), 0> for PickPartnerClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const Program) -> bool { PickPartnerClosure::call(this, p1) }
}

impl Corpus {
    /// Reports the outcome of a mutation of `parent` back to the strategies.
    pub unsafe fn on_result(this: *mut Self, parent: *const Program, interesting: bool) {
        if interesting {
            AtomicBaseTrue::<u32>::fetch_add(
                &raw mut (*(parent as *mut Program)).children.base,
                1,
                MEMORY_ORDER_RELAXED,
            );
            AtomicBaseTrue::<usize>::post_inc(
                &raw mut (*Component::stats(&raw mut (*this).seed_stats)).interesting.base,
                0,
            );
        }
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        let mut outcome = SelectionOutcome::new();
        outcome.kind = SelectionOutcomeKind::Succeeded;
        outcome.interesting = interesting;
        let object = (*this).seeds.arrow();
        Selector::<Program>::on_outcome(object, parent, &raw const outcome);
    }

    pub unsafe fn size(this: *const Self) -> usize {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        VectorProgramPtr::size(&raw const (*this).programs)
    }

    pub unsafe fn get(this: *const Self, id: u32) -> shared_ptr<Program, *const Program> {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        if id == 0 || id as usize > VectorProgramPtr::size(&raw const (*this).programs) {
            return shared_ptr::from_mutrtcvoid_2(std::ptr::null_mut::<rt::c_void>());
        }
        shared_ptr::new_copy(*VectorProgramPtr::index_const(&raw const (*this).programs, (id - 1) as usize))
    }

    pub unsafe fn snapshot(ret: *mut VectorProgramPtr, this: *const Self) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        VectorProgramPtr::construct_copy_vector_7(ret, &raw const (*this).programs);
    }
}
