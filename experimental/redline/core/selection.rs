// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/selection.cc, experimental/redline/core/selection.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::core_::adaptive_selector::AdaptiveSelector;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::corpus::corpus::register_builtin_selectors;
use crate::experimental::redline::engine::fuzzer::Name;
use crate::experimental::redline::generators::generators;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutators;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional::{ConstructPickRelatedClosure, __policy_func, __policy_storage, function_2, less};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{eq_tree_const_iterator, map, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr, unique_ptr_2};
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, string,
};
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::{__tree_node, __tree_node_destructor};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairF64, vector};
use crate::opaque::__value_type;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { strategy: string::new_copy(other.strategy.p()), params: JsonValue::new_copy(other.params.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { strategy: string::new_move(other.strategy.p()), params: JsonValue::new_move(other.params.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.strategy.assign_move(other.strategy.p());
        self.params.assign_move(other.params.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.params.destroy();
        self.strategy.destroy();
    }
}

impl rt::Destroy for SelectionConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectionConfig) { SelectionConfig::destroy(&*this) }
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
    pub vptr: Ptr<rt::Table>,
    pub _of: PhantomData<T>,
}

impl Selector<Program> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(SELECTOR_PROGRAM_VTABLE)), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn name_program(&self) -> string_view {
        ((*self.p().cast::<Ptr<SelectorVtable<Program, *const Program>>>()).name)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_on_added(&self, candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>, index: usize) {
        ((*self.p().cast::<Ptr<SelectorVtable<Program, *const Program>>>()).on_added)(
            self.p().raw(),
            candidates.raw(),
            index,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_pick_related(
        &self,
        candidates: Ptr<vector<Ptr<Program>, allocator<Ptr<Program>>>>,
        anchor: usize,
        rng: Ptr<Random>,
        eligible: Ptr<function_2<*const Program>>,
    ) -> usize {
        ((*self.p().cast::<Ptr<SelectorVtable<Program, *const Program>>>()).pick_related)(
            self.p().raw(),
            candidates.raw(),
            anchor,
            rng.raw(),
            eligible.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_wants_hit_edges(&self) -> bool {
        ((*self.p().cast::<Ptr<SelectorVtable<Program, *const Program>>>()).wants_hit_edges)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_attach_seed_strategy(&self, seeds: Ptr<Self>) {
        ((*self.p().cast::<Ptr<SelectorVtable<Program, *const Program>>>()).attach_seed_strategy)(
            self.p().raw(),
            seeds.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_on_crash_edges(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        ((*self.p().cast::<Ptr<SelectorVtable<Program, *const Program>>>()).on_crash_edges)(self.p().raw(), edges.raw())
    }
}

impl Selector<FakeComponent> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(SELECTOR_FAKE_COMPONENT_VTABLE)), _of: PhantomData }
    }

    /// Picks a candidate to go with `anchor` (the splice partner); an anchor
    /// past the end means "exclude nothing". The default picks like pick()
    /// but never `anchor`.
    #[inline]
    pub unsafe fn pick_related_fake_component(
        &self,
        candidates: Ptr<vector<Ptr<FakeComponent>, allocator<Ptr<FakeComponent>>>>,
        mut anchor: usize,
        rng: Ptr<Random>,
        eligible: Ptr<function_2<*const FakeComponent>>,
    ) -> usize {
        rt::object!(
            function_2<*const FakeComponent>,
            t = <function_2<*const FakeComponent>>::construct_2::<PickRelatedClosure<FakeComponent>>(
                PickRelatedClosure::<FakeComponent> { anchor: anchor.p(), candidates, eligible }
            )
        );
        self.p().cast::<AdaptiveSelector<FakeComponent>>().pick(candidates, rng, t)
    }
}

impl Selector<Generator> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(SELECTOR_GENERATOR_VTABLE)), _of: PhantomData } }
}

impl Selector<Mutator> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(SELECTOR_MUTATOR_VTABLE)), _of: PhantomData } }
}

pub const NO_CHOICE: usize = usize::MAX;

