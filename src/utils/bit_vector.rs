// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/bit-vector.cc, src/utils/bit-vector.h

use crate::lib::__algorithm::fill::fill_usize_ptr_i32;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__numeric::accumulate::accumulate_usize_ptr_i32_Lambda;
use crate::src::base::bits::CountTrailingZeros_usize_64;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kBitsPerSystemPointer, kBitsPerSystemPointerLog2};
use crate::src::copies::base::bits::{CountLeadingZeros_usize_64, CountPopulation_usize};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::copies::base::macros::RoundDown_i32;
use crate::src::copies::lib::__algorithm::all_of::all_of_usize_ptr_logical_not_usize;
use crate::src::copies::lib::__algorithm::copy_n::copy_n_usize_ptr_i32_usize_ptr_0;
use crate::src::copies::lib::__algorithm::fill_n::{fill_n_usize_ptr_i32_i32, fill_n_usize_ptr_i32_usize};
use crate::src::copies::lib::__functional::operations::logical_not_usize;
use crate::src::zone::zone::Zone;

impl BitVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        let accumulate_popcnt = BitVector_Count_Lambda { _empty: 0 };
        accumulate_usize_ptr_i32_Lambda((*this).data_begin_, (*this).data_end_, 0, accumulate_popcnt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_Count_Lambda {
    pub _empty: u8,
}

impl BitVector_Count_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, cnt: i32, word: usize) -> i32 {
        (cnt as u32).wrapping_add(CountPopulation_usize(word)) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector {
    pub length_: i32,
    pub data_: BitVector_DataStorage,
    pub data_begin_: *mut usize,
    pub data_end_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_IteratorBase {
    pub ptr_: *mut usize,
    pub end_: *mut usize,
    pub current_index_: i32,
}

impl BitVector_IteratorBase {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> i32 { (*this).current_index_ }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).current_index_ == (*other).current_index_
    }

    #[inline]
    pub unsafe fn new(target: *const BitVector, ptr: *mut usize, end: *mut usize, current_index: i32) -> Self {
        Self { ptr_: ptr, end_: end, current_index_: current_index }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_IteratorBase_StartTag {
    pub _empty: u8,
}

impl BitVector_IteratorBase {
    pub const kStartTag: BitVector_IteratorBase_StartTag = BitVector_IteratorBase_StartTag { _empty: 0 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_IteratorBase_EndTag {
    pub _empty: u8,
}

impl BitVector_IteratorBase {
    pub const kEndTag: BitVector_IteratorBase_EndTag = BitVector_IteratorBase_EndTag { _empty: 0 };
}

// Iterator for the elements of this BitVector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_Iterator_ {
    pub base: BitVector_IteratorBase,
}

impl BitVector_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) {
        let bit_in_word: i32 = (*this).base.current_index_ & (BitVector::kDataBits - 1);
        if bit_in_word < BitVector::kDataBits - 1 {
            let remaining_bits: usize = (*(*this).base.ptr_).wrapping_shr(bit_in_word.wrapping_add(1) as u32);
            if remaining_bits != 0 {
                let next_bit_in_word = CountTrailingZeros_usize_64(remaining_bits) as i32;
                (*this).base.current_index_ =
                    (*this).base.current_index_.wrapping_add(next_bit_in_word.wrapping_add(1));
                return;
            }
        }
        // Move {current_index_} down to the beginning of the current word, before
        // starting to search for the next non-empty word.
        (*this).base.current_index_ = RoundDown_i32((*this).base.current_index_, BitVector::kDataBits as isize);
        loop {
            (*this).base.ptr_ = (*this).base.ptr_.add(1);
            (*this).base.current_index_ = (*this).base.current_index_.wrapping_add(BitVector::kDataBits);
            if (*this).base.ptr_ == (*this).base.end_ {
                return;
            }
            if *(*this).base.ptr_ != 0 {
                break;
            }
        }
        let trailing_zeros = CountTrailingZeros_usize_64(*(*this).base.ptr_) as usize;
        (*this).base.current_index_ = (*this).base.current_index_.wrapping_add(trailing_zeros as i32);
    }

    #[inline]
    pub unsafe fn new_StartTag(target: *const BitVector, p2: BitVector_IteratorBase_StartTag) -> Self {
        let mut this =
            Self { base: BitVector_IteratorBase::new(target, (*target).data_begin_, (*target).data_end_, 0) };
        while *this.base.ptr_ == 0 {
            this.base.ptr_ = this.base.ptr_.add(1);
            this.base.current_index_ = this.base.current_index_.wrapping_add(BitVector::kDataBits);
            if this.base.ptr_ == this.base.end_ {
                return this;
            }
        }
        this.base.current_index_ =
            (this.base.current_index_ as u32).wrapping_add(CountTrailingZeros_usize_64(*this.base.ptr_)) as i32;
        this
    }

    #[inline]
    pub unsafe fn new(target: *const BitVector, p2: BitVector_IteratorBase_EndTag) -> Self {
        Self {
            base: BitVector_IteratorBase::new(
                target,
                (*target).data_end_,
                (*target).data_end_,
                BitVector::data_length(target).wrapping_mul(BitVector::kDataBits),
            ),
        }
    }
}

// Iterates backwards (highest bit first).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_ReverseIterator {
    pub base: BitVector_IteratorBase,
}

