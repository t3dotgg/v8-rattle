// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/selection.cc, experimental/redline/core/selection.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelector, Destroy};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::corpus::corpus::register_builtin_selectors;
use crate::experimental::redline::engine::fuzzer::Name;
use crate::experimental::redline::generators::generators;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutators;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional::{function_3, less};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{__map_const_iterator, __map_iterator, eq_tree_const_iterator, map, ne_tree_const_iterator};
use crate::lib::memory::{Delete, allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::{__tree_const_iterator, __tree_iterator, __tree_node};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairF64, VectorStringPairJsonValue, vector};
use crate::opaque::__value_type;

/// What happened with the last pick, reported back to the strategy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectionOutcome {
    pub kind: SelectionOutcomeKind,
    /// new deterministic edges
    pub interesting: bool,
    pub time_us: usize,
}

impl SelectionOutcome {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: SelectionOutcomeKind::Noop, interesting: false, time_us: 0 } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SelectionOutcomeKind {
    /// the candidate had nothing to do
    Noop,
    /// its result was rejected before execution
    Invalid,
    Succeeded,
    Failed,
    TimedOut,
    Crashed,
}

/// The configured strategy of one selection point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectionConfig {
    /// empty: the registry's default
    pub strategy: string,
    /// object; null when not given
    pub params: JsonValue,
}

impl SelectionConfig {
    #[inline]
    pub unsafe fn new() -> Self { Self { strategy: string::new(), params: JsonValue::new() } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            strategy: string::new_copy(&raw const (*other).strategy),
            params: JsonValue::new_copy(&raw const (*other).params),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            strategy: string::new_move(&raw mut (*other).strategy),
            params: JsonValue::new_move(&raw mut (*other).params),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).strategy, &raw mut (*other).strategy);
        JsonValue::assign_move(&raw mut (*this).params, &raw mut (*other).params);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JsonValue::destroy(&raw mut (*this).params);
        string::destroy(&raw mut (*this).strategy);
    }
}

impl rt::Destroy for SelectionConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectionConfig) { SelectionConfig::destroy(this) }
}

/// A parameter a strategy accepts. Used to validate the configuration and to
/// print the documentation (`redline fuzz --help-config`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamSpec {
    pub name: string_view,
    pub type_: ParamSpecType,
    /// as JSON text, for the documentation
    pub default_value: string_view,
    pub doc: string_view,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParamSpecType {
    Number,
    Bool,
    String,
    /// free-form object, validated by the strategy itself
    Object,
}

/// One strategy instance per selection point. T is Mutator, Generator or
/// Program. Candidates are passed as a vector of pointers whose order is
/// stable (registration order for mutators and generators, insertion order
/// for the corpus); picks are indices into that vector.
///
/// Threading: mutator and generator selectors are shared by all workers and
/// must be stateless between calls or synchronize their own state. Corpus
/// selectors are called with the corpus lock held.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

