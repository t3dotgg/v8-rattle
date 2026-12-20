// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/bit-vector.cc, src/utils/bit-vector.h

use crate::lib::algorithm::{copy_n, fill_n};
use crate::lib::bit::bit_ceil;
use crate::lib::numeric::accumulate_usize;
use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{BITS_PER_SYSTEM_POINTER, BITS_PER_SYSTEM_POINTER_LOG2};
use crate::src::copies::base::bits::{count_leading_zeros_usize, count_population_usize};
use crate::src::copies::base::logging::cmp_ge_impl_i32;
use crate::src::copies::base::macros::round_down_with_m_i32;
use crate::src::copies::lib::algorithm::{all_of_usize, fill_n_usize, fill_usize};
use crate::src::copies::lib::functional::logical_not;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector {
    pub length: i32,
    pub data: DataStorage,
    pub data_begin: *mut usize,
    pub data_end: *mut usize,
}

/// IteratorBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBase {
    pub ptr: *mut usize,
    pub end: *mut usize,
    pub current_index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBaseStartTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBaseEndTag {
    pub _empty: u8,
}

impl IteratorBase {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> i32 { (*this).current_index }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool { (*this).current_index == (*other).current_index }

    #[inline]
    pub unsafe fn new(target: *const BitVector, ptr: *mut usize, end: *mut usize, current_index: i32) -> Self {
        Self { ptr, end, current_index }
    }

    pub const START_TAG: IteratorBaseStartTag = IteratorBaseStartTag { _empty: 0 };

    pub const END_TAG: IteratorBaseEndTag = IteratorBaseEndTag { _empty: 0 };
}

/// Iterator for the elements of this BitVector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorIterator {
    pub base: IteratorBase,
}

impl BitVectorIterator {
    #[inline]
    pub unsafe fn inc(this: *mut Self) {
        let bit_in_word = (*this).base.current_index & (BitVector::DATA_BITS - 1);
        if bit_in_word < BitVector::DATA_BITS - 1 {
            let remaining_bits = *(*this).base.ptr >> (bit_in_word + 1);
            if remaining_bits != 0 {
                let next_bit_in_word = count_trailing_zeros(remaining_bits) as i32;
                (*this).base.current_index = (*this).base.current_index.wrapping_add(next_bit_in_word.wrapping_add(1));
                return;
            }
        }
        // Move {current_index} down to the beginning of the current word, before
        // starting to search for the next non-empty word.
        (*this).base.current_index = round_down_with_m_i32((*this).base.current_index, BitVector::DATA_BITS as isize);
        loop {
            (*this).base.ptr = (*this).base.ptr.add(1);
            (*this).base.current_index = (*this).base.current_index.wrapping_add(BitVector::DATA_BITS);
            if (*this).base.ptr == (*this).base.end {
                return;
            }
            if *(*this).base.ptr != 0 {
                break;
            }
        }
        let trailing_zeros = count_trailing_zeros(*(*this).base.ptr) as usize;
        (*this).base.current_index = (*this).base.current_index.wrapping_add(trailing_zeros as i32);
    }

    #[inline]
    pub unsafe fn new(target: *const BitVector, p2: IteratorBaseStartTag) -> Self {
        let mut this = Self { base: IteratorBase::new(target, (*target).data_begin, (*target).data_end, 0) };
        while *this.base.ptr == 0 {
            this.base.ptr = this.base.ptr.add(1);
            this.base.current_index = this.base.current_index.wrapping_add(BitVector::DATA_BITS);
            if this.base.ptr == this.base.end {
                return this;
            }
        }
        this.base.current_index = this.base.current_index.wrapping_add(count_trailing_zeros(*this.base.ptr) as i32);
        this
    }

    #[inline]
    pub unsafe fn new_end_tag(target: *const BitVector, p2: IteratorBaseEndTag) -> Self {
        Self {
            base: IteratorBase::new(
                target,
                (*target).data_end,
                (*target).data_end,
                BitVector::data_length(target).wrapping_mul(BitVector::DATA_BITS),
            ),
        }
    }
}

/// Iterates backwards (highest bit first).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorReverseIterator {
    pub base: IteratorBase,
}