impl<T: Copy> Selector<T> {
    #[inline(always)]
    pub unsafe fn delete<U: Copy>(&self) { ((*self.p().cast::<Ptr<SelectorVtable<T, U>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn name(&self) -> string_view { ((*self.p().cast::<Ptr<SelectorVtable<T>>>()).name)(self.p().raw()) }

    /// Called once before the first pick with the candidates known at that
    /// time (the corpus may still be empty); strategies validate the
    /// parameters that refer to candidates here (e.g. weight names).
    #[inline]
    pub unsafe fn initialize(&self, candidates: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>, error: Ptr<string>) -> bool {
        true
    }

    #[inline(always)]
    pub unsafe fn dyn_initialize(
        &self,
        candidates: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
        error: Ptr<string>,
    ) -> bool {
        ((*self.p().cast::<Ptr<SelectorVtable<T>>>()).initialize)(self.p().raw(), candidates.raw(), error.raw())
    }

    /// A candidate was appended (corpus growth).
    #[inline]
    pub unsafe fn on_added(&self, candidates: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>, index: usize) {}

    /// Picks one candidate for which `eligible` is true, or NO_CHOICE.
    #[inline(always)]
    pub unsafe fn pick<U: Copy>(
        &self,
        candidates: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
        rng: Ptr<Random>,
        eligible: Ptr<function_2<*const T>>,
    ) -> usize {
        ((*self.p().cast::<Ptr<SelectorVtable<T, U>>>()).pick)(
            self.p().raw(),
            candidates.raw(),
            rng.raw(),
            eligible.raw(),
        )
    }

    #[inline]
    pub unsafe fn pick_related<U: Copy>(
        &self,
        candidates: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
        mut anchor: usize,
        rng: Ptr<Random>,
        eligible: Ptr<function_2<*const T>>,
    ) -> usize
    where
        function_2<*const T>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>:
            ConstructPickRelatedClosure<PickRelatedClosure<T>>,
    {
        rt::object!(
            function_2<*const T>,
            t = <function_2<*const T>>::construct_2::<PickRelatedClosure<T>>(PickRelatedClosure::<T> {
                anchor: anchor.p(),
                candidates,
                eligible
            })
        );
        self.pick::<U>(candidates, rng, t)
    }

    /// Feedback for the strategy; the default strategies ignore it.
    #[inline]
    pub unsafe fn on_outcome(&self, picked: Ptr<T>, outcome: Ptr<SelectionOutcome>) {}

    /// Corpus strategies only: true if the strategy needs every edge a new
    /// program reaches deterministically (Program::hit_edges), which costs one
    /// extra execution per corpus addition.
    #[inline]
    pub unsafe fn wants_hit_edges(&self) -> bool { false }

    /// Corpus strategies only: called on the partner strategy with the seed
    /// strategy, so that the two can share state (e.g. seed ages).
    #[inline]
    pub unsafe fn attach_seed_strategy(&self, seeds: Ptr<Self>) {}

    /// Corpus strategies only: the edges of a crash that reproduces. Treating
    /// them as already covered steers seeds away from the same crash.
    #[inline]
    pub unsafe fn on_crash_edges(&self, edges: Ptr<vector<u32, allocator<u32>>>) {}

    /// Static weights, for strategies that have them (the stats tables and
    /// the --mutator-weights/--generator-weights shorthands use these).
    #[inline]
    pub unsafe fn weight_of(&self, candidate: Ptr<T>) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(&self, candidate_name: string_view, weight: f64) -> bool { false }

    /// The effective parameters, for the `start` event.
    #[inline(always)]
    pub unsafe fn params<U: Copy>(&self, ret: Ptr<JsonObject>) {
        ((*self.p().cast::<Ptr<SelectorVtable<T, U>>>()).params)(ret.raw(), self.p().raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PickRelatedClosure<T> {
    pub anchor: Ptr<usize>,
    pub candidates: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
    pub eligible: Ptr<function_2<*const T>>,
}

impl<T: Copy> PickRelatedClosure<T> {
    #[inline]
    pub unsafe fn call(&self, c: Ptr<T>) -> bool {
        (*self.anchor >= self.candidates.size() || c != *self.candidates.index(*self.anchor))
            && self.eligible.call_2::<_, bool>(c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorVtable<T, U = *mut T> {
    pub destroy: unsafe fn(*mut Selector<T>),
    pub delete: unsafe fn(*mut Selector<T>),
    pub name: unsafe fn(*const Selector<T>) -> string_view,
    pub initialize: unsafe fn(*mut Selector<T>, *const vector<Ptr<T>, allocator<Ptr<T>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut Selector<T>, *const vector<Ptr<T>, allocator<Ptr<T>>>, usize),
    pub pick: unsafe fn(
        *mut Selector<T>,
        *const vector<Ptr<T>, allocator<Ptr<T>>>,
        *mut Random,
        *const function_2<*const T>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut Selector<T>,
        *const vector<Ptr<T>, allocator<Ptr<T>>>,
        usize,
        *mut Random,
        *const function_2<*const T>,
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
        type_info: ptr::null(),
        slots: SelectorVtable::<Program, *const Program> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| rt::pure_virtual(),
            initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
            on_added: |p0, p1, p2| unsafe { (*p0).on_added(Ptr::new(p1), p2) },
            pick: |p0, p1, p2, p3| rt::pure_virtual(),
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                (*p0).pick_related::<*const Program>(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4))
            },
            on_outcome: |p0, p1, p2| unsafe { (*p0).on_outcome(Ptr::new(p1), Ptr::new(p2)) },
            wants_hit_edges: |p0| unsafe { (*p0).wants_hit_edges() },
            attach_seed_strategy: |p0, p1| unsafe { (*p0).attach_seed_strategy(Ptr::new(p1)) },
            on_crash_edges: |p0, p1| unsafe { (*p0).on_crash_edges(Ptr::new(p1)) },
            weight_of: |p0, p1| unsafe { (*p0).weight_of(Ptr::new(p1)) },
            set_weight: |p0, p1, p2| unsafe { (*p0).set_weight(p1, p2) },
            params: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static SELECTOR_FAKE_COMPONENT_VTABLE: rt::Const<(rt::VTable<SelectorVtable<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SelectorVtable::<FakeComponent, *mut FakeComponent> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| rt::pure_virtual(),
            initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
            on_added: |p0, p1, p2| unsafe { (*p0).on_added(Ptr::new(p1), p2) },
            pick: |p0, p1, p2, p3| rt::pure_virtual(),
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                (*p0).pick_related_fake_component(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4))
            },
            on_outcome: |p0, p1, p2| unsafe { (*p0).on_outcome(Ptr::new(p1), Ptr::new(p2)) },
            wants_hit_edges: |p0| unsafe { (*p0).wants_hit_edges() },
            attach_seed_strategy: |p0, p1| unsafe { (*p0).attach_seed_strategy(Ptr::new(p1)) },
            on_crash_edges: |p0, p1| unsafe { (*p0).on_crash_edges(Ptr::new(p1)) },
            weight_of: |p0, p1| unsafe { (*p0).weight_of(Ptr::new(p1)) },
            set_weight: |p0, p1, p2| unsafe { (*p0).set_weight(p1, p2) },
            params: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<SelectorVtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SelectorVtable::<Generator, *mut Generator> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| rt::pure_virtual(),
            initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
            on_added: |p0, p1, p2| unsafe { (*p0).on_added(Ptr::new(p1), p2) },
            pick: |p0, p1, p2, p3| rt::pure_virtual(),
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                (*p0).pick_related::<*mut Generator>(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4))
            },
            on_outcome: |p0, p1, p2| unsafe { (*p0).on_outcome(Ptr::new(p1), Ptr::new(p2)) },
            wants_hit_edges: |p0| unsafe { (*p0).wants_hit_edges() },
            attach_seed_strategy: |p0, p1| unsafe { (*p0).attach_seed_strategy(Ptr::new(p1)) },
            on_crash_edges: |p0, p1| unsafe { (*p0).on_crash_edges(Ptr::new(p1)) },
            weight_of: |p0, p1| unsafe { (*p0).weight_of(Ptr::new(p1)) },
            set_weight: |p0, p1, p2| unsafe { (*p0).set_weight(p1, p2) },
            params: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<SelectorVtable<Mutator>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectorVtable::<Mutator, *mut Mutator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| rt::pure_virtual(),
        initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
        on_added: |p0, p1, p2| unsafe { (*p0).on_added(Ptr::new(p1), p2) },
        pick: |p0, p1, p2, p3| rt::pure_virtual(),
        pick_related: |p0, p1, p2, p3, p4| unsafe {
            (*p0).pick_related::<*mut Mutator>(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4))
        },
        on_outcome: |p0, p1, p2| unsafe { (*p0).on_outcome(Ptr::new(p1), Ptr::new(p2)) },
        wants_hit_edges: |p0| unsafe { (*p0).wants_hit_edges() },
        attach_seed_strategy: |p0, p1| unsafe { (*p0).attach_seed_strategy(Ptr::new(p1)) },
        on_crash_edges: |p0, p1| unsafe { (*p0).on_crash_edges(Ptr::new(p1)) },
        weight_of: |p0, p1| unsafe { (*p0).weight_of(Ptr::new(p1)) },
        set_weight: |p0, p1, p2| unsafe { (*p0).set_weight(p1, p2) },
        params: |p0, p1| rt::pure_virtual(),
    },
},));

rt::forward!(Selector<Program> as Name: name(&self) -> string_view = Self::name_program);
rt::forward!(Selector<Generator> as Name: name(&self) -> string_view = Self::name);
rt::forward!(Selector<Mutator> as Name: name(&self) -> string_view = Self::name);

/// Name -> factory. One registry per candidate type; the built-in strategies
/// are registered by register_builtin_selectors<T>() (defined next to the
/// strategies: corpus.cc, mutators.cc, generators.cc).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry<T> {
    pub entries: map<string, SelectorRegistryEntry<T>, less<string>, allocator<pair<string, SelectorRegistryEntry<T>>>>,
    pub default: string,
    pub _of: PhantomData<T>,
}