impl Selector<Program> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SELECTOR_PROGRAM_VTABLE), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn name_program(this: *const Self) -> string_view {
        ((**(this as *const *const SelectorVtable<Program, *const Program>)).name)(this)
    }

    /// Called once before the first pick with the candidates known at that
    /// time (the corpus may still be empty); strategies validate the
    /// parameters that refer to candidates here (e.g. weight names).
    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const vector<*const Program, allocator<*const Program>>,
        error: *mut string,
    ) -> bool {
        true
    }

    #[inline(always)]
    pub unsafe fn dyn_on_added(
        this: *mut Self,
        candidates: *const vector<*const Program, allocator<*const Program>>,
        index: usize,
    ) {
        ((**(this as *const *const SelectorVtable<Program, *const Program>)).on_added)(this, candidates, index)
    }

    /// A candidate was appended (corpus growth).
    #[inline]
    pub unsafe fn on_added(
        this: *mut Self,
        candidates: *const vector<*const Program, allocator<*const Program>>,
        index: usize,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_pick_related(
        this: *mut Self,
        candidates: *const vector<*const Program, allocator<*const Program>>,
        anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const Program>,
    ) -> usize {
        ((**(this as *const *const SelectorVtable<Program, *const Program>)).pick_related)(
            this, candidates, anchor, rng, eligible,
        )
    }

    /// Picks a candidate to go with `anchor` (the splice partner); an anchor
    /// past the end means "exclude nothing". The default picks like pick()
    /// but never `anchor`.
    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const vector<*const Program, allocator<*const Program>>,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const Program>,
    ) -> usize {
        rt::temp!(t, function_3<*const Program>);
        <function_3<*const Program>>::construct_2::<PickRelatedClosure<Program, *const Program>>(
            t.p(),
            PickRelatedClosure::<Program, *const Program> { anchor: &raw mut anchor, candidates, eligible },
        );
        Self::pick::<*const Program>(this, candidates, rng, t.live())
    }

    /// Feedback for the strategy; the default strategies ignore it.
    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *const Program, outcome: *const SelectionOutcome) {}

    #[inline(always)]
    pub unsafe fn dyn_wants_hit_edges(this: *const Self) -> bool {
        ((**(this as *const *const SelectorVtable<Program, *const Program>)).wants_hit_edges)(this)
    }

    /// Corpus strategies only: true if the strategy needs every edge a new
    /// program reaches deterministically (Program::hit_edges), which costs one
    /// extra execution per corpus addition.
    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_attach_seed_strategy(this: *mut Self, seeds: *mut Self) {
        ((**(this as *const *const SelectorVtable<Program, *const Program>)).attach_seed_strategy)(this, seeds)
    }

    /// Corpus strategies only: called on the partner strategy with the seed
    /// strategy, so that the two can share state (e.g. seed ages).
    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    #[inline(always)]
    pub unsafe fn dyn_on_crash_edges(this: *mut Self, edges: *const vector<u32, allocator<u32>>) {
        ((**(this as *const *const SelectorVtable<Program, *const Program>)).on_crash_edges)(this, edges)
    }

    /// Corpus strategies only: the edges of a crash that reproduces. Treating
    /// them as already covered steers seeds away from the same crash.
    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const vector<u32, allocator<u32>>) {}

    /// Static weights, for strategies that have them (the stats tables and
    /// the --mutator-weights/--generator-weights shorthands use these).
    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Program) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

impl Selector<FakeComponent> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(SELECTOR_FAKE_COMPONENT_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const vector<*mut FakeComponent, allocator<*mut FakeComponent>>,
        error: *mut string,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn on_added(
        this: *mut Self,
        candidates: *const vector<*mut FakeComponent, allocator<*mut FakeComponent>>,
        index: usize,
    ) {
    }

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const vector<*mut FakeComponent, allocator<*mut FakeComponent>>,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const FakeComponent>,
    ) -> usize {
        rt::temp!(t, function_3<*const FakeComponent>);
        <function_3<*const FakeComponent>>::construct_2::<PickRelatedClosure<FakeComponent>>(
            t.p(),
            PickRelatedClosure::<FakeComponent, *mut FakeComponent> { anchor: &raw mut anchor, candidates, eligible },
        );
        AdaptiveSelector::<FakeComponent>::pick(this as *mut AdaptiveSelector<FakeComponent>, candidates, rng, t.live())
    }

    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *mut FakeComponent, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const vector<u32, allocator<u32>>) {}

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const FakeComponent) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

impl Selector<Generator> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SELECTOR_GENERATOR_VTABLE), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const vector<*mut Generator, allocator<*mut Generator>>,
        error: *mut string,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn on_added(
        this: *mut Self,
        candidates: *const vector<*mut Generator, allocator<*mut Generator>>,
        index: usize,
    ) {
    }

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const vector<*mut Generator, allocator<*mut Generator>>,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const Generator>,
    ) -> usize {
        rt::temp!(t, function_3<*const Generator>);
        <function_3<*const Generator>>::construct_2::<PickRelatedClosure<Generator>>(
            t.p(),
            PickRelatedClosure::<Generator, *mut Generator> { anchor: &raw mut anchor, candidates, eligible },
        );
        Self::pick::<*mut Generator>(this, candidates, rng, t.live())
    }

    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *mut Generator, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const vector<u32, allocator<u32>>) {}

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Generator) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

impl Selector<Mutator> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SELECTOR_MUTATOR_VTABLE), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const vector<*mut Mutator, allocator<*mut Mutator>>,
        error: *mut string,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn on_added(
        this: *mut Self,
        candidates: *const vector<*mut Mutator, allocator<*mut Mutator>>,
        index: usize,
    ) {
    }

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const vector<*mut Mutator, allocator<*mut Mutator>>,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const Mutator>,
    ) -> usize {
        rt::temp!(t, function_3<*const Mutator>);
        <function_3<*const Mutator>>::construct_2::<PickRelatedClosure<Mutator>>(
            t.p(),
            PickRelatedClosure::<Mutator, *mut Mutator> { anchor: &raw mut anchor, candidates, eligible },
        );
        Self::pick::<*mut Mutator>(this, candidates, rng, t.live())
    }

    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *mut Mutator, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const vector<u32, allocator<u32>>) {}

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Mutator) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

