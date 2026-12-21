// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/literal-buffer.cc, src/parsing/literal-buffer.h

use crate::include::v8_internal::MB;
use crate::src::base::macros::round_up;
use crate::src::base::strings::UC16_SIZE;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::common::globals::ONE_BYTE_SIZE;
use crate::src::strings::unicode::{Latin1, Utf16};
use crate::src::utils::memcopy::mem_copy;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) { self.backing_store.destroy(); }

    #[inline(always)]
    pub unsafe fn add_char(&self, code_unit: i8) {
        // DCHECK(IsValidAscii(code_unit));
        self.add_one_byte_char(code_unit as u8);
    }

    #[inline(always)]
    pub unsafe fn add_char_u32(&self, code_unit: u32) {
        if self.is_one_byte() {
            if code_unit <= Latin1::MAX_CHAR as u32 {
                self.add_one_byte_char(code_unit as u8);
                return;
            }
            self.convert_to_two_byte();
        }
        self.add_two_byte_char(code_unit);
    }

    /// Adds a range of UTF-16 code units. In one-byte mode all code units in
    /// the range must fit into one byte (callers batch only ASCII ranges); the
    /// narrowing copy below vectorizes well. In two-byte mode the range is
    /// copied as-is.
    #[inline(always)]
    pub unsafe fn add_range_from_utf16(&self, begin: Ptr<u16>, end: Ptr<u16>) {
        let length = rt::ptr_diff(end, begin) as usize;
        if self.is_one_byte() {
            if self.position.wrapping_add(length) > self.backing_store.size() {
                self.expand_buffer_to(self.position.wrapping_add(length));
            }
            let dst = self.backing_store.begin().add(self.position);
            for i in 0..length {
                rt::dcheck!(*begin.add(i) <= Latin1::MAX_CHAR);
                *dst.add(i).m() = *begin.add(i) as u8;
            }
            self.m().position = self.position.wrapping_add(length);
        } else {
            let size = length.wrapping_mul(UC16_SIZE as usize);
            if self.position.wrapping_add(size) > self.backing_store.size() {
                self.expand_buffer_to(self.position.wrapping_add(size));
            }
            mem_copy(self.backing_store.begin().add(self.position).cast(), begin.cast(), size);
            self.m().position = self.position.wrapping_add(size);
        }
    }

    #[inline]
    pub unsafe fn is_one_byte(&self) -> bool { self.is_one_byte }

    #[inline]
    pub unsafe fn two_byte_literal(&self) -> Vector<u16> { self.literal_u16() }

    #[inline]
    pub unsafe fn one_byte_literal(&self) -> Vector<u8> { self.literal_u8() }

    #[inline]
    // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
    // DCHECK_EQ(position & (sizeof(Char) - 1), 0);
    pub unsafe fn literal_u8(&self) -> Vector<u8> {
        Vector::with_data(self.backing_store.begin(), self.position.wrapping_shr((size_of::<u8>() - 1) as u32))
    }

    #[inline]
    // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
    // DCHECK_EQ(position & (sizeof(Char) - 1), 0);
    pub unsafe fn literal_u16(&self) -> Vector<u16> {
        Vector::with_data(self.backing_store.begin().cast(), self.position.wrapping_shr((size_of::<u16>() - 1) as u32))
    }

    #[inline]
    pub unsafe fn length(&self) -> i32 { (if self.is_one_byte() { self.position } else { self.position >> 1 }) as i32 }

    #[inline]
    pub unsafe fn start(&self) {
        self.m().position = 0;
        self.m().is_one_byte = true;
    }

    pub const INITIAL_CAPACITY: usize = 256;

    pub const GROWTH_FACTOR: usize = 4;

    pub const MAX_GROWTH: usize = (1 * MB) as usize;

    #[inline(always)]
    pub unsafe fn add_one_byte_char_unchecked(&self, one_byte_char: u8) {
        *self.backing_store.index(self.position).m() = one_byte_char;
        self.m().position = self.position.wrapping_add(ONE_BYTE_SIZE as usize);
    }

    #[inline(always)]
    pub unsafe fn add_one_byte_char(&self, one_byte_char: u8) {
        rt::dcheck!(self.is_one_byte());
        if self.position >= self.backing_store.size() {
            self.expand_buffer_and_add_one_byte_char(one_byte_char);
            return;
        }
        self.add_one_byte_char_unchecked(one_byte_char);
    }
}