impl<T: Copy> SelectorRegistry<T> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.entries.construct();
        self.m().default = string::new();
    }

    #[inline]
    pub unsafe fn register(&self, entry: Ptr<SelectorRegistryEntry<T>>)
    where
        unique_ptr_2<
            __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
            __tree_node_destructor<
                allocator<
                    __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
                >,
            >,
        >: rt::Destroy,
    {
        self.entries.emplace::<Ptr<string>, SelectorRegistryEntry<T>, _, __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>, allocator<__tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>>>(entry.name.p(), entry);
    }

    /// The strategy used when the configuration names none.
    #[inline]
    pub unsafe fn set_default(&self, name: string_view) {
        self.default
            .assign_move(Ptr::to(&mut rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0));
    }

    #[inline]
    pub unsafe fn default_name(&self) -> Ptr<string> { self.default.p() }

    /// Validates `config` (strategy name, parameter names and types) and
    /// builds the selector. On error returns nullptr and sets *error.
    pub unsafe fn create(
        &self,
        config: Ptr<SelectionConfig>,
        error: Ptr<string>,
    ) -> unique_ptr<Selector<T>, default_delete<Selector<T>>>
    where
        unique_ptr<Selector<T>, default_delete<Selector<T>>>: rt::Destroy,
    {
        let name: Ptr<string> = if config.strategy.empty() { self.default.p() } else { config.strategy.p() };
        let found = self.entries.find(name);
        if eq_tree_const_iterator(found, self.entries.end()) {
            {
                rt::object!(string, t = add_str_copy(c"unknown selection strategy '".p(), name));
                rt::object!(string, t_3 = add_string(t, c"' (known: ".p()));
                rt::object!(vector<string, allocator<string>>, t_4 = self.names());
                rt::object!(string, t_5 = join_names(t_4));
                rt::object!(string, t_2 = add_string_string(t_3, t_5));
                rt::object!(string, t_6 = add_string(t_2, c")".p()));
                error.assign_move(t_6);
            }
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if !validate_params(name.to_basic_string_view(), config.params.p(), found.arrow().second.params.p(), error) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let mut selector: unique_ptr<Selector<T>, default_delete<Selector<T>>> =
            rt::known(found.arrow().second.factory)(config.params.p().raw(), error.raw());
        let _selector = rt::guard(selector.p());
        if eq_unique_ptr(selector, Ptr::null()) && !error.empty() {
            rt::object!(string, t = add_str_copy(c"selection strategy '".p(), name));
            rt::object!(string, t_2 = add_string(t, c"': ".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_2, error));
            error.assign_move(t_3);
        }
        core::mem::forget(_selector);
        selector
    }

    pub unsafe fn names(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        ret.reserve(self.entries.size());
        let begin = self.entries.begin();
        let end = self.entries.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let name = parts.first.p();
            ret.push_back_copy_3(name);
            begin.inc();
        }
        core::mem::forget(_names);
    }

    /// Documentation of all strategies and their parameters.
    pub unsafe fn help(&self, ret: Ptr<string>, point_name: string_view) {
        {
            rt::scoped!(string, t = string::with_string_view(point_name, rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = add_str(c"  ".p(), t.p()));
            rt::object!(string, t_2 = add_string(t_3, c" (default: ".p()));
            rt::object!(string, t_4 = add_string_string_copy(t_2, self.default.p()));
            add_string(ret, t_4, c")\n".p());
        }
        let _out = rt::guard(ret);
        let begin = self.entries.begin();
        let end = self.entries.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let name = parts.first.p();
            let entry = parts.second.p();
            {
                rt::object!(string, t = add_str_copy(c"    ".p(), name));
                rt::object!(string, t_2 = add_string(t, c": ".p()));
                rt::object!(string, t_3 = add_string_string_copy(t_2, entry.doc.p()));
                rt::object!(string, t_4 = add_string(t_3, c"\n".p()));
                ret.add_assign(t_4);
            }
            for p in rt::each(entry.params.begin().__i, entry.params.end().__i) {
                rt::scoped!(string, t = string::with_string_view(p.name, rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = add_str(c"      ".p(), t.p()));
                rt::object!(string, t_3 = add_string(t_2, c" = ".p()));
                rt::scoped!(string, t_4 = string::with_string_view(p.default_value, rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_5 = add_string_string(t_3, t_4.p()));
                rt::object!(string, t_6 = add_string(t_5, c"  ".p()));
                rt::scoped!(string, t_7 = string::with_string_view(p.doc, rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_8 = add_string_string(t_6, t_7.p()));
                rt::object!(string, t_9 = add_string(t_8, c"\n".p()));
                ret.add_assign(t_9);
            }
            begin.inc();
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
    pub _of: PhantomData<T>,
}

impl<T: Copy> rt::Destroy for SelectorRegistryEntry<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectorRegistryEntry<T>) { SelectorRegistryEntry::<T>::destroy(&*this) }
}

impl<T: Copy> SelectorRegistryEntry<T> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: string::new_move(other.name.p()),
            doc: string::new_move(other.doc.p()),
            params: vector::new_move(other.params.p()),
            factory: other.factory,
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.params.destroy();
        self.doc.destroy();
        self.name.destroy();
    }
}

