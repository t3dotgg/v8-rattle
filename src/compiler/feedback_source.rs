// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/feedback-source.cc, src/compiler/feedback-source.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::hashing::hash_combine_9;
use crate::src::base::logging::check;
use crate::src::codegen::external_reference::Eq;
use crate::src::compiler::common_operator::HashValue;
use crate::src::compiler::heap_refs::FeedbackVectorRef;
use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::utils::utils::{FeedbackSlot, print_feedback_slot};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSource {
    pub vector: Handle<FeedbackVector>,
    pub slot: FeedbackSlot,
}

impl FeedbackSource {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).vector = (*p1).vector;
        (*this).slot = (*p1).slot;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSourceHash {
    pub _empty: u8,
}

impl FeedbackSourceHash {
    #[inline]
    pub unsafe fn call(self, source: *const FeedbackSource) -> usize {
        hash_combine_9::<usize, FeedbackSlot>((*source).vector.base.address(), &raw const (*source).slot)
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
    pub unsafe fn new() -> Self { Self { vector: Handle::<FeedbackVector>::new(), slot: FeedbackSlot::new() } }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { !self.vector.base.is_null() && !self.slot.is_invalid() }
}

#[inline(always)]
pub unsafe fn eq(lhs: FeedbackSource, rhs: FeedbackSource) -> bool { rt::zeroed!(FeedbackSourceEqual).call(lhs, rhs) }

impl Eq for FeedbackSource {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq(lhs, rhs) }
}

#[inline]
pub unsafe fn hash_value(value: *const FeedbackSource) -> usize { rt::zeroed!(FeedbackSourceHash).call(value) }

impl HashValue for *const FeedbackSource {
    #[inline(always)]
    unsafe fn hash_value(value: Self) -> usize { hash_value(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFeedbackSource {
    pub bytecode_array: Handle<BytecodeArray>,
    pub offset: i32,
}

impl EmbeddedFeedbackSource {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { !self.bytecode_array.base.is_null() }
}

impl FeedbackSource {
    pub unsafe fn construct(this: *mut Self, vector_: Handle<FeedbackVector>, slot_: FeedbackSlot) {
        (*this).vector = vector_;
        (*this).slot = slot_;
    }

    pub unsafe fn construct_feedback_vector_ref(this: *mut Self, vector_: FeedbackVectorRef, slot_: FeedbackSlot) {
        Self::construct(this, FeedbackVectorRef::object(&raw const vector_), slot_);
    }

    pub unsafe fn index(this: *const Self) -> i32 {
        check!((*this).is_valid(), c"IsValid()");
        FeedbackVector::get_index((*this).slot)
    }
}

pub unsafe fn ne(lhs: *const FeedbackSource, rhs: *const FeedbackSource) -> bool { !eq(*lhs, *rhs) }

pub unsafe fn print_feedback_source(os: *mut basic_ostream, p: *const FeedbackSource) -> *mut basic_ostream {
    if (*p).is_valid() {
        return print_str(print_feedback_slot(print_str(os, c"FeedbackSource(".as_ptr()), (*p).slot), c")".as_ptr());
    }
    print_str(os, c"FeedbackSource(INVALID)".as_ptr())
}

impl PrintOpcode<*const FeedbackSource> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, p: *const FeedbackSource) -> Self { print_feedback_source(os, p) }
}

impl EmbeddedFeedbackSource {
    pub unsafe fn construct(this: *mut Self, bytecode_array: Handle<BytecodeArray>, offset: i32) {
        (*this).bytecode_array = bytecode_array;
        (*this).offset = offset;
    }
}

pub unsafe fn print_embedded_feedback_source(
    os: *mut basic_ostream,
    p: *const EmbeddedFeedbackSource,
) -> *mut basic_ostream {
    if (*p).is_valid() {
        return print_str(
            basic_ostream::shl_i32(print_str(os, c"EmbeddedFeedbackSource(".as_ptr()), (*p).offset),
            c")".as_ptr(),
        );
    }
    print_str(os, c"EmbeddedFeedbackSource(INVALID)".as_ptr())
}
