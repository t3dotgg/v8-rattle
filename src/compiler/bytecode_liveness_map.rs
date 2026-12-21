// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-liveness-map.cc, src/compiler/bytecode-liveness-map.h

use crate::lib::string::string;
use crate::src::base::small_vector::NewWithObject;
use crate::src::utils::bit_vector::{BitVector, BitVectorIterator};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn deref(&self) -> i32 {
        // Subtract one to compensate for the accumulator at the start of the
        // bit vector.
        self.it.deref().wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn inc(&self) { self.it.inc(); }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.it.eq(other.it.base.p()) }

    pub const START_TAG: IteratorStartTag = IteratorStartTag { _empty: 0 };

    pub const END_TAG: BytecodeLivenessStateIteratorEndTag = BytecodeLivenessStateIteratorEndTag { _empty: 0 };

    #[inline]
    pub unsafe fn new(liveness: Ptr<BytecodeLivenessState>, p2: IteratorStartTag) -> Self {
        let this = Self { it: liveness.bit_vector.begin() };
        // If we're not at the end, and the current value is the accumulator, skip
        // over it.
        if !this.it.eq(Ptr::to(&mut liveness.bit_vector.end().base)) && this.it.deref() == 0 {
            this.it.inc();
        }
        this
    }

    #[inline]
    pub unsafe fn new_end_tag(liveness: Ptr<BytecodeLivenessState>, p2: BytecodeLivenessStateIteratorEndTag) -> Self {
        Self { it: liveness.bit_vector.end() }
    }
}

impl BytecodeLivenessState {
    #[inline]
    pub unsafe fn construct(&self, register_count: i32, zone: Ptr<Zone>) {
        self.bit_vector.construct_with_length(register_count.wrapping_add(1), zone);
    }

    #[inline]
    pub unsafe fn construct_with_other(&self, other: Ptr<Self>, zone: Ptr<Zone>) {
        self.bit_vector.construct_with_other(other.bit_vector.p(), zone);
    }

    #[inline]
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, bit_vector.length() - 1);
    pub unsafe fn register_is_live(&self, index: i32) -> bool { self.bit_vector.contains(index.wrapping_add(1)) }

    #[inline]
    pub unsafe fn accumulator_is_live(&self) -> bool { self.bit_vector.contains(0) }

    #[inline]
    pub unsafe fn mark_register_live(&self, index: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index < self.bit_vector.length().wrapping_sub(1));
        self.bit_vector.add(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn mark_registers_live(&self, index: i32, count: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(count >= 0);
        rt::dcheck!(index.wrapping_add(count) <= self.bit_vector.length().wrapping_sub(1));
        self.bit_vector.add_with_count(index.wrapping_add(1), count);
    }

    #[inline]
    pub unsafe fn mark_register_dead(&self, index: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index < self.bit_vector.length().wrapping_sub(1));
        self.bit_vector.remove(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn mark_registers_dead(&self, index: i32, count: i32) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(count >= 0);
        rt::dcheck!(index.wrapping_add(count) <= self.bit_vector.length().wrapping_sub(1));
        self.bit_vector.remove_with_count(index.wrapping_add(1), count);
    }

    #[inline]
    pub unsafe fn mark_accumulator_live(&self) { self.bit_vector.add(0); }

    #[inline]
    pub unsafe fn mark_accumulator_dead(&self) { self.bit_vector.remove(0); }

    #[inline]
    pub unsafe fn union_(&self, other: Ptr<Self>) { self.bit_vector.union_(other.bit_vector.p()); }

    #[inline]
    pub unsafe fn union_is_changed(&self, other: Ptr<Self>) -> bool {
        self.bit_vector.union_is_changed(other.bit_vector.p())
    }

    #[inline]
    pub unsafe fn copy_from(&self, other: Ptr<Self>) { self.bit_vector.copy_from(other.bit_vector.p()); }

    #[inline]
    pub unsafe fn register_count(&self) -> i32 { self.bit_vector.length().wrapping_sub(1) }

    /// Number of live values, including the accumulator.
    #[inline]
    pub unsafe fn live_value_count(&self) -> i32 { self.bit_vector.count() }

    #[inline]
    pub unsafe fn begin(&self) -> BytecodeLivenessStateIterator {
        BytecodeLivenessStateIterator::new(self.p(), BytecodeLivenessStateIterator::START_TAG)
    }

    #[inline]
    pub unsafe fn end(&self) -> BytecodeLivenessStateIterator {
        BytecodeLivenessStateIterator::new_end_tag(self.p(), BytecodeLivenessStateIterator::END_TAG)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLiveness {
    pub in_: Ptr<BytecodeLivenessState>,
    pub out: Ptr<BytecodeLivenessState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLivenessMap {
    pub liveness: Ptr<BytecodeLiveness>,
}

impl BytecodeLivenessMap {
    #[inline]
    pub unsafe fn new(bytecode_size: i32, zone: Ptr<Zone>) -> Self {
        Self { liveness: zone.allocate_array::<BytecodeLiveness>(bytecode_size as usize) }
    }

    #[inline]
    // DCHECK_GE(offset, 0);
    // DCHECK_LT(offset, size);
    pub unsafe fn insert_new_liveness(&self, offset: i32) -> Ptr<BytecodeLiveness> {
        self.liveness.offset(offset as isize)
    }

    #[inline]
    // DCHECK_GE(offset, 0);
    // DCHECK_LT(offset, size);
    pub unsafe fn get_liveness_mut(&self, offset: i32) -> Ptr<BytecodeLiveness> {
        self.liveness.offset(offset as isize)
    }

    #[inline]
    // DCHECK_GE(offset, 0);
    // DCHECK_LT(offset, size);
    pub unsafe fn get_liveness(self, offset: i32) -> Ptr<BytecodeLiveness> { self.liveness.offset(offset as isize) }

    #[inline]
    pub unsafe fn get_in_liveness(self, offset: i32) -> Ptr<BytecodeLivenessState> { self.get_liveness(offset).in_ }

    #[inline]
    pub unsafe fn get_out_liveness(self, offset: i32) -> Ptr<BytecodeLivenessState> { self.get_liveness(offset).out }
}

rt::forward!(BytecodeLivenessMap as NewWithObject<i32, Ptr<Zone>>: new(bytecode_size: i32, zone: Ptr<Zone>) -> Self = Self::new);

pub unsafe fn to_string(ret: Ptr<string>, liveness: Ptr<BytecodeLivenessState>) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    ret.resize(liveness.register_count().wrapping_add(1) as usize);
    let mut i: i32 = 0;
    while i < liveness.register_count() {
        if liveness.register_is_live(i) {
            *ret.index_mut(i as usize).m() = b'L' as i8;
        } else {
            *ret.index_mut(i as usize).m() = b'.' as i8;
        }
        i += 1;
    }
    if liveness.accumulator_is_live() {
        *ret.index_mut(liveness.register_count() as usize).m() = b'L' as i8;
    } else {
        *ret.index_mut(liveness.register_count() as usize).m() = b'.' as i8;
    }
    core::mem::forget(_out);
}