pub const NO_CHOICE: usize = usize::MAX;

impl<T: Copy> Selector<T> {
    #[inline(always)]
    pub unsafe fn delete<U: Copy>(this: *mut Self) { ((**(this as *const *const SelectorVtable<T, U>)).delete)(this) }

    #[inline(always)]
    pub unsafe fn name(this: *const Self) -> string_view { ((**(this as *const *const SelectorVtable<T>)).name)(this) }

    #[inline(always)]
    pub unsafe fn dyn_initialize(
        this: *mut Self,
        candidates: *const vector<*mut T, allocator<*mut T>>,
        error: *mut string,
    ) -> bool {
        ((**(this as *const *const SelectorVtable<T>)).initialize)(this, candidates, error)
    }

    /// Picks one candidate for which `eligible` is true, or NO_CHOICE.
    #[inline(always)]
    pub unsafe fn pick<U: Copy>(
        this: *mut Self,
        candidates: *const vector<U, allocator<U>>,
        rng: *mut Random,
        eligible: *const function_3<*const T>,
    ) -> usize {
        ((**(this as *const *const SelectorVtable<T, U>)).pick)(this, candidates, rng, eligible)
    }

    /// The effective parameters, for the `start` event.
    #[inline(always)]
    pub unsafe fn params<U: Copy>(ret: *mut JsonObject, this: *const Self) {
        ((**(this as *const *const SelectorVtable<T, U>)).params)(ret, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PickRelatedClosure<T, U = *mut T> {
    pub anchor: *mut usize,
    pub candidates: *const vector<U, allocator<U>>,
    pub eligible: *const function_3<*const T>,
}

impl PickRelatedClosure<Program, *const Program> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const Program) -> bool {
        (*(*this).anchor >= vector::<*const Program, allocator<*const Program>>::size((*this).candidates)
            || c != *vector::<*const Program, allocator<*const Program>>::index((*this).candidates, *(*this).anchor))
            && <function_3<*const Program>>::call((*this).eligible, c)
    }
}

impl<T: Copy> PickRelatedClosure<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const T) -> bool {
        (*(*this).anchor >= vector::<*mut T, allocator<*mut T>>::size((*this).candidates)
            || c != *vector::<*mut T, allocator<*mut T>>::index((*this).candidates, *(*this).anchor) as *const T)
            && <function_3<*const T>>::call((*this).eligible, c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorVtable<T, U = *mut T> {
    pub destroy: unsafe fn(*mut Selector<T>),
    pub delete: unsafe fn(*mut Selector<T>),
    pub name: unsafe fn(*const Selector<T>) -> string_view,
    pub initialize: unsafe fn(*mut Selector<T>, *const vector<U, allocator<U>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut Selector<T>, *const vector<U, allocator<U>>, usize),
    pub pick:
        unsafe fn(*mut Selector<T>, *const vector<U, allocator<U>>, *mut Random, *const function_3<*const T>) -> usize,
    pub pick_related: unsafe fn(
        *mut Selector<T>,
        *const vector<U, allocator<U>>,
        usize,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut Selector<T>, U, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const Selector<T>) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut Selector<T>, *mut Selector<T>),
    pub on_crash_edges: unsafe fn(*mut Selector<T>, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const Selector<T>, *const T) -> f64,
    pub set_weight: unsafe fn(*mut Selector<T>, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const Selector<T>),
}

pub static SELECTOR_PROGRAM_VTABLE: rt::Const<(rt::VTable<SelectorVtable<Program, *const Program>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SelectorVtable::<Program, *const Program> {
            destroy: Selector::<Program>::destroy,
            delete: |p0| unsafe {
                Selector::<Program>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            initialize: Selector::<Program>::initialize,
            on_added: Selector::<Program>::on_added,
            pick: |p0, p1, p2, p3| rt::pure_virtual(),
            pick_related: Selector::<Program>::pick_related,
            on_outcome: Selector::<Program>::on_outcome,
            wants_hit_edges: Selector::<Program>::wants_hit_edges,
            attach_seed_strategy: Selector::<Program>::attach_seed_strategy,
            on_crash_edges: Selector::<Program>::on_crash_edges,
            weight_of: Selector::<Program>::weight_of,
            set_weight: Selector::<Program>::set_weight,
            params: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static SELECTOR_FAKE_COMPONENT_VTABLE: rt::Const<(rt::VTable<SelectorVtable<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SelectorVtable::<FakeComponent, *mut FakeComponent> {
            destroy: Selector::<FakeComponent>::destroy,
            delete: |p0| unsafe {
                Selector::<FakeComponent>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            initialize: Selector::<FakeComponent>::initialize,
            on_added: Selector::<FakeComponent>::on_added,
            pick: |p0, p1, p2, p3| rt::pure_virtual(),
            pick_related: Selector::<FakeComponent>::pick_related,
            on_outcome: Selector::<FakeComponent>::on_outcome,
            wants_hit_edges: Selector::<FakeComponent>::wants_hit_edges,
            attach_seed_strategy: Selector::<FakeComponent>::attach_seed_strategy,
            on_crash_edges: Selector::<FakeComponent>::on_crash_edges,
            weight_of: Selector::<FakeComponent>::weight_of,
            set_weight: Selector::<FakeComponent>::set_weight,
            params: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<SelectorVtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SelectorVtable::<Generator, *mut Generator> {
            destroy: Selector::<Generator>::destroy,
            delete: |p0| unsafe {
                Selector::<Generator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            initialize: Selector::<Generator>::initialize,
            on_added: Selector::<Generator>::on_added,
            pick: |p0, p1, p2, p3| rt::pure_virtual(),
            pick_related: Selector::<Generator>::pick_related,
            on_outcome: Selector::<Generator>::on_outcome,
            wants_hit_edges: Selector::<Generator>::wants_hit_edges,
            attach_seed_strategy: Selector::<Generator>::attach_seed_strategy,
            on_crash_edges: Selector::<Generator>::on_crash_edges,
            weight_of: Selector::<Generator>::weight_of,
            set_weight: Selector::<Generator>::set_weight,
            params: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<SelectorVtable<Mutator>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectorVtable::<Mutator, *mut Mutator> {
        destroy: Selector::<Mutator>::destroy,
        delete: |p0| unsafe {
            Selector::<Mutator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: |p0| rt::pure_virtual(),
        initialize: Selector::<Mutator>::initialize,
        on_added: Selector::<Mutator>::on_added,
        pick: |p0, p1, p2, p3| rt::pure_virtual(),
        pick_related: Selector::<Mutator>::pick_related,
        on_outcome: Selector::<Mutator>::on_outcome,
        wants_hit_edges: Selector::<Mutator>::wants_hit_edges,
        attach_seed_strategy: Selector::<Mutator>::attach_seed_strategy,
        on_crash_edges: Selector::<Mutator>::on_crash_edges,
        weight_of: Selector::<Mutator>::weight_of,
        set_weight: Selector::<Mutator>::set_weight,
        params: |p0, p1| rt::pure_virtual(),
    },
},));

impl<T: Copy, U: Copy> Delete<U, (), ()> for Selector<T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { Selector::<T>::delete::<U>(this) }
}

rt::forward!(Selector<FakeComponent> as Destroy: destroy(this: *mut Self) = Selector::<FakeComponent>::destroy);
rt::forward!(Selector<Generator> as Destroy: destroy(this: *mut Self) = Selector::<Generator>::destroy);
rt::forward!(Selector<Mutator> as Destroy: destroy(this: *mut Self) = Selector::<Mutator>::destroy);
rt::forward!(Selector<Program> as Name: name(this: *const Self) -> string_view = Selector::<Program>::name_program);
rt::forward!(Selector<Generator> as Name: name(this: *const Self) -> string_view = Self::name);
rt::forward!(Selector<Mutator> as Name: name(this: *const Self) -> string_view = Self::name);
rt::forward!(PickRelatedClosure<Program, *const Program> as CallWithSeed<*const Program, bool, 0, 0>: call(this: *const Self, c: *const Program) -> bool = PickRelatedClosure::<Program, *const Program>::call);

impl<T: Copy> CallWithSeed<*const T, bool, 0, 0> for PickRelatedClosure<T> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: *const T) -> bool { <PickRelatedClosure<T>>::call(this, c) }
}

/// Name -> factory. One registry per candidate type; the built-in strategies
/// are registered by register_builtin_selectors<T>() (defined next to the
/// strategies: corpus.cc, mutators.cc, generators.cc).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry<T> {
    pub entries: map<string, SelectorRegistryEntry<T>, less<string>, allocator<pair<string, SelectorRegistryEntry<T>>>>,
    pub default: string,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> SelectorRegistry<T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        map::<string, SelectorRegistryEntry<T>, less<string>, allocator<pair<string, SelectorRegistryEntry<T>>>>::construct(&raw mut (*this).entries);
        (*this).default = string::new();
    }

    #[inline]
    pub unsafe fn register(this: *mut Self, entry: *mut SelectorRegistryEntry<T>)
    where
        map<string, SelectorRegistryEntry<T>, less<string>, allocator<pair<string, SelectorRegistryEntry<T>>>>:
            Emplace<T>,
    {
        <map<string, SelectorRegistryEntry<T>, less<string>, allocator<pair<string, SelectorRegistryEntry<T>>>> as Emplace<T>>::emplace(&raw mut (*this).entries, &raw mut (*entry).name, entry);
    }

    /// The strategy used when the configuration names none.
    #[inline]
    pub unsafe fn set_default(this: *mut Self, name: string_view) {
        string::assign_move(
            &raw mut (*this).default,
            &mut rt::scoped(string::with_t(name, rt::zeroed!(allocator<i8>))).0,
        );
    }

    #[inline]
    pub unsafe fn default_name(this: *const Self) -> *const string { &raw const (*this).default }

    /// Validates `config` (strategy name, parameter names and types) and
    /// builds the selector. On error returns nullptr and sets *error.
    pub unsafe fn create(
        this: *const Self,
        config: *const SelectionConfig,
        error: *mut string,
    ) -> unique_ptr<Selector<T>, default_delete<Selector<T>>>
    where
        unique_ptr<Selector<T>, default_delete<Selector<T>>>: rt::Destroy,
    {
        let name: *const string = if string::empty(&raw const (*config).strategy) {
            &raw const (*this).default
        } else {
            &raw const (*config).strategy
        };
        let found = map::<
            string,
            SelectorRegistryEntry<T>,
            less<string>,
            allocator<pair<string, SelectorRegistryEntry<T>>>,
        >::find(&raw const (*this).entries, name);
        if eq_tree_const_iterator::<string, SelectorRegistryEntry<T>, __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>>(found, map::<string, SelectorRegistryEntry<T>, less<string>, allocator<pair<string, SelectorRegistryEntry<T>>>>::end(&raw const (*this).entries)) {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, vector<string, allocator<string>>);
                rt::temp!(t_5, string);
                rt::temp!(t_2, string);
                rt::temp!(t_6, string);
                add_str_string(t_6.p(), {
                    add(t_2.p(), {
                        add_str_string(t_3.p(), {
                            add_str_copy(t.p(), c"unknown selection strategy '".as_ptr(), name);
                            t.live()
                        }, c"' (known: ".as_ptr());
                        t_3.live()
                    }, {
                        join_names(t_5.p(), {
                            Self::names(t_4.p(), this);
                            t_4.live()
                        });
                        t_5.live()
                    });
                    t_2.live()
                }, c")".as_ptr());
                string::assign_move(error, t_6.live());
            }
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if !validate_params(
            string::to_string_view(name),
            &raw const (*config).params,
            &raw const (*__map_const_iterator::<
                __tree_const_iterator<
                    __value_type<string, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<string, SelectorRegistryEntry<T>>,
                        pair<string, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::arrow(&raw const found))
            .second
            .params,
            error,
        ) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut selector: unique_ptr<Selector<T>, default_delete<Selector<T>>> =
            rt::known(
                (*__map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<string, SelectorRegistryEntry<T>>,
                        *mut __tree_node<
                            __value_type<string, SelectorRegistryEntry<T>>,
                            pair<string, SelectorRegistryEntry<T>>,
                        >,
                    >,
                >::arrow(&raw const found))
                .second
                .factory,
            )(&raw const (*config).params, error);
        let _selector = rt::guard(&raw mut selector);
        if eq_unique_ptr::<Selector<T>, default_delete<Selector<T>>>(selector, std::ptr::null_mut::<rt::c_void>())
            && !string::empty(error)
        {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add_copy(
                    t_3.p(),
                    {
                        add_str_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"selection strategy '".as_ptr(), name);
                                t.live()
                            },
                            c"': ".as_ptr(),
                        );
                        t_2.live()
                    },
                    error,
                );
                string::assign_move(error, t_3.live());
            }
        }
        core::mem::forget(_selector);
        selector
    }

    pub unsafe fn names(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *ret = vector::<string, allocator<string>>::new();
        let _names = rt::guard(ret);
        vector::<string, allocator<string>>::reserve(ret, map::<string, SelectorRegistryEntry<T>, less<string>, allocator<pair<string, SelectorRegistryEntry<T>>>>::size(&raw const (*this).entries));
        let mut begin = map::<
            string,
            SelectorRegistryEntry<T>,
            less<string>,
            allocator<pair<string, SelectorRegistryEntry<T>>>,
        >::begin(&raw const (*this).entries);
        let end = map::<
            string,
            SelectorRegistryEntry<T>,
            less<string>,
            allocator<pair<string, SelectorRegistryEntry<T>>>,
        >::end(&raw const (*this).entries);
        while ne_tree_const_iterator::<
            string,
            SelectorRegistryEntry<T>,
            __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
        >(begin, end)
        {
            let parts = __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<string, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<string, SelectorRegistryEntry<T>>,
                        pair<string, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::deref(&raw const begin);
            let name = &raw const (*parts).first;
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, name);
            __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<string, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<string, SelectorRegistryEntry<T>>,
                        pair<string, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::inc(&raw mut begin);
        }
        core::mem::forget(_names);
    }

    /// Documentation of all strategies and their parameters.
    pub unsafe fn help(ret: *mut string, this: *const Self, point_name: string_view) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            add_copy(
                t_4.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str(t_3.p(), c"  ".as_ptr(), {
                                *t.p() = string::with_t(point_name, rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_3.live()
                        },
                        c" (default: ".as_ptr(),
                    );
                    t_2.live()
                },
                &raw const (*this).default,
            );
            add_str_string(ret, t_4.live(), c")\n".as_ptr());
        }
        let _out = rt::guard(ret);
        let mut begin = map::<
            string,
            SelectorRegistryEntry<T>,
            less<string>,
            allocator<pair<string, SelectorRegistryEntry<T>>>,
        >::begin(&raw const (*this).entries);
        let end = map::<
            string,
            SelectorRegistryEntry<T>,
            less<string>,
            allocator<pair<string, SelectorRegistryEntry<T>>>,
        >::end(&raw const (*this).entries);
        while ne_tree_const_iterator::<
            string,
            SelectorRegistryEntry<T>,
            __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
        >(begin, end)
        {
            let parts = __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<string, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<string, SelectorRegistryEntry<T>>,
                        pair<string, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::deref(&raw const begin);
            let name = &raw const (*parts).first;
            let entry = &raw const (*parts).second;
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                add_str_string(
                    t_4.p(),
                    {
                        add_copy(
                            t_3.p(),
                            {
                                add_str_string(
                                    t_2.p(),
                                    {
                                        add_str_copy(t.p(), c"    ".as_ptr(), name);
                                        t.live()
                                    },
                                    c": ".as_ptr(),
                                );
                                t_2.live()
                            },
                            &raw const (*entry).doc,
                        );
                        t_3.live()
                    },
                    c"\n".as_ptr(),
                );
                string::add_assign(ret, t_4.live());
            }
            for p in rt::each(
                vector::<ParamSpec, allocator<ParamSpec>>::begin(&raw const (*entry).params).__i,
                vector::<ParamSpec, allocator<ParamSpec>>::end(&raw const (*entry).params).__i,
            ) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, string);
                    add_str_string(
                        t_9.p(),
                        {
                            add(
                                t_8.p(),
                                {
                                    add_str_string(
                                        t_6.p(),
                                        {
                                            add(
                                                t_5.p(),
                                                {
                                                    add_str_string(
                                                        t_3.p(),
                                                        {
                                                            add_str(t_2.p(), c"      ".as_ptr(), {
                                                                *t.p() = string::with_t(
                                                                    (*p).name,
                                                                    rt::zeroed!(allocator<i8>),
                                                                );
                                                                t.live()
                                                            });
                                                            t_2.live()
                                                        },
                                                        c" = ".as_ptr(),
                                                    );
                                                    t_3.live()
                                                },
                                                {
                                                    *t_4.p() =
                                                        string::with_t((*p).default_value, rt::zeroed!(allocator<i8>));
                                                    t_4.live()
                                                },
                                            );
                                            t_5.live()
                                        },
                                        c"  ".as_ptr(),
                                    );
                                    t_6.live()
                                },
                                {
                                    *t_7.p() = string::with_t((*p).doc, rt::zeroed!(allocator<i8>));
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                        c"\n".as_ptr(),
                    );
                    string::add_assign(ret, t_9.live());
                }
            }
            __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<string, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<string, SelectorRegistryEntry<T>>,
                        pair<string, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::inc(&raw mut begin);
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistryEntry<T> {
    pub name: string,
    pub doc: string,
    pub params: vector<ParamSpec, allocator<ParamSpec>>,
    pub factory:
        Option<unsafe fn(*const JsonValue, *mut string) -> unique_ptr<Selector<T>, default_delete<Selector<T>>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for SelectorRegistryEntry<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectorRegistryEntry<T>) { SelectorRegistryEntry::<T>::destroy(this) }
}

