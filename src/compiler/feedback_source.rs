// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/feedback-source.cc, src/compiler/feedback-source.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::{HashValueWithCreateArrayParameters, hash_combine_with_2_args_2};
use crate::src::base::logging::check;
use crate::src::compiler::heap_refs::FeedbackVectorRef;
use crate::src::compiler::operator::OpShl;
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
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).vector = (*other).vector;
        (*this).slot = (*other).slot;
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
        hash_combine_with_2_args_2::<usize, FeedbackSlot>((*source).vector.base.address(), &raw const (*source).slot)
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
    pub unsafe fn new() -> Self { Self { vector: Handle::new(), slot: FeedbackSlot::new() } }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { !self.vector.base.is_null() && !self.slot.is_invalid() }
}

#[inline(always)]
pub unsafe fn eq(lhs: FeedbackSource, rhs: FeedbackSource) -> bool { rt::zeroed!(FeedbackSourceEqual).call(lhs, rhs) }

#[inline]
pub unsafe fn hash_value(value: *const FeedbackSource) -> usize { rt::zeroed!(FeedbackSourceHash).call(value) }

rt::forward!(*const FeedbackSource as HashValueWithCreateArrayParameters: hash_value(value: Self) -> usize = hash_value);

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
        rt::dcheck!(!(*this).slot.is_invalid());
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

pub unsafe fn print_feedback_source(os: *mut ostream, p: *const FeedbackSource) -> *mut ostream {
    if (*p).is_valid() {
        return print_str(print_feedback_slot(print_str(os, c"FeedbackSource(".as_ptr()), (*p).slot), c")".as_ptr());
    }
    print_str(os, c"FeedbackSource(INVALID)".as_ptr())
}

rt::forward!(*mut ostream as OpShl<*const FeedbackSource>: op_shl(os: Self, p: *const FeedbackSource) -> Self = print_feedback_source);

impl EmbeddedFeedbackSource {
    pub unsafe fn construct(this: *mut Self, bytecode_array: Handle<BytecodeArray>, offset: i32) {
        (*this).bytecode_array = bytecode_array;
        (*this).offset = offset;
        rt::dcheck!(!bytecode_array.base.is_null());
    }
}

pub unsafe fn print_embedded_feedback_source(os: *mut ostream, p: *const EmbeddedFeedbackSource) -> *mut ostream {
    if (*p).is_valid() {
        return print_str(
            ostream::shl_i32(print_str(os, c"EmbeddedFeedbackSource(".as_ptr()), (*p).offset),
            c")".as_ptr(),
        );
    }
    print_str(os, c"EmbeddedFeedbackSource(INVALID)".as_ptr())
}
