// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/corpus.cc, experimental/redline/corpus/corpus.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::time_util::wall_clock_now_ms;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, ParamSpec, ParamSpecType, SelectionOutcome, SelectionOutcomeKind, Selector, SelectorRegistry,
    SelectorRegistryEntry,
};
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::imports::log_with_f64;
use crate::lib::algorithm::{find_if, sort_wrap_iter, stable_sort, unique};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{
    ProgramPtr, UniquePtrProgram, allocator, default_delete, eq_value_ptrrtcvoid, make_shared_with_arg, make_unique,
    shared_ptr, unique_ptr,
};
use crate::lib::mutex::mutex;
use crate::lib::queue::PriorityQueueRarityStateEntry;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::unordered_map::{UnorderedMapU32U32, UnorderedMapUsizeVectorU32, eq_hash_const_iterator};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// The set of programs known to reach new coverage. Append-only and shared
/// between all workers; programs are immutable so readers only need the lock
/// for the vector itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Corpus {
    pub mutex: mutex,
    pub programs: vector<ProgramPtr, allocator<ProgramPtr>>,
    /// programs as the selectors see them
    pub candidates: vector<Ptr<Program>, allocator<Ptr<Program>>>,
    pub seeds: UniquePtrProgram,
    pub partners: UniquePtrProgram,
    pub seed_stats: Component,
    pub total_nodes: atomic<usize, __atomic_base<usize>>,
    pub total_edges: atomic<usize, __atomic_base<usize>>,
}

impl Corpus {
    #[inline]
    pub unsafe fn seeds(&self) -> Ptr<Selector<Program>> { self.seeds.deref() }

    #[inline]
    pub unsafe fn partners(&self) -> Ptr<Selector<Program>> { self.partners.deref() }

    /// Statistics of the seed picks, named after the strategy, for the stats
    /// tables (invocations = picks, interesting = picks whose mutation
    /// produced a new corpus program).
    #[inline]
    pub unsafe fn seed_stats(&self) -> Ptr<Component> { self.seed_stats.p() }
}

impl rt::Destroy for Corpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut Corpus) { Corpus::destroy(&*this) }
}

/// Every program is equally likely. The baseline every other strategy is
/// measured against.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformSeeds {
    pub base: Selector<Program>,
}

rt::derives!(UniformSeeds, base: Selector<Program>);

impl UniformSeeds {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Selector::<Program>::new() };
        this.vptr = Ptr::new(rt::table!(UNIFORM_SEEDS_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UniformSeedsVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Selector::<Program>::destroy(self); }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"uniform") }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        p3: Ptr<function_2<*const Program>>,
    ) -> usize {
        rng.index(candidates.size())
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) { *ret.m() = JsonObject::new(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformSeedsVtable {
    pub destroy: unsafe fn(*mut UniformSeeds),
    pub delete: unsafe fn(*mut UniformSeeds),
    pub name: unsafe fn(*const UniformSeeds) -> string_view,
    pub initialize:
        unsafe fn(*mut UniformSeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut UniformSeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, usize),
    pub pick: unsafe fn(
        *mut UniformSeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut UniformSeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        usize,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut UniformSeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const UniformSeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut UniformSeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut UniformSeeds, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const UniformSeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut UniformSeeds, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const UniformSeeds),
}

pub static UNIFORM_SEEDS_VTABLE: rt::Const<(rt::VTable<UniformSeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UniformSeedsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        initialize: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).initialize(Ptr::new(p1), Ptr::new(p2))
        },
        on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).pick_related::<*const Program>(
                Ptr::new(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
            )
        },
        on_outcome: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).on_outcome(Ptr::new(p1), Ptr::new(p2))
        },
        wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<Program>).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).attach_seed_strategy(Ptr::new(p1))
        },
        on_crash_edges: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).set_weight(p1, p2) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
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

rt::derives!(RecencySeeds, base: Selector<Program>);

impl RecencySeeds {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RecencySeedsVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Selector::<Program>::destroy(self); }

    #[inline]
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            ParamSpec {
                name: string_view::of(c"window_fraction"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"0.1"),
                doc: string_view::of(c"share of the corpus (newest first) that counts as recent"),
            },
            ParamSpec {
                name: string_view::of(c"min_window"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"8"),
                doc: string_view::of(c"the recent window is at least this many programs"),
            },
            ParamSpec {
                name: string_view::of(c"recent_share"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"0.5"),
                doc: string_view::of(c"probability of picking from the recent window"),
            },
        ]));
    }

    #[inline]
    pub unsafe fn new(params: Ptr<JsonValue>) -> Self {
        let mut this = Self {
            base: Selector::<Program>::new(),
            window_fraction: params.get_number(string_view::of(c"window_fraction"), 0.1),
            min_window: params.get_int(string_view::of(c"min_window"), 8) as usize,
            recent_share: params.get_number(string_view::of(c"recent_share"), 0.5),
        };
        this.vptr = Ptr::new(rt::table!(RECENCY_SEEDS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"recency") }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        p3: Ptr<function_2<*const Program>>,
    ) -> usize {
        let n = candidates.size();
        let window = self.min_window.max(rt::f64_to_usize(n as f64 * self.window_fraction));
        // The historical draw for the default share is a coin flip (one RNG
        // word, low bit); other shares use the probability draw. Both consume
        // one word, so the sequence of later picks is the same either way.
        let recent: bool = if self.recent_share == 0.5 { rng.coin() } else { rng.chance(self.recent_share) };
        if window < n && recent {
            return n.wrapping_sub(window).wrapping_add(rng.index(window));
        }
        rng.index(n)
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        *ret.m() = JsonObject::new();
        let _o = rt::guard(ret);
        (*ret).add_f64(string_view::of(c"window_fraction"), self.window_fraction);
        (*ret).add_usize(string_view::of(c"min_window"), self.min_window);
        (*ret).add_f64(string_view::of(c"recent_share"), self.recent_share);
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecencySeedsVtable {
    pub destroy: unsafe fn(*mut RecencySeeds),
    pub delete: unsafe fn(*mut RecencySeeds),
    pub name: unsafe fn(*const RecencySeeds) -> string_view,
    pub initialize:
        unsafe fn(*mut RecencySeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut RecencySeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, usize),
    pub pick: unsafe fn(
        *mut RecencySeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut RecencySeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        usize,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut RecencySeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const RecencySeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut RecencySeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut RecencySeeds, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const RecencySeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut RecencySeeds, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const RecencySeeds),
}

pub static RECENCY_SEEDS_VTABLE: rt::Const<(rt::VTable<RecencySeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RecencySeedsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        initialize: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).initialize(Ptr::new(p1), Ptr::new(p2))
        },
        on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).pick_related::<*const Program>(
                Ptr::new(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
            )
        },
        on_outcome: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).on_outcome(Ptr::new(p1), Ptr::new(p2))
        },
        wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<Program>).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).attach_seed_strategy(Ptr::new(p1))
        },
        on_crash_edges: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).set_weight(p1, p2) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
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