pub static INSTANCE_REGISTRY_PROGRAM: rt::Global<Ptr<SelectorRegistry<Program>>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_GENERATOR: rt::Global<Ptr<SelectorRegistry<Generator>>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_MUTATOR: rt::Global<Ptr<SelectorRegistry<Mutator>>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_MUTATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static INSTANCE_REGISTRY_GENERATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static INSTANCE_REGISTRY_PROGRAM_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl<T: Copy> NewWithZone<Ptr<SelectorRegistryEntry<T>>, false, (), (), (), false> for SelectorRegistryEntry<T> {
    #[inline(always)]
    unsafe fn new(other: Ptr<SelectorRegistryEntry<T>>) -> Self { SelectorRegistryEntry::<T>::new_move(other) }
}

impl SelectorRegistry<Program> {
    // --- template definitions ---------------------------------------------------

    pub unsafe fn instance() -> Ptr<Self> {
        if INSTANCE_REGISTRY_PROGRAM_GUARD.begin() {
            let r = rt::operator_new(size_of::<Self>()).cast::<Self>();
            *r.m() = rt::zeroed!(Self);
            r.construct();
            register_builtin_selectors(r);
            *INSTANCE_REGISTRY_PROGRAM.p().m() = r;
            INSTANCE_REGISTRY_PROGRAM_GUARD.end();
        }
        *INSTANCE_REGISTRY_PROGRAM.p()
    }
}

