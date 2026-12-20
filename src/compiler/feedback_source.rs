// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/feedback-source.cc, src/compiler/feedback-source.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::heap_refs::FeedbackVectorRef;
use crate::src::copies::base::hashing::hash_combine_usize_FeedbackSlot;
use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::utils::utils::FeedbackSlot;

impl FeedbackSource {
    pub unsafe fn ctor_Handle_FeedbackVector(this: *mut Self, vector_: Handle<FeedbackVector>, slot_: FeedbackSlot) {
        (*this).vector = vector_;
        (*this).slot = slot_;
    }

    pub unsafe fn ctor(this: *mut Self, vector_: FeedbackVectorRef, slot_: FeedbackSlot) {
        Self::ctor_Handle_FeedbackVector(this, FeedbackVectorRef::object(&raw const vector_), slot_);
    }

    pub unsafe fn index(this: *const Self) -> i32 {
        rt::check!((*this).IsValid(), V8_Fatal, c"IsValid()");
        FeedbackVector::GetIndex((*this).slot)
    }
}

pub unsafe fn op_ne(lhs: *const FeedbackSource, rhs: *const FeedbackSource) -> bool { !op_eq(*lhs, *rhs) }

pub unsafe fn op_shl(os: *mut ostream, p: *const FeedbackSource) -> *mut ostream {
    if (*p).IsValid() {
        return op_shl_char_traits_i8_i8_ptr(
            crate::src::utils::utils::op_shl(op_shl_char_traits_i8_i8_ptr(os, c"FeedbackSource(".as_ptr()), (*p).slot),
            c")".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"FeedbackSource(INVALID)".as_ptr())
}

impl EmbeddedFeedbackSource {
    pub unsafe fn ctor(this: *mut Self, bytecode_array: Handle<BytecodeArray>, offset: i32) {
        (*this).bytecode_array_ = bytecode_array;
        (*this).offset_ = offset;
    }
}

pub unsafe fn op_shl_EmbeddedFeedbackSource_ref(os: *mut ostream, p: *const EmbeddedFeedbackSource) -> *mut ostream {
    if (*p).IsValid() {
        return op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"EmbeddedFeedbackSource(".as_ptr()), (*p).offset_),
            c")".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"EmbeddedFeedbackSource(INVALID)".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSource {
    pub vector: Handle<FeedbackVector>,
    pub slot: FeedbackSlot,
}

impl FeedbackSource {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).vector = (*p1).vector;
        (*this).slot = (*p1).slot;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vector: Handle::<FeedbackVector>::new(), slot: FeedbackSlot::new() } }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { !self.vector.base.is_null() && !self.slot.IsInvalid() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSource_Hash {
    pub _empty: u8,
}

impl FeedbackSource_Hash {
    #[inline]
    pub unsafe fn call(self, source: *const FeedbackSource) -> usize {
        hash_combine_usize_FeedbackSlot((*source).vector.base.address(), &raw const (*source).slot)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSource_Equal {
    pub _empty: u8,
}

impl FeedbackSource_Equal {
    #[inline]
    pub unsafe fn call(self, lhs: FeedbackSource, rhs: FeedbackSource) -> bool {
        lhs.vector.equals(rhs.vector) && lhs.slot.op_eq(rhs.slot)
    }
}

#[inline(always)]
pub unsafe fn op_eq(lhs: FeedbackSource, rhs: FeedbackSource) -> bool {
    rt::zeroed!(FeedbackSource_Equal).call(lhs, rhs)
}

#[inline]
pub unsafe fn hash_value(value: *const FeedbackSource) -> usize { rt::zeroed!(FeedbackSource_Hash).call(value) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFeedbackSource {
    pub bytecode_array_: Handle<BytecodeArray>,
    pub offset_: i32,
}

impl EmbeddedFeedbackSource {
    #[inline]
    pub unsafe fn IsValid(self) -> bool { !self.bytecode_array_.base.is_null() }
}
