// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutator.h

use crate::experimental::redline::core_::builder::Builder;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::Selector;
use crate::experimental::redline::generators::generator::GeneratorSet;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_Selector_Mutator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_ExploreProbe, vector_Mutator_ptr, vector_unique_ptr_Mutator};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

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
    pub probes: vector_ExploreProbe,
}

impl rt::Destroy for MutationContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutationContext) { MutationContext::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutator {
    pub base: Component,
    pub description_: basic_string_view<i8, char_traits_i8>,
    pub weight_: f64,
    pub needs_partner_: bool,
    pub max_simultaneous_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutator_vtable {
    pub destroy: unsafe fn(*mut Mutator),
    pub delete: unsafe fn(*mut Mutator),
    pub description: unsafe fn(*const Mutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut Mutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const Mutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut Mutator, i32, i32) -> bool,
}

pub static Mutator_VTABLE: rt::Const<(rt::VTable<Mutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mutator_vtable {
        destroy: Mutator::dtor,
        delete: |p0| unsafe {
            Mutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: Mutator::description,
        Mutate: |p0, p1, p2| rt::pure_virtual(),
        runtime_assisted: Mutator::runtime_assisted,
        SetInsertCounts: Mutator::SetInsertCounts,
    },
},));

impl Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Component::dtor(this as *mut Component); }

    /// `max_simultaneous` is the largest number of sub-mutations one
    /// application may perform (Fuzzilli's maxSimultaneousMutations: 7 for
    /// instruction-level mutators, 3 for code generation, 1 for everything
    /// else); the engine draws the actual number uniformly from 1..max.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, char_traits_i8>,
        weight: f64,
        needs_partner: bool,
        max_simultaneous: i32,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            Component::ctor(this as *mut Component, t_1.live());
        }
        (*this).base.vptr = &raw const Mutator_VTABLE.0.0.slots as *const rt::Table;
        (*this).description_ = description;
        (*this).weight_ = weight;
        (*this).needs_partner_ = needs_partner;
        (*this).max_simultaneous_ = max_simultaneous;
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> basic_string_view<i8, char_traits_i8> { (*this).description_ }

    #[inline]
    pub unsafe fn weight(this: *const Self) -> f64 { (*this).weight_ }

    #[inline]
    pub unsafe fn needs_partner(this: *const Self) -> bool { (*this).needs_partner_ }

    #[inline]
    pub unsafe fn max_simultaneous(this: *const Self) -> i32 { (*this).max_simultaneous_ }

    /// True if Mutate() only instruments the program and the worker must run
    /// it and apply the target's answers to obtain the real mutation.
    #[inline]
    pub unsafe fn runtime_assisted(this: *const Self) -> bool { false }

    /// For mutators that insert generated code: how many generator outputs
    /// one application inserts (min_count plus 0..extra_count). Others
    /// return false.
    #[inline]
    pub unsafe fn SetInsertCounts(this: *mut Self, min_count: i32, extra_count: i32) -> bool { false }
}

/// All mutators, and the strategy that picks among them (core/selection.h).
/// CreateDefault() installs the built-in mutators with the default `weighted`
/// strategy; a fuzzing session replaces the strategy with the configured one
/// through SetSelector().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSet {
    pub mutators_: vector_unique_ptr_Mutator,
    pub candidates_: vector_Mutator_ptr,
    pub selector_: unique_ptr_Selector_Mutator,
}

impl MutatorSet {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            mutators_: vector_unique_ptr_Mutator::new(),
            candidates_: vector_Mutator_ptr::new(),
            selector_: unique_ptr_Selector_Mutator::new_157(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Selector_Mutator::__Cr_dtor_29149::<*mut Mutator>(&raw mut (*this).selector_);
        vector_Mutator_ptr::__Cr_dtor_6810b(&raw mut (*this).candidates_);
        vector_unique_ptr_Mutator::__Cr_dtor_ff072(&raw mut (*this).mutators_);
    }

    #[inline]
    pub unsafe fn all(this: *const Self) -> *const vector_unique_ptr_Mutator { &raw const (*this).mutators_ }

    /// The same mutators as plain pointers, in the same order: what the
    /// selector sees.
    #[inline]
    pub unsafe fn candidates(this: *const Self) -> *const vector_Mutator_ptr { &raw const (*this).candidates_ }

    #[inline]
    pub unsafe fn selector(this: *const Self) -> *mut Selector<Mutator> { (*this).selector_.op_deref() }
}