impl BitVector_ReverseIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) {
        let bit_in_word: i32 = (*this).base.current_index_ & (BitVector::kDataBits - 1);
        if bit_in_word > 0 {
            let remaining_bits: usize =
                (*(*this).base.ptr_).wrapping_shl(BitVector::kDataBits.wrapping_sub(bit_in_word) as u32);
            if remaining_bits != 0 {
                let next_bit_in_word = CountLeadingZeros_usize_64(remaining_bits) as i32;
                (*this).base.current_index_ =
                    (*this).base.current_index_.wrapping_sub(next_bit_in_word.wrapping_add(1));
                return;
            }
        }
        // Move {current_index_} down to the end of the next lower word, before
        // starting to search for the next non-empty word.
        (*this).base.current_index_ =
            RoundDown_i32((*this).base.current_index_, BitVector::kDataBits as isize).wrapping_sub(1);
        (*this).base.ptr_ = (*this).base.ptr_.sub(1);
        if (*this).base.ptr_ == (*this).base.end_ {
            return;
        }
        while *(*this).base.ptr_ == 0 {
            (*this).base.ptr_ = (*this).base.ptr_.sub(1);
            (*this).base.current_index_ = (*this).base.current_index_.wrapping_sub(BitVector::kDataBits);
            if (*this).base.ptr_ == (*this).base.end_ {
                return;
            }
        }
        let leading_zeros = CountLeadingZeros_usize_64(*(*this).base.ptr_) as usize;
        (*this).base.current_index_ = (*this).base.current_index_.wrapping_sub(leading_zeros as i32);
    }

    #[inline]
    pub unsafe fn new_StartTag(target: *const BitVector, p2: BitVector_IteratorBase_StartTag) -> Self {
        let mut this = Self {
            base: BitVector_IteratorBase::new(
                target,
                (*target).data_end_.sub(1),
                (*target).data_begin_.sub(1),
                BitVector::data_length(target).wrapping_mul(BitVector::kDataBits).wrapping_sub(1),
            ),
        };
        while *this.base.ptr_ == 0 {
            this.base.ptr_ = this.base.ptr_.sub(1);
            this.base.current_index_ = this.base.current_index_.wrapping_sub(BitVector::kDataBits);
            if this.base.ptr_ == this.base.end_ {
                return this;
            }
        }
        this.base.current_index_ =
            (this.base.current_index_ as u32).wrapping_sub(CountLeadingZeros_usize_64(*this.base.ptr_)) as i32;
        this
    }

    #[inline]
    pub unsafe fn new(target: *const BitVector, p2: BitVector_IteratorBase_EndTag) -> Self {
        Self {
            base: BitVector_IteratorBase::new(target, (*target).data_begin_.sub(1), (*target).data_begin_.sub(1), -1),
        }
    }
}

impl BitVector {
    pub const kDataBits: i32 = kBitsPerSystemPointer;