impl<T: Copy> SelectorRegistryEntry<T> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: string::new_move(&raw mut (*other).name),
            doc: string::new_move(&raw mut (*other).doc),
            params: vector::<ParamSpec, allocator<ParamSpec>>::new_move(&raw mut (*other).params),
            factory: (*other).factory,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ParamSpec, allocator<ParamSpec>>::destroy(&raw mut (*this).params);
        string::destroy(&raw mut (*this).doc);
        string::destroy(&raw mut (*this).name);
    }
}

pub static INSTANCE_REGISTRY_PROGRAM: rt::Global<*mut SelectorRegistry<Program>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_GENERATOR: rt::Global<*mut SelectorRegistry<Generator>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_MUTATOR: rt::Global<*mut SelectorRegistry<Mutator>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_MUTATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static INSTANCE_REGISTRY_GENERATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static INSTANCE_REGISTRY_PROGRAM_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl<T: Copy> NewWithZone<*mut SelectorRegistryEntry<T>, (), false, (), (), false> for SelectorRegistryEntry<T> {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { SelectorRegistryEntry::<T>::new_move(other) }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for SelectorRegistryEntry<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SelectorRegistryEntry::<T>::destroy(this) }
}

pub trait Emplace<T>: Sized {
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistryEntry<T>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<string, SelectorRegistryEntry<T>>,
                *mut __tree_node<
                    __value_type<string, SelectorRegistryEntry<T>>,
                    pair<string, SelectorRegistryEntry<T>>,
                >,
            >,
        >,
        bool,
    >;
}

