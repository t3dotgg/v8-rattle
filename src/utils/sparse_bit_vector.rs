// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/sparse-bit-vector.h

use std::ptr;
use crate::lib::algorithm::{all_of_2, copy};
use crate::lib::iterator::{begin, begin_const, end, end_const};
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::lib::utility::pair;
use crate::src::base::bits::count_trailing_zeros;
use crate::src::common::globals::{BITS_PER_BYTE, SYSTEM_POINTER_SIZE};
use crate::src::copies::lib::algorithm::transform_usize;
use crate::src::copies::lib::functional::bit_or;
use crate::src::zone::zone::Zone;

/// A sparse bit vector implementation optimized for small sizes.
/// For up to {NUM_BITS_PER_SEGMENT} bits, no additional storage is needed, and
/// accesses should be nearly as fast as {BitVector}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVector {
    pub first_segment: SparseBitVectorSegment,
    pub zone: *mut Zone,
}
// Check that {Segment}s are nicely aligned, for (hopefully) better cache line
// alignment.
const _: () = assert!(size_of::<SparseBitVectorSegment>() == (8 * SYSTEM_POINTER_SIZE) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorSegment {
    /// Offset of the first bit in this segment.
    pub offset: i32,
    /// {words} covers bits [{offset}, {offset + NUM_BITS_PER_SEGMENT}).
    pub words: [usize; SparseBitVector::NUM_WORDS_PER_SEGMENT as usize],
    /// The next segment (with strict larger offset), or {nullptr}.
    pub next: *mut SparseBitVectorSegment,
}

impl SparseBitVectorSegment {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        all_of_2(begin_const(&raw const (*this).words), end_const(&raw const (*this).words), EmptyClosure { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyClosure {
    pub _empty: u8,
}

impl EmptyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, segment: usize) -> bool { segment == 0 }
}

/// An iterator to iterate all set bits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorIterator {
    pub segment: *const SparseBitVectorSegment,
    pub bit_in_segment: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorIteratorEndTag {
    pub _empty: u8,
}

impl SparseBitVectorIterator {
    #[inline]
    pub unsafe fn new(p1: SparseBitVectorIteratorEndTag) -> Self { Self { segment: ptr::null(), bit_in_segment: 0 } }

    #[inline]
    pub unsafe fn from_sparse_bit_vector_segment(mut segment: *const SparseBitVectorSegment) -> Self {
        let mut this = Self { segment: ptr::null(), bit_in_segment: 0 };
        // {segment} is {&first_segment}, so cannot be null initially.
        loop {
            for word in 0..SparseBitVector::NUM_WORDS_PER_SEGMENT {
                if *(&raw const (*segment).words as *const usize).offset(word as isize) == 0 {
                    continue;
                }
                let bit_in_word =
                    count_trailing_zeros(*(&raw const (*segment).words as *const usize).offset(word as isize)) as i32;
                this.segment = segment;
                this.bit_in_segment = (word * SparseBitVector::BITS_PER_WORD).wrapping_add(bit_in_word);
                return this;
            }
            segment = (*segment).next;
            if segment.is_null() {
                break;
            }
        }
        rt::dcheck!(!this.segment.is_null() || this.eq(Self::new(SparseBitVectorIteratorEndTag { _empty: 0 })));
        rt::dcheck!(
            this.segment.is_null()
                || SparseBitVector::contains_sparse_bit_vector_segment(
                    this.segment,
                    (*this.segment).offset.wrapping_add(this.bit_in_segment)
                )
        );
        this
    }

    #[inline]
    pub unsafe fn deref(self) -> i32 {
        rt::dcheck!(!self.segment.is_null());
        let offset = (*self.segment).offset.wrapping_add(self.bit_in_segment);
        rt::dcheck!(SparseBitVector::contains_sparse_bit_vector_segment(self.segment, offset));
        offset
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.segment == other.segment && self.bit_in_segment == other.bit_in_segment
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) {
        let mut word = (*this).bit_in_segment / SparseBitVector::BITS_PER_WORD;
        let mut bit_in_word = (*this).bit_in_segment % SparseBitVector::BITS_PER_WORD;
        if bit_in_word < SparseBitVector::BITS_PER_WORD - 1 {
            let remaining_bits = *(&raw const (*(*this).segment).words as *const usize).offset(word as isize)
                & usize::MAX.wrapping_shl((1 + bit_in_word) as u32);
            if remaining_bits != 0 {
                let next_bit_in_word = count_trailing_zeros(remaining_bits) as i32;
                rt::dcheck!(bit_in_word < next_bit_in_word);
                (*this).bit_in_segment =
                    word.wrapping_mul(SparseBitVector::BITS_PER_WORD).wrapping_add(next_bit_in_word);
                return;
            }
        }
        // No remaining bits in the current word. Search in succeeding words and
        // segments.
        word = word.wrapping_add(1);
        loop {
            while word < SparseBitVector::NUM_WORDS_PER_SEGMENT {
                'next: {
                    if *(&raw const (*(*this).segment).words as *const usize).offset(word as isize) == 0 {
                        break 'next;
                    }
                    bit_in_word = count_trailing_zeros(
                        *(&raw const (*(*this).segment).words as *const usize).offset(word as isize),
                    ) as i32;
                    (*this).bit_in_segment =
                        word.wrapping_mul(SparseBitVector::BITS_PER_WORD).wrapping_add(bit_in_word);
                    return;
                }
                word += 1;
            }
            (*this).segment = (*(*this).segment).next;
            word = 0;
            if (*this).segment.is_null() {
                break;
            }
        }
        // If we reach here, there are no more bits.
        (*this).bit_in_segment = 0;
        rt::dcheck!((*this).eq(Self::new(SparseBitVectorIteratorEndTag { _empty: 0 })));
    }
}

impl SparseBitVector {
    /// 6 words for the bits plus {offset} plus {next} will be 8 machine words per
    /// {Segment}. Most bit vectors are expected to fit in that single {Segment}.
    pub const NUM_WORDS_PER_SEGMENT: i32 = 6;

    pub const BITS_PER_WORD: i32 = BITS_PER_BYTE * SYSTEM_POINTER_SIZE;

    pub const NUM_BITS_PER_SEGMENT: i32 = Self::BITS_PER_WORD * Self::NUM_WORDS_PER_SEGMENT;
}

impl SparseBitVectorSegment {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { offset: 0, words: [0; SparseBitVector::NUM_WORDS_PER_SEGMENT as usize], next: ptr::null_mut() }
    }
}

