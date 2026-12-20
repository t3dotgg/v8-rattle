// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/frame.cc, src/compiler/frame.h

use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::common::globals::{kElidedFrameSlots, kSystemPointerSize};
use crate::src::execution::frame_constants::{CommonFrameConstants, FrameSlotToFPOffset};
use crate::src::utils::bit_vector::{BitVector, GrowableBitVector};
use crate::src::zone::zone::Zone;

impl Frame {
    pub unsafe fn ctor(this: *mut Self, fixed_frame_size_in_slots: i32, zone: *mut Zone) {
        (*this).fixed_slot_count_ = fixed_frame_size_in_slots;
        (*this).spill_slot_count_ = 0;
        (*this).return_slot_count_ = 0;
        (*this).slot_allocator_ = AlignedSlotAllocator::new();
        (*this).allocated_registers_ = std::ptr::null_mut::<BitVector>();
        (*this).allocated_double_registers_ = std::ptr::null_mut::<BitVector>();
        (*this).zone_ = zone;
        GrowableBitVector::ctor(&raw mut (*this).tagged_slots_bits_);
        (*this).invalidates_sp_ = false;
        AlignedSlotAllocator::AllocateUnaligned(&raw mut (*this).slot_allocator_, fixed_frame_size_in_slots);
    }

    pub unsafe fn AlignFrame(this: *mut Self, alignment: i32) {
        // In the calculations below we assume that alignment is a power of 2.
        let alignment_in_slots = AlignedSlotAllocator::NumSlotsForWidth(alignment);
        // We have to align return slots separately, because they are claimed
        // separately on the stack.
        let mask = alignment_in_slots.wrapping_sub(1);
        let return_delta = alignment_in_slots.wrapping_sub((*this).return_slot_count_ & mask);
        if return_delta != alignment_in_slots {
            (*this).return_slot_count_ = (*this).return_slot_count_.wrapping_add(return_delta);
        }
        let delta = alignment_in_slots.wrapping_sub((*this).slot_allocator_.Size() & mask);
        if delta != alignment_in_slots {
            AlignedSlotAllocator::Align(&raw mut (*this).slot_allocator_, alignment_in_slots);
            if (*this).spill_slot_count_ != 0 {
                (*this).spill_slot_count_ = (*this).spill_slot_count_.wrapping_add(delta);
            }
        }
    }
}

impl FrameAccessState {
    pub unsafe fn MarkHasFrame(this: *mut Self, state: bool) {
        (*this).has_frame_ = state;
        Self::SetFrameAccessToDefault(this);
    }

    pub unsafe fn SetFrameAccessToDefault(this: *mut Self) {
        if Self::has_frame(this) {
            Self::SetFrameAccessToFP(this);
        } else {
            Self::SetFrameAccessToSP(this);
        }
    }

    /// Get the frame offset for a given spill slot. The location depends on the
    /// calling convention and the specific frame layout, and may thus be
    /// architecture-specific. Negative spill slots indicate arguments on the
    /// caller's frame.
    pub unsafe fn GetFrameOffset(this: *const Self, spill_slot: i32) -> FrameOffset {
        let frame_offset = FrameSlotToFPOffset(spill_slot);
        if Self::access_frame_with_fp(this) && spill_slot < Frame::GetTotalFrameSlotCount((*this).frame_) {
            FrameOffset::FromFramePointer(frame_offset)
        } else {
            // Either there is no frame (or we are accessing relative to SP), or this is
            // a temporary stack slot pushed below the frame (e.g., by GapResolver).
            // Temporary stack slots must always be addressed relative to SP because SP
            // may have been dynamically adjusted (e.g., aligned by PrepareCallCFunction
            // or switched by SetStackPointer), in which case FP-relative addressing
            // would not reach the pushed slot.
            let sp_offset = frame_offset.wrapping_add(Self::GetSPToFPOffset(this));
            FrameOffset::FromStackPointer(sp_offset)
        }
    }

    pub unsafe fn GetSPSlotCount(this: *const Self) -> i32 {
        (if Self::has_frame(this) { Frame::GetTotalFrameSlotCount((*this).frame_) } else { kElidedFrameSlots })
            .wrapping_add(Self::sp_delta(this))
    }
}

