// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutator.h

use std::ptr;
use crate::experimental::redline::core_::builder::Builder;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::selection::Selector;
use crate::experimental::redline::generators::generator::GeneratorSet;
use crate::experimental::redline::mutators::explore::ExploreProbe;
use crate::lib::memory::{ProgramPtr, UniquePtrMutatorSelector, allocator};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorMutator, vector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutationContext {
    /// The program being mutated (its tree is NOT the one in the Builder; the
    /// Builder works on a copy). May be null for ad-hoc trees.
    pub parent: ProgramPtr,
    /// A second program for splicing/combining; null if none available.
    pub partner: ProgramPtr,
    pub env: Ptr<Environment>,
    pub generators: Ptr<GeneratorSet>,
    /// Out: a short human-readable description of what was changed.
    pub detail: string,
    /// Out, for runtime-assisted mutators: the probes they inserted. The
    /// worker executes the instrumented program and completes the mutation
    /// from the target's answers (see mutators/explore.h).
    pub probes: vector<ExploreProbe, allocator<ExploreProbe>>,
}

impl rt::Destroy for MutationContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutationContext) { MutationContext::destroy(&*this) }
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

rt::derives!(Mutator, base: Component);

impl Mutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Component::destroy(self); }

    /// `max_simultaneous` is the largest number of sub-mutations one
    /// application may perform (Fuzzilli's maxSimultaneousMutations: 7 for
    /// instruction-level mutators, 3 for code generation, 1 for everything
    /// else); the engine draws the actual number uniformly from 1..max.
    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<string>,
        description: string_view,
        weight: f64,
        needs_partner: bool,
        max_simultaneous: i32,
    ) {
        Component::construct(self, Ptr::to(&mut rt::scoped(string::new_move(name)).0));
        self.m().vptr = Ptr::new(rt::table!(MUTATOR_VTABLE));
        self.m().description = description;
        self.m().weight = weight;
        self.m().needs_partner = needs_partner;
        self.m().max_simultaneous = max_simultaneous;
    }

    #[inline]
    pub unsafe fn description(&self) -> string_view { self.description }

    #[inline]
    pub unsafe fn weight(&self) -> f64 { self.weight }

    #[inline]
    pub unsafe fn needs_partner(&self) -> bool { self.needs_partner }

    #[inline]
    pub unsafe fn max_simultaneous(&self) -> i32 { self.max_simultaneous }

    /// Mutates the Builder's tree in place. Returns false if the mutator could
    /// not find anything to do (the tree is then unchanged).
    #[inline(always)]
    pub unsafe fn mutate(&self, builder: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        ((*self.p().cast::<Ptr<MutatorVtable>>()).mutate)(self.p().raw(), builder.raw(), ctx.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_runtime_assisted(&self) -> bool {
        ((*self.p().cast::<Ptr<MutatorVtable>>()).runtime_assisted)(self.p().raw())
    }

    /// True if Mutate() only instruments the program and the worker must run
    /// it and apply the target's answers to obtain the real mutation.
    #[inline]
    pub unsafe fn runtime_assisted(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_set_insert_counts(&self, min_count: i32, extra_count: i32) -> bool {
        ((*self.p().cast::<Ptr<MutatorVtable>>()).set_insert_counts)(self.p().raw(), min_count, extra_count)
    }

    /// For mutators that insert generated code: how many generator outputs
    /// one application inserts (min_count plus 0..extra_count). Others
    /// return false.
    #[inline]
    pub unsafe fn set_insert_counts(&self, min_count: i32, extra_count: i32) -> bool { false }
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
    type_info: ptr::null(),
    slots: MutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { (*p0).description() },
        mutate: |p0, p1, p2| rt::pure_virtual(),
        runtime_assisted: |p0| unsafe { (*p0).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { (*p0).set_insert_counts(p1, p2) },
    },
},));

/// All mutators, and the strategy that picks among them (core/selection.h).
/// CreateDefault() installs the built-in mutators with the default `weighted`
/// strategy; a fuzzing session replaces the strategy with the configured one
/// through set_selector().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSet {
    pub mutators: VectorMutator,
    pub candidates: vector<Ptr<Mutator>, allocator<Ptr<Mutator>>>,
    pub selector: UniquePtrMutatorSelector,
}

impl MutatorSet {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { mutators: VectorMutator::new(), candidates: vector::new(), selector: UniquePtrMutatorSelector::new() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.selector.destroy::<*mut Mutator, (), (), *mut Mutator>();
        self.candidates.destroy();
        self.mutators.destroy_2();
    }

    #[inline]
    pub unsafe fn all(&self) -> Ptr<VectorMutator> { self.mutators.p() }

    /// The same mutators as plain pointers, in the same order: what the
    /// selector sees.
    #[inline]
    pub unsafe fn candidates(&self) -> Ptr<vector<Ptr<Mutator>, allocator<Ptr<Mutator>>>> { self.candidates.p() }

    #[inline]
    pub unsafe fn selector(&self) -> Ptr<Selector<Mutator>> { self.selector.deref() }
}
