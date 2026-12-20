// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/selection.cc, experimental/redline/core/selection.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::{ConstructCopy, JsonValue};
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::core_::adaptive_selector::AdaptiveSelectorVtable;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::corpus::corpus::RegisterBuiltinSelectors;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::functional::{function_3, less};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{__map_const_iterator, eq_tree_const_iterator, map, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr, unique_ptr_2};
use crate::lib::string::{
    CharTraitsI8, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string,
};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tree::{__tree_const_iterator, __tree_node, __tree_node_destructor};
use crate::lib::utility::{PairStringBasicStringJsonValue, pair};
use crate::lib::vector::{
    VectorFakeComponent, VectorGeneratorPtrAllocator, VectorMutatorPtrAllocator, VectorParamSpec, VectorProgram,
    VectorStringAllocator, VectorStringPairAllocatorF64, VectorStringPairAllocatorJsonValue, VectorU32Allocator,
    vector,
};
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
    pub strategy: basic_string<i8>,
    /// object; null when not given
    pub params: JsonValue,
}

impl SelectionConfig {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).strategy);
        JsonValue::construct(&raw mut (*this).params);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).strategy, &raw const (*p1).strategy);
        JsonValue::construct_copy(&raw mut (*this).params, &raw const (*p1).params);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).strategy, &raw mut (*p1).strategy);
        JsonValue::construct_move(&raw mut (*this).params, &raw mut (*p1).params);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).strategy, &raw mut (*p1).strategy);
        JsonValue::assign_move(&raw mut (*this).params, &raw mut (*p1).params);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JsonValue::destroy(&raw mut (*this).params);
        <basic_string<i8>>::destroy(&raw mut (*this).strategy);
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
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub type_: ParamSpecType,
    /// as JSON text, for the documentation
    pub default_value: basic_string_view<i8, CharTraitsI8>,
    pub doc: basic_string_view<i8, CharTraitsI8>,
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
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const SELECTOR_PROGRAM_VTABLE.0.0.slots as *const rt::Table, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Called once before the first pick with the candidates known at that
    /// time (the corpus may still be empty); strategies validate the
    /// parameters that refer to candidates here (e.g. weight names).
    #[inline]
    pub unsafe fn initialize(this: *mut Self, candidates: *const VectorProgram, error: *mut basic_string<i8>) -> bool {
        true
    }

    /// A candidate was appended (corpus growth).
    #[inline]
    pub unsafe fn on_added(this: *mut Self, candidates: *const VectorProgram, index: usize) {}

    /// Picks a candidate to go with `anchor` (the splice partner); an anchor
    /// past the end means "exclude nothing". The default picks like pick()
    /// but never `anchor`.
    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const VectorProgram,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const Program>,
    ) -> usize {
        rt::temp!(t, function_3<*const Program>);
        ((**(this as *const *const Selector_2<Program, *const Program>)).pick)(this, candidates, rng, {
            <function_3<*const Program>>::construct_2::<PickRelatedClosure<Program, *const Program>>(
                t.p(),
                PickRelatedClosure::<Program, *const Program> { anchor: &raw mut anchor, candidates, eligible },
            );
            t.live()
        })
    }

    /// Feedback for the strategy; the default strategies ignore it.
    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *const Program, outcome: *const SelectionOutcome) {}

    /// Corpus strategies only: true if the strategy needs every edge a new
    /// program reaches deterministically (Program::hit_edges), which costs one
    /// extra execution per corpus addition.
    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    /// Corpus strategies only: called on the partner strategy with the seed
    /// strategy, so that the two can share state (e.g. seed ages).
    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    /// Corpus strategies only: the edges of a crash that reproduces. Treating
    /// them as already covered steers seeds away from the same crash.
    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {}

    /// Static weights, for strategies that have them (the stats tables and
    /// the --mutator-weights/--generator-weights shorthands use these).
    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Program) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        false
    }
}