/// Collects the spill slot and other frame slot requirements for a compiled
/// function. Frames are usually populated by the register allocator and are used
/// by Linkage to generate code for the prologue and epilogue to compiled
/// code. Frame objects must be considered immutable once they've been
/// instantiated and the basic information about the frame has been collected
/// into them. Mutable state associated with the frame is stored separately in
/// FrameAccessState.
///
/// Frames are divided up into four regions.
/// - The first is the fixed header, which always has a constant size and can be
///   predicted before code generation begins depending on the type of code being
///   generated.
/// - The second is the region for spill slots, which is immediately below the
///   fixed header and grows as the register allocator needs to spill to the
///   stack and asks the frame for more space.
/// - The third region, which contains the callee-saved registers must be
///   reserved after register allocation, since its size can only be precisely
///   determined after register allocation once the number of used callee-saved
///   register is certain.
/// - The fourth region is a scratch area for return values from other functions
///   called, if multiple returns cannot all be passed in registers. This region
///   Must be last in a stack frame, so that it is positioned immediately below
///   the stack frame of a callee to store to.
///
/// The frame region immediately below the fixed header contains spill slots
/// starting at slot 4 for JSFunctions.  The callee-saved frame region below that
/// starts at 4+spill_slot_count_.  Callee stack slots correspond to
/// parameters that are accessible through negative slot ids.
///
/// Every slot of a caller or callee frame is accessible by the register
/// allocator and gap resolver with a SpillSlotOperand containing its
/// corresponding slot id.
///
/// Below an example JSFunction Frame with slot ids, frame regions and contents:
///
///  slot      JS frame
///       +-----------------+--------------------------------
///  -n-1 |  parameter n    |                            ^
///       |- - - - - - - - -|                            |
///  -n   |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2   |  parameter 1    |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1   |  parameter 0    |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | Fixed                      |
///       |- - - - - - - - -| Header <-- frame ptr       |
///   2   |Context/Frm. Type|   |                        |
///       |- - - - - - - - -|   |                        |
///   3   |   [JSFunction]  |   v                        |
///       +-----------------+----                        |
///   4   |    spill 1      |   ^                      Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  |      ...        | Spill slots           (slot >= 0)
///       |- - - - - - - - -|   |                        |
///  m+3  |    spill m      |   v                        |
///       +-----------------+----                        |
///  m+4  |  callee-saved 1 |   ^                        |
///       |- - - - - - - - -|   |                        |
///       |      ...        | Callee-saved               |
///       |- - - - - - - - -|   |                        |
/// m+r+3 |  callee-saved r |   v                        |
///       +-----------------+----                        |
/// m+r+4 |    return 0     |   ^                        |
///       |- - - - - - - - -|   |                        |
///       |      ...        | Return                     |
///       |- - - - - - - - -|   |                        |
///       |    return q-1   |   v                        v
///  -----+-----------------+----- <-- stack ptr -------------
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    pub fixed_slot_count_: i32,
    pub spill_slot_count_: i32,
    /// Account for return slots separately. Conceptually, they follow all
    /// allocated spill slots.
    pub return_slot_count_: i32,
    pub slot_allocator_: AlignedSlotAllocator,
    pub allocated_registers_: *mut BitVector,
    pub allocated_double_registers_: *mut BitVector,
    pub zone_: *mut Zone,
    pub tagged_slots_bits_: GrowableBitVector,
    pub invalidates_sp_: bool,
}

impl Frame {
    #[inline]
    pub unsafe fn GetTotalFrameSlotCount(this: *const Self) -> i32 {
        (*this).slot_allocator_.Size().wrapping_add((*this).return_slot_count_)
    }

    #[inline]
    pub unsafe fn GetFixedSlotCount(this: *const Self) -> i32 { (*this).fixed_slot_count_ }

    #[inline]
    pub unsafe fn GetSpillSlotCount(this: *const Self) -> i32 { (*this).spill_slot_count_ }

    #[inline]
    pub unsafe fn GetReturnSlotCount(this: *const Self) -> i32 { (*this).return_slot_count_ }

    #[inline]
    pub unsafe fn SetAllocatedRegisters(this: *mut Self, regs: *mut BitVector) { (*this).allocated_registers_ = regs; }

    #[inline]
    pub unsafe fn SetAllocatedDoubleRegisters(this: *mut Self, regs: *mut BitVector) {
        (*this).allocated_double_registers_ = regs;
    }

    #[inline]
    pub unsafe fn DidAllocateDoubleRegisters(this: *const Self) -> bool {
        !BitVector::IsEmpty((*this).allocated_double_registers_)
    }

    #[inline]
    pub unsafe fn AlignSavedCalleeRegisterSlots(this: *mut Self, alignment: i32) {
        let alignment_in_slots = AlignedSlotAllocator::NumSlotsForWidth(alignment);
        let padding = AlignedSlotAllocator::Align(&raw mut (*this).slot_allocator_, alignment_in_slots);
        (*this).spill_slot_count_ = (*this).spill_slot_count_.wrapping_add(padding);
    }

    #[inline]
    pub unsafe fn AllocateSavedCalleeRegisterSlots(this: *mut Self, count: i32) {
        AlignedSlotAllocator::AllocateUnaligned(&raw mut (*this).slot_allocator_, count);
    }