impl SelectorRegistry<Program> {
    // --- template definitions ---------------------------------------------------

    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_REGISTRY_PROGRAM_GUARD.begin() {
            let r = rt::operator_new(size_of::<Self>()) as *mut Self;
            *r = rt::zeroed!(Self);
            Self::construct(r);
            register_builtin_selectors(r);
            *INSTANCE_REGISTRY_PROGRAM.p() = r;
            INSTANCE_REGISTRY_PROGRAM_GUARD.end();
        }
        *INSTANCE_REGISTRY_PROGRAM.p()
    }
}

impl SelectorRegistry<Generator> {
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_REGISTRY_GENERATOR_GUARD.begin() {
            let r = rt::operator_new(size_of::<Self>()) as *mut Self;
            *r = rt::zeroed!(Self);
            Self::construct(r);
            generators::register_builtin_selectors(r);
            *INSTANCE_REGISTRY_GENERATOR.p() = r;
            INSTANCE_REGISTRY_GENERATOR_GUARD.end();
        }
        *INSTANCE_REGISTRY_GENERATOR.p()
    }
}

impl SelectorRegistry<Mutator> {
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_REGISTRY_MUTATOR_GUARD.begin() {
            let r = rt::operator_new(size_of::<Self>()) as *mut Self;
            *r = rt::zeroed!(Self);
            Self::construct(r);
            mutators::register_builtin_selectors(r);
            *INSTANCE_REGISTRY_MUTATOR.p() = r;
            INSTANCE_REGISTRY_MUTATOR_GUARD.end();
        }
        *INSTANCE_REGISTRY_MUTATOR.p()
    }
}