impl SelectorRegistry<Generator> {
    pub unsafe fn instance() -> Ptr<Self> {
        if INSTANCE_REGISTRY_GENERATOR_GUARD.begin() {
            let r = rt::operator_new(size_of::<Self>()).cast::<Self>();
            *r.m() = rt::zeroed!(Self);
            r.construct();
            generators::register_builtin_selectors(r);
            *INSTANCE_REGISTRY_GENERATOR.p().m() = r;
            INSTANCE_REGISTRY_GENERATOR_GUARD.end();
        }
        *INSTANCE_REGISTRY_GENERATOR.p()
    }
}

impl SelectorRegistry<Mutator> {
    pub unsafe fn instance() -> Ptr<Self> {
        if INSTANCE_REGISTRY_MUTATOR_GUARD.begin() {
            let r = rt::operator_new(size_of::<Self>()).cast::<Self>();
            *r.m() = rt::zeroed!(Self);
            r.construct();
            mutators::register_builtin_selectors(r);
            *INSTANCE_REGISTRY_MUTATOR.p().m() = r;
            INSTANCE_REGISTRY_MUTATOR_GUARD.end();
        }
        *INSTANCE_REGISTRY_MUTATOR.p()
    }
}

pub unsafe fn type_name(type_: ParamSpecType) -> Ptr<i8> {
    match type_ {
        ParamSpecType::Number => c"number".p(),
        ParamSpecType::Bool => c"bool".p(),
        ParamSpecType::String => c"string".p(),
        ParamSpecType::Object => c"object".p(),
    }
}

