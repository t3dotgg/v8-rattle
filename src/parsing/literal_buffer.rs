// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/literal-buffer.cc, src/parsing/literal-buffer.h

use crate::include::v8_internal::MB;
use crate::src::base::strings::kUC16Size;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::kOneByteSize;
use crate::src::copies::base::macros::RoundUp_2_usize;
use crate::src::strings::unicode::{Latin1, Utf16};
use crate::src::utils::memcopy::MemCopy;

impl LiteralBuffer {
    pub unsafe fn NewCapacity(this: *mut Self, min_capacity: usize) -> usize {
        if min_capacity < Self::kMaxGrowth / (Self::kGrowthFactor - 1) {
            min_capacity.wrapping_mul(Self::kGrowthFactor)
        } else {
            min_capacity.wrapping_add(Self::kMaxGrowth)
        }
    }

    #[inline(never)]
    pub unsafe fn ExpandBuffer(this: *mut Self) {
        let min_capacity =
            Self::kInitialCapacity.max(UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_));
        let mut new_store = rt::room!(UniqueArray<u8, *mut u8>);
        UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(
            &raw mut new_store,
            Self::NewCapacity(this, min_capacity),
        );
        let _new_store = rt::guard(&raw mut new_store);
        if (*this).position_ > 0 {
            MemCopy(
                UniqueArray::<u8, *mut u8>::begin(&raw const new_store) as *mut rt::c_void,
                UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_) as *const rt::c_void,
                (*this).position_,
            );
        }
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*this).backing_store_, &raw mut new_store);
    }

    #[inline(never)]
    pub unsafe fn ExpandBufferAndAddOneByteChar(this: *mut Self, one_byte_char: u8) {
        Self::ExpandBuffer(this);
        Self::AddOneByteCharUnchecked(this, one_byte_char);
    }

    #[inline(never)]
    pub unsafe fn ExpandBufferTo(this: *mut Self, min_size: usize) {
        // Round up the min_size to the next even number. This prevents the buffer
        // from acquiring an odd capacity, which can lead to a heap-buffer-overflow
        // (out-of-bounds write) during in-place transition to two-byte mode when the
        // buffer is at capacity minus one.
        let mut min_capacity = RoundUp_2_usize(min_size);
        min_capacity = Self::kInitialCapacity
            .max(UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_))
            .max(min_capacity);
        let mut new_store = rt::room!(UniqueArray<u8, *mut u8>);
        UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(
            &raw mut new_store,
            Self::NewCapacity(this, min_capacity),
        );
        let _new_store = rt::guard(&raw mut new_store);
        if (*this).position_ > 0 {
            MemCopy(
                UniqueArray::<u8, *mut u8>::begin(&raw const new_store) as *mut rt::c_void,
                UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_) as *const rt::c_void,
                (*this).position_,
            );
        }
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*this).backing_store_, &raw mut new_store);
    }

    pub unsafe fn ConvertToTwoByte(this: *mut Self) {
        let mut new_store = UniqueArray::<u8, *mut u8>::base_new_491a7();
        let _new_store = rt::guard(&raw mut new_store);
        let mut dst_bytes = UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_);
        let new_content_size = (*this).position_.wrapping_mul(kUC16Size as usize);
        if new_content_size >= UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_) {
            // Ensure room for all currently read code units as UC16 as well
            // as the code unit about to be stored.
            {
                rt::temp!(t_1, UniqueArray<u8, *mut u8>);
                UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(
                    t_1.p(),
                    Self::NewCapacity(this, new_content_size),
                );
                UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut new_store, t_1.live());
            }
            dst_bytes = UniqueArray::<u8, *mut u8>::begin(&raw const new_store);
        }
        let src = UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_);
        let dst = dst_bytes as *mut u16;
        let mut i = (*this).position_;
        while i > 0 {
            *dst.add(i.wrapping_sub(1)) = *src.add(i.wrapping_sub(1)) as u16;
            i = i.wrapping_sub(1);
        }
        if !UniqueArray::<u8, *mut u8>::empty(&raw const new_store) {
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*this).backing_store_, &raw mut new_store);
        }
        (*this).position_ = new_content_size;
        (*this).is_one_byte_ = false;
    }

    pub unsafe fn AddTwoByteChar(this: *mut Self, code_unit: u32) {
        if (*this).position_ >= UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_) {
            Self::ExpandBuffer(this);
        }
        if code_unit <= Utf16::kMaxNonSurrogateCharCode {
            *(UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                &raw const (*this).backing_store_,
                (*this).position_,
            ) as *mut u16) = code_unit as u16;
            (*this).position_ = (*this).position_.wrapping_add(kUC16Size as usize);
        } else {
            *(UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                &raw const (*this).backing_store_,
                (*this).position_,
            ) as *mut u16) = Utf16::LeadSurrogate(code_unit);
            (*this).position_ = (*this).position_.wrapping_add(kUC16Size as usize);
            if (*this).position_ >= UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_) {
                Self::ExpandBuffer(this);
            }
            *(UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                &raw const (*this).backing_store_,
                (*this).position_,
            ) as *mut u16) = Utf16::TrailSurrogate(code_unit);
            (*this).position_ = (*this).position_.wrapping_add(kUC16Size as usize);
        }
    }
}