rt::derives!(TournamentSeeds, base: Selector<Program>);

impl TournamentSeeds {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TournamentSeedsVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Selector::<Program>::destroy(self); }

    #[inline]
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[ParamSpec {
            name: string_view::of(c"size"),
            type_: ParamSpecType::Number,
            default_value: string_view::of(c"3"),
            doc: string_view::of(c"candidates per tournament"),
        }]));
    }

    #[inline]
    pub unsafe fn new(params: Ptr<JsonValue>) -> Self {
        let mut this =
            Self { base: Selector::<Program>::new(), size: params.get_int(string_view::of(c"size"), 3) as i32 };
        this.vptr = Ptr::new(rt::table!(TOURNAMENT_SEEDS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"tournament") }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        p3: Ptr<function_2<*const Program>>,
    ) -> usize {
        let mut best = rng.index(candidates.size());
        let mut i: i32 = 1;
        while i < self.size {
            let candidate = rng.index(candidates.size());
            if (*candidates.index(candidate)).picks.load(MEMORY_ORDER_RELAXED)
                < (*candidates.index(best)).picks.load(MEMORY_ORDER_RELAXED)
            {
                best = candidate;
            }
            i += 1;
        }
        best
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        *ret.m() = JsonObject::new();
        let _o = rt::guard(ret);
        (*ret).add_i32(string_view::of(c"size"), self.size);
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TournamentSeedsVtable {
    pub destroy: unsafe fn(*mut TournamentSeeds),
    pub delete: unsafe fn(*mut TournamentSeeds),
    pub name: unsafe fn(*const TournamentSeeds) -> string_view,
    pub initialize:
        unsafe fn(*mut TournamentSeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut TournamentSeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, usize),
    pub pick: unsafe fn(
        *mut TournamentSeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut TournamentSeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        usize,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut TournamentSeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const TournamentSeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut TournamentSeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut TournamentSeeds, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const TournamentSeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut TournamentSeeds, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const TournamentSeeds),
}

pub static TOURNAMENT_SEEDS_VTABLE: rt::Const<(rt::VTable<TournamentSeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TournamentSeedsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        initialize: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).initialize(Ptr::new(p1), Ptr::new(p2))
        },
        on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).pick_related::<*const Program>(
                Ptr::new(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
            )
        },
        on_outcome: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).on_outcome(Ptr::new(p1), Ptr::new(p2))
        },
        wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<Program>).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).attach_seed_strategy(Ptr::new(p1))
        },
        on_crash_edges: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).set_weight(p1, p2) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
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

rt::derives!(ProductiveSeeds, base: Selector<Program>);

impl ProductiveSeeds {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProductiveSeedsVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Selector::<Program>::destroy(self); }

    #[inline]
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[ParamSpec {
            name: string_view::of(c"size"),
            type_: ParamSpecType::Number,
            default_value: string_view::of(c"3"),
            doc: string_view::of(c"candidates per tournament"),
        }]));
    }

    #[inline]
    pub unsafe fn new(params: Ptr<JsonValue>) -> Self {
        let mut this =
            Self { base: Selector::<Program>::new(), size: params.get_int(string_view::of(c"size"), 3) as i32 };
        this.vptr = Ptr::new(rt::table!(PRODUCTIVE_SEEDS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"productive") }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        p3: Ptr<function_2<*const Program>>,
    ) -> usize {
        let mut best = rng.index(candidates.size());
        let mut i: i32 = 1;
        while i < self.size {
            let candidate = rng.index(candidates.size());
            let bc = (*candidates.index(best)).children.load(MEMORY_ORDER_RELAXED);
            let cc = (*candidates.index(candidate)).children.load(MEMORY_ORDER_RELAXED);
            if cc > bc
                || (cc == bc
                    && (*candidates.index(candidate)).picks.load(MEMORY_ORDER_RELAXED)
                        < (*candidates.index(best)).picks.load(MEMORY_ORDER_RELAXED))
            {
                best = candidate;
            }
            i += 1;
        }
        best
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        *ret.m() = JsonObject::new();
        let _o = rt::guard(ret);
        (*ret).add_i32(string_view::of(c"size"), self.size);
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProductiveSeedsVtable {
    pub destroy: unsafe fn(*mut ProductiveSeeds),
    pub delete: unsafe fn(*mut ProductiveSeeds),
    pub name: unsafe fn(*const ProductiveSeeds) -> string_view,
    pub initialize:
        unsafe fn(*mut ProductiveSeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut ProductiveSeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, usize),
    pub pick: unsafe fn(
        *mut ProductiveSeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut ProductiveSeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        usize,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut ProductiveSeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const ProductiveSeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut ProductiveSeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut ProductiveSeeds, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const ProductiveSeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut ProductiveSeeds, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const ProductiveSeeds),
}

pub static PRODUCTIVE_SEEDS_VTABLE: rt::Const<(rt::VTable<ProductiveSeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProductiveSeedsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        initialize: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).initialize(Ptr::new(p1), Ptr::new(p2))
        },
        on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).pick_related::<*const Program>(
                Ptr::new(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
            )
        },
        on_outcome: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).on_outcome(Ptr::new(p1), Ptr::new(p2))
        },
        wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<Program>).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).attach_seed_strategy(Ptr::new(p1))
        },
        on_crash_edges: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).set_weight(p1, p2) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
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

rt::derives!(UniformPartners, base: Selector<Program>);

impl UniformPartners {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UniformPartnersVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Selector::<Program>::destroy(self); }

    #[inline]
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[ParamSpec {
            name: string_view::of(c"tries"),
            type_: ParamSpecType::Number,
            default_value: string_view::of(c"4"),
            doc: string_view::of(c"attempts to draw a program other than the anchor"),
        }]));
    }

    #[inline]
    pub unsafe fn new(params: Ptr<JsonValue>) -> Self {
        let mut this =
            Self { base: Selector::<Program>::new(), tries: params.get_int(string_view::of(c"tries"), 4) as i32 };
        this.vptr = Ptr::new(rt::table!(UNIFORM_PARTNERS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"uniform-partner") }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        p3: Ptr<function_2<*const Program>>,
    ) -> usize {
        rng.index(candidates.size())
    }

    #[inline]
    pub unsafe fn pick_related(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        anchor: usize,
        rng: Ptr<Random>,
        p4: Ptr<function_2<*const Program>>,
    ) -> usize {
        if candidates.size() < 2 {
            return NO_CHOICE;
        }
        let mut attempt: i32 = 0;
        while attempt < self.tries {
            let candidate = rng.index(candidates.size());
            if candidate != anchor {
                return candidate;
            }
            attempt += 1;
        }
        NO_CHOICE
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        *ret.m() = JsonObject::new();
        let _o = rt::guard(ret);
        (*ret).add_i32(string_view::of(c"tries"), self.tries);
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformPartnersVtable {
    pub destroy: unsafe fn(*mut UniformPartners),
    pub delete: unsafe fn(*mut UniformPartners),
    pub name: unsafe fn(*const UniformPartners) -> string_view,
    pub initialize:
        unsafe fn(*mut UniformPartners, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut UniformPartners, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, usize),
    pub pick: unsafe fn(
        *mut UniformPartners,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut UniformPartners,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        usize,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut UniformPartners, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const UniformPartners) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut UniformPartners, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut UniformPartners, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const UniformPartners, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut UniformPartners, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const UniformPartners),
}

