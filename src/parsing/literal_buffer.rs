// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/literal-buffer.cc, src/parsing/literal-buffer.h

use crate::include::v8_internal::MB;
use crate::src::base::macros::round_up;
use crate::src::base::strings::UC16_SIZE;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::ONE_BYTE_SIZE;
use crate::src::strings::unicode::{Latin1, Utf16};
use crate::src::utils::memcopy::mem_copy;

/// LiteralBuffer -  Collector of chars of literals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralBuffer {
    pub backing_store: UniqueArray<u8>,
    pub position: usize,
    pub is_one_byte: bool,
}

impl LiteralBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { backing_store: UniqueArray::new(), position: 0, is_one_byte: true } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniqueArray::destroy(&raw mut (*this).backing_store); }

    #[inline(always)]
    pub unsafe fn add_char(this: *mut Self, code_unit: i8) {
        // DCHECK(IsValidAscii(code_unit));
        Self::add_one_byte_char(this, code_unit as u8);
    }

    #[inline(always)]
    pub unsafe fn add_char_u32(this: *mut Self, code_unit: u32) {
        if Self::is_one_byte(this) {
            if code_unit <= Latin1::MAX_CHAR as u32 {
                Self::add_one_byte_char(this, code_unit as u8);
                return;
            }
            Self::convert_to_two_byte(this);
        }
        Self::add_two_byte_char(this, code_unit);
    }

    /// Adds a range of UTF-16 code units. In one-byte mode all code units in
    /// the range must fit into one byte (callers batch only ASCII ranges); the
    /// narrowing copy below vectorizes well. In two-byte mode the range is
    /// copied as-is.
    #[inline(always)]
    pub unsafe fn add_range_from_utf16(this: *mut Self, begin: *const u16, end: *const u16) {
        let length = rt::ptr_diff(end, begin) as usize;
        if Self::is_one_byte(this) {
            if (*this).position.wrapping_add(length) > <UniqueArray<u8>>::size_u8(&raw const (*this).backing_store) {
                Self::expand_buffer_to(this, (*this).position.wrapping_add(length));
            }
            let dst = <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store).add((*this).position);
            for i in 0..length {
                rt::dcheck!(*begin.add(i) <= Latin1::MAX_CHAR);
                *dst.add(i) = *begin.add(i) as u8;
            }
            (*this).position = (*this).position.wrapping_add(length);
        } else {
            let size = length.wrapping_mul(UC16_SIZE as usize);
            if (*this).position.wrapping_add(size) > <UniqueArray<u8>>::size_u8(&raw const (*this).backing_store) {
                Self::expand_buffer_to(this, (*this).position.wrapping_add(size));
            }
            mem_copy(
                <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store).add((*this).position) as *mut rt::c_void,
                begin as *const rt::c_void,
                size,
            );
            (*this).position = (*this).position.wrapping_add(size);
        }
    }

    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool { (*this).is_one_byte }

    #[inline]
    pub unsafe fn two_byte_literal(this: *const Self) -> ConstVector<u16> { Self::literal_u16(this) }

    #[inline]
    pub unsafe fn one_byte_literal(this: *const Self) -> ConstVector<u8> { Self::literal_u8(this) }

    #[inline]
    // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
    // DCHECK_EQ(position & (sizeof(Char) - 1), 0);
    pub unsafe fn literal_u8(this: *const Self) -> ConstVector<u8> {
        ConstVector::with_data(
            <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store),
            (*this).position.wrapping_shr((size_of::<u8>() - 1) as u32),
        )
    }

    #[inline]
    // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
    // DCHECK_EQ(position & (sizeof(Char) - 1), 0);
    pub unsafe fn literal_u16(this: *const Self) -> ConstVector<u16> {
        ConstVector::with_data(
            <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store) as *const u16,
            (*this).position.wrapping_shr((size_of::<u16>() - 1) as u32),
        )
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        (if Self::is_one_byte(this) { (*this).position } else { (*this).position >> 1 }) as i32
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) {
        (*this).position = 0;
        (*this).is_one_byte = true;
    }

    pub const INITIAL_CAPACITY: usize = 256;

    pub const GROWTH_FACTOR: usize = 4;

    pub const MAX_GROWTH: usize = (1 * MB) as usize;

    #[inline(always)]
    pub unsafe fn add_one_byte_char_unchecked(this: *mut Self, one_byte_char: u8) {
        *UniqueArray::index(&raw const (*this).backing_store, (*this).position) = one_byte_char;
        (*this).position = (*this).position.wrapping_add(ONE_BYTE_SIZE as usize);
    }

    #[inline(always)]
    pub unsafe fn add_one_byte_char(this: *mut Self, one_byte_char: u8) {
        rt::dcheck!(Self::is_one_byte(this));
        if (*this).position >= <UniqueArray<u8>>::size_u8(&raw const (*this).backing_store) {
            Self::expand_buffer_and_add_one_byte_char(this, one_byte_char);
            return;
        }
        Self::add_one_byte_char_unchecked(this, one_byte_char);
    }
}

impl rt::Destroy for LiteralBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiteralBuffer) { LiteralBuffer::destroy(this) }
}