pub unsafe fn type_name(type_: ParamSpecType) -> *const i8 {
    match type_ {
        ParamSpecType::Number => c"number".as_ptr(),
        ParamSpecType::Bool => c"bool".as_ptr(),
        ParamSpecType::String => c"string".as_ptr(),
        ParamSpecType::Object => c"object".as_ptr(),
    }
}

pub unsafe fn has_type(value: *const JsonValue, type_: ParamSpecType) -> bool {
    match type_ {
        ParamSpecType::Number => JsonValue::is_number(value),
        ParamSpecType::Bool => JsonValue::is_bool(value),
        ParamSpecType::String => JsonValue::is_string(value),
        ParamSpecType::Object => JsonValue::is_object(value),
    }
}

// --- shared helpers for strategies and registries (selection.cc) --------

/// Checks that `params` is an object whose keys are all declared in `specs`
/// with the declared types. Returns false with a message naming the offender.
pub unsafe fn validate_params(
    strategy: string_view,
    params: *const JsonValue,
    specs: *const vector<ParamSpec, allocator<ParamSpec>>,
    error: *mut string,
) -> bool {
    if JsonValue::is_null(params) {
        return true;
    }
    let mut prefix = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        add_str(t_2.p(), c"selection strategy '".as_ptr(), {
            *t.p() = string::with_t(strategy, rt::zeroed!(allocator<i8>));
            t.live()
        });
        add_str_string(&raw mut prefix, t_2.live(), c"': ".as_ptr());
    }
    let _prefix = rt::guard(&raw mut prefix);
    if !JsonValue::is_object(params) {
        {
            rt::temp!(t, string);
            add_copy_copy_str(t.p(), &raw const prefix, c"\"params\" must be an object".as_ptr());
            string::assign_move(error, t.live());
        }
        return false;
    }
    let range = JsonValue::as_object(params);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        let value = &raw const (*parts).second;
        let mut spec_: *const ParamSpec = std::ptr::null::<ParamSpec>();
        for s in rt::each(
            vector::<ParamSpec, allocator<ParamSpec>>::begin(specs).__i,
            vector::<ParamSpec, allocator<ParamSpec>>::end(specs).__i,
        ) {
            if eq((*s).name, string::to_string_view(key)) {
                spec_ = s;
                break;
            }
        }
        if spec_.is_null() {
            rt::scoped!(vector<string, allocator<string>>, known = vector::<string, allocator<string>>::new());
            vector::<string, allocator<string>>::reserve(
                &raw mut known,
                vector::<ParamSpec, allocator<ParamSpec>>::size(specs),
            );
            for s in rt::each(
                vector::<ParamSpec, allocator<ParamSpec>>::begin(specs).__i,
                vector::<ParamSpec, allocator<ParamSpec>>::end(specs).__i,
            ) {
                vector::<string, allocator<string>>::emplace_back_string_view(&raw mut known, &raw const (*s).name);
            }
            string::assign_str_str_2(error, &raw const prefix);
            string::add_assign_2(error, c"unknown parameter '".as_ptr());
            string::add_assign(error, key);
            string::add_assign_i8(error, 39);
            if vector::<string, allocator<string>>::empty(&raw const known) {
                string::add_assign_2(error, c" (it takes no parameters)".as_ptr());
            } else {
                string::add_assign_2(error, c" (known: ".as_ptr());
                {
                    rt::temp!(t, string);
                    join_names(t.p(), &raw const known);
                    string::add_assign(error, t.live());
                }
                string::add_assign_i8(error, b')' as i8);
            }
            return false;
        }
        if !has_type(value, (*spec_).type_) {
            string::assign_str_str_2(error, &raw const prefix);
            string::add_assign_2(error, c"parameter '".as_ptr());
            string::add_assign(error, key);
            string::add_assign_2(error, c"' must be a ".as_ptr());
            string::add_assign_2(error, type_name((*spec_).type_));
            return false;
        }
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    true
}