impl Selector<FakeComponent> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const SELECTOR_FAKE_COMPONENT_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorFakeComponent,
        error: *mut basic_string<i8>,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn on_added(this: *mut Self, candidates: *const VectorFakeComponent, index: usize) {}

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const VectorFakeComponent,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const FakeComponent>,
    ) -> usize {
        rt::temp!(t, function_3<*const FakeComponent>);
        AdaptiveSelectorVtable::<FakeComponent>::pick(
            this as *mut AdaptiveSelectorVtable<FakeComponent>,
            candidates,
            rng,
            {
                <function_3<*const FakeComponent>>::construct_2::<PickRelatedClosure<FakeComponent>>(
                    t.p(),
                    PickRelatedClosure::<FakeComponent, *mut FakeComponent> {
                        anchor: &raw mut anchor,
                        candidates,
                        eligible,
                    },
                );
                t.live()
            },
        )
    }

    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *mut FakeComponent, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {}

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const FakeComponent) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        false
    }
}

impl Selector<Generator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const SELECTOR_GENERATOR_VTABLE.0.0.slots as *const rt::Table, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorGeneratorPtrAllocator,
        error: *mut basic_string<i8>,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn on_added(this: *mut Self, candidates: *const VectorGeneratorPtrAllocator, index: usize) {}

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const VectorGeneratorPtrAllocator,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const Generator>,
    ) -> usize {
        rt::temp!(t, function_3<*const Generator>);
        ((**(this as *const *const Selector_2<Generator>)).pick)(this, candidates, rng, {
            <function_3<*const Generator>>::construct_2::<PickRelatedClosure<Generator>>(
                t.p(),
                PickRelatedClosure::<Generator, *mut Generator> { anchor: &raw mut anchor, candidates, eligible },
            );
            t.live()
        })
    }

    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *mut Generator, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {}

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Generator) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        false
    }
}