impl SparseBitVector {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { first_segment: SparseBitVectorSegment::new(), zone } }

    #[inline(always)]
    pub unsafe fn contains(this: *const Self, i: i32) -> bool {
        rt::dcheck!(0 <= i);
        let mut segment = &raw const (*this).first_segment;
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::NUM_BITS_PER_SEGMENT {
            loop {
                segment = (*segment).next;
                if segment.is_null() {
                    return false;
                }
                if (*segment).offset > i - Self::NUM_BITS_PER_SEGMENT {
                    break;
                }
            }
            if (*segment).offset > i {
                return false;
            }
        }
        Self::contains_sparse_bit_vector_segment(segment, i)
    }

    #[inline(always)]
    pub unsafe fn add(this: *mut Self, i: i32) {
        rt::dcheck!(0 <= i);
        let mut last: *mut SparseBitVectorSegment = ptr::null_mut();
        let mut segment = &raw mut (*this).first_segment;
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::NUM_BITS_PER_SEGMENT {
            loop {
                last = segment;
                segment = (*segment).next;
                if segment.is_null() {
                    Self::insert_bit_after(this, last, i);
                    return;
                }
                if (*segment).offset > i - Self::NUM_BITS_PER_SEGMENT {
                    break;
                }
            }
            if (*segment).offset > i {
                Self::insert_bit_after(this, last, i);
                return;
            }
        }
        Self::set(segment, i);
    }

    #[inline(always)]
    pub unsafe fn remove(this: *mut Self, i: i32) {
        rt::dcheck!(0 <= i);
        let mut segment = &raw mut (*this).first_segment;
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::NUM_BITS_PER_SEGMENT {
            loop {
                segment = (*segment).next;
                if segment.is_null() {
                    return;
                }
                if (*segment).offset > i - Self::NUM_BITS_PER_SEGMENT {
                    break;
                }
            }
            if (*segment).offset > i {
                return;
            }
        }
        Self::unset(segment, i);
    }

    #[inline]
    pub unsafe fn union_(this: *mut Self, other: *const Self) {
        // Always remember the segment before {segment}, because we sometimes need
        // to insert *before* {segment}, but we have to backlinks.
        let mut last: *mut SparseBitVectorSegment = ptr::null_mut();
        let mut segment = &raw mut (*this).first_segment;
        // Iterate all segments in {other}, merging with with existing segments in
        // {this}, or inserting new segments when needed.
        let mut other_segment = &raw const (*other).first_segment;
        while !other_segment.is_null() {
            // Find the first segment whose offset is >= {other_segment}'s offset.
            while !segment.is_null() && (*segment).offset < (*other_segment).offset {
                last = segment;
                segment = (*segment).next;
            }
            // Now either merge {other_segment} into {segment}, or insert between
            // {last} and {segment}.
            if !segment.is_null() && (*segment).offset == (*other_segment).offset {
                transform_usize(
                    begin(&raw mut (*segment).words),
                    end(&raw mut (*segment).words),
                    begin_const(&raw const (*other_segment).words),
                    begin(&raw mut (*segment).words),
                    bit_or { _empty: 0 },
                );
            } else if !SparseBitVectorSegment::empty(other_segment) {
                rt::dcheck!((*last).offset < (*other_segment).offset);
                let new_segment = Zone::make((*this).zone, SparseBitVectorSegment::new());
                (*new_segment).offset = (*other_segment).offset;
                copy::<_, _, *const usize>(
                    begin_const(&raw const (*other_segment).words),
                    end_const(&raw const (*other_segment).words),
                    begin(&raw mut (*new_segment).words),
                );
                Self::insert_segment_after(this, last, new_segment);
                last = new_segment;
            }
            other_segment = (*other_segment).next;
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> SparseBitVectorIterator {
        SparseBitVectorIterator::from_sparse_bit_vector_segment(&raw const (*this).first_segment)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SparseBitVectorIterator {
        SparseBitVectorIterator::new(SparseBitVectorIteratorEndTag { _empty: 0 })
    }

    #[inline]
    pub unsafe fn get_word_and_bit_in_word(segment: *const SparseBitVectorSegment, i: i32) -> pair<i32, i32> {
        rt::dcheck!((*segment).offset <= i);
        rt::dcheck!((*segment).offset.wrapping_add(Self::NUM_BITS_PER_SEGMENT) > i);
        let bit_in_segment = i.wrapping_sub((*segment).offset);
        pair::with_u1(bit_in_segment / Self::BITS_PER_WORD, bit_in_segment % Self::BITS_PER_WORD)
    }

    #[inline(never)]
    pub unsafe fn insert_bit_after(this: *mut Self, mut segment: *mut SparseBitVectorSegment, i: i32) {
        // Search for an empty segment to reuse.
        let mut new_segment: *mut SparseBitVectorSegment = ptr::null_mut();
        let mut prev = &raw mut (*this).first_segment;
        while !(*prev).next.is_null() {
            let curr = (*prev).next;
            if SparseBitVectorSegment::empty(curr) {
                (*prev).next = (*curr).next;
                (*curr).next = ptr::null_mut();
                new_segment = curr;
                // If {segment} itself was empty and unlinked, insert after {prev}.
                if curr == segment {
                    segment = prev;
                }
                break;
            }
            prev = (*prev).next;
        }
        if new_segment.is_null() {
            new_segment = Zone::make((*this).zone, SparseBitVectorSegment::new());
        }
        (*new_segment).offset = i / Self::NUM_BITS_PER_SEGMENT * Self::NUM_BITS_PER_SEGMENT;
        Self::set(new_segment, i);
        Self::insert_segment_after(this, segment, new_segment);
        rt::dcheck!(Self::contains(this, i));
    }

    #[inline]
    pub unsafe fn insert_segment_after(
        this: *mut Self,
        segment: *mut SparseBitVectorSegment,
        new_segment: *mut SparseBitVectorSegment,
    ) {
        rt::dcheck!(!segment.is_null());
        rt::dcheck!((*segment).offset < (*new_segment).offset);
        Self::insert_after(segment, new_segment);
        // DCHECK(check_consistency(segment));
        // DCHECK(check_consistency(new_segment));
    }

    #[inline]
    pub unsafe fn contains_sparse_bit_vector_segment(segment: *const SparseBitVectorSegment, i: i32) -> bool {
        let pair { first: word, second: bit } = Self::get_word_and_bit_in_word(segment, i);
        ((*(&raw const (*segment).words as *const usize).offset(word as isize)).wrapping_shr(bit as u32) & 1) != 0
    }

    #[inline]
    pub unsafe fn set(segment: *mut SparseBitVectorSegment, i: i32) -> bool {
        let pair { first: word, second: bit } = Self::get_word_and_bit_in_word(segment, i);
        let p = (&raw mut (*segment).words as *mut usize).offset(word as isize);
        *p |= 1usize.wrapping_shl(bit as u32);
        *p != 0
    }

    #[inline]
    pub unsafe fn unset(segment: *mut SparseBitVectorSegment, i: i32) -> bool {
        let pair { first: word, second: bit } = Self::get_word_and_bit_in_word(segment, i);
        let p = (&raw mut (*segment).words as *mut usize).offset(word as isize);
        *p &= !1usize.wrapping_shl(bit as u32);
        *p != 0
    }

    #[inline]
    pub unsafe fn insert_after(segment: *mut SparseBitVectorSegment, new_next: *mut SparseBitVectorSegment) {
        rt::dcheck!((*new_next).next.is_null());
        rt::dcheck!((*segment).offset < (*new_next).offset);
        (*new_next).next = (*segment).next;
        (*segment).next = new_next;
    }
}

rt::forward!(EmptyClosure as CallWithArgsAndArgs<usize, bool, usize, (), 0, 0, 0>: call(this: *const Self, segment: usize) -> bool = Self::call);
