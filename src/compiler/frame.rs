// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/frame.cc, src/compiler/frame.h

use std::ptr;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::common::globals::{ELIDED_FRAME_SLOTS, SYSTEM_POINTER_SIZE};
use crate::src::execution::frame_constants::{CommonFrameConstants, frame_slot_to_fp_offset};
use crate::src::utils::bit_vector::{BitVector, GrowableBitVector};
use crate::src::zone::zone::Zone;
#[cfg(feature = "dchecks")]
use crate::{src::base::bits::is_power_of_two_i32, src::common::globals::SIMD128_SIZE};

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
/// starts at 4+spill_slot_count.  Callee stack slots correspond to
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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    pub fixed_slot_count: i32,
    pub spill_slot_count: i32,
    /// Account for return slots separately. Conceptually, they follow all
    /// allocated spill slots.
    pub return_slot_count: i32,
    pub slot_allocator: AlignedSlotAllocator,
    pub allocated_registers: *mut BitVector,
    pub allocated_double_registers: *mut BitVector,
    pub zone: *mut Zone,
    pub tagged_slots_bits: GrowableBitVector,
    pub invalidates_sp: bool,
}

impl Frame {
    #[inline]
    pub unsafe fn get_total_frame_slot_count(this: *const Self) -> i32 {
        (*this).slot_allocator.size().wrapping_add((*this).return_slot_count)
    }

    #[inline]
    pub unsafe fn get_fixed_slot_count(this: *const Self) -> i32 { (*this).fixed_slot_count }

    #[inline]
    pub unsafe fn get_spill_slot_count(this: *const Self) -> i32 { (*this).spill_slot_count }

    #[inline]
    pub unsafe fn get_return_slot_count(this: *const Self) -> i32 { (*this).return_slot_count }

    #[inline]
    pub unsafe fn set_allocated_registers(this: *mut Self, regs: *mut BitVector) {
        rt::dcheck!((*this).allocated_registers.is_null());
        (*this).allocated_registers = regs;
    }

    #[inline]
    pub unsafe fn set_allocated_double_registers(this: *mut Self, regs: *mut BitVector) {
        rt::dcheck!((*this).allocated_double_registers.is_null());
        (*this).allocated_double_registers = regs;
    }

    #[inline]
    pub unsafe fn did_allocate_double_registers(this: *const Self) -> bool {
        !BitVector::is_empty((*this).allocated_double_registers)
    }

    #[inline]
    pub unsafe fn align_saved_callee_register_slots(this: *mut Self, alignment: i32) {
        // DCHECK(!frame_aligned);
        rt::dcheck!(is_power_of_two_i32(alignment));
        rt::dcheck!(alignment <= SIMD128_SIZE);
        let alignment_in_slots = AlignedSlotAllocator::num_slots_for_width(alignment);
        let padding = AlignedSlotAllocator::align(&raw mut (*this).slot_allocator, alignment_in_slots);
        (*this).spill_slot_count = (*this).spill_slot_count.wrapping_add(padding);
    }

    #[inline]
    pub unsafe fn allocate_saved_callee_register_slots(this: *mut Self, count: i32) {
        // DCHECK(!frame_aligned);
        AlignedSlotAllocator::allocate_unaligned(&raw mut (*this).slot_allocator, count);
    }

    #[inline]
    pub unsafe fn allocate_spill_slot(this: *mut Self, width: i32, alignment: i32, is_tagged: bool) -> i32 {
        rt::dcheck!(
            Self::get_total_frame_slot_count(this)
                == (*this)
                    .fixed_slot_count
                    .wrapping_add((*this).spill_slot_count)
                    .wrapping_add((*this).return_slot_count)
        );
        rt::dcheck!(!is_tagged || width as usize == size_of::<usize>());
        rt::dcheck!(!is_tagged || alignment as usize == size_of::<usize>());
        // Never allocate spill slots after the callee-saved slots are defined.
        // DCHECK(!spill_slots_finished);
        // DCHECK(!frame_aligned);
        let actual_width = width.max(AlignedSlotAllocator::SLOT_SIZE);
        let actual_alignment = alignment.max(AlignedSlotAllocator::SLOT_SIZE);
        let slots = AlignedSlotAllocator::num_slots_for_width(actual_width);
        let old_end = (*this).slot_allocator.size();
        let slot: i32 = if actual_width == actual_alignment {
            // Simple allocation, alignment equal to width.
            AlignedSlotAllocator::allocate(&raw mut (*this).slot_allocator, slots)
        } else {
            // Complex allocation, alignment different from width.
            if actual_alignment > AlignedSlotAllocator::SLOT_SIZE {
                // Alignment required.
                let alignment_in_slots = AlignedSlotAllocator::num_slots_for_width(actual_alignment);
                AlignedSlotAllocator::align(&raw mut (*this).slot_allocator, alignment_in_slots);
            }
            AlignedSlotAllocator::allocate_unaligned(&raw mut (*this).slot_allocator, slots)
        };
        let end = (*this).slot_allocator.size();
        (*this).spill_slot_count = (*this).spill_slot_count.wrapping_add(end.wrapping_sub(old_end));
        let result_slot = slot.wrapping_add(slots).wrapping_sub(1);
        if is_tagged {
            GrowableBitVector::add(&raw mut (*this).tagged_slots_bits, result_slot, (*this).zone);
        }
        result_slot
    }