/// Reads params.weights ({"Name": number, ...}) into `out`. Returns false with
/// a message for a non-object or a non-numeric weight. Names are checked
/// later against the candidates (Initialize).
pub unsafe fn read_weight_overrides(
    params: *const JsonValue,
    out: *mut VectorStringPairF64,
    error: *mut string,
) -> bool {
    VectorStringPairF64::clear_3(out);
    if JsonValue::is_null(params) || !JsonValue::has(params, string_view::of(c"weights")) {
        return true;
    }
    let weights = JsonValue::get(params, string_view::of(c"weights"));
    if !JsonValue::is_object(weights) {
        string::assign_str_2(error, c"\"weights\" must be an object of {\"Name\": number}".as_ptr());
        return false;
    }
    let range = JsonValue::as_object(weights);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let name = &raw const (*parts).first;
        let value = &raw const (*parts).second;
        if !JsonValue::is_number(value) || JsonValue::as_number(value) < 0.0 {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"weight of '".as_ptr(), name);
                        t.live()
                    },
                    c"' must be a non-negative number".as_ptr(),
                );
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        VectorStringPairF64::emplace_back::<*const string, *mut f64, *const string, f64>(
            out,
            name,
            &mut JsonValue::as_number(value),
        );
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    true
}

pub unsafe fn join_names(ret: *mut string, names: *const vector<string, allocator<string>>) {
    *ret = string::new();
    let _out = rt::guard(ret);
    for n in rt::each(
        vector::<string, allocator<string>>::begin(names).__i,
        vector::<string, allocator<string>>::end(names).__i,
    ) {
        if !string::empty(ret) {
            string::add_assign_2(ret, c", ".as_ptr());
        }
        string::add_assign(ret, n);
    }
    core::mem::forget(_out);
}