impl BitVectorReverseIterator {
    #[inline]
    pub unsafe fn inc(this: *mut Self) {
        let bit_in_word = (*this).base.current_index & (BitVector::DATA_BITS - 1);
        if bit_in_word > 0 {
            let remaining_bits = *(*this).base.ptr << (BitVector::DATA_BITS - bit_in_word);
            if remaining_bits != 0 {
                let next_bit_in_word = count_leading_zeros_usize(remaining_bits) as i32;
                (*this).base.current_index = (*this).base.current_index.wrapping_sub(next_bit_in_word.wrapping_add(1));
                return;
            }
        }
        // Move {current_index} down to the end of the next lower word, before
        // starting to search for the next non-empty word.
        (*this).base.current_index =
            round_down_with_m_i32((*this).base.current_index, BitVector::DATA_BITS as isize).wrapping_sub(1);
        (*this).base.ptr = (*this).base.ptr.sub(1);
        if (*this).base.ptr == (*this).base.end {
            return;
        }
        while *(*this).base.ptr == 0 {
            (*this).base.ptr = (*this).base.ptr.sub(1);
            (*this).base.current_index = (*this).base.current_index.wrapping_sub(BitVector::DATA_BITS);
            if (*this).base.ptr == (*this).base.end {
                return;
            }
        }
        let leading_zeros = count_leading_zeros_usize(*(*this).base.ptr) as usize;
        (*this).base.current_index = (*this).base.current_index.wrapping_sub(leading_zeros as i32);
    }

    #[inline]
    pub unsafe fn new(target: *const BitVector, p2: IteratorBaseStartTag) -> Self {
        let mut this = Self {
            base: IteratorBase::new(
                target,
                (*target).data_end.sub(1),
                (*target).data_begin.sub(1),
                BitVector::data_length(target).wrapping_mul(BitVector::DATA_BITS).wrapping_sub(1),
            ),
        };
        while *this.base.ptr == 0 {
            this.base.ptr = this.base.ptr.sub(1);
            this.base.current_index = this.base.current_index.wrapping_sub(BitVector::DATA_BITS);
            if this.base.ptr == this.base.end {
                return this;
            }
        }
        this.base.current_index =
            this.base.current_index.wrapping_sub(count_leading_zeros_usize(*this.base.ptr) as i32);
        this
    }

