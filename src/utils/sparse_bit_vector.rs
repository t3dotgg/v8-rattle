// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/sparse-bit-vector.h

use crate::lib::algorithm::{all_of_2, copy};
use crate::lib::iterator::{begin, end};
use crate::lib::utility::pair;
use crate::src::base::bits::count_trailing_zeros;
use crate::src::common::globals::{BITS_PER_BYTE, SYSTEM_POINTER_SIZE};
use crate::src::copies::lib::algorithm::transform_usize;
use crate::src::copies::lib::functional::bit_or;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// A sparse bit vector implementation optimized for small sizes.
/// For up to {NUM_BITS_PER_SEGMENT} bits, no additional storage is needed, and
/// accesses should be nearly as fast as {BitVector}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVector {
    pub first_segment: SparseBitVectorSegment,
    pub zone: Ptr<Zone>,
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
    pub next: Ptr<SparseBitVectorSegment>,
}

impl SparseBitVectorSegment {
    #[inline]
    pub unsafe fn empty(&self) -> bool {
        all_of_2(begin(self.words.p()), end(self.words.p()), EmptyClosure { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyClosure {
    pub _empty: u8,
}

impl EmptyClosure {
    #[inline]
    pub unsafe fn call(&self, segment: usize) -> bool { segment == 0 }
}

/// An iterator to iterate all set bits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorIterator {
    pub segment: Ptr<SparseBitVectorSegment>,
    pub bit_in_segment: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorIteratorEndTag {
    pub _empty: u8,
}

impl SparseBitVectorIterator {
    #[inline]
    pub unsafe fn new(p1: SparseBitVectorIteratorEndTag) -> Self { Self { segment: Ptr::null(), bit_in_segment: 0 } }

    #[inline]
    pub unsafe fn from_sparse_bit_vector_segment(mut segment: Ptr<SparseBitVectorSegment>) -> Self {
        let mut this = Self { segment: Ptr::null(), bit_in_segment: 0 };
        // {segment} is {&first_segment}, so cannot be null initially.
        loop {
            for word in 0..SparseBitVector::NUM_WORDS_PER_SEGMENT {
                if *segment.words.p().cast::<usize>().offset(word as isize) == 0 {
                    continue;
                }
                let bit_in_word = count_trailing_zeros(*segment.words.p().cast::<usize>().offset(word as isize)) as i32;
                this.segment = segment;
                this.bit_in_segment = (word * SparseBitVector::BITS_PER_WORD).wrapping_add(bit_in_word);
                return this;
            }
            segment = segment.next;
            if segment.is_null() {
                break;
            }
        }
        rt::dcheck!(!this.segment.is_null() || this.eq(Self::new(SparseBitVectorIteratorEndTag { _empty: 0 })));
        rt::dcheck!(
            this.segment.is_null()
                || SparseBitVector::contains_sparse_bit_vector_segment(
                    this.segment,
                    this.segment.offset.wrapping_add(this.bit_in_segment)
                )
        );
        this
    }

    #[inline]
    pub unsafe fn deref(self) -> i32 {
        rt::dcheck!(!self.segment.is_null());
        let offset = self.segment.offset.wrapping_add(self.bit_in_segment);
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
    pub unsafe fn inc(&self) {
        let mut word = self.bit_in_segment / SparseBitVector::BITS_PER_WORD;
        let mut bit_in_word = self.bit_in_segment % SparseBitVector::BITS_PER_WORD;
        if bit_in_word < SparseBitVector::BITS_PER_WORD - 1 {
            let remaining_bits = *self.segment.words.p().cast::<usize>().offset(word as isize)
                & usize::MAX.wrapping_shl((1 + bit_in_word) as u32);
            if remaining_bits != 0 {
                let next_bit_in_word = count_trailing_zeros(remaining_bits) as i32;
                rt::dcheck!(bit_in_word < next_bit_in_word);
                self.m().bit_in_segment =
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
                    if *self.segment.words.p().cast::<usize>().offset(word as isize) == 0 {
                        break 'next;
                    }
                    bit_in_word =
                        count_trailing_zeros(*self.segment.words.p().cast::<usize>().offset(word as isize)) as i32;
                    self.m().bit_in_segment =
                        word.wrapping_mul(SparseBitVector::BITS_PER_WORD).wrapping_add(bit_in_word);
                    return;
                }
                word += 1;
            }
            self.m().segment = self.segment.next;
            word = 0;
            if self.segment.is_null() {
                break;
            }
        }
        // If we reach here, there are no more bits.
        self.m().bit_in_segment = 0;
        rt::dcheck!((*self).eq(Self::new(SparseBitVectorIteratorEndTag { _empty: 0 })));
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
        Self { offset: 0, words: [0; SparseBitVector::NUM_WORDS_PER_SEGMENT as usize], next: Ptr::null() }
    }
}

impl SparseBitVector {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { first_segment: SparseBitVectorSegment::new(), zone } }

    #[inline(always)]
    pub unsafe fn contains(&self, i: i32) -> bool {
        rt::dcheck!(0 <= i);
        let mut segment = self.first_segment.p();
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::NUM_BITS_PER_SEGMENT {
            loop {
                segment = segment.next;
                if segment.is_null() {
                    return false;
                }
                if segment.offset > i - Self::NUM_BITS_PER_SEGMENT {
                    break;
                }
            }
            if segment.offset > i {
                return false;
            }
        }
        Self::contains_sparse_bit_vector_segment(segment, i)
    }

    /// Returns whether {i} wasn't in the set before.
    #[inline(always)]
    pub unsafe fn add(&self, i: i32) -> bool {
        rt::dcheck!(0 <= i);
        let mut last: Ptr<SparseBitVectorSegment> = Ptr::null();
        let mut segment = self.first_segment.p();
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::NUM_BITS_PER_SEGMENT {
            loop {
                last = segment;
                segment = segment.next;
                if segment.is_null() {
                    self.insert_bit_after(last, i);
                    return true;
                }
                if segment.offset > i - Self::NUM_BITS_PER_SEGMENT {
                    break;
                }
            }
            if segment.offset > i {
                self.insert_bit_after(last, i);
                return true;
            }
        }
        Self::set(segment, i)
    }

    /// Returns whether {i} was in the set.
    #[inline(always)]
    pub unsafe fn remove(&self, i: i32) -> bool {
        rt::dcheck!(0 <= i);
        let mut segment = self.first_segment.p();
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::NUM_BITS_PER_SEGMENT {
            loop {
                segment = segment.next;
                if segment.is_null() {
                    return false;
                }
                if segment.offset > i - Self::NUM_BITS_PER_SEGMENT {
                    break;
                }
            }
            if segment.offset > i {
                return false;
            }
        }
        Self::unset(segment, i)
    }

    /// Calls {function(i)} for each {i} that is in {a} and not in {b}.
    #[inline]
    pub unsafe fn for_each_in_difference(a: Ptr<Self>, b: Ptr<Self>, function: impl Fn(i32) + Copy) {
        let mut other = b.first_segment.p();
        let mut segment = a.first_segment.p();
        while !segment.is_null() {
            while !other.is_null() && other.offset < segment.offset {
                other = other.next;
            }
            let both = !other.is_null() && other.offset == segment.offset;
            for word in 0..Self::NUM_WORDS_PER_SEGMENT {
                let mut bits = *segment.words.p().cast::<usize>().offset(word as isize);
                if both {
                    bits &= !*other.words.p().cast::<usize>().offset(word as isize);
                }
                while bits != 0 {
                    function(
                        segment
                            .offset
                            .wrapping_add(word * Self::BITS_PER_WORD)
                            .wrapping_add(count_trailing_zeros(bits) as i32),
                    );
                    bits &= bits.wrapping_sub(1);
                }
            }
            segment = segment.next;
        }
    }

    #[inline]
    pub unsafe fn union_(&self, other: Ptr<Self>) {
        // Always remember the segment before {segment}, because we sometimes need
        // to insert *before* {segment}, but we have to backlinks.
        let mut last: Ptr<SparseBitVectorSegment> = Ptr::null();
        let mut segment = self.first_segment.p();
        // Iterate all segments in {other}, merging with with existing segments in
        // {this}, or inserting new segments when needed.
        let mut other_segment = other.first_segment.p();
        while !other_segment.is_null() {
            // Find the first segment whose offset is >= {other_segment}'s offset.
            while !segment.is_null() && segment.offset < other_segment.offset {
                last = segment;
                segment = segment.next;
            }
            // Now either merge {other_segment} into {segment}, or insert between
            // {last} and {segment}.
            if !segment.is_null() && segment.offset == other_segment.offset {
                transform_usize(
                    begin(segment.words.p()),
                    end(segment.words.p()),
                    begin(other_segment.words.p()),
                    begin(segment.words.p()),
                    bit_or { _empty: 0 },
                );
            } else if !other_segment.empty() {
                rt::dcheck!(last.offset < other_segment.offset);
                let new_segment = self.zone.make(SparseBitVectorSegment::new());
                new_segment.m().offset = other_segment.offset;
                copy::<_, _, usize>(
                    begin(other_segment.words.p()),
                    end(other_segment.words.p()),
                    begin(new_segment.words.p()),
                );
                self.insert_segment_after(last, new_segment);
                last = new_segment;
            }
            other_segment = other_segment.next;
        }
    }

    #[inline]
    pub unsafe fn begin(&self) -> SparseBitVectorIterator {
        SparseBitVectorIterator::from_sparse_bit_vector_segment(self.first_segment.p())
    }

    #[inline]
    pub unsafe fn end(&self) -> SparseBitVectorIterator {
        SparseBitVectorIterator::new(SparseBitVectorIteratorEndTag { _empty: 0 })
    }

    #[inline]
    pub unsafe fn get_word_and_bit_in_word(segment: Ptr<SparseBitVectorSegment>, i: i32) -> pair<i32, i32> {
        rt::dcheck!(segment.offset <= i);
        rt::dcheck!(segment.offset.wrapping_add(Self::NUM_BITS_PER_SEGMENT) > i);
        let bit_in_segment = i.wrapping_sub(segment.offset);
        pair::with_u1(bit_in_segment / Self::BITS_PER_WORD, bit_in_segment % Self::BITS_PER_WORD)
    }

    #[inline(never)]
    pub unsafe fn insert_bit_after(&self, mut segment: Ptr<SparseBitVectorSegment>, i: i32) {
        // Search for an empty segment to reuse.
        let mut new_segment: Ptr<SparseBitVectorSegment> = Ptr::null();
        let mut prev = self.first_segment.p();
        while !prev.next.is_null() {
            let curr = prev.next;
            if curr.empty() {
                prev.m().next = curr.next;
                curr.m().next = Ptr::null();
                new_segment = curr;
                // If {segment} itself was empty and unlinked, insert after {prev}.
                if curr == segment {
                    segment = prev;
                }
                break;
            }
            prev = prev.next;
        }
        if new_segment.is_null() {
            new_segment = self.zone.make(SparseBitVectorSegment::new());
        }
        new_segment.m().offset = i / Self::NUM_BITS_PER_SEGMENT * Self::NUM_BITS_PER_SEGMENT;
        Self::set(new_segment, i);
        self.insert_segment_after(segment, new_segment);
        rt::dcheck!(self.contains(i));
    }

    #[inline]
    pub unsafe fn insert_segment_after(
        &self,
        segment: Ptr<SparseBitVectorSegment>,
        new_segment: Ptr<SparseBitVectorSegment>,
    ) {
        rt::dcheck!(!segment.is_null());
        rt::dcheck!(segment.offset < new_segment.offset);
        Self::insert_after(segment, new_segment);
        // DCHECK(check_consistency(segment));
        // DCHECK(check_consistency(new_segment));
    }

    #[inline]
    pub unsafe fn contains_sparse_bit_vector_segment(segment: Ptr<SparseBitVectorSegment>, i: i32) -> bool {
        let pair { first: word, second: bit } = Self::get_word_and_bit_in_word(segment, i);
        ((*segment.words.p().cast::<usize>().offset(word as isize)).wrapping_shr(bit as u32) & 1) != 0
    }

    #[inline]
    pub unsafe fn set(segment: Ptr<SparseBitVectorSegment>, i: i32) -> bool {
        let pair { first: word, second: bit } = Self::get_word_and_bit_in_word(segment, i);
        let old = *segment.words.p().cast::<usize>().offset(word as isize);
        *segment.words.p().cast::<usize>().offset(word as isize).m() = old | 1usize.wrapping_shl(bit as u32);
        (old.wrapping_shr(bit as u32) & 1) == 0
    }

    #[inline]
    pub unsafe fn unset(segment: Ptr<SparseBitVectorSegment>, i: i32) -> bool {
        let pair { first: word, second: bit } = Self::get_word_and_bit_in_word(segment, i);
        let old = *segment.words.p().cast::<usize>().offset(word as isize);
        *segment.words.p().cast::<usize>().offset(word as isize).m() = old & !1usize.wrapping_shl(bit as u32);
        (old.wrapping_shr(bit as u32) & 1) != 0
    }

    #[inline]
    pub unsafe fn insert_after(segment: Ptr<SparseBitVectorSegment>, new_next: Ptr<SparseBitVectorSegment>) {
        rt::dcheck!(new_next.next.is_null());
        rt::dcheck!(segment.offset < new_next.offset);
        new_next.m().next = segment.next;
        segment.m().next = new_next;
    }
}
