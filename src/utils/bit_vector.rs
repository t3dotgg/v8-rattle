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
use crate::src::copies::base::macros::round_down_with_isize_i32;
use crate::src::copies::lib::algorithm::{all_of_usize, fill_n_usize, fill_usize};
use crate::src::copies::lib::functional::logical_not;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector {
    pub length: i32,
    pub data: DataStorage,
    pub data_begin: Ptr<usize>,
    pub data_end: Ptr<usize>,
}

/// IteratorBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBase {
    pub ptr: Ptr<usize>,
    pub end: Ptr<usize>,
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
    // DCHECK_NE(end, ptr);
    // DCHECK(target->Contains(current_index));
    pub unsafe fn deref(&self) -> i32 { self.current_index }

    #[inline]
    // DCHECK_EQ(target, other.target);
    // DCHECK_EQ(end, other.end);
    // DCHECK_IMPLIES(current_index == other.current_index, ptr == other.ptr);
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { self.current_index == other.current_index }

    #[inline]
    pub unsafe fn new(target: Ptr<BitVector>, ptr: Ptr<usize>, end: Ptr<usize>, current_index: i32) -> Self {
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

rt::derives!(BitVectorIterator, base: IteratorBase);

impl BitVectorIterator {
    #[inline]
    pub unsafe fn inc(&self) {
        let bit_in_word = self.current_index & (BitVector::DATA_BITS - 1);
        if bit_in_word < BitVector::DATA_BITS - 1 {
            let remaining_bits = *self.ptr >> (bit_in_word + 1);
            if remaining_bits != 0 {
                let next_bit_in_word = count_trailing_zeros(remaining_bits) as i32;
                self.m().current_index = self.current_index.wrapping_add(next_bit_in_word.wrapping_add(1));
                return;
            }
        }
        // Move {current_index} down to the beginning of the current word, before
        // starting to search for the next non-empty word.
        self.m().current_index = round_down_with_isize_i32(self.current_index, BitVector::DATA_BITS as isize);
        loop {
            self.m().ptr = self.ptr.add(1);
            self.m().current_index = self.current_index.wrapping_add(BitVector::DATA_BITS);
            if self.ptr == self.end {
                return;
            }
            if *self.ptr != 0 {
                break;
            }
        }
        let trailing_zeros = count_trailing_zeros(*self.ptr) as usize;
        self.m().current_index = self.current_index.wrapping_add(trailing_zeros as i32);
    }

    #[inline]
    pub unsafe fn new(target: Ptr<BitVector>, p2: IteratorBaseStartTag) -> Self {
        let mut this = Self { base: IteratorBase::new(target, target.data_begin, target.data_end, 0) };
        rt::dcheck!(this.ptr < this.end);
        while *this.ptr == 0 {
            this.ptr = this.ptr.add(1);
            this.current_index = this.current_index.wrapping_add(BitVector::DATA_BITS);
            if this.ptr == this.end {
                return this;
            }
        }
        this.current_index = this.current_index.wrapping_add(count_trailing_zeros(*this.ptr) as i32);
        this
    }

    #[inline]
    pub unsafe fn new_end_tag(target: Ptr<BitVector>, p2: IteratorBaseEndTag) -> Self {
        Self {
            base: IteratorBase::new(
                target,
                target.data_end,
                target.data_end,
                target.data_length().wrapping_mul(BitVector::DATA_BITS),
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

rt::derives!(BitVectorReverseIterator, base: IteratorBase);

impl BitVectorReverseIterator {
    #[inline]
    pub unsafe fn inc(&self) {
        let bit_in_word = self.current_index & (BitVector::DATA_BITS - 1);
        if bit_in_word > 0 {
            rt::dcheck!(0 != (*self.ptr & (1 << bit_in_word)));
            let remaining_bits = *self.ptr << (BitVector::DATA_BITS - bit_in_word);
            if remaining_bits != 0 {
                let next_bit_in_word = count_leading_zeros_usize(remaining_bits) as i32;
                self.m().current_index = self.current_index.wrapping_sub(next_bit_in_word.wrapping_add(1));
                return;
            }
        }
        // Move {current_index} down to the end of the next lower word, before
        // starting to search for the next non-empty word.
        self.m().current_index =
            round_down_with_isize_i32(self.current_index, BitVector::DATA_BITS as isize).wrapping_sub(1);
        self.m().ptr = self.ptr.sub(1);
        if self.ptr == self.end {
            return;
        }
        while *self.ptr == 0 {
            self.m().ptr = self.ptr.sub(1);
            self.m().current_index = self.current_index.wrapping_sub(BitVector::DATA_BITS);
            if self.ptr == self.end {
                return;
            }
        }
        let leading_zeros = count_leading_zeros_usize(*self.ptr) as usize;
        self.m().current_index = self.current_index.wrapping_sub(leading_zeros as i32);
    }

    #[inline]
    pub unsafe fn new(target: Ptr<BitVector>, p2: IteratorBaseStartTag) -> Self {
        let mut this = Self {
            base: IteratorBase::new(
                target,
                target.data_end.sub(1),
                target.data_begin.sub(1),
                target.data_length().wrapping_mul(BitVector::DATA_BITS).wrapping_sub(1),
            ),
        };
        rt::dcheck!(this.ptr > this.end);
        while *this.ptr == 0 {
            this.ptr = this.ptr.sub(1);
            this.current_index = this.current_index.wrapping_sub(BitVector::DATA_BITS);
            if this.ptr == this.end {
                return this;
            }
        }
        this.current_index = this.current_index.wrapping_sub(count_leading_zeros_usize(*this.ptr) as i32);
        this
    }

    #[inline]
    pub unsafe fn new_end_tag(target: Ptr<BitVector>, p2: IteratorBaseEndTag) -> Self {
        Self { base: IteratorBase::new(target, target.data_begin.sub(1), target.data_begin.sub(1), -1) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataStorage {
    /// valid if >1 machine word is needed
    pub ptr: Ptr<usize>,
}

impl DataStorage {
    /// valid if <=1 machine word is needed
    #[inline(always)]
    pub unsafe fn inline(&self) -> Ptr<usize> { Ptr::new(&raw const self.ptr as *mut usize) }
}

impl DataStorage {
    #[inline]
    pub unsafe fn new(value: usize) -> Self {
        let this = Self { ptr: Ptr::null() };
        *this.inline().m() = value;
        this
    }
}

impl BitVector {
    pub const DATA_BITS: i32 = BITS_PER_SYSTEM_POINTER;

    pub const DATA_BIT_SHIFT: i32 = BITS_PER_SYSTEM_POINTER_LOG2;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().length = 0;
        self.m().data = DataStorage::new(0);
        self.m().data_begin = self.data.inline();
        self.m().data_end = self.data.inline().add(1);
    }

    #[inline]
    pub unsafe fn construct_with_length(&self, length: i32, zone: Ptr<Zone>) {
        self.m().length = length;
        self.m().data = DataStorage::new(0);
        self.m().data_begin = self.data.inline();
        self.m().data_end = self.data.inline().add(1);
        rt::dcheck!(0 <= length);
        let data_length = length.wrapping_add(Self::DATA_BITS).wrapping_sub(1) >> Self::DATA_BIT_SHIFT;
        if data_length > 1 {
            self.m().data.ptr = zone.allocate_array::<usize>(data_length as usize);
            fill_n_usize(self.data.ptr, data_length, Ptr::to(&mut 0));
            self.m().data_begin = self.data.ptr;
            self.m().data_end = self.data_begin.offset(data_length as isize);
        }
    }

    #[inline]
    pub unsafe fn construct_with_other(&self, other: Ptr<Self>, zone: Ptr<Zone>) {
        self.m().length = other.length;
        self.m().data = DataStorage::new(*other.data.inline());
        self.m().data_begin = self.data.inline();
        self.m().data_end = self.data.inline().add(1);
        if !other.is_inline() {
            let data_length = other.data_length();
            rt::dcheck!(1 < data_length);
            self.m().data.ptr = zone.allocate_array::<usize>(data_length as usize);
            self.m().data_begin = self.data.ptr;
            self.m().data_end = self.data_begin.offset(data_length as isize);
            copy_n(other.data_begin, data_length, self.data_begin);
        }
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().length = 0;
        self.m().data = DataStorage::new(0);
        self.m().data_begin = self.data.inline();
        self.m().data_end = self.data.inline().add(1);
        self.assign_move(other);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().length = other.length;
        self.m().data = other.data;
        if other.is_inline() {
            self.m().data_begin = self.data.inline();
            self.m().data_end = self.data_begin.offset(other.data_length() as isize);
        } else {
            self.m().data_begin = other.data_begin;
            self.m().data_end = other.data_end;
            // Reset other to inline.
            other.m().length = 0;
            other.m().data_begin = other.data.inline();
            other.m().data_end = other.data_begin.add(1);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn copy_from(&self, other: Ptr<Self>) {
        rt::dcheck!(other.length() == self.length());
        rt::dcheck!(self.is_inline() == other.is_inline());
        copy_n(other.data_begin, self.data_length(), self.data_begin);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn copy_from_with_index(&self, other: Ptr<Self>, index: i32, count: i32) {
        rt::dcheck!(other.length() <= self.length());
        self.for_range(
            index,
            count,
            move |w: i32, mask: usize| {
                *self.data_begin.offset(w as isize).m() =
                    (*self.data_begin.offset(w as isize) & !mask) | (*other.data_begin.offset(w as isize) & mask);
            },
            move |start_w: i32, num_words: i32| {
                copy_n(other.data_begin.offset(start_w as isize), num_words, self.data_begin.offset(start_w as isize));
            },
        );
    }

    #[inline]
    pub unsafe fn resize(&self, new_length: i32, zone: Ptr<Zone>) {
        rt::dcheck!(new_length > self.length());
        let old_data_length = self.data_length();
        rt::dcheck!(1 <= old_data_length);
        let new_data_length = new_length.wrapping_add(Self::DATA_BITS).wrapping_sub(1) >> Self::DATA_BIT_SHIFT;
        if new_data_length > old_data_length {
            let new_data = zone.allocate_array::<usize>(new_data_length as usize);
            // Copy over the data.
            copy_n(self.data_begin, old_data_length, new_data);
            // Zero out the rest of the data.
            fill_usize(
                new_data.offset(old_data_length as isize),
                new_data.offset(new_data_length as isize),
                Ptr::to(&mut 0),
            );
            self.m().data_begin = new_data;
            self.m().data_end = new_data.offset(new_data_length as isize);
        }
        self.m().length = new_length;
    }

    #[inline]
    // DCHECK(i >= 0 && i < length());
    pub unsafe fn contains(&self, i: i32) -> bool {
        (*self.data_begin.offset(Self::word(i) as isize) & Self::bit(i)) != 0
    }

    #[inline]
    pub unsafe fn add(&self, i: i32) {
        rt::dcheck!(i >= 0 && i < self.length());
        *self.data_begin.offset(Self::word(i) as isize).m() |= Self::bit(i);
    }

    #[inline]
    pub unsafe fn add_with_count(&self, index: i32, count: i32) {
        self.for_range(
            index,
            count,
            move |w: i32, mask: usize| {
                *self.data_begin.offset(w as isize).m() |= mask;
            },
            move |start_w: i32, num_words: i32| {
                fill_n(self.data_begin.offset(start_w as isize), num_words, Ptr::to(&mut !0));
            },
        );
    }

    #[inline]
    pub unsafe fn add_all(&self) {
        if self.length() == 0 {
            return;
        }
        let partial_size = self.length() % Self::DATA_BITS;
        let bulk_size = self.data_length().wrapping_sub(if partial_size != 0 { 1 } else { 0 });
        fill_n(self.data_begin, bulk_size, Ptr::to(&mut !0));
        if partial_size != 0 {
            *self.data_begin.offset(bulk_size as isize).m() =
                (!0usize).wrapping_shr((Self::DATA_BITS - partial_size) as u32);
        }
    }

    #[inline]
    pub unsafe fn remove(&self, i: i32) {
        rt::dcheck!(i >= 0 && i < self.length());
        *self.data_begin.offset(Self::word(i) as isize).m() &= !Self::bit(i);
    }

    #[inline]
    pub unsafe fn remove_with_count(&self, index: i32, count: i32) {
        self.for_range(
            index,
            count,
            move |w: i32, mask: usize| {
                *self.data_begin.offset(w as isize).m() &= !mask;
            },
            move |start_w: i32, num_words: i32| {
                fill_n_usize(self.data_begin.offset(start_w as isize), num_words, Ptr::to(&mut 0));
            },
        );
    }

    #[inline]
    pub unsafe fn union_(&self, other: Ptr<Self>) {
        rt::dcheck!(other.length() <= self.length());
        let mut i: i32 = 0;
        while i < other.data_length() {
            *self.data_begin.offset(i as isize).m() |= *other.data_begin.offset(i as isize);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn union_is_changed(&self, other: Ptr<Self>) -> bool {
        rt::dcheck!(other.length() <= self.length());
        let mut changed = false;
        let mut i: i32 = 0;
        while i < other.data_length() {
            let old_data = *self.data_begin.offset(i as isize);
            *self.data_begin.offset(i as isize).m() |= *other.data_begin.offset(i as isize);
            if *self.data_begin.offset(i as isize) != old_data {
                changed = true;
            }
            i += 1;
        }
        changed
    }

    #[inline]
    pub unsafe fn intersect(&self, other: Ptr<Self>) {
        rt::dcheck!(other.length() == self.length());
        let mut i: i32 = 0;
        while i < self.data_length() {
            *self.data_begin.offset(i as isize).m() &= *other.data_begin.offset(i as isize);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn intersect_is_changed(&self, other: Ptr<Self>) -> bool {
        rt::dcheck!(other.length() == self.length());
        let mut changed = false;
        let mut i: i32 = 0;
        while i < self.data_length() {
            let old_data = *self.data_begin.offset(i as isize);
            *self.data_begin.offset(i as isize).m() &= *other.data_begin.offset(i as isize);
            if *self.data_begin.offset(i as isize) != old_data {
                changed = true;
            }
            i += 1;
        }
        changed
    }

    #[inline]
    pub unsafe fn is_subset_of(&self, other: Ptr<Self>) -> bool {
        rt::dcheck!(other.length() == self.length());
        for i in 0..self.data_length() {
            if (*self.data_begin.offset(i as isize) & !*other.data_begin.offset(i as isize)) != 0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn clear(&self) { fill_n_usize(self.data_begin, self.data_length(), Ptr::to(&mut 0)); }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { all_of_usize(self.data_begin, self.data_end, logical_not { _empty: 0 }) }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length }

    /// For overallocated vectors, finds the last bit to determine the used length.
    #[inline]
    pub unsafe fn used_length(&self) -> i32 {
        let last = self.rbegin();
        if last.eq(Ptr::to(&mut self.rend().base)) {
            return 0;
        }
        last.deref().wrapping_add(1)
    }

    #[inline]
    pub unsafe fn begin(&self) -> BitVectorIterator { BitVectorIterator::new(self.p(), IteratorBase::START_TAG) }

    #[inline]
    pub unsafe fn end(&self) -> BitVectorIterator { BitVectorIterator::new_end_tag(self.p(), IteratorBase::END_TAG) }

    #[inline]
    pub unsafe fn rbegin(&self) -> BitVectorReverseIterator {
        BitVectorReverseIterator::new(self.p(), IteratorBase::START_TAG)
    }

    #[inline]
    pub unsafe fn rend(&self) -> BitVectorReverseIterator {
        BitVectorReverseIterator::new_end_tag(self.p(), IteratorBase::END_TAG)
    }

    #[inline]
    pub unsafe fn for_range(
        &self,
        index: i32,
        count: i32,
        word_op: impl Fn(i32, usize) + Copy,
        full_words_op: impl Fn(i32, i32) + Copy,
    ) {
        // DCHECK_GE(index, 0);
        // DCHECK_GE(count, 0);
        // DCHECK_LE(index + count, length());
        if count == 0 {
            return;
        }
        let start_word = Self::word(index);
        let start_bit = index & (Self::DATA_BITS - 1);
        if start_bit.wrapping_add(count) <= Self::DATA_BITS {
            let mask: usize = (!0usize).wrapping_shr(Self::DATA_BITS.wrapping_sub(count) as u32) << start_bit;
            word_op(start_word, mask);
            return;
        }
        let first_mask: usize = !0 << start_bit;
        word_op(start_word, first_mask);
        let mut remaining = count.wrapping_sub(Self::DATA_BITS - start_bit);
        let mut current_word = start_word.wrapping_add(1);
        let full_words = remaining >> Self::DATA_BIT_SHIFT;
        full_words_op(current_word, full_words);
        remaining &= Self::DATA_BITS - 1;
        if remaining > 0 {
            current_word = current_word.wrapping_add(full_words);
            let last_mask: usize = (!0usize).wrapping_shr((Self::DATA_BITS - remaining) as u32);
            word_op(current_word, last_mask);
        }
    }

    #[inline]
    pub unsafe fn is_inline(&self) -> bool { self.data_begin == self.data.inline() }

    #[inline]
    pub unsafe fn data_length(&self) -> i32 { rt::ptr_diff(self.data_end, self.data_begin) as i32 }

    #[inline(always)]
    pub unsafe fn word(index: i32) -> i32 { index >> Self::DATA_BIT_SHIFT }

    #[inline(always)]
    pub unsafe fn bit(index: i32) -> usize { 1 << (index & (Self::DATA_BITS - 1)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableBitVector {
    pub bits: BitVector,
}

impl GrowableBitVector {
    #[inline]
    pub unsafe fn construct(&self) { self.bits.construct(); }

    #[inline]
    pub unsafe fn construct_with_length(&self, length: i32, zone: Ptr<Zone>) {
        self.bits.construct_with_length(length, zone);
    }

    #[inline]
    pub unsafe fn add(&self, value: i32, zone: Ptr<Zone>) {
        if !self.in_bits_range(value) {
            self.grow(value, zone);
        }
        self.bits.add(value);
    }

    #[inline]
    pub unsafe fn add_growable_bit_vector(&self, other: Ptr<Self>, zone: Ptr<Zone>) {
        if other.length() == 0 {
            return;
        }
        let max = other.length().wrapping_sub(1);
        if !self.in_bits_range(max) {
            self.grow(max, zone);
        }
        self.bits.union_(other.bits.p());
    }

    #[inline]
    pub unsafe fn clear(&self) { self.bits.clear(); }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.bits.length() }

    #[inline]
    pub unsafe fn begin(&self) -> BitVectorIterator { self.bits.begin() }

    #[inline]
    pub unsafe fn end(&self) -> BitVectorIterator { self.bits.end() }

    pub const INITIAL_LENGTH: i32 = 1024;

    /// The allocated size is always a power of two, and needs to be strictly
    /// bigger than the biggest contained value.
    pub const MAX_SUPPORTED_VALUE: i32 = (1 << 30) - 1;

    #[inline]
    pub unsafe fn in_bits_range(&self, value: i32) -> bool { self.bits.length() > value }

    #[inline(never)]
    pub unsafe fn grow(&self, needed_value: i32, zone: Ptr<Zone>) {
        rt::dcheck!(!self.in_bits_range(needed_value));
        // Ensure that {std::bit_ceil} does not overflow {int} range.
        let _cmp = Self::MAX_SUPPORTED_VALUE >= needed_value;
        rt::check!(_cmp, v8_fatal, c"kMaxSupportedValue >= needed_value");
        let new_length = Self::INITIAL_LENGTH.max(bit_ceil(needed_value.wrapping_add(1) as u32) as i32);
        self.bits.resize(new_length, zone);
    }
}

impl BitVector {
    pub unsafe fn count(&self) -> i32 {
        let accumulate_popcnt = |cnt: i32, word: usize| cnt.wrapping_add(count_population_usize(word) as i32);
        accumulate_usize(self.data_begin, self.data_end, 0, accumulate_popcnt)
    }
}
