// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-liveness-map.cc, src/compiler/bytecode-liveness-map.h

use crate::lib::string::string;
use crate::src::codegen::compiler::New;
use crate::src::utils::bit_vector::{BitVector, BitVectorIterator, IteratorBase};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessState {
    pub _empty: [u8; 8],
    pub bit_vector: BitVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessStateIterator {
    pub it: BitVectorIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorStartTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessStateIteratorEndTag {
    pub _empty: u8,
}

impl BytecodeLivenessStateIterator {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> i32 {
        // Subtract one to compensate for the accumulator at the start of the
        // bit vector.
        IteratorBase::deref(&raw const (*this).it.base).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) { BitVectorIterator::inc(&raw mut (*this).it); }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool {
        !IteratorBase::eq(&raw const (*this).it.base, &raw const (*other).it.base)
    }

    pub const START_TAG: IteratorStartTag = IteratorStartTag { _empty: 0 };

    pub const END_TAG: BytecodeLivenessStateIteratorEndTag = BytecodeLivenessStateIteratorEndTag { _empty: 0 };

    #[inline]
    pub unsafe fn new(liveness: *const BytecodeLivenessState, p2: IteratorStartTag) -> Self {
        let mut this = Self { it: BitVector::begin(&raw const (*liveness).bit_vector) };
        // If we're not at the end, and the current value is the accumulator, skip
        // over it.
        if !IteratorBase::eq(&raw const this.it.base, &BitVector::end(&raw const (*liveness).bit_vector).base)
            && IteratorBase::deref(&raw const this.it.base) == 0
        {
            BitVectorIterator::inc(&raw mut this.it);
        }
        this
    }

    #[inline]
    pub unsafe fn new_end_tag(liveness: *const BytecodeLivenessState, p2: BytecodeLivenessStateIteratorEndTag) -> Self {
        Self { it: BitVector::end(&raw const (*liveness).bit_vector) }
    }
}

impl BytecodeLivenessState {
    #[inline]
    pub unsafe fn construct(this: *mut Self, register_count: i32, zone: *mut Zone) {
        BitVector::construct_with_length(&raw mut (*this).bit_vector, register_count.wrapping_add(1), zone);
    }

    #[inline]
    pub unsafe fn construct_with_other(this: *mut Self, other: *const Self, zone: *mut Zone) {
        BitVector::construct_with_other(&raw mut (*this).bit_vector, &raw const (*other).bit_vector, zone);
    }

    #[inline]
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, bit_vector.length() - 1);
    pub unsafe fn register_is_live(this: *const Self, index: i32) -> bool {
        BitVector::contains(&raw const (*this).bit_vector, index.wrapping_add(1))
    }

    #[inline]
    pub unsafe fn accumulator_is_live(this: *const Self) -> bool {
        BitVector::contains(&raw const (*this).bit_vector, 0)
    }

    #[inline]
    pub unsafe fn mark_register_live(this: *mut Self, index: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index < BitVector::length(&raw const (*this).bit_vector).wrapping_sub(1));
        BitVector::add(&raw mut (*this).bit_vector, index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn mark_registers_live(this: *mut Self, index: i32, count: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(count >= 0);
        rt::dcheck!(index.wrapping_add(count) <= BitVector::length(&raw const (*this).bit_vector).wrapping_sub(1));
        BitVector::add_with_count(&raw mut (*this).bit_vector, index.wrapping_add(1), count);
    }

    #[inline]
    pub unsafe fn mark_register_dead(this: *mut Self, index: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index < BitVector::length(&raw const (*this).bit_vector).wrapping_sub(1));
        BitVector::remove(&raw mut (*this).bit_vector, index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn mark_registers_dead(this: *mut Self, index: i32, count: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(count >= 0);
        rt::dcheck!(index.wrapping_add(count) <= BitVector::length(&raw const (*this).bit_vector).wrapping_sub(1));
        BitVector::remove_with_count(&raw mut (*this).bit_vector, index.wrapping_add(1), count);
    }

    #[inline]
    pub unsafe fn mark_accumulator_live(this: *mut Self) { BitVector::add(&raw mut (*this).bit_vector, 0); }

    #[inline]
    pub unsafe fn mark_accumulator_dead(this: *mut Self) { BitVector::remove(&raw mut (*this).bit_vector, 0); }

    #[inline]
    pub unsafe fn union_(this: *mut Self, other: *const Self) {
        BitVector::union_(&raw mut (*this).bit_vector, &raw const (*other).bit_vector);
    }

    #[inline]
    pub unsafe fn union_is_changed(this: *mut Self, other: *const Self) -> bool {
        BitVector::union_is_changed(&raw mut (*this).bit_vector, &raw const (*other).bit_vector)
    }

    #[inline]
    pub unsafe fn copy_from(this: *mut Self, other: *const Self) {
        BitVector::copy_from(&raw mut (*this).bit_vector, &raw const (*other).bit_vector);
    }

    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 {
        BitVector::length(&raw const (*this).bit_vector).wrapping_sub(1)
    }

    /// Number of live values, including the accumulator.
    #[inline]
    pub unsafe fn live_value_count(this: *const Self) -> i32 { BitVector::count(&raw const (*this).bit_vector) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> BytecodeLivenessStateIterator {
        BytecodeLivenessStateIterator::new(this, BytecodeLivenessStateIterator::START_TAG)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> BytecodeLivenessStateIterator {
        BytecodeLivenessStateIterator::new_end_tag(this, BytecodeLivenessStateIterator::END_TAG)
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
    pub liveness: *mut BytecodeLiveness,
}

impl BytecodeLivenessMap {
    #[inline]
    pub unsafe fn new(bytecode_size: i32, zone: *mut Zone) -> Self {
        Self { liveness: Zone::allocate_array::<BytecodeLiveness>(zone, bytecode_size as usize) }
    }

    #[inline]
    // DCHECK_GE(offset, 0);
    // DCHECK_LT(offset, size);
    pub unsafe fn insert_new_liveness(this: *mut Self, offset: i32) -> *mut BytecodeLiveness {
        (*this).liveness.offset(offset as isize)
    }

    #[inline]
    // DCHECK_GE(offset, 0);
    // DCHECK_LT(offset, size);
    pub unsafe fn get_liveness_mut(this: *mut Self, offset: i32) -> *mut BytecodeLiveness {
        (*this).liveness.offset(offset as isize)
    }

    #[inline]
    // DCHECK_GE(offset, 0);
    // DCHECK_LT(offset, size);
    pub unsafe fn get_liveness(self, offset: i32) -> *const BytecodeLiveness { self.liveness.offset(offset as isize) }

    #[inline]
    pub unsafe fn get_in_liveness(self, offset: i32) -> *const BytecodeLivenessState {
        (*self.get_liveness(offset)).in_
    }

    #[inline]
    pub unsafe fn get_out_liveness(self, offset: i32) -> *const BytecodeLivenessState {
        (*self.get_liveness(offset)).out
    }
}

rt::forward!(BytecodeLivenessMap as New<i32, *mut Zone>: new(bytecode_size: i32, zone: *mut Zone) -> Self = Self::new);

pub unsafe fn to_string(ret: *mut string, liveness: *const BytecodeLivenessState) {
    *ret = string::new();
    let _out = rt::guard(ret);
    string::resize(ret, BytecodeLivenessState::register_count(liveness).wrapping_add(1) as usize);
    let mut i: i32 = 0;
    while i < BytecodeLivenessState::register_count(liveness) {
        if BytecodeLivenessState::register_is_live(liveness, i) {
            *string::index_mut(ret, i as usize) = b'L' as i8;
        } else {
            *string::index_mut(ret, i as usize) = b'.' as i8;
        }
        i += 1;
    }
    if BytecodeLivenessState::accumulator_is_live(liveness) {
        *string::index_mut(ret, BytecodeLivenessState::register_count(liveness) as usize) = b'L' as i8;
    } else {
        *string::index_mut(ret, BytecodeLivenessState::register_count(liveness) as usize) = b'.' as i8;
    }
    core::mem::forget(_out);
}
