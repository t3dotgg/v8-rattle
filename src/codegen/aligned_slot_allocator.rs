// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/aligned-slot-allocator.cc, src/codegen/aligned-slot-allocator.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kSystemPointerSize;

impl AlignedSlotAllocator {
    pub unsafe fn NextSlot(this: *const Self, n: i32) -> i32 {
        if n <= 1 && Self::IsValid((*this).next1_) {
            return (*this).next1_;
        }
        if n <= 2 && Self::IsValid((*this).next2_) {
            return (*this).next2_;
        }
        (*this).next4_
    }

    pub unsafe fn Allocate(this: *mut Self, n: i32) -> i32 {
        // The sentinel value kInvalidSlot is used to indicate no slot.
        // next1_ is the index of the 1 slot fragment, or kInvalidSlot.
        // next2_ is the 2-aligned index of the 2 slot fragment, or kInvalidSlot.
        // next4_ is the 4-aligned index of the next 4 slot group. It is always valid.
        // In order to ensure we only have a single 1- or 2-slot fragment, we greedily
        // use any fragment that satisfies the request.
        let mut result: i32 = Self::kInvalidSlot;
        match n {
            1 => {
                if Self::IsValid((*this).next1_) {
                    result = (*this).next1_;
                    (*this).next1_ = Self::kInvalidSlot;
                } else if Self::IsValid((*this).next2_) {
                    result = (*this).next2_;
                    (*this).next1_ = result.wrapping_add(1);
                    (*this).next2_ = Self::kInvalidSlot;
                } else {
                    result = (*this).next4_;
                    (*this).next1_ = result.wrapping_add(1);
                    (*this).next2_ = result.wrapping_add(2);
                    (*this).next4_ = (*this).next4_.wrapping_add(4);
                }
            }
            2 => {
                if Self::IsValid((*this).next2_) {
                    result = (*this).next2_;
                    (*this).next2_ = Self::kInvalidSlot;
                } else {
                    result = (*this).next4_;
                    (*this).next2_ = result.wrapping_add(2);
                    (*this).next4_ = (*this).next4_.wrapping_add(4);
                }
            }
            4 => {
                result = (*this).next4_;
                (*this).next4_ = (*this).next4_.wrapping_add(4);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        (*this).size_ = (*this).size_.max(result.wrapping_add(n));
        result
    }

    pub unsafe fn AllocateUnaligned(this: *mut Self, n: i32) -> i32 {
        // Reserve |n| slots at |size_|, invalidate fragments below the new |size_|,
        // and add any new fragments beyond the new |size_|.
        let result = (*this).size_;
        (*this).size_ = (*this).size_.wrapping_add(n);
        match (*this).size_ & 3 {
            0 => {
                (*this).next2_ = Self::kInvalidSlot;
                (*this).next1_ = (*this).next2_;
                (*this).next4_ = (*this).size_;
            }
            1 => {
                (*this).next1_ = (*this).size_;
                (*this).next2_ = (*this).size_.wrapping_add(1);
                (*this).next4_ = (*this).size_.wrapping_add(3);
            }
            2 => {
                (*this).next1_ = Self::kInvalidSlot;
                (*this).next2_ = (*this).size_;
                (*this).next4_ = (*this).size_.wrapping_add(2);
            }
            3 => {
                (*this).next1_ = (*this).size_;
                (*this).next2_ = Self::kInvalidSlot;
                (*this).next4_ = (*this).size_.wrapping_add(1);
            }
            _ => {}
        }
        result
    }

    pub unsafe fn Align(this: *mut Self, n: i32) -> i32 {
        let mask: i32 = n.wrapping_sub(1);
        let misalignment: i32 = (*this).size_ & mask;
        let padding: i32 = n.wrapping_sub(misalignment) & mask;
        Self::AllocateUnaligned(this, padding);
        padding
    }
}

// An aligned slot allocator. Allocates groups of 1, 2, or 4 slots such that the
// first slot of the group is aligned to the group size. The allocator can also
// allocate unaligned groups of arbitrary size, and an align the number of slots
// to 1, 2, or 4 slots. The allocator tries to be as thrifty as possible by
// reusing alignment padding slots in subsequent smaller slot allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocator {
    pub next1_: i32,
    pub next2_: i32,
    pub next4_: i32,
    pub size_: i32,
}

impl AlignedSlotAllocator {
    // Slots are always multiples of pointer-sized units.
    pub const kSlotSize: i32 = kSystemPointerSize;

    #[inline]
    pub unsafe fn NumSlotsForWidth(bytes: i32) -> i32 {
        bytes.wrapping_add(Self::kSlotSize).wrapping_sub(1) / Self::kSlotSize
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { next1_: Self::kInvalidSlot, next2_: Self::kInvalidSlot, next4_: 0, size_: 0 } }

    // Returns the size of the slot area, in slots. This will be greater than any
    // already allocated slot index.
    #[inline]
    pub unsafe fn Size(self) -> i32 { self.size_ }

    pub const kInvalidSlot: i32 = -1;

    #[inline]
    pub unsafe fn IsValid(slot: i32) -> bool { slot > Self::kInvalidSlot }
}