impl rt::Destroy for LiteralBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiteralBuffer) { LiteralBuffer::destroy(&*this) }
}

impl LiteralBuffer {
    pub unsafe fn new_capacity(&self, min_capacity: usize) -> usize {
        if min_capacity < Self::MAX_GROWTH / (Self::GROWTH_FACTOR - 1) {
            min_capacity * Self::GROWTH_FACTOR
        } else {
            min_capacity.wrapping_add(Self::MAX_GROWTH)
        }
    }

    #[inline(never)]
    pub unsafe fn expand_buffer(&self) {
        let min_capacity = Self::INITIAL_CAPACITY.max(self.backing_store.size());
        rt::object!(mut new_store = UniqueArray::<u8>::new_for_overwrite(self.new_capacity(min_capacity)));
        if self.position > 0 {
            mem_copy(new_store.begin().cast(), self.backing_store.begin().cast(), self.position);
        }
        self.backing_store.assign(new_store.p());
    }

    #[inline(never)]
    pub unsafe fn expand_buffer_and_add_one_byte_char(&self, one_byte_char: u8) {
        self.expand_buffer();
        self.add_one_byte_char_unchecked(one_byte_char);
    }

    #[inline(never)]
    pub unsafe fn expand_buffer_to(&self, min_size: usize) {
        // Round up the min_size to the next even number. This prevents the buffer
        // from acquiring an odd capacity, which can lead to a heap-buffer-overflow
        // (out-of-bounds write) during in-place transition to two-byte mode when the
        // buffer is at capacity minus one.
        let mut min_capacity = round_up::<2>(min_size);
        min_capacity = Self::INITIAL_CAPACITY.max(self.backing_store.size()).max(min_capacity);
        rt::object!(mut new_store = UniqueArray::<u8>::new_for_overwrite(self.new_capacity(min_capacity)));
        if self.position > 0 {
            mem_copy(new_store.begin().cast(), self.backing_store.begin().cast(), self.position);
        }
        self.backing_store.assign(new_store.p());
    }

    pub unsafe fn convert_to_two_byte(&self) {
        rt::dcheck!(self.is_one_byte());
        rt::scoped!(UniqueArray<u8>, new_store = UniqueArray::<u8>::new());
        let mut dst_bytes = self.backing_store.begin();
        let new_content_size = self.position.wrapping_mul(UC16_SIZE as usize);
        if new_content_size >= self.backing_store.size() {
            // Ensure room for all currently read code units as UC16 as well
            // as the code unit about to be stored.
            {
                rt::object!(t = UniqueArray::<u8>::new_for_overwrite(self.new_capacity(new_content_size)));
                new_store.assign(t);
            }
            dst_bytes = new_store.begin();
        }
        let src = self.backing_store.begin();
        let dst = dst_bytes.cast::<u16>();
        let mut i = self.position;
        while i > 0 {
            *dst.add(i - 1).m() = *src.add(i - 1) as u16;
            i -= 1;
        }
        if !new_store.empty() {
            self.backing_store.assign(new_store.p());
        }
        self.m().position = new_content_size;
        self.m().is_one_byte = false;
    }

    pub unsafe fn add_two_byte_char(&self, code_unit: u32) {
        rt::dcheck!(!self.is_one_byte());
        if self.position >= self.backing_store.size() {
            self.expand_buffer();
        }
        if code_unit <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
            *self.backing_store.index(self.position).cast::<u16>().m() = code_unit as u16;
            self.m().position = self.position.wrapping_add(UC16_SIZE as usize);
        } else {
            *self.backing_store.index(self.position).cast::<u16>().m() = Utf16::lead_surrogate(code_unit);
            self.m().position = self.position.wrapping_add(UC16_SIZE as usize);
            if self.position >= self.backing_store.size() {
                self.expand_buffer();
            }
            *self.backing_store.index(self.position).cast::<u16>().m() = Utf16::trail_surrogate(code_unit);
            self.m().position = self.position.wrapping_add(UC16_SIZE as usize);
        }
    }
}