pub static UNIFORM_PARTNERS_VTABLE: rt::Const<(rt::VTable<UniformPartnersVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UniformPartnersVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        initialize: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).initialize(Ptr::new(p1), Ptr::new(p2))
        },
        on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        pick_related: |p0, p1, p2, p3, p4| unsafe { (*p0).pick_related(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4)) },
        on_outcome: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).on_outcome(Ptr::new(p1), Ptr::new(p2))
        },
        wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<Program>).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).attach_seed_strategy(Ptr::new(p1))
        },
        on_crash_edges: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).set_weight(p1, p2) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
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
    pub counts: vector<u16, allocator<u16>>,
    pub heap: PriorityQueueRarityStateEntry,
    pub target_programs: vector<usize, allocator<usize>>,
    /// Change-based fuzzing: the favored programs of each reached target feature,
    /// and the reached target features in the order of their first program.
    pub favored: UnorderedMapUsizeVectorU32,
    pub reached_targets: vector<u32, allocator<u32>>,
    /// The imported seeds, and how many of them reach each target feature.
    pub imports: usize,
    pub import_target_hits: UnorderedMapU32U32,
}

impl RarityState {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.import_target_hits.destroy_2();
        self.reached_targets.destroy();
        self.favored.destroy();
        self.target_programs.destroy();
        self.heap.destroy();
        self.counts.destroy();
    }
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
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[ParamSpec { name: string_view::of(c"age_exponent"), type_: ParamSpecType::Number, default_value: string_view::of(c"1.5"), doc: string_view::of(c"energy decay with uses: (age + 1)^-x") }, ParamSpec { name: string_view::of(c"size_exponent"), type_: ParamSpecType::Number, default_value: string_view::of(c"2.0"), doc: string_view::of(c"size penalty: 1 + ln(size)^x") }, ParamSpec { name: string_view::of(c"rarity_exponent"), type_: ParamSpecType::Number, default_value: string_view::of(c"3.0"), doc: string_view::of(c"edge weight 1 / count^x") }, ParamSpec { name: string_view::of(c"rare_edge_limit"), type_: ParamSpecType::Number, default_value: string_view::of(c"8"), doc: string_view::of(c"an edge reached by this many programs is common") }, ParamSpec { name: string_view::of(c"max_tracked_edges"), type_: ParamSpecType::Number, default_value: string_view::of(c"128"), doc: string_view::of(c"rare edges remembered per program") }, ParamSpec { name: string_view::of(c"size_unit"), type_: ParamSpecType::Number, default_value: string_view::of(c"4"), doc: string_view::of(c"AST nodes per size unit (Fuzzilli counts instructions)") }, ParamSpec { name: string_view::of(c"partner_pool"), type_: ParamSpecType::Number, default_value: string_view::of(c"3"), doc: string_view::of(c"tournament size of the partner pick") }, ParamSpec { name: string_view::of(c"partner_age_increment"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.2"), doc: string_view::of(c"age added to a program picked as partner") }, ParamSpec { name: string_view::of(c"target_pick"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.5"), doc: string_view::of(c"change-based fuzzing: share of picks among the programs that reach a target") }, ParamSpec { name: string_view::of(c"target_tournament"), type_: ParamSpecType::Number, default_value: string_view::of(c"4"), doc: string_view::of(c"change-based fuzzing: tournament size of a target pick") }, ParamSpec { name: string_view::of(c"target_favored"), type_: ParamSpecType::Number, default_value: string_view::of(c"4"), doc: string_view::of(c"change-based fuzzing: cheapest programs (size x time) kept per target feature; a target pick takes the rarest of target_tournament reached target features and its least used program (0: tournament on energy)") }, ParamSpec { name: string_view::of(c"target_common_share"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.25"), doc: string_view::of(c"change-based fuzzing: target picks skip a target feature that more than this share of the imported seeds reach (0: off)") }, ParamSpec { name: string_view::of(c"time_exponent"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.5"), doc: string_view::of(c"execution-time penalty exponent (0 disables)") }, ParamSpec { name: string_view::of(c"time_unit_ms"), type_: ParamSpecType::Number, default_value: string_view::of(c"10"), doc: string_view::of(c"execution time (ms) at which the time penalty doubles") }]));
    }

    #[inline]
    pub unsafe fn read_params(params: Ptr<JsonValue>) -> RarityStateParams {
        let mut p = RarityStateParams::new();
        p.age_exponent = params.get_number(string_view::of(c"age_exponent"), p.age_exponent);
        p.size_exponent = params.get_number(string_view::of(c"size_exponent"), p.size_exponent);
        p.rarity_exponent = params.get_number(string_view::of(c"rarity_exponent"), p.rarity_exponent);
        p.rare_edge_limit = params.get_int(string_view::of(c"rare_edge_limit"), p.rare_edge_limit as isize) as i32;
        p.max_tracked_edges =
            params.get_int(string_view::of(c"max_tracked_edges"), p.max_tracked_edges as isize) as i32;
        p.size_unit = params.get_number(string_view::of(c"size_unit"), p.size_unit);
        p.partner_pool = params.get_int(string_view::of(c"partner_pool"), p.partner_pool as isize) as i32;
        p.partner_age_increment = params.get_number(string_view::of(c"partner_age_increment"), p.partner_age_increment);
        p.target_pick = params.get_number(string_view::of(c"target_pick"), p.target_pick);
        p.target_tournament =
            params.get_int(string_view::of(c"target_tournament"), p.target_tournament as isize) as i32;
        p.target_favored = params.get_int(string_view::of(c"target_favored"), p.target_favored as isize) as i32;
        p.target_common_share = params.get_number(string_view::of(c"target_common_share"), p.target_common_share);
        p.time_exponent = params.get_number(string_view::of(c"time_exponent"), p.time_exponent);
        p.time_unit_ms = params.get_number(string_view::of(c"time_unit_ms"), p.time_unit_ms);
        p
    }

    #[inline]
    pub unsafe fn validate(p: Ptr<RarityStateParams>, error: Ptr<string>) -> bool {
        if p.rare_edge_limit < 1 || p.rare_edge_limit > 254 {
            error.assign_str_2(c"rare_edge_limit must be in [1, 254]".p());
            return false;
        }
        if p.target_pick < 0.0
            || p.target_pick > 1.0
            || p.target_tournament < 1
            || p.target_favored < 0
            || p.target_common_share < 0.0
            || p.target_common_share > 1.0
        {
            error.assign_str_2(
                c"target_pick and target_common_share must be in [0, 1], target_tournament >= 1, target_favored >= 0"
                    .p(),
            );
            return false;
        }
        if p.max_tracked_edges < 1 || p.partner_pool < 1 || p.size_unit <= 0.0 || p.time_unit_ms <= 0.0 {
            error.assign_str_2(c"max_tracked_edges and partner_pool must be >= 1, size_unit and time_unit_ms > 0".p());
            return false;
        }
        {
            rt::local!(t, [f64; 5]);
            *t.cast::<f64>().m() = p.age_exponent;
            *t.cast::<f64>().add(1).m() = p.size_exponent;
            *t.cast::<f64>().add(2).m() = p.rarity_exponent;
            *t.cast::<f64>().add(3).m() = p.partner_age_increment;
            *t.cast::<f64>().add(4).m() = p.time_exponent;
            let range = initializer_list::<f64>::of(t.raw());
            for x in rt::values(range.begin(), range.end()) {
                if !isfinite_f64(x) || x < 0.0 {
                    error.assign_str_2(c"exponents and partner_age_increment must be finite and >= 0".p());
                    return false;
                }
            }
        }
        true
    }

    #[inline]
    pub unsafe fn construct(&self, params: Ptr<RarityStateParams>) {
        self.m().params = *params;
        self.m().counts = vector::<u16, allocator<u16>>::new();
        self.m().heap = PriorityQueueRarityStateEntry::new();
        self.m().target_programs = vector::<usize, allocator<usize>>::new();
        self.m().favored = UnorderedMapUsizeVectorU32::new();
        self.m().reached_targets = vector::<u32, allocator<u32>>::new();
        self.m().imports = 0;
        self.m().import_target_hits = UnorderedMapU32U32::new();
    }

    #[inline]
    pub unsafe fn params_json(&self, ret: Ptr<JsonObject>) {
        *ret.m() = JsonObject::new();
        let _o = rt::guard(ret);
        (*(*ret).add_f64(string_view::of(c"age_exponent"), self.params.age_exponent))
            .add_f64(string_view::of(c"size_exponent"), self.params.size_exponent);
        (*(*ret).add_f64(string_view::of(c"rarity_exponent"), self.params.rarity_exponent))
            .add_i32(string_view::of(c"rare_edge_limit"), self.params.rare_edge_limit);
        (*(*ret).add_i32(string_view::of(c"max_tracked_edges"), self.params.max_tracked_edges))
            .add_f64(string_view::of(c"size_unit"), self.params.size_unit);
        (*(*ret).add_i32(string_view::of(c"partner_pool"), self.params.partner_pool))
            .add_f64(string_view::of(c"partner_age_increment"), self.params.partner_age_increment);
        (*(*ret).add_f64(string_view::of(c"target_pick"), self.params.target_pick))
            .add_i32(string_view::of(c"target_tournament"), self.params.target_tournament);
        (*(*ret).add_i32(string_view::of(c"target_favored"), self.params.target_favored))
            .add_f64(string_view::of(c"target_common_share"), self.params.target_common_share);
        (*(*ret).add_f64(string_view::of(c"time_exponent"), self.params.time_exponent))
            .add_f64(string_view::of(c"time_unit_ms"), self.params.time_unit_ms);
        core::mem::forget(_o);
    }

    #[inline]
    pub unsafe fn on_added(&self, candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>, index: usize) {
        let program = *candidates.index(index);
        // Without the full edge set (e.g. imports that were not re-run), fall
        // back to the program's new edges.
        rt::scoped!(vector<u32, allocator<u32>>, edges = vector::<u32, allocator<u32>>::new_copy(if program.hit_edges.empty() { program.edges.p() } else { program.hit_edges.p() }));
        for edge in rt::values(program.edges.begin().__i, program.edges.end().__i) {
            edges.push_back_copy(edge);
        }
        sort_wrap_iter(edges.begin_mut(), edges.end_mut());
        edges.erase_wrap_iter(
            __wrap_iter::from_ptr(unique(edges.begin_mut(), edges.end_mut())),
            __wrap_iter::from_ptr(edges.end_mut()),
        );
        let limit = self.params.rare_edge_limit as u16;
        if !edges.empty() && *edges.back_mut() as usize >= self.counts.size() {
            self.counts.resize_with_value(*edges.back_mut() as usize + 4096, Ptr::to(&mut 0));
        }
        let mut weights = FeatureWeights::active();
        rt::scoped!(vector<u32, allocator<u32>>, rare = vector::<u32, allocator<u32>>::new());
        for edge in rt::values(edges.begin_mut().__i, edges.end_mut().__i) {
            let is_target = !weights.is_null() && weights.is_target(edge);
            let cap = if is_target { 65535i32 } else { limit as i32 } as u16;
            let count = self.counts.index_mut(edge as usize);
            if *count < cap {
                *count.m() = (*count).wrapping_add(1);
            }
            if is_target || *count < limit {
                rare.push_back_copy(edge);
            }
        }
        // Keep target features first so max_tracked_edges never drops them, then
        // sort by highest weighted rarity (rarest first when all weights are 1).
        stable_sort::<_, _, 128>(
            rare.begin_mut(),
            rare.end_mut(),
            OnAddedClosure { weights: weights.p(), this_: self.p() },
        );
        if rare.size() > self.params.max_tracked_edges as usize {
            rare.resize(self.params.max_tracked_edges as usize);
        }
        program.rare_edges.assign_move(rare.p());
        self.heap.push_move(RarityStateEntry { energy: self.energy(program), index });
        if !weights.is_null() {
            let imported = eq_str(program.lineage().origin.p(), c"import".p());
            if imported {
                self.m().imports = self.imports.wrapping_add(1);
            }
            let mut reaches_target = false;
            for edge in rt::values(edges.begin_mut().__i, edges.end_mut().__i) {
                if weights.is_target(edge) {
                    reaches_target = true;
                    self.add_favored(candidates, edge, index);
                    if imported {
                        let p = self.import_target_hits.index_copy_2(edge.p());
                        *p.m() = (*p).wrapping_add(1);
                    }
                }
            }
            if reaches_target {
                self.target_programs.push_back_copy_usize_2(index);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnAddedClosure {
    pub weights: Ptr<Ptr<FeatureWeights>>,
    pub this_: Ptr<RarityState>,
}

impl OnAddedClosure {
    #[inline]
    pub unsafe fn call(&self, a: u32, b: u32) -> bool {
        let ta = !(*self.weights).is_null() && (*self.weights).is_target(a);
        let tb = !(*self.weights).is_null() && (*self.weights).is_target(b);
        if ta != tb {
            return ta;
        }
        self.this_.score(a, *self.weights) > self.this_.score(b, *self.weights)
    }
}

impl RarityState {
    /// The cost of a program for the favored lists: its size times its
    /// execution time, like the "top rated" entries of AFL.
    #[inline]
    pub unsafe fn cost(&self, program: Ptr<Program>) -> f64 {
        let ms = program.exec_time_us as f64 / 1000.0;
        rt::max(1.0f64, program.node_count() as f64) * (1.0 + ms / self.params.time_unit_ms)
    }

    /// Keeps the target_favored cheapest programs that reach `edge`, cheapest
    /// first.
    #[inline]
    pub unsafe fn add_favored(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        edge: u32,
        index: usize,
    ) {
        if self.params.target_favored <= 0 {
            return;
        }
        let favored = self.favored.index_copy(edge.p());
        if favored.empty() {
            self.reached_targets.push_back_copy(edge);
        }
        let cost = self.cost(*candidates.index(index));
        let at = find_if::<_, usize, _>(favored.begin_mut(), favored.end_mut(), move |other: usize| {
            cost < self.cost(*candidates.index(other))
        });
        if eq_wrap_iter(at, favored.end_mut()) && favored.size() >= self.params.target_favored as usize {
            return;
        }
        favored.insert_copy(__wrap_iter::from_ptr(at), index.p());
        if favored.size() > self.params.target_favored as usize {
            favored.pop_back();
        }
    }

    /// True if more than target_common_share of the imported seeds reach the
    /// target feature `edge`. Such a feature runs in most compilations, so it
    /// does not tell the programs apart. The seeds are a sample that the
    /// target picks did not bias.
    #[inline]
    pub unsafe fn common_target(&self, edge: u32) -> bool {
        if self.imports == 0 || self.params.target_common_share <= 0.0 {
            return false;
        }
        let it = self.import_target_hits.find(edge.p());
        !eq_hash_const_iterator(it, self.import_target_hits.end())
            && it.second as f64 > self.params.target_common_share * self.imports as f64
    }

    /// A favored program of a reached target feature, other than `anchor`
    /// (NO_CHOICE if none). The feature is the rarest of target_tournament
    /// random reached target features that are not common (common_target). The
    /// program is the least used one of the feature.
    #[inline]
    pub unsafe fn pick_favored(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        anchor: usize,
    ) -> usize {
        let weights = FeatureWeights::active();
        let mut best: u32 = 0;
        let mut best_score: f64 = -1.0;
        let mut i: i32 = 0;
        let mut tries: i32 = 0;
        while i < self.params.target_tournament
            && tries < 4i32.wrapping_mul(self.params.target_tournament)
            && !self.reached_targets.empty()
        {
            'next: {
                let edge = *self.reached_targets.index(rng.index(self.reached_targets.size()));
                if self.common_target(edge) {
                    break 'next;
                }
                i += 1;
                let score = self.score(edge, weights);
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
        let range = self.favored.at(best.p());
        for index in rt::values(range.begin().__i, range.end().__i) {
            if index != anchor && (pick == NO_CHOICE || (*candidates.index(index)).age < (*candidates.index(pick)).age)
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
    pub unsafe fn pick_target(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
    ) -> usize {
        if self.target_programs.empty() || !rng.chance(self.params.target_pick) {
            return NO_CHOICE;
        }
        if self.params.target_favored > 0 {
            let index = self.pick_favored(candidates, rng, NO_CHOICE);
            if index != NO_CHOICE {
                (*candidates.index(index)).m().age += 1.0;
            }
            return index;
        }
        let mut best = *self.target_programs.index_mut(rng.index(self.target_programs.size()));
        let mut best_energy = self.energy(*candidates.index(best));
        let mut i: i32 = 1;
        while i < self.params.target_tournament {
            let candidate = *self.target_programs.index_mut(rng.index(self.target_programs.size()));
            let energy = self.energy(*candidates.index(candidate));
            if energy > best_energy {
                best = candidate;
                best_energy = energy;
            }
            i += 1;
        }
        (*candidates.index(best)).m().age += 1.0;
        best
    }

    /// Fuzzilli's RarityCorpus counts the edges of a reproducible crash as
    /// seen once more, which lowers the energy of the programs leading there.
    #[inline]
    pub unsafe fn record_crash_edges(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        let limit = self.params.rare_edge_limit as u16;
        let weights = FeatureWeights::active();
        for edge in rt::values(edges.begin().__i, edges.end().__i) {
            if edge as usize >= self.counts.size() {
                self.counts.resize_with_value(edge as usize + 4096, Ptr::to(&mut 0));
            }
            let is_target = !weights.is_null() && weights.is_target(edge);
            let cap = if is_target { 65535i32 } else { limit as i32 } as u16;
            if *self.counts.index_mut(edge as usize) < cap {
                let p = self.counts.index_mut(edge as usize);
                *p.m() = (*p).wrapping_add(1);
            }
        }
    }

    /// The contribution of one feature to the rarity of a program: its weight
    /// (corpus/feature_weights.h) divided by count^rarity_exponent.
    #[inline]
    pub unsafe fn score(&self, edge: u32, weights: Ptr<FeatureWeights>) -> f64 {
        let w: f64 = if !weights.is_null() { weights.of(edge) } else { 1.0 };
        w / rt::math::pow((*self.counts.index(edge as usize)).max(1) as f64, self.params.rarity_exponent)
    }

    #[inline]
    pub unsafe fn energy(&self, program: Ptr<Program>) -> f64 {
        let mut rarity: f64 = 0.0;
        let weights = FeatureWeights::active();
        let limit = self.params.rare_edge_limit as u16;
        for edge in rt::values(program.rare_edges.begin_mut().__i, program.rare_edges.end_mut().__i) {
            let is_target = !weights.is_null() && weights.is_target(edge);
            if is_target || *self.counts.index(edge as usize) < limit {
                rarity += self.score(edge, weights);
            }
        }
        if rarity == 0.0 {
            return 0.0;
        }
        let size: f64 = rt::max(1.0f64, program.node_count() as f64 / self.params.size_unit);
        let ln_size = log_with_f64(size);
        let size_pen: f64 = 1.0 + rt::math::pow(ln_size, self.params.size_exponent);
        let mut time_pen: f64 = 1.0;
        if program.exec_time_us > 0 && self.params.time_exponent > 0.0 {
            let time_units = program.exec_time_us as f64 / (self.params.time_unit_ms * 1000.0);
            time_pen += rt::math::pow(time_units, self.params.time_exponent);
        }
        rarity / (rt::math::pow(program.age + 1.0, self.params.age_exponent) * size_pen * time_pen)
    }

    /// The seed pick: highest current energy (NO_CHOICE if every program's
    /// energy is 0; the caller then picks uniformly).
    #[inline]
    pub unsafe fn pick_seed(&self, candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>) -> usize {
        while !self.heap.empty() {
            let top = *self.heap.top();
            self.heap.pop();
            let current = self.energy(*candidates.index(top.index));
            if current <= 0.0 {
                // never schedulable again: drop it from the heap
                continue;
            }
            if current < top.energy * (1.0 - 1e-9) {
                self.heap.push_move(RarityStateEntry { energy: current, index: top.index });
                continue;
            }
            let program = *candidates.index(top.index);
            program.m().age += 1.0;
            self.heap.push_move(RarityStateEntry { energy: self.energy(program), index: top.index });
            return top.index;
        }
        NO_CHOICE
    }

    /// The partner pick: the best of `partner_pool` random programs with
    /// energy (uniform among all if none has energy left).
    #[inline]
    pub unsafe fn pick_partner(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        anchor: usize,
        rng: Ptr<Random>,
    ) -> usize {
        let n = candidates.size();
        if n < 2 {
            return NO_CHOICE;
        }
        let has_other_target = self.target_programs.size() > 1
            || (self.target_programs.size() == 1 && *self.target_programs.index_mut(0) != anchor);
        let mut use_targets = has_other_target && rng.chance(self.params.target_pick);
        if use_targets && self.params.target_favored > 0 {
            let index = self.pick_favored(candidates, rng, anchor);
            if index != NO_CHOICE {
                (*candidates.index(index)).m().age += self.params.partner_age_increment;
                return index;
            }
            // No rare target feature: a normal partner pick.
            use_targets = false;
        }
        let mut best = NO_CHOICE;
        let mut best_energy: f64 = 0.0;
        let mut i: i32 = 0;
        let mut attempts: i32 = 0;
        while i < self.params.partner_pool && attempts < 4i32.wrapping_mul(self.params.partner_pool) {
            'next: {
                let candidate: usize = if use_targets {
                    *self.target_programs.index_mut(rng.index(self.target_programs.size()))
                } else {
                    rng.index(n)
                };
                if candidate == anchor {
                    break 'next;
                }
                let energy = self.energy(*candidates.index(candidate));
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
                let candidate = rng.index(n);
                if candidate != anchor {
                    best = candidate;
                }
                attempt += 1;
            }
            return best;
        }
        (*candidates.index(best)).m().age += self.params.partner_age_increment;
        best
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaritySeeds {
    pub base: Selector<Program>,
    pub state: shared_ptr<RarityState>,
}

rt::derives!(RaritySeeds, base: Selector<Program>);

impl RaritySeeds {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RaritySeedsVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.state.destroy();
        Selector::<Program>::destroy(self);
    }

    #[inline]
    pub unsafe fn new(params: Ptr<RarityStateParams>) -> Self {
        let mut this = Self { base: Selector::<Program>::new(), state: make_shared_with_arg(params) };
        this.vptr = Ptr::new(rt::table!(RARITY_SEEDS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"rarity") }

    #[inline]
    pub unsafe fn wants_hit_edges(&self) -> bool { true }

    #[inline]
    pub unsafe fn on_added(&self, candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>, index: usize) {
        self.state.on_added(candidates, index);
    }

    #[inline]
    pub unsafe fn on_crash_edges(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        self.state.record_crash_edges(edges);
    }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        p3: Ptr<function_2<*const Program>>,
    ) -> usize {
        let mut index = self.state.pick_target(candidates, rng);
        if index == NO_CHOICE {
            index = self.state.pick_seed(candidates);
        }
        if index != NO_CHOICE { index } else { rng.index(candidates.size()) }
    }

    #[inline]
    pub unsafe fn pick_related(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        anchor: usize,
        rng: Ptr<Random>,
        p4: Ptr<function_2<*const Program>>,
    ) -> usize {
        self.state.pick_partner(candidates, anchor, rng)
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) { self.state.params_json(ret); }

    #[inline]
    pub unsafe fn state(&self) -> shared_ptr<RarityState> { shared_ptr::new_copy(self.state) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaritySeedsVtable {
    pub destroy: unsafe fn(*mut RaritySeeds),
    pub delete: unsafe fn(*mut RaritySeeds),
    pub name: unsafe fn(*const RaritySeeds) -> string_view,
    pub initialize:
        unsafe fn(*mut RaritySeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut RaritySeeds, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, usize),
    pub pick: unsafe fn(
        *mut RaritySeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut RaritySeeds,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        usize,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut RaritySeeds, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const RaritySeeds) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut RaritySeeds, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut RaritySeeds, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const RaritySeeds, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut RaritySeeds, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const RaritySeeds),
}

pub static RARITY_SEEDS_VTABLE: rt::Const<(rt::VTable<RaritySeedsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RaritySeedsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        initialize: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).initialize(Ptr::new(p1), Ptr::new(p2))
        },
        on_added: |p0, p1, p2| unsafe { (*p0).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        pick_related: |p0, p1, p2, p3, p4| unsafe { (*p0).pick_related(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4)) },
        on_outcome: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).on_outcome(Ptr::new(p1), Ptr::new(p2))
        },
        wants_hit_edges: |p0| unsafe { (*p0).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).attach_seed_strategy(Ptr::new(p1))
        },
        on_crash_edges: |p0, p1| unsafe { (*p0).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).set_weight(p1, p2) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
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

rt::derives!(RarityPartners, base: Selector<Program>);

impl RarityPartners {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RarityPartnersVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.shared.destroy();
        self.own.destroy();
        Selector::<Program>::destroy(self);
    }

    #[inline]
    pub unsafe fn new(params: Ptr<RarityStateParams>) -> Self {
        let mut this =
            Self { base: Selector::<Program>::new(), own: make_shared_with_arg(params), shared: shared_ptr::new() };
        this.vptr = Ptr::new(rt::table!(RARITY_PARTNERS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"rarity-partner") }

    #[inline]
    pub unsafe fn wants_hit_edges(&self) -> bool { true }

    #[inline]
    pub unsafe fn attach_seed_strategy(&self, seeds: Ptr<Selector<Program>>) {
        // No RTTI in V8 builds: the name identifies the class.
        if !seeds.is_null() && eq(seeds.name_program(), string_view::of(c"rarity")) {
            self.shared.assign_move(Ptr::to(&mut rt::scoped(seeds.cast::<RaritySeeds>().state()).0));
        } else if !seeds.is_null() && eq(seeds.name_program(), string_view::of(c"rarity-partner")) {
            self.shared.assign(seeds.cast::<Self>().own);
        }
    }

    #[inline]
    pub unsafe fn on_added(&self, candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>, index: usize) {
        if eq_value_ptrrtcvoid(self.shared, Ptr::null()) {
            self.own.on_added(candidates, index);
        }
    }

    #[inline]
    pub unsafe fn on_crash_edges(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        if eq_value_ptrrtcvoid(self.shared, Ptr::null()) {
            self.own.record_crash_edges(edges);
        }
    }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        rng: Ptr<Random>,
        p3: Ptr<function_2<*const Program>>,
    ) -> usize {
        rng.index(candidates.size())
    }

    #[inline]
    pub unsafe fn pick_related(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        anchor: usize,
        rng: Ptr<Random>,
        p4: Ptr<function_2<*const Program>>,
    ) -> usize {
        (if !eq_value_ptrrtcvoid(self.shared, Ptr::null()) { self.shared.p() } else { self.own.p() })
            .pick_partner(candidates, anchor, rng)
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        self.own.params_json(ret);
        let _o = rt::guard(ret);
        (*ret).add_bool(string_view::of(c"shares_seed_state"), !eq_value_ptrrtcvoid(self.shared, Ptr::null()));
        core::mem::forget(_o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RarityPartnersVtable {
    pub destroy: unsafe fn(*mut RarityPartners),
    pub delete: unsafe fn(*mut RarityPartners),
    pub name: unsafe fn(*const RarityPartners) -> string_view,
    pub initialize:
        unsafe fn(*mut RarityPartners, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut RarityPartners, *const vector<Ptr<Program>, allocator<Ptr<Program>>>, usize),
    pub pick: unsafe fn(
        *mut RarityPartners,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut RarityPartners,
        *const vector<Ptr<Program>, allocator<Ptr<Program>>>,
        usize,
        *mut Random,
        *const function_2<*const Program>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut RarityPartners, *const Program, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const RarityPartners) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut RarityPartners, *mut Selector<Program>),
    pub on_crash_edges: unsafe fn(*mut RarityPartners, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const RarityPartners, *const Program) -> f64,
    pub set_weight: unsafe fn(*mut RarityPartners, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const RarityPartners),
}

pub static RARITY_PARTNERS_VTABLE: rt::Const<(rt::VTable<RarityPartnersVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RarityPartnersVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        initialize: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).initialize(Ptr::new(p1), Ptr::new(p2))
        },
        on_added: |p0, p1, p2| unsafe { (*p0).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        pick_related: |p0, p1, p2, p3, p4| unsafe { (*p0).pick_related(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4)) },
        on_outcome: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Selector<Program>).on_outcome(Ptr::new(p1), Ptr::new(p2))
        },
        wants_hit_edges: |p0| unsafe { (*p0).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe { (*p0).attach_seed_strategy(Ptr::new(p1)) },
        on_crash_edges: |p0, p1| unsafe { (*p0).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Program>).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Program>).set_weight(p1, p2) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
    },
},));