    pub const kDataBitShift: i32 = kBitsPerSystemPointerLog2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).length_ = 0;
        (*this).data_ = BitVector_DataStorage::new(0);
        (*this).data_begin_ = (*this).data_.inline_();
        (*this).data_end_ = (*this).data_.inline_().add(1);
    }

    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, length: i32, zone: *mut Zone) {
        (*this).length_ = length;
        (*this).data_ = BitVector_DataStorage::new(0);
        (*this).data_begin_ = (*this).data_.inline_();
        (*this).data_end_ = (*this).data_.inline_().add(1);
        let data_length: i32 =
            length.wrapping_add(Self::kDataBits).wrapping_sub(1).wrapping_shr(Self::kDataBitShift as u32);
        if data_length > 1 {
            (*this).data_.ptr_ = Zone::AllocateArray_usize_usize_array(zone, data_length as usize);
            fill_n_usize_ptr_i32_i32((*this).data_.ptr_, data_length, &0);
            (*this).data_begin_ = (*this).data_.ptr_;
            (*this).data_end_ = (*this).data_begin_.offset(data_length as isize);
        }
    }

    #[inline]
    pub unsafe fn ctor_BitVector_ref_Zone_ptr(this: *mut Self, other: *const Self, zone: *mut Zone) {
        (*this).length_ = (*other).length_;
        (*this).data_ = BitVector_DataStorage::new(*(*other).data_.inline_());
        (*this).data_begin_ = (*this).data_.inline_();
        (*this).data_end_ = (*this).data_.inline_().add(1);
        if !Self::is_inline(other) {
            let data_length = Self::data_length(other);
            (*this).data_.ptr_ = Zone::AllocateArray_usize_usize_array(zone, data_length as usize);
            (*this).data_begin_ = (*this).data_.ptr_;
            (*this).data_end_ = (*this).data_begin_.offset(data_length as isize);
            copy_n_usize_ptr_i32_usize_ptr_0((*other).data_begin_, data_length, (*this).data_begin_);
        }
    }

    #[inline]
    pub unsafe fn ctor_BitVector_ref(this: *mut Self, other: *mut Self) {
        (*this).length_ = 0;
        (*this).data_ = BitVector_DataStorage::new(0);
        (*this).data_begin_ = (*this).data_.inline_();
        (*this).data_end_ = (*this).data_.inline_().add(1);
        Self::op_assign(this, other);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).length_ = (*other).length_;
        (*this).data_ = (*other).data_;
        if Self::is_inline(other) {
            (*this).data_begin_ = (*this).data_.inline_();
            (*this).data_end_ = (*this).data_begin_.offset(Self::data_length(other) as isize);
        } else {
            (*this).data_begin_ = (*other).data_begin_;
            (*this).data_end_ = (*other).data_end_;
            // Reset other to inline.
            (*other).length_ = 0;
            (*other).data_begin_ = (*other).data_.inline_();
            (*other).data_end_ = (*other).data_begin_.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, other: *const Self) {
        copy_n_usize_ptr_i32_usize_ptr_0((*other).data_begin_, Self::data_length(this), (*this).data_begin_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn CopyFrom_i32(this: *mut Self, other: *const Self, index: i32, count: i32) {
        Self::internal_ForRange_Lambda_Lambda_i32_i32_Lambda_Lambda_391_feaa3(
            this,
            index,
            count,
            BitVector_CopyFrom_Lambda_220 { this_: this, other },
            BitVector_CopyFrom_Lambda_224 { other, this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_CopyFrom_Lambda_220 {
    pub this_: *mut BitVector,
    pub other: *const BitVector,
}

impl BitVector_CopyFrom_Lambda_220 {
    #[inline]
    pub unsafe fn call(this: *const Self, w: i32, mask: usize) {
        *(*(*this).this_).data_begin_.offset(w as isize) = (*(*(*this).this_).data_begin_.offset(w as isize) & !mask)
            | (*(*(*this).other).data_begin_.offset(w as isize) & mask);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_CopyFrom_Lambda_224 {
    pub other: *const BitVector,
    pub this_: *mut BitVector,
}

impl BitVector_CopyFrom_Lambda_224 {
    #[inline]
    pub unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        copy_n_usize_ptr_i32_usize_ptr_0(
            (*(*this).other).data_begin_.offset(start_w as isize),
            num_words,
            (*(*this).this_).data_begin_.offset(start_w as isize),
        );
    }
}

impl BitVector {
    #[inline]
    pub unsafe fn Resize(this: *mut Self, new_length: i32, zone: *mut Zone) {
        let old_data_length = Self::data_length(this);
        let new_data_length: i32 =
            new_length.wrapping_add(Self::kDataBits).wrapping_sub(1).wrapping_shr(Self::kDataBitShift as u32);
        if new_data_length > old_data_length {
            let new_data = Zone::AllocateArray_usize_usize_array(zone, new_data_length as usize);
            // Copy over the data.
            copy_n_usize_ptr_i32_usize_ptr_0((*this).data_begin_, old_data_length, new_data);
            // Zero out the rest of the data.
            fill_usize_ptr_i32(
                new_data.offset(old_data_length as isize),
                new_data.offset(new_data_length as isize),
                &0,
            );
            (*this).data_begin_ = new_data;
            (*this).data_end_ = new_data.offset(new_data_length as isize);
        }
        (*this).length_ = new_length;
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, i: i32) -> bool {
        (*(*this).data_begin_.offset(Self::word(i) as isize) & Self::bit(i)) != 0
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, i: i32) { *(*this).data_begin_.offset(Self::word(i) as isize) |= Self::bit(i); }

    #[inline]
    pub unsafe fn Add_i32(this: *mut Self, index: i32, count: i32) {
        Self::internal_ForRange_Lambda_Lambda_i32_i32_Lambda_Lambda_391_52174(
            this,
            index,
            count,
            BitVector_Add_Lambda_261 { this_: this },
            BitVector_Add_Lambda_262 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_Add_Lambda_261 {
    pub this_: *mut BitVector,
}

impl BitVector_Add_Lambda_261 {
    #[inline]
    pub unsafe fn call(this: *const Self, w: i32, mask: usize) {
        *(*(*this).this_).data_begin_.offset(w as isize) |= mask;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_Add_Lambda_262 {
    pub this_: *mut BitVector,
}

impl BitVector_Add_Lambda_262 {
    #[inline]
    pub unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        fill_n_usize_ptr_i32_usize((*(*this).this_).data_begin_.offset(start_w as isize), num_words, &!0);
    }
}

impl BitVector {
    #[inline]
    pub unsafe fn AddAll(this: *mut Self) {
        if Self::length(this) == 0 {
            return;
        }
        let partial_size: i32 = Self::length(this) % Self::kDataBits;
        let bulk_size: i32 = Self::data_length(this).wrapping_sub(if partial_size != 0 { 1 } else { 0 });
        fill_n_usize_ptr_i32_usize((*this).data_begin_, bulk_size, &!0);
        if partial_size != 0 {
            *(*this).data_begin_.offset(bulk_size as isize) =
                (!0usize).wrapping_shr(Self::kDataBits.wrapping_sub(partial_size) as u32);
        }
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, i: i32) {
        *(*this).data_begin_.offset(Self::word(i) as isize) &= !Self::bit(i);
    }

    #[inline]
    pub unsafe fn Remove_i32(this: *mut Self, index: i32, count: i32) {
        Self::internal_ForRange_Lambda_Lambda_i32_i32_Lambda_Lambda_391_ad39a(
            this,
            index,
            count,
            BitVector_Remove_Lambda_284 { this_: this },
            BitVector_Remove_Lambda_285 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_Remove_Lambda_284 {
    pub this_: *mut BitVector,
}

impl BitVector_Remove_Lambda_284 {
    #[inline]
    pub unsafe fn call(this: *const Self, w: i32, mask: usize) {
        *(*(*this).this_).data_begin_.offset(w as isize) &= !mask;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_Remove_Lambda_285 {
    pub this_: *mut BitVector,
}

impl BitVector_Remove_Lambda_285 {
    #[inline]
    pub unsafe fn call(this: *const Self, start_w: i32, num_words: i32) {
        fill_n_usize_ptr_i32_i32((*(*this).this_).data_begin_.offset(start_w as isize), num_words, &0);
    }
}

impl BitVector {
    #[inline]
    pub unsafe fn Union(this: *mut Self, other: *const Self) {
        let mut i: i32 = 0;
        while i < Self::data_length(other) {
            *(*this).data_begin_.offset(i as isize) |= *(*other).data_begin_.offset(i as isize);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn UnionIsChanged(this: *mut Self, other: *const Self) -> bool {
        let mut changed: bool = false;
        let mut i: i32 = 0;
        while i < Self::data_length(other) {
            let old_data = *(*this).data_begin_.offset(i as isize);
            *(*this).data_begin_.offset(i as isize) |= *(*other).data_begin_.offset(i as isize);
            if *(*this).data_begin_.offset(i as isize) != old_data {
                changed = true;
            }
            i = i.wrapping_add(1);
        }
        changed
    }

    #[inline]
    pub unsafe fn Intersect(this: *mut Self, other: *const Self) {
        let mut i: i32 = 0;
        while i < Self::data_length(this) {
            *(*this).data_begin_.offset(i as isize) &= *(*other).data_begin_.offset(i as isize);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IntersectIsChanged(this: *mut Self, other: *const Self) -> bool {
        let mut changed: bool = false;
        let mut i: i32 = 0;
        while i < Self::data_length(this) {
            let old_data = *(*this).data_begin_.offset(i as isize);
            *(*this).data_begin_.offset(i as isize) &= *(*other).data_begin_.offset(i as isize);
            if *(*this).data_begin_.offset(i as isize) != old_data {
                changed = true;
            }
            i = i.wrapping_add(1);
        }
        changed
    }

    #[inline]
    pub unsafe fn IsSubsetOf(this: *const Self, other: *const Self) -> bool {
        for i in 0..Self::data_length(this) {
            if (*(*this).data_begin_.offset(i as isize) & !*(*other).data_begin_.offset(i as isize)) != 0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) { fill_n_usize_ptr_i32_i32((*this).data_begin_, Self::data_length(this), &0); }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        all_of_usize_ptr_logical_not_usize((*this).data_begin_, (*this).data_end_, logical_not_usize { _empty: 0 })
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }

    // For overallocated vectors, finds the last bit to determine the used length.
    #[inline]
    pub unsafe fn UsedLength(this: *const Self) -> i32 {
        let last = Self::rbegin(this);
        if BitVector_IteratorBase::op_eq(&raw const last.base, &Self::rend(this).base) {
            return 0;
        }
        BitVector_IteratorBase::op_deref(&raw const last.base).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> BitVector_Iterator_ {
        BitVector_Iterator_::new_StartTag(this, BitVector_IteratorBase::kStartTag)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> BitVector_Iterator_ {
        BitVector_Iterator_::new(this, BitVector_IteratorBase::kEndTag)
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> BitVector_ReverseIterator {
        BitVector_ReverseIterator::new_StartTag(this, BitVector_IteratorBase::kStartTag)
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> BitVector_ReverseIterator {
        BitVector_ReverseIterator::new(this, BitVector_IteratorBase::kEndTag)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVector_DataStorage {
    pub ptr_: *mut usize,
}

impl BitVector_DataStorage {
    #[inline(always)]
    pub unsafe fn inline_(&self) -> *mut usize { &raw const *self as *mut usize }
}

impl BitVector_DataStorage {
    #[inline]
    pub unsafe fn new(value: usize) -> Self {
        let mut this = Self { ptr_: std::ptr::null_mut::<usize>() };
        *this.inline_() = value;
        this
    }
}

impl BitVector {
    #[inline]
    pub unsafe fn internal_ForRange_Lambda_Lambda_i32_i32_Lambda_Lambda_391_52174(
        this: *mut Self,
        index: i32,
        count: i32,
        word_op: BitVector_Add_Lambda_261,
        full_words_op: BitVector_Add_Lambda_262,
    ) {
        if count == 0 {
            return;
        }
        let start_word = Self::word(index);
        let start_bit: i32 = index & (Self::kDataBits - 1);
        if start_bit.wrapping_add(count) <= Self::kDataBits {
            let mask: usize =
                (!0usize).wrapping_shr(Self::kDataBits.wrapping_sub(count) as u32).wrapping_shl(start_bit as u32);
            BitVector_Add_Lambda_261::call(&raw const word_op, start_word, mask);
            return;
        }
        let first_mask: usize = (!0usize).wrapping_shl(start_bit as u32);
        BitVector_Add_Lambda_261::call(&raw const word_op, start_word, first_mask);
        let mut remaining: i32 = count.wrapping_sub(Self::kDataBits.wrapping_sub(start_bit));
        let mut current_word: i32 = start_word.wrapping_add(1);
        let full_words: i32 = remaining.wrapping_shr(Self::kDataBitShift as u32);
        BitVector_Add_Lambda_262::call(&raw const full_words_op, current_word, full_words);
        remaining &= Self::kDataBits - 1;
        if remaining > 0 {
            current_word = current_word.wrapping_add(full_words);
            let last_mask: usize = (!0usize).wrapping_shr(Self::kDataBits.wrapping_sub(remaining) as u32);
            BitVector_Add_Lambda_261::call(&raw const word_op, current_word, last_mask);
        }
    }

    #[inline]
    pub unsafe fn internal_ForRange_Lambda_Lambda_i32_i32_Lambda_Lambda_391_ad39a(
        this: *mut Self,
        index: i32,
        count: i32,
        word_op: BitVector_Remove_Lambda_284,
        full_words_op: BitVector_Remove_Lambda_285,
    ) {
        if count == 0 {
            return;
        }
        let start_word = Self::word(index);
        let start_bit: i32 = index & (Self::kDataBits - 1);
        if start_bit.wrapping_add(count) <= Self::kDataBits {
            let mask: usize =
                (!0usize).wrapping_shr(Self::kDataBits.wrapping_sub(count) as u32).wrapping_shl(start_bit as u32);
            BitVector_Remove_Lambda_284::call(&raw const word_op, start_word, mask);
            return;
        }
        let first_mask: usize = (!0usize).wrapping_shl(start_bit as u32);
        BitVector_Remove_Lambda_284::call(&raw const word_op, start_word, first_mask);
        let mut remaining: i32 = count.wrapping_sub(Self::kDataBits.wrapping_sub(start_bit));
        let mut current_word: i32 = start_word.wrapping_add(1);
        let full_words: i32 = remaining.wrapping_shr(Self::kDataBitShift as u32);
        BitVector_Remove_Lambda_285::call(&raw const full_words_op, current_word, full_words);
        remaining &= Self::kDataBits - 1;
        if remaining > 0 {
            current_word = current_word.wrapping_add(full_words);
            let last_mask: usize = (!0usize).wrapping_shr(Self::kDataBits.wrapping_sub(remaining) as u32);
            BitVector_Remove_Lambda_284::call(&raw const word_op, current_word, last_mask);
        }
    }

    #[inline]
    pub unsafe fn is_inline(this: *const Self) -> bool {
        (*this).data_begin_ as *const usize == (*this).data_.inline_() as *const usize
    }

    #[inline]
    pub unsafe fn data_length(this: *const Self) -> i32 { rt::ptr_diff((*this).data_end_, (*this).data_begin_) as i32 }

    #[inline(always)]
    pub unsafe fn word(index: i32) -> i32 { index.wrapping_shr(Self::kDataBitShift as u32) }

    #[inline(always)]
    pub unsafe fn bit(index: i32) -> usize { 1usize.wrapping_shl((index & (Self::kDataBits - 1)) as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableBitVector {
    pub bits_: BitVector,
}

impl GrowableBitVector {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { BitVector::ctor(&raw mut (*this).bits_); }

    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, length: i32, zone: *mut Zone) {
        BitVector::ctor_i32(&raw mut (*this).bits_, length, zone);
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, value: i32, zone: *mut Zone) {
        if !Self::InBitsRange(this, value) {
            Self::Grow(this, value, zone);
        }
        BitVector::Add(&raw mut (*this).bits_, value);
    }

    #[inline]
    pub unsafe fn Add_GrowableBitVector_ref(this: *mut Self, other: *const Self, zone: *mut Zone) {
        if Self::length(other) == 0 {
            return;
        }
        let max: i32 = Self::length(other).wrapping_sub(1);
        if !Self::InBitsRange(this, max) {
            Self::Grow(this, max, zone);
        }
        BitVector::Union(&raw mut (*this).bits_, &raw const (*other).bits_);
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) { BitVector::Clear(&raw mut (*this).bits_); }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { BitVector::length(&raw const (*this).bits_) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> BitVector_Iterator_ { BitVector::begin(&raw const (*this).bits_) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> BitVector_Iterator_ { BitVector::end(&raw const (*this).bits_) }

    pub const kInitialLength: i32 = 1024;

    // The allocated size is always a power of two, and needs to be strictly
    // bigger than the biggest contained value.
    pub const kMaxSupportedValue: i32 = (1 << 30) - 1;

    #[inline]
    pub unsafe fn InBitsRange(this: *const Self, value: i32) -> bool {
        BitVector::length(&raw const (*this).bits_) > value
    }

    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, needed_value: i32, zone: *mut Zone) {
        let _cmp = CmpGEImpl_i32_i32(Self::kMaxSupportedValue, needed_value);
        rt::check!(_cmp, V8_Fatal, c"kMaxSupportedValue >= needed_value");
        let new_length: i32 = Self::kInitialLength.max(bit_ceil_u32(needed_value.wrapping_add(1) as u32) as i32);
        BitVector::Resize(&raw mut (*this).bits_, new_length, zone);
    }
}
