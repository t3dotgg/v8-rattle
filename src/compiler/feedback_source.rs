// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/feedback-source.cc, src/compiler/feedback-source.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::{HashValueWithValue, hash_combine_with_2_args};
use crate::src::base::logging::check;
use crate::src::compiler::heap_refs::FeedbackVectorRef;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::utils::utils::{FeedbackSlot, print_feedback_slot};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSource {
    pub vector: Handle_2<FeedbackVector>,
    pub slot: FeedbackSlot,
}

impl FeedbackSource {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().vector = other.vector;
        self.m().slot = other.slot;
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSourceHash {
    pub _empty: u8,
}

impl FeedbackSourceHash {
    #[inline]
    pub unsafe fn call(self, source: Ptr<FeedbackSource>) -> usize {
        hash_combine_with_2_args(source.vector.base.address(), source.slot.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSourceEqual {
    pub _empty: u8,
}

impl FeedbackSourceEqual {
    #[inline]
    pub unsafe fn call(self, lhs: FeedbackSource, rhs: FeedbackSource) -> bool {
        lhs.vector.equals(rhs.vector) && lhs.slot.eq(rhs.slot)
    }
}

impl FeedbackSource {
    #[inline]
    // DCHECK(!is_valid());
    pub unsafe fn new() -> Self { Self { vector: Handle_2::new(), slot: FeedbackSlot::new() } }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { !self.vector.base.is_null() && !self.slot.is_invalid() }
}

#[inline(always)]
pub unsafe fn eq(lhs: FeedbackSource, rhs: FeedbackSource) -> bool { rt::zeroed!(FeedbackSourceEqual).call(lhs, rhs) }

rt::forward!(FeedbackSource as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq);

#[inline]
pub unsafe fn hash_value(value: Ptr<FeedbackSource>) -> usize { rt::zeroed!(FeedbackSourceHash).call(value) }

rt::forward!(Ptr<FeedbackSource> as HashValueWithValue: hash_value(value: Self) -> usize = hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFeedbackSource {
    pub bytecode_array: Handle_2<BytecodeArray>,
    pub offset: i32,
}

impl EmbeddedFeedbackSource {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { !self.bytecode_array.base.is_null() }
}

impl FeedbackSource {
    pub unsafe fn construct(&self, vector_: Handle_2<FeedbackVector>, slot_: FeedbackSlot) {
        self.m().vector = vector_;
        self.m().slot = slot_;
        rt::dcheck!(!self.slot.is_invalid());
    }

    pub unsafe fn construct_feedback_vector_ref(&self, vector_: FeedbackVectorRef, slot_: FeedbackSlot) {
        self.construct(vector_.object(), slot_);
    }

    pub unsafe fn index(&self) -> i32 {
        check!(self.is_valid(), c"IsValid()");
        FeedbackVector::get_index(self.slot)
    }
}

pub unsafe fn ne(lhs: Ptr<FeedbackSource>, rhs: Ptr<FeedbackSource>) -> bool { !eq(*lhs, *rhs) }

pub unsafe fn print_feedback_source(os: Ptr<ostream>, p: Ptr<FeedbackSource>) -> Ptr<ostream> {
    if p.is_valid() {
        return print_str(print_feedback_slot(print_str(os, c"FeedbackSource(".p()), p.slot), c")".p());
    }
    print_str(os, c"FeedbackSource(INVALID)".p())
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<FeedbackSource>>: op_shl(os: Self, p: Ptr<FeedbackSource>) -> Self = print_feedback_source);

impl EmbeddedFeedbackSource {
    pub unsafe fn construct(&self, bytecode_array: Handle_2<BytecodeArray>, offset: i32) {
        self.m().bytecode_array = bytecode_array;
        self.m().offset = offset;
        rt::dcheck!(!bytecode_array.base.is_null());
    }
}

pub unsafe fn print_embedded_feedback_source(os: Ptr<ostream>, p: Ptr<EmbeddedFeedbackSource>) -> Ptr<ostream> {
    if p.is_valid() {
        return print_str(print_str(os, c"EmbeddedFeedbackSource(".p()).shl_i32(p.offset), c")".p());
    }
    print_str(os, c"EmbeddedFeedbackSource(INVALID)".p())
}
