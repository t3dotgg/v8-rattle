// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-liveness-map.cc, src/compiler/bytecode-liveness-map.h

use crate::lib::string::basic_string;
use crate::src::utils::bit_vector::{BitVector, BitVector_IteratorBase, BitVector_Iterator_};
use crate::src::zone::zone::Zone;

pub unsafe fn ToString(ret: *mut basic_string<i8>, liveness: *const BytecodeLivenessState) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::__Cr_resize_usize_e5ae4(
        ret,
        BytecodeLivenessState::register_count(liveness).wrapping_add(1) as usize,
    );
    let mut i: i32 = 0;
    while i < BytecodeLivenessState::register_count(liveness) {
        if BytecodeLivenessState::RegisterIsLive(liveness, i) {
            *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, i as usize) = b'L' as i8;
        } else {
            *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, i as usize) = b'.' as i8;
        }
        i += 1;
    }
    if BytecodeLivenessState::AccumulatorIsLive(liveness) {
        *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, BytecodeLivenessState::register_count(liveness) as usize) =
            b'L' as i8;
    } else {
        *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, BytecodeLivenessState::register_count(liveness) as usize) =
            b'.' as i8;
    }
    core::mem::forget(_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessState {
    pub _empty: [u8; 8],
    pub bit_vector_: BitVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessState_Iterator_ {
    pub it_: BitVector_Iterator_,
}

impl BytecodeLivenessState_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> i32 {
        // Subtract one to compensate for the accumulator at the start of the
        // bit vector.
        BitVector_IteratorBase::op_deref(&raw const (*this).it_.base).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) { BitVector_Iterator_::op_inc(&raw mut (*this).it_); }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        !BitVector_IteratorBase::op_eq(&raw const (*this).it_.base, &raw const (*other).it_.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessState_Iterator__StartTag {
    pub _empty: u8,
}

impl BytecodeLivenessState_Iterator_ {
    pub const kStartTag: BytecodeLivenessState_Iterator__StartTag =
        BytecodeLivenessState_Iterator__StartTag { _empty: 0 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessState_Iterator__EndTag {
    pub _empty: u8,
}

impl BytecodeLivenessState_Iterator_ {
    pub const kEndTag: BytecodeLivenessState_Iterator__EndTag = BytecodeLivenessState_Iterator__EndTag { _empty: 0 };

    #[inline]
    pub unsafe fn new_StartTag(
        liveness: *const BytecodeLivenessState,
        p2: BytecodeLivenessState_Iterator__StartTag,
    ) -> Self {
        let mut this = Self { it_: BitVector::begin(&raw const (*liveness).bit_vector_) };
        // If we're not at the end, and the current value is the accumulator, skip
        // over it.
        if !BitVector_IteratorBase::op_eq(
            &raw const this.it_.base,
            &BitVector::end(&raw const (*liveness).bit_vector_).base,
        ) && BitVector_IteratorBase::op_deref(&raw const this.it_.base) == 0
        {
            BitVector_Iterator_::op_inc(&raw mut this.it_);
        }
        this
    }

    #[inline]
    pub unsafe fn new(liveness: *const BytecodeLivenessState, p2: BytecodeLivenessState_Iterator__EndTag) -> Self {
        Self { it_: BitVector::end(&raw const (*liveness).bit_vector_) }
    }
}

impl BytecodeLivenessState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, register_count: i32, zone: *mut Zone) {
        BitVector::ctor_i32(&raw mut (*this).bit_vector_, register_count.wrapping_add(1), zone);
    }

    #[inline]
    pub unsafe fn ctor_BytecodeLivenessState_ref(this: *mut Self, other: *const Self, zone: *mut Zone) {
        BitVector::ctor_BitVector_ref_Zone_ptr(&raw mut (*this).bit_vector_, &raw const (*other).bit_vector_, zone);
    }

    #[inline]
    pub unsafe fn RegisterIsLive(this: *const Self, index: i32) -> bool {
        BitVector::Contains(&raw const (*this).bit_vector_, index.wrapping_add(1))
    }

    #[inline]
    pub unsafe fn AccumulatorIsLive(this: *const Self) -> bool {
        BitVector::Contains(&raw const (*this).bit_vector_, 0)
    }

    #[inline]
    pub unsafe fn MarkRegisterLive(this: *mut Self, index: i32) {
        BitVector::Add(&raw mut (*this).bit_vector_, index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn MarkRegistersLive(this: *mut Self, index: i32, count: i32) {
        BitVector::Add_i32(&raw mut (*this).bit_vector_, index.wrapping_add(1), count);
    }

    #[inline]
    pub unsafe fn MarkRegisterDead(this: *mut Self, index: i32) {
        BitVector::Remove(&raw mut (*this).bit_vector_, index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn MarkRegistersDead(this: *mut Self, index: i32, count: i32) {
        BitVector::Remove_i32(&raw mut (*this).bit_vector_, index.wrapping_add(1), count);
    }

    #[inline]
    pub unsafe fn MarkAccumulatorLive(this: *mut Self) { BitVector::Add(&raw mut (*this).bit_vector_, 0); }

    #[inline]
    pub unsafe fn MarkAccumulatorDead(this: *mut Self) { BitVector::Remove(&raw mut (*this).bit_vector_, 0); }

    #[inline]
    pub unsafe fn Union(this: *mut Self, other: *const Self) {
        BitVector::Union(&raw mut (*this).bit_vector_, &raw const (*other).bit_vector_);
    }

    #[inline]
    pub unsafe fn UnionIsChanged(this: *mut Self, other: *const Self) -> bool {
        BitVector::UnionIsChanged(&raw mut (*this).bit_vector_, &raw const (*other).bit_vector_)
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, other: *const Self) {
        BitVector::CopyFrom(&raw mut (*this).bit_vector_, &raw const (*other).bit_vector_);
    }

    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 {
        BitVector::length(&raw const (*this).bit_vector_).wrapping_sub(1)
    }

    /// Number of live values, including the accumulator.
    #[inline]
    pub unsafe fn live_value_count(this: *const Self) -> i32 { BitVector::Count(&raw const (*this).bit_vector_) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> BytecodeLivenessState_Iterator_ {
        BytecodeLivenessState_Iterator_::new_StartTag(this, BytecodeLivenessState_Iterator_::kStartTag)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> BytecodeLivenessState_Iterator_ {
        BytecodeLivenessState_Iterator_::new(this, BytecodeLivenessState_Iterator_::kEndTag)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLiveness {
    pub in_: *mut BytecodeLivenessState,
    pub out: *mut BytecodeLivenessState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessMap {
    pub liveness_: *mut BytecodeLiveness,
}

impl BytecodeLivenessMap {
    #[inline]
    pub unsafe fn new(bytecode_size: i32, zone: *mut Zone) -> Self {
        Self {
            liveness_: Zone::internal_AllocateArray_usize_115_76b27::<BytecodeLiveness>(zone, bytecode_size as usize),
        }
    }

    #[inline]
    pub unsafe fn InsertNewLiveness(this: *mut Self, offset: i32) -> *mut BytecodeLiveness {
        (*this).liveness_.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn GetLiveness(this: *mut Self, offset: i32) -> *mut BytecodeLiveness {
        (*this).liveness_.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn GetLiveness_const(self, offset: i32) -> *const BytecodeLiveness {
        self.liveness_.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn GetInLiveness(self, offset: i32) -> *const BytecodeLivenessState {
        (*self.GetLiveness_const(offset)).in_
    }

    #[inline]
    pub unsafe fn GetOutLiveness(self, offset: i32) -> *const BytecodeLivenessState {
        (*self.GetLiveness_const(offset)).out
    }
}