impl Selector<Mutator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const SELECTOR_MUTATOR_VTABLE.0.0.slots as *const rt::Table, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorMutatorPtrAllocator,
        error: *mut basic_string<i8>,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn on_added(this: *mut Self, candidates: *const VectorMutatorPtrAllocator, index: usize) {}

    #[inline]
    pub unsafe fn pick_related(
        this: *mut Self,
        candidates: *const VectorMutatorPtrAllocator,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const function_3<*const Mutator>,
    ) -> usize {
        rt::temp!(t, function_3<*const Mutator>);
        ((**(this as *const *const Selector_2<Mutator>)).pick)(this, candidates, rng, {
            <function_3<*const Mutator>>::construct_2::<PickRelatedClosure<Mutator>>(
                t.p(),
                PickRelatedClosure::<Mutator, *mut Mutator> { anchor: &raw mut anchor, candidates, eligible },
            );
            t.live()
        })
    }

    #[inline]
    pub unsafe fn on_outcome(this: *mut Self, picked: *mut Mutator, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn wants_hit_edges(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn attach_seed_strategy(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn on_crash_edges(this: *mut Self, edges: *const VectorU32Allocator) {}

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Mutator) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn set_weight(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        false
    }
}

pub const NO_CHOICE: usize = usize::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PickRelatedClosure<T, U = *mut T> {
    pub anchor: *mut usize,
    pub candidates: *const vector<U, allocator<U>>,
    pub eligible: *const function_3<*const T>,
}

impl PickRelatedClosure<Program, *const Program> {
    #[inline]
    pub unsafe fn call_program(this: *const Self, c: *const Program) -> bool {
        (*(*this).anchor >= VectorProgram::size((*this).candidates)
            || c != *VectorProgram::index_const((*this).candidates, *(*this).anchor))
            && <function_3<*const Program>>::call((*this).eligible, c)
    }
}

impl<T: Copy> PickRelatedClosure<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const T) -> bool {
        (*(*this).anchor >= vector::<*mut T, allocator<*mut T>>::size((*this).candidates)
            || c != *vector::<*mut T, allocator<*mut T>>::index_const((*this).candidates, *(*this).anchor) as *const T)
            && <function_3<*const T>>::call((*this).eligible, c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_2<T, U = *mut T> {
    pub destroy: unsafe fn(*mut Selector<T>),
    pub delete: unsafe fn(*mut Selector<T>),
    pub name: unsafe fn(*const Selector<T>) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(*mut Selector<T>, *const vector<U, allocator<U>>, *mut basic_string<i8>) -> bool,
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
    pub on_crash_edges: unsafe fn(*mut Selector<T>, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const Selector<T>, *const T) -> f64,
    pub set_weight: unsafe fn(*mut Selector<T>, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const Selector<T>),
}

pub static SELECTOR_PROGRAM_VTABLE: rt::Const<(rt::VTable<Selector_2<Program, *const Program>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_2::<Program, *const Program> {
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

pub static SELECTOR_FAKE_COMPONENT_VTABLE: rt::Const<(rt::VTable<Selector_2<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_2::<FakeComponent, *mut FakeComponent> {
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

pub static SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<Selector_2<Generator>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Selector_2::<Generator, *mut Generator> {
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

pub static SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<Selector_2<Mutator>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Selector_2::<Mutator, *mut Mutator> {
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

impl Call<*const Program, bool, 0, (), 0> for PickRelatedClosure<Program, *const Program> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: *const Program) -> bool {
        PickRelatedClosure::<Program, *const Program>::call_program(this, c)
    }
}

impl<T: Copy> Call<*const T, bool, 0, (), 0> for PickRelatedClosure<T> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: *const T) -> bool { <PickRelatedClosure<T>>::call(this, c) }
}

/// Name -> factory. One registry per candidate type; the built-in strategies
/// are registered by RegisterBuiltinSelectors<T>() (defined next to the
/// strategies: corpus.cc, mutators.cc, generators.cc).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry<T> {
    pub entries: map<
        basic_string<i8>,
        SelectorRegistryEntry<T>,
        less<basic_string<i8>>,
        allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
    >,
    pub default: basic_string<i8>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> SelectorRegistry<T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        map::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
        >::construct(&raw mut (*this).entries);
        <basic_string<i8>>::construct(&raw mut (*this).default);
    }

    #[inline]
    pub unsafe fn register(this: *mut Self, entry: *mut SelectorRegistryEntry<T>)
    where
        unique_ptr_2<
            __tree_node<
                __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                pair<basic_string<i8>, SelectorRegistryEntry<T>>,
            >,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                        pair<basic_string<i8>, SelectorRegistryEntry<T>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        map::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
        >::emplace::<
            *mut basic_string<i8>,
            *mut SelectorRegistryEntry<T>,
            __tree_node<
                __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                pair<basic_string<i8>, SelectorRegistryEntry<T>>,
            >,
            *mut basic_string<i8>,
            SelectorRegistryEntry<T>,
            (),
            (),
            unique_ptr_2<
                __tree_node<
                    __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                    pair<basic_string<i8>, SelectorRegistryEntry<T>>,
                >,
                __tree_node_destructor<
                    allocator<
                        __tree_node<
                            __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                            pair<basic_string<i8>, SelectorRegistryEntry<T>>,
                        >,
                    >,
                >,
            >,
        >(&raw mut (*this).entries, &raw mut (*entry).name, entry);
    }

    /// The strategy used when the configuration names none.
    #[inline]
    pub unsafe fn set_default(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), name, rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::assign_move(&raw mut (*this).default, t.live());
        }
    }

    #[inline]
    pub unsafe fn default_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).default }

    /// Validates `config` (strategy name, parameter names and types) and
    /// builds the selector. On error returns nullptr and sets *error.
    pub unsafe fn create(
        this: *const Self,
        config: *const SelectionConfig,
        error: *mut basic_string<i8>,
    ) -> unique_ptr<Selector<T>, default_delete<Selector<T>>>
    where
        unique_ptr<Selector<T>, default_delete<Selector<T>>>: rt::Destroy,
    {
        let name: *const basic_string<i8> = if <basic_string<i8>>::empty(&raw const (*config).strategy) {
            &raw const (*this).default
        } else {
            &raw const (*config).strategy
        };
        let found = map::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
        >::find_const(&raw const (*this).entries, name);
        if eq_tree_const_iterator::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            __tree_node<
                __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                pair<basic_string<i8>, SelectorRegistryEntry<T>>,
            >,
        >(
            found,
            map::<
                basic_string<i8>,
                SelectorRegistryEntry<T>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
            >::end_const(&raw const (*this).entries),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, VectorStringAllocator);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                add_move_str(
                    t_6.p(),
                    {
                        add_move_move(
                            t_2.p(),
                            {
                                add_move_str(
                                    t_3.p(),
                                    {
                                        add_str(t.p(), c"unknown selection strategy '".as_ptr(), name);
                                        t.live()
                                    },
                                    c"' (known: ".as_ptr(),
                                );
                                t_3.live()
                            },
                            {
                                join_names(t_5.p(), {
                                    Self::names(t_4.p(), this);
                                    t_4.live()
                                });
                                t_5.live()
                            },
                        );
                        t_2.live()
                    },
                    c")".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_6.live());
            }
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if !validate_params(
            <basic_string<i8>>::to_string_view(name),
            &raw const (*config).params,
            &raw const (*__map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                        pair<basic_string<i8>, SelectorRegistryEntry<T>>,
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
                        __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                        *mut __tree_node<
                            __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                            pair<basic_string<i8>, SelectorRegistryEntry<T>>,
                        >,
                    >,
                >::arrow(&raw const found))
                .second
                .factory,
            )(&raw const (*config).params, error);
        let _selector = rt::guard(&raw mut selector);
        if eq_unique_ptr::<Selector<T>, default_delete<Selector<T>>>(selector, std::ptr::null_mut::<rt::c_void>())
            && !<basic_string<i8>>::empty(error)
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move(
                    t_3.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"selection strategy '".as_ptr(), name);
                                t.live()
                            },
                            c"': ".as_ptr(),
                        );
                        t_2.live()
                    },
                    error,
                );
                <basic_string<i8>>::assign_move(error, t_3.live());
            }
        }
        core::mem::forget(_selector);
        selector
    }

    pub unsafe fn names(ret: *mut VectorStringAllocator, this: *const Self) {
        *ret = VectorStringAllocator::new();
        let _names = rt::guard(ret);
        VectorStringAllocator::reserve(
            ret,
            map::<
                basic_string<i8>,
                SelectorRegistryEntry<T>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
            >::size(&raw const (*this).entries),
        );
        let mut begin = map::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
        >::begin_const(&raw const (*this).entries);
        let end = map::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
        >::end_const(&raw const (*this).entries);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            __tree_node<
                __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                pair<basic_string<i8>, SelectorRegistryEntry<T>>,
            >,
        >(begin, end)
        {
            let parts = __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                        pair<basic_string<i8>, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::deref(&raw const begin);
            let name = &raw const (*parts).first;
            VectorStringAllocator::push_back_string_basic_string_2(ret, name);
            __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                        pair<basic_string<i8>, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::inc(&raw mut begin);
        }
        core::mem::forget(_names);
    }

    /// Documentation of all strategies and their parameters.
    pub unsafe fn help(ret: *mut basic_string<i8>, this: *const Self, point_name: basic_string_view<i8, CharTraitsI8>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move(
                t_4.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str_move(t_3.p(), c"  ".as_ptr(), {
                                <basic_string<i8>>::construct_with_t(t.p(), point_name, rt::zeroed!(allocator<i8>));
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
            add_move_str(ret, t_4.live(), c")\n".as_ptr());
        }
        let _out = rt::guard(ret);
        let mut begin = map::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
        >::begin_const(&raw const (*this).entries);
        let end = map::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistryEntry<T>>>,
        >::end_const(&raw const (*this).entries);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            SelectorRegistryEntry<T>,
            __tree_node<
                __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                pair<basic_string<i8>, SelectorRegistryEntry<T>>,
            >,
        >(begin, end)
        {
            let parts = __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                        pair<basic_string<i8>, SelectorRegistryEntry<T>>,
                    >,
                >,
            >::deref(&raw const begin);
            let name = &raw const (*parts).first;
            let entry = &raw const (*parts).second;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                add_move_str(
                    t_4.p(),
                    {
                        add_move(
                            t_3.p(),
                            {
                                add_move_str(
                                    t_2.p(),
                                    {
                                        add_str(t.p(), c"    ".as_ptr(), name);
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
                <basic_string<i8>>::add_assign(ret, t_4.live());
            }
            for p in rt::each(
                VectorParamSpec::begin_const(&raw const (*entry).params).__i,
                VectorParamSpec::end_const(&raw const (*entry).params).__i,
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    add_move_str(
                        t_9.p(),
                        {
                            add_move_move(
                                t_8.p(),
                                {
                                    add_move_str(
                                        t_6.p(),
                                        {
                                            add_move_move(
                                                t_5.p(),
                                                {
                                                    add_move_str(
                                                        t_3.p(),
                                                        {
                                                            add_str_move(t_2.p(), c"      ".as_ptr(), {
                                                                <basic_string<i8>>::construct_with_t(
                                                                    t.p(),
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
                                                    <basic_string<i8>>::construct_with_t(
                                                        t_4.p(),
                                                        (*p).default_value,
                                                        rt::zeroed!(allocator<i8>),
                                                    );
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
                                    <basic_string<i8>>::construct_with_t(t_7.p(), (*p).doc, rt::zeroed!(allocator<i8>));
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                        c"\n".as_ptr(),
                    );
                    <basic_string<i8>>::add_assign(ret, t_9.live());
                }
            }
            __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                    *mut __tree_node<
                        __value_type<basic_string<i8>, SelectorRegistryEntry<T>>,
                        pair<basic_string<i8>, SelectorRegistryEntry<T>>,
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
    pub name: basic_string<i8>,
    pub doc: basic_string<i8>,
    pub params: VectorParamSpec,
    pub factory: Option<
        unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr<Selector<T>, default_delete<Selector<T>>>,
    >,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for SelectorRegistryEntry<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectorRegistryEntry<T>) { SelectorRegistryEntry::<T>::destroy(this) }
}

impl<T: Copy> SelectorRegistryEntry<T> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::construct_move(&raw mut (*this).doc, &raw mut (*p1).doc);
        (*this).params = VectorParamSpec::new_move(&raw mut (*p1).params);
        (*this).factory = (*p1).factory;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorParamSpec::destroy(&raw mut (*this).params);
        <basic_string<i8>>::destroy(&raw mut (*this).doc);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub static INSTANCE_REGISTRY_PROGRAM: rt::Global<*mut SelectorRegistry<Program>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_GENERATOR: rt::Global<*mut SelectorRegistry<Generator>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_MUTATOR: rt::Global<*mut SelectorRegistry<Mutator>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_MUTATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static INSTANCE_REGISTRY_GENERATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static INSTANCE_REGISTRY_PROGRAM_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl<T: Copy> ConstructCopy<*mut SelectorRegistryEntry<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for SelectorRegistryEntry<T>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { SelectorRegistryEntry::<T>::construct_move(this, p1) }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for SelectorRegistryEntry<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SelectorRegistryEntry::<T>::destroy(this) }
}

impl SelectorRegistry<Program> {
    // --- template definitions ---------------------------------------------------

    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_REGISTRY_PROGRAM_GUARD.begin() {
            *INSTANCE_REGISTRY_PROGRAM.p() = InstanceClosure::<Program>::call(&InstanceClosure::<Program> {
                _empty: 0,
                _of: std::marker::PhantomData,
            });
            INSTANCE_REGISTRY_PROGRAM_GUARD.end();
        }
        *INSTANCE_REGISTRY_PROGRAM.p()
    }
}

impl SelectorRegistry<Generator> {
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_REGISTRY_GENERATOR_GUARD.begin() {
            *INSTANCE_REGISTRY_GENERATOR.p() = InstanceClosure::<Generator>::call(&InstanceClosure::<Generator> {
                _empty: 0,
                _of: std::marker::PhantomData,
            });
            INSTANCE_REGISTRY_GENERATOR_GUARD.end();
        }
        *INSTANCE_REGISTRY_GENERATOR.p()
    }
}

impl SelectorRegistry<Mutator> {
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_REGISTRY_MUTATOR_GUARD.begin() {
            *INSTANCE_REGISTRY_MUTATOR.p() = InstanceClosure::<Mutator>::call(&InstanceClosure::<Mutator> {
                _empty: 0,
                _of: std::marker::PhantomData,
            });
            INSTANCE_REGISTRY_MUTATOR_GUARD.end();
        }
        *INSTANCE_REGISTRY_MUTATOR.p()
    }
}

impl<T: Copy> InstanceClosure<T> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut SelectorRegistry<T>
    where
        *mut SelectorRegistry<T>: RegisterBuiltinSelectors,
    {
        let r = rt::operator_new(size_of::<SelectorRegistry<T>>()) as *mut SelectorRegistry<T>;
        *r = rt::zeroed::<SelectorRegistry<T>>();
        SelectorRegistry::<T>::construct(r);
        <*mut SelectorRegistry<T> as RegisterBuiltinSelectors>::register_builtin_selectors(r);
        r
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
    strategy: basic_string_view<i8, CharTraitsI8>,
    params: *const JsonValue,
    specs: *const VectorParamSpec,
    error: *mut basic_string<i8>,
) -> bool {
    if JsonValue::is_null(params) {
        return true;
    }
    let mut prefix = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_str_move(t_2.p(), c"selection strategy '".as_ptr(), {
            <basic_string<i8>>::construct_with_t(t.p(), strategy, rt::zeroed!(allocator<i8>));
            t.live()
        });
        add_move_str(&raw mut prefix, t_2.live(), c"': ".as_ptr());
    }
    let _prefix = rt::guard(&raw mut prefix);
    if !JsonValue::is_object(params) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), &raw const prefix, c"\"params\" must be an object".as_ptr());
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    let range = JsonValue::as_object(params);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        let value = &raw const (*parts).second;
        let mut spec_: *const ParamSpec = std::ptr::null::<ParamSpec>();
        for s in rt::each(VectorParamSpec::begin_const(specs).__i, VectorParamSpec::end_const(specs).__i) {
            if eq((*s).name, <basic_string<i8>>::to_string_view(key)) {
                spec_ = s;
                break;
            }
        }
        if spec_.is_null() {
            rt::scoped!(VectorStringAllocator, known = VectorStringAllocator::new());
            VectorStringAllocator::reserve(&raw mut known, VectorParamSpec::size(specs));
            for s in rt::each(VectorParamSpec::begin_const(specs).__i, VectorParamSpec::end_const(specs).__i) {
                VectorStringAllocator::emplace_back_string_view(&raw mut known, &raw const (*s).name);
            }
            <basic_string<i8>>::assign_str_str_2(error, &raw const prefix);
            <basic_string<i8>>::add_assign_2(error, c"unknown parameter '".as_ptr());
            <basic_string<i8>>::add_assign(error, key);
            <basic_string<i8>>::add_assign_i8(error, 39);
            if VectorStringAllocator::empty(&raw const known) {
                <basic_string<i8>>::add_assign_2(error, c" (it takes no parameters)".as_ptr());
            } else {
                <basic_string<i8>>::add_assign_2(error, c" (known: ".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
                    join_names(t.p(), &raw const known);
                    <basic_string<i8>>::add_assign(error, t.live());
                }
                <basic_string<i8>>::add_assign_i8(error, b')' as i8);
            }
            return false;
        }
        if !has_type(value, (*spec_).type_) {
            <basic_string<i8>>::assign_str_str_2(error, &raw const prefix);
            <basic_string<i8>>::add_assign_2(error, c"parameter '".as_ptr());
            <basic_string<i8>>::add_assign(error, key);
            <basic_string<i8>>::add_assign_2(error, c"' must be a ".as_ptr());
            <basic_string<i8>>::add_assign_2(error, type_name((*spec_).type_));
            return false;
        }
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    true
}

/// Reads params.weights ({"Name": number, ...}) into `out`. Returns false with
/// a message for a non-object or a non-numeric weight. Names are checked
/// later against the candidates (Initialize).
pub unsafe fn read_weight_overrides(
    params: *const JsonValue,
    out: *mut VectorStringPairAllocatorF64,
    error: *mut basic_string<i8>,
) -> bool {
    VectorStringPairAllocatorF64::clear_5(out);
    if JsonValue::is_null(params)
        || !JsonValue::has(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"weights".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        )
    {
        return true;
    }
    let weights = JsonValue::get(
        params,
        basic_string_view::<i8, CharTraitsI8> { __data: c"weights".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    );
    if !JsonValue::is_object(weights) {
        <basic_string<i8>>::assign_str_2(error, c"\"weights\" must be an object of {\"Name\": number}".as_ptr());
        return false;
    }
    let range = JsonValue::as_object(weights);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let name = &raw const (*parts).first;
        let value = &raw const (*parts).second;
        if !JsonValue::is_number(value) || JsonValue::as_number(value) < 0.0 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"weight of '".as_ptr(), name);
                        t.live()
                    },
                    c"' must be a non-negative number".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        VectorStringPairAllocatorF64::emplace_back::<*const basic_string<i8>, *mut f64, *const basic_string<i8>, f64>(
            out,
            name,
            &mut JsonValue::as_number(value),
        );
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    true
}

pub unsafe fn join_names(ret: *mut basic_string<i8>, names: *const VectorStringAllocator) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    for n in rt::each(VectorStringAllocator::begin_const(names).__i, VectorStringAllocator::end_const(names).__i) {
        if !<basic_string<i8>>::empty(ret) {
            <basic_string<i8>>::add_assign_2(ret, c", ".as_ptr());
        }
        <basic_string<i8>>::add_assign(ret, n);
    }
    core::mem::forget(_out);
}