    #[inline]
    pub unsafe fn ensure_return_slots(this: *mut Self, count: i32) {
        // DCHECK(!frame_aligned);
        (*this).return_slot_count = (*this).return_slot_count.max(count);
    }

    #[inline]
    pub unsafe fn reserve_spill_slots(this: *mut Self, slot_count: usize) -> i32 {
        rt::dcheck!(0 == (*this).spill_slot_count);
        // DCHECK(!frame_aligned);
        (*this).spill_slot_count = (*this).spill_slot_count.wrapping_add(slot_count as i32);
        AlignedSlotAllocator::allocate_unaligned(&raw mut (*this).slot_allocator, slot_count as i32);
        (*this).slot_allocator.size().wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn tagged_slots(this: *const Self) -> *const GrowableBitVector { &raw const (*this).tagged_slots_bits }

    #[inline]
    pub unsafe fn set_invalidates_sp(this: *mut Self) { (*this).invalidates_sp = true; }
}

/// Represents an offset from either the stack pointer or frame pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameOffset {
    /// Encodes SP or FP in the low order bit.
    pub offset: i32,
}

impl FrameOffset {
    #[inline]
    pub unsafe fn from_stack_pointer(this: *mut Self) -> bool { ((*this).offset & 1) == Self::FROM_SP }

    #[inline]
    pub unsafe fn offset(this: *mut Self) -> i32 { (*this).offset & !1 }

    #[inline]
    // DCHECK_EQ(0, offset & 1);
    pub unsafe fn from_stack_pointer_with_offset(offset: i32) -> Self { Self::new(offset | Self::FROM_SP) }

    #[inline]
    // DCHECK_EQ(0, offset & 1);
    pub unsafe fn from_frame_pointer(offset: i32) -> Self { Self::new(offset | Self::FROM_FP) }

    #[inline]
    pub unsafe fn new(offset: i32) -> Self { Self { offset } }

    pub const FROM_SP: i32 = 1;

    pub const FROM_FP: i32 = 0;
}

/// Encapsulates the mutable state maintained during code generation about the
/// current function's frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameAccessState {
    pub frame: *const Frame,
    pub access_frame_with_fp: bool,
    pub sp_delta: i32,
    pub has_frame: bool,
}