pub unsafe fn has_type(value: Ptr<JsonValue>, type_: ParamSpecType) -> bool {
    match type_ {
        ParamSpecType::Number => value.is_number(),
        ParamSpecType::Bool => value.is_bool(),
        ParamSpecType::String => value.is_string(),
        ParamSpecType::Object => value.is_object(),
    }
}

// --- shared helpers for strategies and registries (selection.cc) --------

/// Checks that `params` is an object whose keys are all declared in `specs`
/// with the declared types. Returns false with a message naming the offender.
pub unsafe fn validate_params(
    strategy: string_view,
    params: Ptr<JsonValue>,
    specs: Ptr<vector<ParamSpec, allocator<ParamSpec>>>,
    error: Ptr<string>,
) -> bool {
    if (*params).is_null() {
        return true;
    }
    let mut prefix = rt::room!(string);
    {
        rt::scoped!(string, t = string::with_string_view(strategy, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_str(c"selection strategy '".p(), t.p()));
        add_string(prefix.p(), t_2, c"': ".p());
    }
    let _prefix = rt::guard(prefix.p());
    if !params.is_object() {
        {
            rt::object!(string, t = add_string_copy(prefix.p(), c"\"params\" must be an object".p()));
            error.assign_move(t);
        }
        return false;
    }
    let range = params.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let key = parts.first.p();
        let value = parts.second.p();
        let mut spec_: Ptr<ParamSpec> = Ptr::null();
        for s in rt::each(specs.begin().__i, specs.end().__i) {
            if eq(s.name, key.to_basic_string_view()) {
                spec_ = s;
                break;
            }
        }
        if spec_.is_null() {
            rt::scoped!(vector<string, allocator<string>>, known = vector::<string, allocator<string>>::new());
            known.reserve(specs.size());
            for s in rt::each(specs.begin().__i, specs.end().__i) {
                known.emplace_back_with_arg_3::<Ptr<string_view>, _>(s.name.p());
            }
            error.assign_str_str_2(prefix.p());
            error.add_assign_2(c"unknown parameter '".p());
            error.add_assign(key);
            error.add_assign_i8(39);
            if known.empty() {
                error.add_assign_2(c" (it takes no parameters)".p());
            } else {
                error.add_assign_2(c" (known: ".p());
                {
                    rt::object!(string, t = join_names(known.p()));
                    error.add_assign(t);
                }
                error.add_assign_i8(b')' as i8);
            }
            return false;
        }
        if !has_type(value, spec_.type_) {
            error.assign_str_str_2(prefix.p());
            error.add_assign_2(c"parameter '".p());
            error.add_assign(key);
            error.add_assign_2(c"' must be a ".p());
            error.add_assign_2(type_name(spec_.type_));
            return false;
        }
        begin.inc();
    }
    true
}

/// Reads params.weights ({"Name": number, ...}) into `out`. Returns false with
/// a message for a non-object or a non-numeric weight. Names are checked
/// later against the candidates (Initialize).
pub unsafe fn read_weight_overrides(params: Ptr<JsonValue>, out: Ptr<VectorStringPairF64>, error: Ptr<string>) -> bool {
    out.clear_2();
    if (*params).is_null() || !params.has(string_view::of(c"weights")) {
        return true;
    }
    let weights = params.get(string_view::of(c"weights"));
    if !weights.is_object() {
        error.assign_str_2(c"\"weights\" must be an object of {\"Name\": number}".p());
        return false;
    }
    let range = weights.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let name = parts.first.p();
        let value = parts.second.p();
        if !value.is_number() || value.as_number() < 0.0 {
            {
                rt::object!(string, t = add_str_copy(c"weight of '".p(), name));
                rt::object!(string, t_2 = add_string(t, c"' must be a non-negative number".p()));
                error.assign_move(t_2);
            }
            return false;
        }
        out.emplace_back_with_2_args::<Ptr<string>, f64, _, Ptr<f64>>(name, Ptr::to(&mut value.as_number()));
        begin.inc();
    }
    true
}

pub unsafe fn join_names(ret: Ptr<string>, names: Ptr<vector<string, allocator<string>>>) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    for n in rt::each(names.begin().__i, names.end().__i) {
        if !ret.empty() {
            ret.add_assign_2(c", ".p());
        }
        ret.add_assign(n);
    }
    core::mem::forget(_out);
}
