// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/sparse-bit-vector.h

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_abaf9;
use crate::lib::__iterator::access::{
    __Cr_begin_T_23_2e67b, __Cr_begin_T_23_a9371, __Cr_end_T_28_45b61, __Cr_end_T_28_6c3bd,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::src::base::bits::CountTrailingZeros_usize_64;
use crate::src::common::globals::{kBitsPerByte, kSystemPointerSize};
use crate::src::copies::lib::__algorithm::all_of::all_of_const_usize_ptr_Lambda;
use crate::src::copies::lib::__algorithm::transform::transform_usize_ptr_873c;
use crate::src::copies::lib::__functional::operations::bit_or_usize;
use crate::src::zone::zone::Zone;

/// A sparse bit vector implementation optimized for small sizes.
/// For up to {kNumBitsPerSegment} bits, no additional storage is needed, and
/// accesses should be nearly as fast as {BitVector}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVector {
    pub first_segment_: SparseBitVector_Segment,
    pub zone_: *mut Zone,
}
// Check that {Segment}s are nicely aligned, for (hopefully) better cache line
// alignment.
const _: () = assert!(size_of::<SparseBitVector_Segment>() == (8 * kSystemPointerSize) as usize);

impl SparseBitVector {
    /// 6 words for the bits plus {offset} plus {next} will be 8 machine words per
    /// {Segment}. Most bit vectors are expected to fit in that single {Segment}.
    pub const kNumWordsPerSegment: i32 = 6;

    pub const kBitsPerWord: i32 = kBitsPerByte * kSystemPointerSize;