    #[inline]
    pub unsafe fn new_end_tag(target: *const BitVector, p2: IteratorBaseEndTag) -> Self {
        Self { base: IteratorBase::new(target, (*target).data_begin.sub(1), (*target).data_begin.sub(1), -1) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataStorage {
    /// valid if >1 machine word is needed
    pub ptr: *mut usize,
}

impl DataStorage {
    /// valid if <=1 machine word is needed
    #[inline(always)]
    pub unsafe fn inline(&self) -> *mut usize { &raw const self.ptr as *mut usize }
}

impl DataStorage {
    #[inline]
    pub unsafe fn new(value: usize) -> Self {
        let mut this = Self { ptr: std::ptr::null_mut::<usize>() };
        *this.inline() = value;
        this
    }
}

impl BitVector {
    pub const DATA_BITS: i32 = BITS_PER_SYSTEM_POINTER;

    pub const DATA_BIT_SHIFT: i32 = BITS_PER_SYSTEM_POINTER_LOG2;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).length = 0;
        (*this).data = DataStorage::new(0);
        (*this).data_begin = (*this).data.inline();
        (*this).data_end = (*this).data.inline().add(1);
    }

    #[inline]
    pub unsafe fn construct_with_length(this: *mut Self, length: i32, zone: *mut Zone) {
        (*this).length = length;
        (*this).data = DataStorage::new(0);
        (*this).data_begin = (*this).data.inline();
        (*this).data_end = (*this).data.inline().add(1);
        let data_length = length.wrapping_add(Self::DATA_BITS).wrapping_sub(1) >> Self::DATA_BIT_SHIFT;
        if data_length > 1 {
            (*this).data.ptr = Zone::allocate_array::<usize>(zone, data_length as usize);
            fill_n_usize((*this).data.ptr, data_length, &0);
            (*this).data_begin = (*this).data.ptr;
            (*this).data_end = (*this).data_begin.offset(data_length as isize);
        }
    }

    #[inline]
    pub unsafe fn construct_with_other(this: *mut Self, other: *const Self, zone: *mut Zone) {
        (*this).length = (*other).length;
        (*this).data = DataStorage::new(*(*other).data.inline());
        (*this).data_begin = (*this).data.inline();
        (*this).data_end = (*this).data.inline().add(1);
        if !Self::is_inline(other) {
            let data_length = Self::data_length(other);
            (*this).data.ptr = Zone::allocate_array::<usize>(zone, data_length as usize);
            (*this).data_begin = (*this).data.ptr;
            (*this).data_end = (*this).data_begin.offset(data_length as isize);
            copy_n::<*mut usize, *mut usize>((*other).data_begin, data_length, (*this).data_begin);
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).length = 0;
        (*this).data = DataStorage::new(0);
        (*this).data_begin = (*this).data.inline();
        (*this).data_end = (*this).data.inline().add(1);
        Self::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).length = (*other).length;
        (*this).data = (*other).data;
        if Self::is_inline(other) {
            (*this).data_begin = (*this).data.inline();
            (*this).data_end = (*this).data_begin.offset(Self::data_length(other) as isize);
        } else {
            (*this).data_begin = (*other).data_begin;
            (*this).data_end = (*other).data_end;
            // Reset other to inline.
            (*other).length = 0;
            (*other).data_begin = (*other).data.inline();
            (*other).data_end = (*other).data_begin.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn copy_from(this: *mut Self, other: *const Self) {
        copy_n::<*mut usize, *mut usize>((*other).data_begin, Self::data_length(this), (*this).data_begin);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn copy_from_with_index(this: *mut Self, other: *const Self, index: i32, count: i32) {
        Self::for_range::<BitVectorCopyFromClosure, BitVectorCopyFromClosure_2>(
            this,
            index,
            count,
            BitVectorCopyFromClosure { this_: this, other },
            BitVectorCopyFromClosure_2 { other, this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorCopyFromClosure {
    pub this_: *mut BitVector,
    pub other: *const BitVector,
}

impl BitVectorCopyFromClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, w: i32, mask: usize) {
        *(*(*this).this_).data_begin.offset(w as isize) = (*(*(*this).this_).data_begin.offset(w as isize) & !mask)
            | (*(*(*this).other).data_begin.offset(w as isize) & mask);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorCopyFromClosure_2 {
    pub other: *const BitVector,
    pub this_: *mut BitVector,
}

impl BitVectorCopyFromClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        copy_n::<*mut usize, *mut usize>(
            (*(*this).other).data_begin.offset(start_w as isize),
            num_words,
            (*(*this).this_).data_begin.offset(start_w as isize),
        );
    }
}

impl BitVector {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_length: i32, zone: *mut Zone) {
        let old_data_length = Self::data_length(this);
        let new_data_length = new_length.wrapping_add(Self::DATA_BITS).wrapping_sub(1) >> Self::DATA_BIT_SHIFT;
        if new_data_length > old_data_length {
            let new_data = Zone::allocate_array::<usize>(zone, new_data_length as usize);
            // Copy over the data.
            copy_n::<*mut usize, *mut usize>((*this).data_begin, old_data_length, new_data);
            // Zero out the rest of the data.
            fill_usize(new_data.offset(old_data_length as isize), new_data.offset(new_data_length as isize), &0);
            (*this).data_begin = new_data;
            (*this).data_end = new_data.offset(new_data_length as isize);
        }
        (*this).length = new_length;
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, i: i32) -> bool {
        (*(*this).data_begin.offset(Self::word(i) as isize) & Self::bit(i)) != 0
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, i: i32) { *(*this).data_begin.offset(Self::word(i) as isize) |= Self::bit(i); }

    #[inline]
    pub unsafe fn add_with_count(this: *mut Self, index: i32, count: i32) {
        Self::for_range::<BitVectorAddClosure, BitVectorAddClosure_2>(
            this,
            index,
            count,
            BitVectorAddClosure { this_: this },
            BitVectorAddClosure_2 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorAddClosure {
    pub this_: *mut BitVector,
}

impl BitVectorAddClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, w: i32, mask: usize) {
        *(*(*this).this_).data_begin.offset(w as isize) |= mask;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorAddClosure_2 {
    pub this_: *mut BitVector,
}

impl BitVectorAddClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        fill_n::<*mut usize, i32, usize>((*(*this).this_).data_begin.offset(start_w as isize), num_words, &!0);
    }
}

impl BitVector {
    #[inline]
    pub unsafe fn add_all(this: *mut Self) {
        if Self::length(this) == 0 {
            return;
        }
        let partial_size = Self::length(this) % Self::DATA_BITS;
        let bulk_size = Self::data_length(this).wrapping_sub(if partial_size != 0 { 1 } else { 0 });
        fill_n::<*mut usize, i32, usize>((*this).data_begin, bulk_size, &!0);
        if partial_size != 0 {
            *(*this).data_begin.offset(bulk_size as isize) =
                (!0usize).wrapping_shr((Self::DATA_BITS - partial_size) as u32);
        }
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, i: i32) {
        *(*this).data_begin.offset(Self::word(i) as isize) &= !Self::bit(i);
    }

    #[inline]
    pub unsafe fn remove_with_count(this: *mut Self, index: i32, count: i32) {
        Self::for_range::<BitVectorRemoveClosure, BitVectorRemoveClosure_2>(
            this,
            index,
            count,
            BitVectorRemoveClosure { this_: this },
            BitVectorRemoveClosure_2 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorRemoveClosure {
    pub this_: *mut BitVector,
}

impl BitVectorRemoveClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, w: i32, mask: usize) {
        *(*(*this).this_).data_begin.offset(w as isize) &= !mask;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorRemoveClosure_2 {
    pub this_: *mut BitVector,
}

impl BitVectorRemoveClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        fill_n_usize((*(*this).this_).data_begin.offset(start_w as isize), num_words, &0);
    }
}

impl BitVector {
    #[inline]
    pub unsafe fn union_(this: *mut Self, other: *const Self) {
        let mut i: i32 = 0;
        while i < Self::data_length(other) {
            *(*this).data_begin.offset(i as isize) |= *(*other).data_begin.offset(i as isize);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn union_is_changed(this: *mut Self, other: *const Self) -> bool {
        let mut changed = false;
        let mut i: i32 = 0;
        while i < Self::data_length(other) {
            let old_data = *(*this).data_begin.offset(i as isize);
            *(*this).data_begin.offset(i as isize) |= *(*other).data_begin.offset(i as isize);
            if *(*this).data_begin.offset(i as isize) != old_data {
                changed = true;
            }
            i += 1;
        }
        changed
    }

    #[inline]
    pub unsafe fn intersect(this: *mut Self, other: *const Self) {
        let mut i: i32 = 0;
        while i < Self::data_length(this) {
            *(*this).data_begin.offset(i as isize) &= *(*other).data_begin.offset(i as isize);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn intersect_is_changed(this: *mut Self, other: *const Self) -> bool {
        let mut changed = false;
        let mut i: i32 = 0;
        while i < Self::data_length(this) {
            let old_data = *(*this).data_begin.offset(i as isize);
            *(*this).data_begin.offset(i as isize) &= *(*other).data_begin.offset(i as isize);
            if *(*this).data_begin.offset(i as isize) != old_data {
                changed = true;
            }
            i += 1;
        }
        changed
    }

    #[inline]
    pub unsafe fn is_subset_of(this: *const Self, other: *const Self) -> bool {
        for i in 0..Self::data_length(this) {
            if (*(*this).data_begin.offset(i as isize) & !*(*other).data_begin.offset(i as isize)) != 0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { fill_n_usize((*this).data_begin, Self::data_length(this), &0); }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        all_of_usize((*this).data_begin, (*this).data_end, logical_not { _empty: 0 })
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }

    /// For overallocated vectors, finds the last bit to determine the used length.
    #[inline]
    pub unsafe fn used_length(this: *const Self) -> i32 {
        let last = Self::rbegin(this);
        if IteratorBase::eq(&raw const last.base, &Self::rend(this).base) {
            return 0;
        }
        IteratorBase::deref(&raw const last.base).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> BitVectorIterator {
        BitVectorIterator::new(this, IteratorBase::START_TAG)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> BitVectorIterator {
        BitVectorIterator::new_end_tag(this, IteratorBase::END_TAG)
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> BitVectorReverseIterator {
        BitVectorReverseIterator::new(this, IteratorBase::START_TAG)
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> BitVectorReverseIterator {
        BitVectorReverseIterator::new_end_tag(this, IteratorBase::END_TAG)
    }

    #[inline]
    pub unsafe fn for_range<WordOp: Copy, FullWordsOp: Copy>(
        this: *mut Self,
        index: i32,
        count: i32,
        word_op: WordOp,
        full_words_op: FullWordsOp,
    ) where
        WordOp: Call,
        FullWordsOp: Call_2,
    {
        if count == 0 {
            return;
        }
        let start_word = Self::word(index);
        let start_bit = index & (Self::DATA_BITS - 1);
        if start_bit.wrapping_add(count) <= Self::DATA_BITS {
            let mask: usize = (!0usize).wrapping_shr(Self::DATA_BITS.wrapping_sub(count) as u32) << start_bit;
            <WordOp as Call>::call(&raw const word_op, start_word, mask);
            return;
        }
        let first_mask: usize = !0 << start_bit;
        <WordOp as Call>::call(&raw const word_op, start_word, first_mask);
        let mut remaining = count.wrapping_sub(Self::DATA_BITS - start_bit);
        let mut current_word = start_word.wrapping_add(1);
        let full_words = remaining >> Self::DATA_BIT_SHIFT;
        <FullWordsOp as Call_2>::call(&raw const full_words_op, current_word, full_words);
        remaining &= Self::DATA_BITS - 1;
        if remaining > 0 {
            current_word = current_word.wrapping_add(full_words);
            let last_mask: usize = (!0usize).wrapping_shr((Self::DATA_BITS - remaining) as u32);
            <WordOp as Call>::call(&raw const word_op, current_word, last_mask);
        }
    }

    #[inline]
    pub unsafe fn is_inline(this: *const Self) -> bool {
        (*this).data_begin as *const usize == (*this).data.inline() as *const usize
    }

    #[inline]
    pub unsafe fn data_length(this: *const Self) -> i32 { rt::ptr_diff((*this).data_end, (*this).data_begin) as i32 }

    #[inline(always)]
    pub unsafe fn word(index: i32) -> i32 { index >> Self::DATA_BIT_SHIFT }

    #[inline(always)]
    pub unsafe fn bit(index: i32) -> usize { 1 << (index & (Self::DATA_BITS - 1)) }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, w: i32, mask: usize);
}

impl Call for BitVectorCopyFromClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, w: i32, mask: usize) { BitVectorCopyFromClosure::call(this, w, mask) }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, start_w: i32, num_words: i32);
}

impl Call_2 for BitVectorCopyFromClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        BitVectorCopyFromClosure_2::call(this, start_w, num_words)
    }
}

impl Call for BitVectorAddClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, w: i32, mask: usize) { BitVectorAddClosure::call(this, w, mask) }
}

impl Call_2 for BitVectorAddClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        BitVectorAddClosure_2::call(this, start_w, num_words)
    }
}

impl Call for BitVectorRemoveClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, w: i32, mask: usize) { BitVectorRemoveClosure::call(this, w, mask) }
}

impl Call_2 for BitVectorRemoveClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        BitVectorRemoveClosure_2::call(this, start_w, num_words)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableBitVector {
    pub bits: BitVector,
}

impl GrowableBitVector {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { BitVector::construct(&raw mut (*this).bits); }

    #[inline]
    pub unsafe fn construct_with_length(this: *mut Self, length: i32, zone: *mut Zone) {
        BitVector::construct_with_length(&raw mut (*this).bits, length, zone);
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, value: i32, zone: *mut Zone) {
        if !Self::in_bits_range(this, value) {
            Self::grow(this, value, zone);
        }
        BitVector::add(&raw mut (*this).bits, value);
    }

    #[inline]
    pub unsafe fn add_growable_bit_vector(this: *mut Self, other: *const Self, zone: *mut Zone) {
        if Self::length(other) == 0 {
            return;
        }
        let max = Self::length(other).wrapping_sub(1);
        if !Self::in_bits_range(this, max) {
            Self::grow(this, max, zone);
        }
        BitVector::union_(&raw mut (*this).bits, &raw const (*other).bits);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { BitVector::clear(&raw mut (*this).bits); }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { BitVector::length(&raw const (*this).bits) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> BitVectorIterator { BitVector::begin(&raw const (*this).bits) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> BitVectorIterator { BitVector::end(&raw const (*this).bits) }

    pub const INITIAL_LENGTH: i32 = 1024;

    /// The allocated size is always a power of two, and needs to be strictly
    /// bigger than the biggest contained value.
    pub const MAX_SUPPORTED_VALUE: i32 = (1 << 30) - 1;

    #[inline]
    pub unsafe fn in_bits_range(this: *const Self, value: i32) -> bool {
        BitVector::length(&raw const (*this).bits) > value
    }

    #[inline(never)]
    pub unsafe fn grow(this: *mut Self, needed_value: i32, zone: *mut Zone) {
        // Ensure that {std::bit_ceil} does not overflow {int} range.
        let _cmp = cmp_ge_impl_i32(Self::MAX_SUPPORTED_VALUE, needed_value);
        rt::check!(_cmp, v8_fatal, c"kMaxSupportedValue >= needed_value");
        let new_length = Self::INITIAL_LENGTH.max(bit_ceil::<u32>(needed_value.wrapping_add(1) as u32) as i32);
        BitVector::resize(&raw mut (*this).bits, new_length, zone);
    }
}

impl BitVector {
    pub unsafe fn count(this: *const Self) -> i32 {
        let accumulate_popcnt = CountClosure { _empty: 0 };
        accumulate_usize((*this).data_begin, (*this).data_end, 0, accumulate_popcnt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountClosure {
    pub _empty: u8,
}

impl CountClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, cnt: i32, word: usize) -> i32 {
        cnt.wrapping_add(count_population_usize(word) as i32)
    }
}