/// LiteralBuffer -  Collector of chars of literals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralBuffer {
    pub backing_store_: UniqueArray<u8, *mut u8>,
    pub position_: usize,
    pub is_one_byte_: bool,
}

impl rt::Destroy for LiteralBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiteralBuffer) { LiteralBuffer::dtor(this) }
}

impl LiteralBuffer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { backing_store_: UniqueArray::<u8, *mut u8>::base_new_491a7(), position_: 0, is_one_byte_: true }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).backing_store_);
    }

    #[inline(always)]
    pub unsafe fn AddChar(this: *mut Self, code_unit: i8) { Self::AddOneByteChar(this, code_unit as u8); }

    #[inline(always)]
    pub unsafe fn AddChar_u32(this: *mut Self, code_unit: u32) {
        if Self::is_one_byte(this) {
            if code_unit <= Latin1::kMaxChar as u32 {
                Self::AddOneByteChar(this, code_unit as u8);
                return;
            }
            Self::ConvertToTwoByte(this);
        }
        Self::AddTwoByteChar(this, code_unit);
    }

    /// Adds a range of UTF-16 code units. In one-byte mode all code units in
    /// the range must fit into one byte (callers batch only ASCII ranges); the
    /// narrowing copy below vectorizes well. In two-byte mode the range is
    /// copied as-is.
    #[inline(always)]
    pub unsafe fn AddRangeFromUtf16(this: *mut Self, begin: *const u16, end: *const u16) {
        let length = rt::ptr_diff(end, begin) as usize;
        if Self::is_one_byte(this) {
            if (*this).position_.wrapping_add(length)
                > UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_)
            {
                Self::ExpandBufferTo(this, (*this).position_.wrapping_add(length));
            }
            let dst = UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_).add((*this).position_);
            for i in 0..length {
                *dst.add(i) = *begin.add(i) as u8;
            }
            (*this).position_ = (*this).position_.wrapping_add(length);
        } else {
            let size = length.wrapping_mul(kUC16Size as usize);
            if (*this).position_.wrapping_add(size)
                > UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_)
            {
                Self::ExpandBufferTo(this, (*this).position_.wrapping_add(size));
            }
            MemCopy(
                UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_).add((*this).position_)
                    as *mut rt::c_void,
                begin as *const rt::c_void,
                size,
            );
            (*this).position_ = (*this).position_.wrapping_add(size);
        }
    }

    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool { (*this).is_one_byte_ }

    #[inline]
    pub unsafe fn two_byte_literal(this: *const Self) -> base_Vector_d161b<u16> { Self::literal_u16(this) }

    #[inline]
    pub unsafe fn one_byte_literal(this: *const Self) -> base_Vector_d161b<u8> { Self::literal_u8(this) }

    #[inline]
    pub unsafe fn literal_u8(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(
            UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_),
            (*this).position_.wrapping_shr((size_of::<u8>() - 1) as u32),
        )
    }

    #[inline]
    pub unsafe fn literal_u16(this: *const Self) -> base_Vector_d161b<u16> {
        base_Vector_d161b::<u16>::new_T_usize(
            UniqueArray::<u8, *mut u8>::begin(&raw const (*this).backing_store_) as *const u16,
            (*this).position_.wrapping_shr((size_of::<u16>() - 1) as u32),
        )
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        (if Self::is_one_byte(this) { (*this).position_ } else { (*this).position_ >> 1 }) as i32
    }

    #[inline]
    pub unsafe fn Start(this: *mut Self) {
        (*this).position_ = 0;
        (*this).is_one_byte_ = true;
    }

    pub const kInitialCapacity: usize = 256;

    pub const kGrowthFactor: usize = 4;

    pub const kMaxGrowth: usize = (1 * MB) as usize;

    #[inline(always)]
    pub unsafe fn AddOneByteCharUnchecked(this: *mut Self, one_byte_char: u8) {
        *UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
            &raw const (*this).backing_store_,
            (*this).position_,
        ) = one_byte_char;
        (*this).position_ = (*this).position_.wrapping_add(kOneByteSize as usize);
    }

    #[inline(always)]
    pub unsafe fn AddOneByteChar(this: *mut Self, one_byte_char: u8) {
        if (*this).position_ >= UniqueArray::<u8, *mut u8>::size(&raw const (*this).backing_store_) {
            Self::ExpandBufferAndAddOneByteChar(this, one_byte_char);
            return;
        }
        Self::AddOneByteCharUnchecked(this, one_byte_char);
    }
}
