// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/aligned-slot-allocator.cc, src/codegen/aligned-slot-allocator.h

use crate::src::base::logging::unreachable;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
#[cfg(feature = "dchecks")]
use crate::{src::base::bits::is_power_of_two_i32};

/// An aligned slot allocator. Allocates groups of 1, 2, or 4 slots such that the
/// first slot of the group is aligned to the group size. The allocator can also
/// allocate unaligned groups of arbitrary size, and an align the number of slots
/// to 1, 2, or 4 slots. The allocator tries to be as thrifty as possible by
/// reusing alignment padding slots in subsequent smaller slot allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocator {
    pub next1: i32,
    pub next2: i32,
    pub next4: i32,
    pub size: i32,
}

impl AlignedSlotAllocator {
    /// Slots are always multiples of pointer-sized units.
    pub const SLOT_SIZE: i32 = SYSTEM_POINTER_SIZE;

    #[inline]
    // DCHECK_GT(bytes, 0);
    pub unsafe fn num_slots_for_width(bytes: i32) -> i32 {
        bytes.wrapping_add(Self::SLOT_SIZE).wrapping_sub(1) / Self::SLOT_SIZE
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { next1: Self::INVALID_SLOT, next2: Self::INVALID_SLOT, next4: 0, size: 0 } }

    /// Returns the size of the slot area, in slots. This will be greater than any
    /// already allocated slot index.
    #[inline]
    pub unsafe fn size(self) -> i32 { self.size }

    pub const INVALID_SLOT: i32 = -1;

    #[inline]
    pub unsafe fn is_valid(slot: i32) -> bool { slot > Self::INVALID_SLOT }

    /// Gets the starting index of the slots that would be returned by Allocate(n).
    pub unsafe fn next_slot(this: *const Self, n: i32) -> i32 {
        rt::dcheck!(n == 1 || n == 2 || n == 4);
        if n <= 1 && Self::is_valid((*this).next1) {
            return (*this).next1;
        }
        if n <= 2 && Self::is_valid((*this).next2) {
            return (*this).next2;
        }
        rt::dcheck!(Self::is_valid((*this).next4));
        (*this).next4
    }

    /// Allocates |n| slots, where |n| must be 1, 2, or 4. Padding slots may be
    /// inserted for alignment.
    /// Returns the starting index of the slots, which is evenly divisible by |n|.
    pub unsafe fn allocate(this: *mut Self, n: i32) -> i32 {
        rt::dcheck!(n == 1 || n == 2 || n == 4);
        // Check invariants.
        rt::dcheck!(0 == ((*this).next4 & 3));
        rt::dcheck!(!Self::is_valid((*this).next2) || ((*this).next2 & 1) == 0);
        // The sentinel value INVALID_SLOT is used to indicate no slot.
        // next1 is the index of the 1 slot fragment, or INVALID_SLOT.
        // next2 is the 2-aligned index of the 2 slot fragment, or INVALID_SLOT.
        // next4 is the 4-aligned index of the next 4 slot group. It is always valid.
        // In order to ensure we only have a single 1- or 2-slot fragment, we greedily
        // use any fragment that satisfies the request.
        let result: i32;
        match n {
            1 => {
                if Self::is_valid((*this).next1) {
                    result = (*this).next1;
                    (*this).next1 = Self::INVALID_SLOT;
                } else if Self::is_valid((*this).next2) {
                    result = (*this).next2;
                    (*this).next1 = result.wrapping_add(1);
                    (*this).next2 = Self::INVALID_SLOT;
                } else {
                    result = (*this).next4;
                    (*this).next1 = result.wrapping_add(1);
                    (*this).next2 = result.wrapping_add(2);
                    (*this).next4 = (*this).next4.wrapping_add(4);
                }
            }
            2 => {
                if Self::is_valid((*this).next2) {
                    result = (*this).next2;
                    (*this).next2 = Self::INVALID_SLOT;
                } else {
                    result = (*this).next4;
                    (*this).next2 = result.wrapping_add(2);
                    (*this).next4 = (*this).next4.wrapping_add(4);
                }
            }
            4 => {
                result = (*this).next4;
                (*this).next4 = (*this).next4.wrapping_add(4);
            }
            _ => {
                unreachable!();
            }
        }
        rt::dcheck!(Self::is_valid(result));
        (*this).size = (*this).size.max(result.wrapping_add(n));
        result
    }

    /// Allocates the given number of slots at the current end of the slot area,
    /// and returns the starting index of the slots. This resets any fragment
    /// slots, so subsequent allocations will be after the end of this one.
    /// allocate_unaligned(0) can be used to partition the slot area, for example
    /// to make sure tagged values follow untagged values on a Frame.
    pub unsafe fn allocate_unaligned(this: *mut Self, n: i32) -> i32 {
        rt::dcheck!(n >= 0);
        // Check invariants.
        rt::dcheck!(0 == ((*this).next4 & 3));
        rt::dcheck!(!Self::is_valid((*this).next2) || ((*this).next2 & 1) == 0);
        // Reserve |n| slots at |size|, invalidate fragments below the new |size|,
        // and add any new fragments beyond the new |size|.
        let result = (*this).size;
        (*this).size = (*this).size.wrapping_add(n);
        match (*this).size & 3 {
            0 => {
                (*this).next2 = Self::INVALID_SLOT;
                (*this).next1 = (*this).next2;
                (*this).next4 = (*this).size;
            }
            1 => {
                (*this).next1 = (*this).size;
                (*this).next2 = (*this).size.wrapping_add(1);
                (*this).next4 = (*this).size.wrapping_add(3);
            }
            2 => {
                (*this).next1 = Self::INVALID_SLOT;
                (*this).next2 = (*this).size;
                (*this).next4 = (*this).size.wrapping_add(2);
            }
            3 => {
                (*this).next1 = (*this).size;
                (*this).next2 = Self::INVALID_SLOT;
                (*this).next4 = (*this).size.wrapping_add(1);
            }
            _ => {}
        }
        result
    }

    /// Aligns the slot area so that future allocations begin at the alignment.
    /// Returns the number of slots needed to align the slot area.
    pub unsafe fn align(this: *mut Self, n: i32) -> i32 {
        rt::dcheck!(is_power_of_two_i32(n));
        rt::dcheck!(n <= 4);
        let mask = n.wrapping_sub(1);
        let misalignment = (*this).size & mask;
        let padding = n.wrapping_sub(misalignment) & mask;
        Self::allocate_unaligned(this, padding);
        padding
    }
}
