// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutator.h

use crate::experimental::redline::core_::adaptive_selector::Weight;
use crate::experimental::redline::core_::builder::Builder;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::selection::Selector;
use crate::experimental::redline::generators::generator::GeneratorSet;
use crate::experimental::redline::mutators::explore::ExploreProbe;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{Delete, ProgramPtr, UniquePtrMutatorSelector, allocator};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorMutator, vector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutationContext {
    /// The program being mutated (its tree is NOT the one in the Builder; the
    /// Builder works on a copy). May be null for ad-hoc trees.
    pub parent: ProgramPtr,
    /// A second program for splicing/combining; null if none available.
    pub partner: ProgramPtr,
    pub env: *const Environment,
    pub generators: *const GeneratorSet,
    /// Out: a short human-readable description of what was changed.
    pub detail: string,
    /// Out, for runtime-assisted mutators: the probes they inserted. The
    /// worker executes the instrumented program and completes the mutation
    /// from the target's answers (see mutators/explore.h).
    pub probes: vector<ExploreProbe, allocator<ExploreProbe>>,
}

impl rt::Destroy for MutationContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutationContext) { MutationContext::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutator {
    pub base: Component,
    pub description: string_view,
    pub weight: f64,
    pub needs_partner: bool,
    pub max_simultaneous: i32,
}

impl Mutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Component::destroy(this as *mut Component); }
}

rt::forward!(Mutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Mutator {
    /// `max_simultaneous` is the largest number of sub-mutations one
    /// application may perform (Fuzzilli's maxSimultaneousMutations: 7 for
    /// instruction-level mutators, 3 for code generation, 1 for everything
    /// else); the engine draws the actual number uniformly from 1..max.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut string,
        description: string_view,
        weight: f64,
        needs_partner: bool,
        max_simultaneous: i32,
    ) {
        Component::construct(this as *mut Component, &mut rt::scoped(string::new_move(name)).0);
        (*this).base.vptr = rt::table!(MUTATOR_VTABLE);
        (*this).description = description;
        (*this).weight = weight;
        (*this).needs_partner = needs_partner;
        (*this).max_simultaneous = max_simultaneous;
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> string_view { (*this).description }

    #[inline]
    pub unsafe fn weight(this: *const Self) -> f64 { (*this).weight }

    #[inline]
    pub unsafe fn needs_partner(this: *const Self) -> bool { (*this).needs_partner }

    #[inline]
    pub unsafe fn max_simultaneous(this: *const Self) -> i32 { (*this).max_simultaneous }

    /// Mutates the Builder's tree in place. Returns false if the mutator could
    /// not find anything to do (the tree is then unchanged).
    #[inline(always)]
    pub unsafe fn mutate(this: *mut Self, builder: *mut Builder, ctx: *mut MutationContext) -> bool {
        ((**(this as *const *const MutatorVtable)).mutate)(this, builder, ctx)
    }

    #[inline(always)]
    pub unsafe fn dyn_runtime_assisted(this: *const Self) -> bool {
        ((**(this as *const *const MutatorVtable)).runtime_assisted)(this)
    }

    /// True if Mutate() only instruments the program and the worker must run
    /// it and apply the target's answers to obtain the real mutation.
    #[inline]
    pub unsafe fn runtime_assisted(this: *const Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_set_insert_counts(this: *mut Self, min_count: i32, extra_count: i32) -> bool {
        ((**(this as *const *const MutatorVtable)).set_insert_counts)(this, min_count, extra_count)
    }

    /// For mutators that insert generated code: how many generator outputs
    /// one application inserts (min_count plus 0..extra_count). Others
    /// return false.
    #[inline]
    pub unsafe fn set_insert_counts(this: *mut Self, min_count: i32, extra_count: i32) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorVtable {
    pub destroy: unsafe fn(*mut Mutator),
    pub delete: unsafe fn(*mut Mutator),
    pub description: unsafe fn(*const Mutator) -> string_view,
    pub mutate: unsafe fn(*mut Mutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const Mutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut Mutator, i32, i32) -> bool,
}

pub static MUTATOR_VTABLE: rt::Const<(rt::VTable<MutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MutatorVtable {
        destroy: Mutator::destroy,
        delete: |p0| unsafe {
            Mutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: Mutator::description,
        mutate: |p0, p1, p2| rt::pure_virtual(),
        runtime_assisted: Mutator::runtime_assisted,
        set_insert_counts: Mutator::set_insert_counts,
    },
},));

rt::forward!(Mutator as Weight: weight(this: *const Self) -> f64 = Self::weight);

/// All mutators, and the strategy that picks among them (core/selection.h).
/// CreateDefault() installs the built-in mutators with the default `weighted`
/// strategy; a fuzzing session replaces the strategy with the configured one
/// through set_selector().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSet {
    pub mutators: VectorMutator,
    pub candidates: vector<*mut Mutator, allocator<*mut Mutator>>,
    pub selector: UniquePtrMutatorSelector,
}

impl MutatorSet {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            mutators: VectorMutator::new(),
            candidates: vector::<*mut Mutator, allocator<*mut Mutator>>::new(),
            selector: UniquePtrMutatorSelector::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrMutatorSelector::destroy::<*mut Mutator, (), ()>(&raw mut (*this).selector);
        vector::<*mut Mutator, allocator<*mut Mutator>>::destroy(&raw mut (*this).candidates);
        VectorMutator::destroy_2(&raw mut (*this).mutators);
    }
}

rt::forward!(MutatorSet as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl MutatorSet {
    #[inline]
    pub unsafe fn all(this: *const Self) -> *const VectorMutator { &raw const (*this).mutators }

    /// The same mutators as plain pointers, in the same order: what the
    /// selector sees.
    #[inline]
    pub unsafe fn candidates(this: *const Self) -> *const vector<*mut Mutator, allocator<*mut Mutator>> {
        &raw const (*this).candidates
    }

    #[inline]
    pub unsafe fn selector(this: *const Self) -> *mut Selector<Mutator> { (*this).selector.deref() }
}