/// Seeds and partners share one registry (both pick corpus programs); the
/// seed strategies ignore the anchor and the partner strategy has a plain
/// pick() too, so either can be configured at either point.
pub unsafe fn register_builtin_selectors(registry: Ptr<SelectorRegistry<Program>>) {
    registry.register(Ptr::to(
        &mut rt::scoped(SelectorRegistryEntry::<Program> {
            name: string::with_value(c"uniform".p(), rt::zeroed!(allocator<i8>)),
            doc: string::with_value(c"every program equally likely".p(), rt::zeroed!(allocator<i8>)),
            params: vector::<ParamSpec, allocator<ParamSpec>>::new(),
            factory: Some(|_: *const JsonValue, _: *mut string| {
                UniquePtrProgram::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<UniformSeeds, default_delete<UniformSeeds>>>(
                        UniformSeeds::new(),
                    ))
                    .0,
                ))
            }),
            _of: PhantomData,
        })
        .0,
    ));
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_value(c"recency".p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"some picks from the newest part of the corpus, the rest uniform".p(),
                rt::zeroed!(allocator<i8>),
            );
            RecencySeeds::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, _: *mut string| -> UniquePtrProgram {
                let params = Ptr::new(params);
                UniquePtrProgram::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<RecencySeeds, default_delete<RecencySeeds>>>(
                        RecencySeeds::new(params),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_value(c"tournament".p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(c"least mutated of a few random candidates".p(), rt::zeroed!(allocator<i8>));
            TournamentSeeds::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, _: *mut string| -> UniquePtrProgram {
                let params = Ptr::new(params);
                UniquePtrProgram::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<TournamentSeeds, default_delete<TournamentSeeds>>>(
                        TournamentSeeds::new(params),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_value(c"productive".p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"most productive of a few random candidates (ties: least mutated)".p(),
                rt::zeroed!(allocator<i8>),
            );
            ProductiveSeeds::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, _: *mut string| -> UniquePtrProgram {
                let params = Ptr::new(params);
                UniquePtrProgram::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<ProductiveSeeds, default_delete<ProductiveSeeds>>>(
                        ProductiveSeeds::new(params),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_value(c"uniform-partner".p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"a uniform pick other than the anchor (the partner strategy)".p(),
                rt::zeroed!(allocator<i8>),
            );
            UniformPartners::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, _: *mut string| -> UniquePtrProgram {
                let params = Ptr::new(params);
                UniquePtrProgram::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<UniformPartners, default_delete<UniformPartners>>>(
                        UniformPartners::new(params),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_value(c"rarity".p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"Fuzzilli's RarityCorpus: highest energy (rare edges, age, size) as seed, tournament as partner".p(),
                rt::zeroed!(allocator<i8>),
            );
            RarityState::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrProgram {
                let params = Ptr::new(params);
                let error = Ptr::new(error);
                let p = RarityState::read_params(params);
                if !RarityState::validate(p.p(), error) {
                    return UniquePtrProgram::from_ptrrtcvoid(Ptr::null());
                }
                UniquePtrProgram::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<RaritySeeds, default_delete<RaritySeeds>>>(
                        RaritySeeds::new(p.p()),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Program>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_value(c"rarity-partner".p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"partner strategy of \"rarity\": best of a few random programs by energy (shares the seed state)".p(),
                rt::zeroed!(allocator<i8>),
            );
            RarityState::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrProgram {
                let params = Ptr::new(params);
                let error = Ptr::new(error);
                let p = RarityState::read_params(params);
                if !RarityState::validate(p.p(), error) {
                    return UniquePtrProgram::from_ptrrtcvoid(Ptr::null());
                }
                UniquePtrProgram::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<RarityPartners, default_delete<RarityPartners>>>(
                        RarityPartners::new(p.p()),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    registry.set_default(string_view::of(c"uniform"));
}

impl Corpus {
    // ---------------------------------------------------------------------------
    // Corpus

    pub unsafe fn construct(&self, mut seeds: UniquePtrProgram, mut partners: UniquePtrProgram) {
        let _seeds = rt::guard(seeds.p());
        let _partners = rt::guard(partners.p());
        self.m().mutex = mutex::new();
        self.m().programs = vector::<ProgramPtr, allocator<ProgramPtr>>::new();
        self.m().candidates = vector::<Ptr<Program>, allocator<Ptr<Program>>>::new();
        self.m().seeds = UniquePtrProgram::new_move(seeds.p());
        self.m().partners = UniquePtrProgram::new_move(partners.p());
        self.seed_stats.construct(Ptr::to(
            &mut rt::scoped(string::with_string_view(self.seeds.arrow().name_program(), rt::zeroed!(allocator<i8>))).0,
        ));
        self.m().total_nodes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().total_edges = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.partners.arrow().dyn_attach_seed_strategy(self.seeds.get());
    }

    /// True if a strategy needs Program::hit_edges filled before Add().
    pub unsafe fn wants_hit_edges(&self) -> bool {
        self.seeds.arrow().dyn_wants_hit_edges() || self.partners.arrow().dyn_wants_hit_edges()
    }

    /// The edges of a crash that reproduces (see Selector::on_crash_edges).
    pub unsafe fn record_crash_edges(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        self.seeds.arrow().dyn_on_crash_edges(edges);
        self.partners.arrow().dyn_on_crash_edges(edges);
    }

    pub unsafe fn destroy(&self) {
        self.seed_stats.destroy();
        self.partners.destroy::<*const Program, (), (), *const Program>();
        self.seeds.destroy::<*const Program, (), (), *const Program>();
        self.candidates.destroy();
        self.programs.destroy_2();
    }

    /// Assigns an id and publishes the program. Returns the published pointer.
    pub unsafe fn add(&self, mut program: ProgramPtr) -> ProgramPtr {
        let _program = rt::guard(program.p());
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        program.m().id = self.programs.size().wrapping_add(1) as u32;
        if program.added_at_ms == 0 {
            program.m().added_at_ms = wall_clock_now_ms();
        }
        self.total_nodes.fetch_add(program.node_count(), MEMORY_ORDER_RELAXED);
        self.total_edges.fetch_add(program.edges.size(), MEMORY_ORDER_RELAXED);
        let mut published = ProgramPtr::from_shared_ptr_2(program.p());
        let _published = rt::guard(published.p());
        self.programs.push_back_copy_7(published.p());
        self.candidates.push_back_move(published.get());
        self.seeds.arrow().dyn_on_added(self.candidates.p(), self.candidates.size().wrapping_sub(1));
        self.partners.arrow().dyn_on_added(self.candidates.p(), self.candidates.size().wrapping_sub(1));
        Ptr::to(&mut rt::scoped(vector::<u32, allocator<u32>>::new()).0).swap(published.arrow().hit_edges.p());
        core::mem::forget(_published);
        published
    }

    /// Picks a parent for mutation (nullptr if the corpus is empty) and counts
    /// the pick on the program.
    pub unsafe fn pick(&self, rng: Ptr<Random>) -> ProgramPtr {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        if self.programs.empty() {
            return ProgramPtr::from_ptrrtcvoid(Ptr::null());
        }
        self.seed_stats.stats_mut().invocations.post_inc(0);
        let index = self.seeds.arrow().pick::<*const Program>(
            self.candidates.p(),
            rng,
            Ptr::to(&mut rt::scoped::<function_2<*const Program>>(rt::function!(|_: Ptr<Program>| -> bool { true })).0),
        );
        if index == NO_CHOICE {
            return ProgramPtr::from_ptrrtcvoid(Ptr::null());
        }
        let picked = self.programs.index_mut(index);
        picked.arrow().picks.fetch_add(1, MEMORY_ORDER_RELAXED);
        self.seed_stats.stats_mut().produced.post_inc(0);
        ProgramPtr::new_copy(*picked)
    }

    /// Picks a partner for `parent` (nullptr if there is no other program).
    pub unsafe fn pick_partner(&self, parent: Ptr<Program>, rng: Ptr<Random>) -> ProgramPtr {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        // The anchor is the parent's position in the corpus; an intermediate
        // program of a mutation chain is not in the corpus, so nothing is
        // excluded for it (anchor past the end).
        let mut anchor = self.candidates.size();
        if parent.id != 0
            && parent.id as usize <= self.programs.size()
            && self.programs.index_mut(parent.id.wrapping_sub(1) as usize).get() == parent
        {
            anchor = parent.id.wrapping_sub(1) as usize;
        }
        let index = self.partners.arrow().dyn_pick_related(
            self.candidates.p(),
            anchor,
            rng,
            Ptr::to(&mut rt::scoped::<function_2<*const Program>>(rt::function!(|_: Ptr<Program>| -> bool { true })).0),
        );
        if index == NO_CHOICE {
            ProgramPtr::from_ptrrtcvoid(Ptr::null())
        } else {
            ProgramPtr::new_copy(*self.programs.index_mut(index))
        }
    }

    /// Reports the outcome of a mutation of `parent` back to the strategies.
    pub unsafe fn on_result(&self, parent: Ptr<Program>, interesting: bool) {
        if interesting {
            parent.children.fetch_add(1, MEMORY_ORDER_RELAXED);
            self.seed_stats.stats_mut().interesting.post_inc(0);
        }
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        let mut outcome = SelectionOutcome::new();
        outcome.kind = SelectionOutcomeKind::Succeeded;
        outcome.interesting = interesting;
        self.seeds.arrow().cast::<Selector<Program>>().on_outcome(parent, outcome.p());
    }

    pub unsafe fn size(&self) -> usize {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        self.programs.size()
    }

    pub unsafe fn get(&self, id: u32) -> ProgramPtr {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        if id == 0 || id as usize > self.programs.size() {
            return ProgramPtr::from_ptrrtcvoid(Ptr::null());
        }
        ProgramPtr::new_copy(*self.programs.index((id - 1) as usize))
    }

    pub unsafe fn snapshot(&self, ret: Ptr<vector<ProgramPtr, allocator<ProgramPtr>>>) {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        *ret.m() = vector::new_copy_vector_3(self.programs.p());
    }
}