impl FrameAccessState {
    #[inline]
    pub unsafe fn new(frame: *const Frame) -> Self {
        Self { frame, access_frame_with_fp: false, sp_delta: 0, has_frame: false }
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *const Frame { (*this).frame }

    #[inline]
    pub unsafe fn sp_delta(this: *const Self) -> i32 { (*this).sp_delta }

    #[inline]
    pub unsafe fn clear_sp_delta(this: *mut Self) { (*this).sp_delta = 0; }

    #[inline]
    pub unsafe fn increase_sp_delta(this: *mut Self, amount: i32) {
        (*this).sp_delta = (*this).sp_delta.wrapping_add(amount);
    }

    #[inline]
    pub unsafe fn access_frame_with_fp(this: *const Self) -> bool { (*this).access_frame_with_fp }

    /// Regardless of how we access slots on the stack - using sp or fp - do we
    /// have a frame, at the current stage in code generation.
    #[inline]
    pub unsafe fn has_frame(this: *const Self) -> bool { (*this).has_frame }

    #[inline]
    pub unsafe fn set_frame_access_to_fp(this: *mut Self) { (*this).access_frame_with_fp = true; }

    #[inline]
    pub unsafe fn set_frame_access_to_sp(this: *mut Self) { (*this).access_frame_with_fp = false; }

    #[inline]
    pub unsafe fn get_sp_to_fp_slot_count(this: *const Self) -> i32 {
        let frame_slot_count: i32 = (if Self::has_frame(this) {
            Frame::get_total_frame_slot_count(Self::frame(this))
        } else {
            ELIDED_FRAME_SLOTS
        })
        .wrapping_sub(CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP);
        frame_slot_count.wrapping_add(Self::sp_delta(this))
    }

    #[inline]
    pub unsafe fn get_sp_to_fp_offset(this: *const Self) -> i32 {
        Self::get_sp_to_fp_slot_count(this).wrapping_mul(SYSTEM_POINTER_SIZE)
    }
}

impl Frame {
    pub unsafe fn construct(this: *mut Self, fixed_frame_size_in_slots: i32, zone: *mut Zone) {
        (*this).fixed_slot_count = fixed_frame_size_in_slots;
        (*this).spill_slot_count = 0;
        (*this).return_slot_count = 0;
        (*this).slot_allocator = AlignedSlotAllocator::new();
        (*this).allocated_registers = ptr::null_mut();
        (*this).allocated_double_registers = ptr::null_mut();
        (*this).zone = zone;
        GrowableBitVector::construct(&raw mut (*this).tagged_slots_bits);
        (*this).invalidates_sp = false;
        AlignedSlotAllocator::allocate_unaligned(&raw mut (*this).slot_allocator, fixed_frame_size_in_slots);
    }

    pub unsafe fn align_frame(this: *mut Self, alignment: i32) {
        // In the calculations below we assume that alignment is a power of 2.
        rt::dcheck!(is_power_of_two_i32(alignment));
        let alignment_in_slots = AlignedSlotAllocator::num_slots_for_width(alignment);
        // We have to align return slots separately, because they are claimed
        // separately on the stack.
        let mask = alignment_in_slots.wrapping_sub(1);
        let return_delta = alignment_in_slots.wrapping_sub((*this).return_slot_count & mask);
        if return_delta != alignment_in_slots {
            (*this).return_slot_count = (*this).return_slot_count.wrapping_add(return_delta);
        }
        let delta = alignment_in_slots.wrapping_sub((*this).slot_allocator.size() & mask);
        if delta != alignment_in_slots {
            AlignedSlotAllocator::align(&raw mut (*this).slot_allocator, alignment_in_slots);
            if (*this).spill_slot_count != 0 {
                (*this).spill_slot_count = (*this).spill_slot_count.wrapping_add(delta);
            }
        }
    }
}

impl FrameAccessState {
    pub unsafe fn mark_has_frame(this: *mut Self, state: bool) {
        (*this).has_frame = state;
        Self::set_frame_access_to_default(this);
    }

    pub unsafe fn set_frame_access_to_default(this: *mut Self) {
        if Self::has_frame(this) {
            Self::set_frame_access_to_fp(this);
        } else {
            Self::set_frame_access_to_sp(this);
        }
    }

    /// Get the frame offset for a given spill slot. The location depends on the
    /// calling convention and the specific frame layout, and may thus be
    /// architecture-specific. Negative spill slots indicate arguments on the
    /// caller's frame.
    pub unsafe fn get_frame_offset(this: *const Self, spill_slot: i32) -> FrameOffset {
        let frame_offset = frame_slot_to_fp_offset(spill_slot);
        if Self::access_frame_with_fp(this) && spill_slot < Frame::get_total_frame_slot_count((*this).frame) {
            FrameOffset::from_frame_pointer(frame_offset)
        } else {
            // Either there is no frame (or we are accessing relative to SP), or this is
            // a temporary stack slot pushed below the frame (e.g., by GapResolver).
            // Temporary stack slots must always be addressed relative to SP because SP
            // may have been dynamically adjusted (e.g., aligned by prepare_call_c_function
            // or switched by set_stack_pointer), in which case FP-relative addressing
            // would not reach the pushed slot.
            rt::dcheck!(!Self::access_frame_with_fp(this) || Self::has_frame(this));
            let sp_offset = frame_offset.wrapping_add(Self::get_sp_to_fp_offset(this));
            rt::dcheck!(sp_offset >= 0);
            FrameOffset::from_stack_pointer_with_offset(sp_offset)
        }
    }

    pub unsafe fn get_sp_slot_count(this: *const Self) -> i32 {
        (if Self::has_frame(this) { Frame::get_total_frame_slot_count((*this).frame) } else { ELIDED_FRAME_SLOTS })
            .wrapping_add(Self::sp_delta(this))
    }
}
