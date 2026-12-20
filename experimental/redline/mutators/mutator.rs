// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutator.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::core_::builder::Builder;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::Selector;
use crate::experimental::redline::generators::generator::GeneratorSet;
use crate::lib::memory::{UniquePtrMutatorSelector, shared_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorExploreProbe, VectorMutatorPtrAllocator, VectorMutatorUniquePtrAllocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutationContext {
    /// The program being mutated (its tree is NOT the one in the Builder; the
    /// Builder works on a copy). May be null for ad-hoc trees.
    pub parent: shared_ptr<Program, *const Program>,
    /// A second program for splicing/combining; null if none available.
    pub partner: shared_ptr<Program, *const Program>,
    pub env: *const Environment,
    pub generators: *const GeneratorSet,
    /// Out: a short human-readable description of what was changed.
    pub detail: basic_string<i8>,
    /// Out, for runtime-assisted mutators: the probes they inserted. The
    /// worker executes the instrumented program and completes the mutation
    /// from the target's answers (see mutators/explore.h).
    pub probes: VectorExploreProbe,
}

impl rt::Destroy for MutationContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutationContext) { MutationContext::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutator {
    pub base: Component,
    pub description: basic_string_view<i8, CharTraitsI8>,
    pub weight: f64,
    pub needs_partner: bool,
    pub max_simultaneous: i32,
}

impl Mutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Component::destroy(this as *mut Component); }

    /// `max_simultaneous` is the largest number of sub-mutations one
    /// application may perform (Fuzzilli's maxSimultaneousMutations: 7 for
    /// instruction-level mutators, 3 for code generation, 1 for everything
    /// else); the engine draws the actual number uniformly from 1..max.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
        needs_partner: bool,
        max_simultaneous: i32,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), name);
            Component::construct(this as *mut Component, t.live());
        }
        (*this).base.vptr = &raw const MUTATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).description = description;
        (*this).weight = weight;
        (*this).needs_partner = needs_partner;
        (*this).max_simultaneous = max_simultaneous;
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { (*this).description }

    #[inline]
    pub unsafe fn weight(this: *const Self) -> f64 { (*this).weight }

    #[inline]
    pub unsafe fn needs_partner(this: *const Self) -> bool { (*this).needs_partner }

    #[inline]
    pub unsafe fn max_simultaneous(this: *const Self) -> i32 { (*this).max_simultaneous }

    /// True if Mutate() only instruments the program and the worker must run
    /// it and apply the target's answers to obtain the real mutation.
    #[inline]
    pub unsafe fn runtime_assisted(this: *const Self) -> bool { false }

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
    pub description: unsafe fn(*const Mutator) -> basic_string_view<i8, CharTraitsI8>,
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

/// All mutators, and the strategy that picks among them (core/selection.h).
/// CreateDefault() installs the built-in mutators with the default `weighted`
/// strategy; a fuzzing session replaces the strategy with the configured one
/// through set_selector().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSet {
    pub mutators: VectorMutatorUniquePtrAllocator,
    pub candidates: VectorMutatorPtrAllocator,
    pub selector: UniquePtrMutatorSelector,
}

impl MutatorSet {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            mutators: VectorMutatorUniquePtrAllocator::new(),
            candidates: VectorMutatorPtrAllocator::new(),
            selector: UniquePtrMutatorSelector::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrMutatorSelector::destroy::<*mut Mutator, (), ()>(&raw mut (*this).selector);
        VectorMutatorPtrAllocator::destroy(&raw mut (*this).candidates);
        VectorMutatorUniquePtrAllocator::destroy_2(&raw mut (*this).mutators);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MutatorSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MutatorSet::destroy(this) }
}

impl MutatorSet {
    #[inline]
    pub unsafe fn all(this: *const Self) -> *const VectorMutatorUniquePtrAllocator { &raw const (*this).mutators }

    /// The same mutators as plain pointers, in the same order: what the
    /// selector sees.
    #[inline]
    pub unsafe fn candidates(this: *const Self) -> *const VectorMutatorPtrAllocator { &raw const (*this).candidates }

    #[inline]
    pub unsafe fn selector(this: *const Self) -> *mut Selector<Mutator> { (*this).selector.deref() }
}