    pub const kNumBitsPerSegment: i32 = Self::kBitsPerWord * Self::kNumWordsPerSegment;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVector_Segment {
    /// Offset of the first bit in this segment.
    pub offset: i32,
    /// {words} covers bits [{offset}, {offset + kNumBitsPerSegment}).
    pub words: [usize; SparseBitVector::kNumWordsPerSegment as usize],
    /// The next segment (with strict larger offset), or {nullptr}.
    pub next: *mut SparseBitVector_Segment,
}

impl SparseBitVector_Segment {
    #[inline]
    pub unsafe fn new() -> Self { Self { offset: 0, words: [0, 0, 0, 0, 0, 0], next: std::ptr::null_mut::<Self>() } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        all_of_const_usize_ptr_Lambda(
            __Cr_begin_T_23_2e67b::<usize, 6>(&raw const (*this).words),
            __Cr_end_T_28_45b61::<usize, 6>(&raw const (*this).words),
            SparseBitVector_Segment_empty_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVector_Segment_empty_Lambda {
    pub _empty: u8,
}

impl SparseBitVector_Segment_empty_Lambda {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, segment: usize) -> bool { segment == 0 }
}

/// An iterator to iterate all set bits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVector_Iterator_ {
    pub segment_: *const SparseBitVector_Segment,
    pub bit_in_segment_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVector_Iterator__EndTag {
    pub _empty: u8,
}

impl SparseBitVector_Iterator_ {
    #[inline]
    pub unsafe fn new(p1: SparseBitVector_Iterator__EndTag) -> Self {
        Self { segment_: std::ptr::null::<SparseBitVector_Segment>(), bit_in_segment_: 0 }
    }

    #[inline]
    pub unsafe fn new_Segment_ptr(mut segment: *const SparseBitVector_Segment) -> Self {
        let mut this = Self { segment_: std::ptr::null::<SparseBitVector_Segment>(), bit_in_segment_: 0 };
        // {segment} is {&first_segment_}, so cannot be null initially.
        loop {
            for word in 0..SparseBitVector::kNumWordsPerSegment {
                if *(&raw const (*segment).words as *const usize).offset(word as isize) == 0 {
                    continue;
                }
                let bit_in_word =
                    CountTrailingZeros_usize_64(*(&raw const (*segment).words as *const usize).offset(word as isize))
                        as i32;
                this.segment_ = segment;
                this.bit_in_segment_ = word.wrapping_mul(SparseBitVector::kBitsPerWord).wrapping_add(bit_in_word);
                return this;
            }
            segment = (*segment).next;
            if segment.is_null() {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn op_deref(self) -> i32 {
        let offset = (*self.segment_).offset.wrapping_add(self.bit_in_segment_);
        offset
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.segment_ == other.segment_ && self.bit_in_segment_ == other.bit_in_segment_
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) {
        let mut word = (*this).bit_in_segment_ / SparseBitVector::kBitsPerWord;
        let mut bit_in_word = (*this).bit_in_segment_ % SparseBitVector::kBitsPerWord;
        if bit_in_word < SparseBitVector::kBitsPerWord - 1 {
            let remaining_bits = *(&raw const (*(*this).segment_).words as *const usize).offset(word as isize)
                & usize::MAX.wrapping_shl(1i32.wrapping_add(bit_in_word) as u32);
            if remaining_bits != 0 {
                let next_bit_in_word = CountTrailingZeros_usize_64(remaining_bits) as i32;
                (*this).bit_in_segment_ =
                    word.wrapping_mul(SparseBitVector::kBitsPerWord).wrapping_add(next_bit_in_word);
                return;
            }
        }
        // No remaining bits in the current word. Search in succeeding words and
        // segments.
        word = word.wrapping_add(1);
        loop {
            while word < SparseBitVector::kNumWordsPerSegment {
                'next: {
                    if *(&raw const (*(*this).segment_).words as *const usize).offset(word as isize) == 0 {
                        break 'next;
                    }
                    bit_in_word = CountTrailingZeros_usize_64(
                        *(&raw const (*(*this).segment_).words as *const usize).offset(word as isize),
                    ) as i32;
                    (*this).bit_in_segment_ =
                        word.wrapping_mul(SparseBitVector::kBitsPerWord).wrapping_add(bit_in_word);
                    return;
                }
                word = word.wrapping_add(1);
            }
            (*this).segment_ = (*(*this).segment_).next;
            word = 0;
            if (*this).segment_.is_null() {
                break;
            }
        }
        // If we reach here, there are no more bits.
        (*this).bit_in_segment_ = 0;
    }
}

impl SparseBitVector {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { first_segment_: SparseBitVector_Segment::new(), zone_: zone } }

    #[inline(always)]
    pub unsafe fn Contains(this: *const Self, i: i32) -> bool {
        let mut segment = &raw const (*this).first_segment_;
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::kNumBitsPerSegment {
            loop {
                segment = (*segment).next;
                if segment.is_null() {
                    return false;
                }
                if (*segment).offset > i.wrapping_sub(Self::kNumBitsPerSegment) {
                    break;
                }
            }
            if (*segment).offset > i {
                return false;
            }
        }
        Self::contains(segment, i)
    }

    #[inline(always)]
    pub unsafe fn Add(this: *mut Self, i: i32) {
        let mut last: *mut SparseBitVector_Segment = std::ptr::null_mut::<SparseBitVector_Segment>();
        let mut segment = &raw mut (*this).first_segment_;
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::kNumBitsPerSegment {
            loop {
                last = segment;
                segment = (*segment).next;
                if segment.is_null() {
                    Self::InsertBitAfter(this, last, i);
                    return;
                }
                if (*segment).offset > i.wrapping_sub(Self::kNumBitsPerSegment) {
                    break;
                }
            }
            if (*segment).offset > i {
                Self::InsertBitAfter(this, last, i);
                return;
            }
        }
        Self::set(segment, i);
    }

    #[inline(always)]
    pub unsafe fn Remove(this: *mut Self, i: i32) {
        let mut segment = &raw mut (*this).first_segment_;
        // Explicit fast path for the first segment which always starts at offset 0.
        if i >= Self::kNumBitsPerSegment {
            loop {
                segment = (*segment).next;
                if segment.is_null() {
                    return;
                }
                if (*segment).offset > i.wrapping_sub(Self::kNumBitsPerSegment) {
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
    pub unsafe fn Union(this: *mut Self, other: *const Self) {
        // Always remember the segment before {segment}, because we sometimes need
        // to insert *before* {segment}, but we have to backlinks.
        let mut last: *mut SparseBitVector_Segment = std::ptr::null_mut::<SparseBitVector_Segment>();
        let mut segment = &raw mut (*this).first_segment_;
        // Iterate all segments in {other}, merging with with existing segments in
        // {this}, or inserting new segments when needed.
        let mut other_segment = &raw const (*other).first_segment_;
        while !other_segment.is_null() {
            // Find the first segment whose offset is >= {other_segment}'s offset.
            while !segment.is_null() && (*segment).offset < (*other_segment).offset {
                last = segment;
                segment = (*segment).next;
            }
            // Now either merge {other_segment} into {segment}, or insert between
            // {last} and {segment}.
            if !segment.is_null() && (*segment).offset == (*other_segment).offset {
                transform_usize_ptr_873c(
                    __Cr_begin_T_23_a9371::<usize, 6>(&raw mut (*segment).words),
                    __Cr_end_T_28_6c3bd::<usize, 6>(&raw mut (*segment).words),
                    __Cr_begin_T_23_2e67b::<usize, 6>(&raw const (*other_segment).words),
                    __Cr_begin_T_23_a9371::<usize, 6>(&raw mut (*segment).words),
                    bit_or_usize { _empty: 0 },
                );
            } else if !SparseBitVector_Segment::empty(other_segment) {
                let new_segment = Zone::internal_New_T_102_41a51::<SparseBitVector_Segment>(
                    (*this).zone_,
                    SparseBitVector_Segment::new(),
                );
                (*new_segment).offset = (*other_segment).offset;
                __Cr_copy_T_T_T_128_abaf9::<usize>(
                    __Cr_begin_T_23_2e67b::<usize, 6>(&raw const (*other_segment).words),
                    __Cr_end_T_28_45b61::<usize, 6>(&raw const (*other_segment).words),
                    __Cr_begin_T_23_a9371::<usize, 6>(&raw mut (*new_segment).words),
                );
                Self::InsertSegmentAfter(this, last, new_segment);
                last = new_segment;
            }
            other_segment = (*other_segment).next;
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> SparseBitVector_Iterator_ {
        SparseBitVector_Iterator_::new_Segment_ptr(&raw const (*this).first_segment_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SparseBitVector_Iterator_ {
        SparseBitVector_Iterator_::new(SparseBitVector_Iterator__EndTag { _empty: 0 })
    }

    #[inline]
    pub unsafe fn GetWordAndBitInWord(segment: *const SparseBitVector_Segment, i: i32) -> pair<i32, i32> {
        let bit_in_segment = i.wrapping_sub((*segment).offset);
        pair::<i32, i32>::__Cr_new_T_T_155_a811d(
            bit_in_segment / Self::kBitsPerWord,
            bit_in_segment % Self::kBitsPerWord,
        )
    }

    #[inline(never)]
    pub unsafe fn InsertBitAfter(this: *mut Self, mut segment: *mut SparseBitVector_Segment, i: i32) {
        // Search for an empty segment to reuse.
        let mut new_segment: *mut SparseBitVector_Segment = std::ptr::null_mut::<SparseBitVector_Segment>();
        let mut prev = &raw mut (*this).first_segment_;
        while !(*prev).next.is_null() {
            let curr = (*prev).next;
            if SparseBitVector_Segment::empty(curr) {
                (*prev).next = (*curr).next;
                (*curr).next = std::ptr::null_mut::<SparseBitVector_Segment>();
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
            new_segment = Zone::internal_New_T_102_41a51::<SparseBitVector_Segment>(
                (*this).zone_,
                SparseBitVector_Segment::new(),
            );
        }
        (*new_segment).offset = (i / Self::kNumBitsPerSegment).wrapping_mul(Self::kNumBitsPerSegment);
        Self::set(new_segment, i);
        Self::InsertSegmentAfter(this, segment, new_segment);
    }

    #[inline]
    pub unsafe fn InsertSegmentAfter(
        this: *mut Self,
        segment: *mut SparseBitVector_Segment,
        new_segment: *mut SparseBitVector_Segment,
    ) {
        Self::insert_after(segment, new_segment);
    }

    #[inline]
    pub unsafe fn contains(segment: *const SparseBitVector_Segment, i: i32) -> bool {
        let mut parts = Self::GetWordAndBitInWord(segment, i);
        let word = __Cr_get_T_610_8d36b::<i32, i32>(&raw mut parts);
        let bit = __Cr_get_T_610_04e97::<i32, i32>(&raw mut parts);
        ((*(&raw const (*segment).words as *const usize).offset(*word as isize)).wrapping_shr(*bit as u32) & 1) != 0
    }

    #[inline]
    pub unsafe fn set(segment: *mut SparseBitVector_Segment, i: i32) -> bool {
        let mut parts = Self::GetWordAndBitInWord(segment, i);
        let word = __Cr_get_T_610_8d36b::<i32, i32>(&raw mut parts);
        let bit = __Cr_get_T_610_04e97::<i32, i32>(&raw mut parts);
        let p_1 = (&raw mut (*segment).words as *mut usize).offset(*word as isize);
        *p_1 |= 1usize.wrapping_shl(*bit as u32);
        *p_1 != 0
    }

    #[inline]
    pub unsafe fn unset(segment: *mut SparseBitVector_Segment, i: i32) -> bool {
        let mut parts = Self::GetWordAndBitInWord(segment, i);
        let word = __Cr_get_T_610_8d36b::<i32, i32>(&raw mut parts);
        let bit = __Cr_get_T_610_04e97::<i32, i32>(&raw mut parts);
        let p_1 = (&raw mut (*segment).words as *mut usize).offset(*word as isize);
        *p_1 &= !1usize.wrapping_shl(*bit as u32);
        *p_1 != 0
    }

    #[inline]
    pub unsafe fn insert_after(segment: *mut SparseBitVector_Segment, new_next: *mut SparseBitVector_Segment) {
        (*new_next).next = (*segment).next;
        (*segment).next = new_next;
    }
}