impl LiteralBuffer {
    pub unsafe fn new_capacity(this: *mut Self, min_capacity: usize) -> usize {
        if min_capacity < Self::MAX_GROWTH / (Self::GROWTH_FACTOR - 1) {
            min_capacity * Self::GROWTH_FACTOR
        } else {
            min_capacity.wrapping_add(Self::MAX_GROWTH)
        }
    }

    #[inline(never)]
    pub unsafe fn expand_buffer(this: *mut Self) {
        let min_capacity = Self::INITIAL_CAPACITY.max(<UniqueArray<u8>>::size_u8(&raw const (*this).backing_store));
        let mut new_store = rt::room!(UniqueArray<u8>);
        UniqueArray::new_for_overwrite(&raw mut new_store, Self::new_capacity(this, min_capacity));
        let _new_store = rt::guard(&raw mut new_store);
        if (*this).position > 0 {
            mem_copy(
                <UniqueArray<u8>>::begin_u8(&raw const new_store) as *mut rt::c_void,
                <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store) as *const rt::c_void,
                (*this).position,
            );
        }
        UniqueArray::assign(&raw mut (*this).backing_store, &raw mut new_store);
    }

    #[inline(never)]
    pub unsafe fn expand_buffer_and_add_one_byte_char(this: *mut Self, one_byte_char: u8) {
        Self::expand_buffer(this);
        Self::add_one_byte_char_unchecked(this, one_byte_char);
    }

    #[inline(never)]
    pub unsafe fn expand_buffer_to(this: *mut Self, min_size: usize) {
        // Round up the min_size to the next even number. This prevents the buffer
        // from acquiring an odd capacity, which can lead to a heap-buffer-overflow
        // (out-of-bounds write) during in-place transition to two-byte mode when the
        // buffer is at capacity minus one.
        let mut min_capacity = round_up::<2>(min_size);
        min_capacity =
            Self::INITIAL_CAPACITY.max(<UniqueArray<u8>>::size_u8(&raw const (*this).backing_store)).max(min_capacity);
        let mut new_store = rt::room!(UniqueArray<u8>);
        UniqueArray::new_for_overwrite(&raw mut new_store, Self::new_capacity(this, min_capacity));
        let _new_store = rt::guard(&raw mut new_store);
        if (*this).position > 0 {
            mem_copy(
                <UniqueArray<u8>>::begin_u8(&raw const new_store) as *mut rt::c_void,
                <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store) as *const rt::c_void,
                (*this).position,
            );
        }
        UniqueArray::assign(&raw mut (*this).backing_store, &raw mut new_store);
    }

    pub unsafe fn convert_to_two_byte(this: *mut Self) {
        rt::dcheck!(Self::is_one_byte(this));
        rt::scoped!(UniqueArray<u8>, new_store = <UniqueArray<u8>>::new());
        let mut dst_bytes = <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store);
        let new_content_size = (*this).position.wrapping_mul(UC16_SIZE as usize);
        if new_content_size >= <UniqueArray<u8>>::size_u8(&raw const (*this).backing_store) {
            // Ensure room for all currently read code units as UC16 as well
            // as the code unit about to be stored.
            {
                rt::temp!(t, UniqueArray<u8>);
                <UniqueArray<u8>>::new_for_overwrite(t.p(), Self::new_capacity(this, new_content_size));
                UniqueArray::assign(&raw mut new_store, t.live());
            }
            dst_bytes = <UniqueArray<u8>>::begin_u8(&raw const new_store);
        }
        let src = <UniqueArray<u8>>::begin_u8(&raw const (*this).backing_store);
        let dst = dst_bytes as *mut u16;
        let mut i = (*this).position;
        while i > 0 {
            *dst.add(i - 1) = *src.add(i - 1) as u16;
            i -= 1;
        }
        if !UniqueArray::empty(&raw const new_store) {
            UniqueArray::assign(&raw mut (*this).backing_store, &raw mut new_store);
        }
        (*this).position = new_content_size;
        (*this).is_one_byte = false;
    }

    pub unsafe fn add_two_byte_char(this: *mut Self, code_unit: u32) {
        rt::dcheck!(!Self::is_one_byte(this));
        if (*this).position >= <UniqueArray<u8>>::size_u8(&raw const (*this).backing_store) {
            Self::expand_buffer(this);
        }
        if code_unit <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
            *(UniqueArray::index(&raw const (*this).backing_store, (*this).position) as *mut u16) = code_unit as u16;
            (*this).position = (*this).position.wrapping_add(UC16_SIZE as usize);
        } else {
            *(UniqueArray::index(&raw const (*this).backing_store, (*this).position) as *mut u16) =
                Utf16::lead_surrogate(code_unit);
            (*this).position = (*this).position.wrapping_add(UC16_SIZE as usize);
            if (*this).position >= <UniqueArray<u8>>::size_u8(&raw const (*this).backing_store) {
                Self::expand_buffer(this);
            }
            *(UniqueArray::index(&raw const (*this).backing_store, (*this).position) as *mut u16) =
                Utf16::trail_surrogate(code_unit);
            (*this).position = (*this).position.wrapping_add(UC16_SIZE as usize);
        }
    }
}