    #[inline]
    pub unsafe fn AllocateSpillSlot(this: *mut Self, width: i32, alignment: i32, is_tagged: bool) -> i32 {
        // Never allocate spill slots after the callee-saved slots are defined.
        let actual_width = width.max(AlignedSlotAllocator::kSlotSize);
        let actual_alignment = alignment.max(AlignedSlotAllocator::kSlotSize);
        let slots = AlignedSlotAllocator::NumSlotsForWidth(actual_width);
        let old_end = (*this).slot_allocator_.Size();
        let slot: i32 = if actual_width == actual_alignment {
            // Simple allocation, alignment equal to width.
            AlignedSlotAllocator::Allocate(&raw mut (*this).slot_allocator_, slots)
        } else {
            // Complex allocation, alignment different from width.
            if actual_alignment > AlignedSlotAllocator::kSlotSize {
                // Alignment required.
                let alignment_in_slots = AlignedSlotAllocator::NumSlotsForWidth(actual_alignment);
                AlignedSlotAllocator::Align(&raw mut (*this).slot_allocator_, alignment_in_slots);
            }
            AlignedSlotAllocator::AllocateUnaligned(&raw mut (*this).slot_allocator_, slots)
        };
        let end = (*this).slot_allocator_.Size();
        (*this).spill_slot_count_ = (*this).spill_slot_count_.wrapping_add(end.wrapping_sub(old_end));
        let result_slot = slot.wrapping_add(slots).wrapping_sub(1);
        if is_tagged {
            GrowableBitVector::Add(&raw mut (*this).tagged_slots_bits_, result_slot, (*this).zone_);
        }
        result_slot
    }

    #[inline]
    pub unsafe fn EnsureReturnSlots(this: *mut Self, count: i32) {
        (*this).return_slot_count_ = (*this).return_slot_count_.max(count);
    }

    #[inline]
    pub unsafe fn ReserveSpillSlots(this: *mut Self, slot_count: usize) -> i32 {
        (*this).spill_slot_count_ = (*this).spill_slot_count_.wrapping_add(slot_count as i32);
        AlignedSlotAllocator::AllocateUnaligned(&raw mut (*this).slot_allocator_, slot_count as i32);
        (*this).slot_allocator_.Size().wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn tagged_slots(this: *const Self) -> *const GrowableBitVector { &raw const (*this).tagged_slots_bits_ }

    #[inline]
    pub unsafe fn set_invalidates_sp(this: *mut Self) { (*this).invalidates_sp_ = true; }
}

/// Represents an offset from either the stack pointer or frame pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameOffset {
    /// Encodes SP or FP in the low order bit.
    pub offset_: i32,
}

impl FrameOffset {
    #[inline]
    pub unsafe fn from_stack_pointer(this: *mut Self) -> bool { ((*this).offset_ & 1) == Self::kFromSp }

    #[inline]
    pub unsafe fn offset(this: *mut Self) -> i32 { (*this).offset_ & !1 }

    #[inline]
    pub unsafe fn FromStackPointer(offset: i32) -> Self { Self::new(offset | Self::kFromSp) }

    #[inline]
    pub unsafe fn FromFramePointer(offset: i32) -> Self { Self::new(offset | Self::kFromFp) }

    #[inline]
    pub unsafe fn new(offset: i32) -> Self { Self { offset_: offset } }

    pub const kFromSp: i32 = 1;

    pub const kFromFp: i32 = 0;
}

/// Encapsulates the mutable state maintained during code generation about the
/// current function's frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameAccessState {
    pub frame_: *const Frame,
    pub access_frame_with_fp_: bool,
    pub sp_delta_: i32,
    pub has_frame_: bool,
}

impl FrameAccessState {
    #[inline]
    pub unsafe fn new(frame: *const Frame) -> Self {
        Self { frame_: frame, access_frame_with_fp_: false, sp_delta_: 0, has_frame_: false }
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *const Frame { (*this).frame_ }

    #[inline]
    pub unsafe fn sp_delta(this: *const Self) -> i32 { (*this).sp_delta_ }

    #[inline]
    pub unsafe fn ClearSPDelta(this: *mut Self) { (*this).sp_delta_ = 0; }

    #[inline]
    pub unsafe fn IncreaseSPDelta(this: *mut Self, amount: i32) {
        (*this).sp_delta_ = (*this).sp_delta_.wrapping_add(amount);
    }

    #[inline]
    pub unsafe fn access_frame_with_fp(this: *const Self) -> bool { (*this).access_frame_with_fp_ }

    /// Regardless of how we access slots on the stack - using sp or fp - do we
    /// have a frame, at the current stage in code generation.
    #[inline]
    pub unsafe fn has_frame(this: *const Self) -> bool { (*this).has_frame_ }

    #[inline]
    pub unsafe fn SetFrameAccessToFP(this: *mut Self) { (*this).access_frame_with_fp_ = true; }

    #[inline]
    pub unsafe fn SetFrameAccessToSP(this: *mut Self) { (*this).access_frame_with_fp_ = false; }

    #[inline]
    pub unsafe fn GetSPToFPSlotCount(this: *const Self) -> i32 {
        let frame_slot_count: i32 =
            (if Self::has_frame(this) { Frame::GetTotalFrameSlotCount(Self::frame(this)) } else { kElidedFrameSlots })
                .wrapping_sub(CommonFrameConstants::kFixedSlotCountAboveFp);
        frame_slot_count.wrapping_add(Self::sp_delta(this))
    }

    #[inline]
    pub unsafe fn GetSPToFPOffset(this: *const Self) -> i32 {
        Self::GetSPToFPSlotCount(this).wrapping_mul(kSystemPointerSize)
    }
}
