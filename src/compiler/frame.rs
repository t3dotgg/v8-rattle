// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/frame.cc, src/compiler/frame.h

use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::common::globals::{ELIDED_FRAME_SLOTS, SYSTEM_POINTER_SIZE};
use crate::src::execution::frame_constants::{CommonFrameConstants, frame_slot_to_fp_offset};
use crate::src::utils::bit_vector::{BitVector, GrowableBitVector};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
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
    pub allocated_registers: Ptr<BitVector>,
    pub allocated_double_registers: Ptr<BitVector>,
    pub zone: Ptr<Zone>,
    pub tagged_slots_bits: GrowableBitVector,
    pub invalidates_sp: bool,
}

impl Frame {
    #[inline]
    pub unsafe fn get_total_frame_slot_count(&self) -> i32 {
        self.slot_allocator.size().wrapping_add(self.return_slot_count)
    }

    #[inline]
    pub unsafe fn get_fixed_slot_count(&self) -> i32 { self.fixed_slot_count }

    #[inline]
    pub unsafe fn get_spill_slot_count(&self) -> i32 { self.spill_slot_count }

    #[inline]
    pub unsafe fn get_return_slot_count(&self) -> i32 { self.return_slot_count }

    #[inline]
    pub unsafe fn set_allocated_registers(&self, regs: Ptr<BitVector>) {
        rt::dcheck!(self.allocated_registers.is_null());
        self.m().allocated_registers = regs;
    }

    #[inline]
    pub unsafe fn set_allocated_double_registers(&self, regs: Ptr<BitVector>) {
        rt::dcheck!(self.allocated_double_registers.is_null());
        self.m().allocated_double_registers = regs;
    }

    #[inline]
    pub unsafe fn did_allocate_double_registers(&self) -> bool { !self.allocated_double_registers.is_empty() }

    #[inline]
    pub unsafe fn align_saved_callee_register_slots(&self, alignment: i32) {
        // DCHECK(!frame_aligned);
        rt::dcheck!(is_power_of_two_i32(alignment));
        rt::dcheck!(alignment <= SIMD128_SIZE);
        let alignment_in_slots = AlignedSlotAllocator::num_slots_for_width(alignment);
        let padding = self.slot_allocator.align(alignment_in_slots);
        self.m().spill_slot_count = self.spill_slot_count.wrapping_add(padding);
    }

    #[inline]
    pub unsafe fn allocate_saved_callee_register_slots(&self, count: i32) {
        // DCHECK(!frame_aligned);
        self.slot_allocator.allocate_unaligned(count);
    }

    #[inline]
    pub unsafe fn allocate_spill_slot(&self, width: i32, alignment: i32, is_tagged: bool) -> i32 {
        rt::dcheck!(
            self.get_total_frame_slot_count()
                == self.fixed_slot_count.wrapping_add(self.spill_slot_count).wrapping_add(self.return_slot_count)
        );
        rt::dcheck!(!is_tagged || width as usize == size_of::<usize>());
        rt::dcheck!(!is_tagged || alignment as usize == size_of::<usize>());
        // Never allocate spill slots after the callee-saved slots are defined.
        // DCHECK(!spill_slots_finished);
        // DCHECK(!frame_aligned);
        let actual_width = width.max(AlignedSlotAllocator::SLOT_SIZE);
        let actual_alignment = alignment.max(AlignedSlotAllocator::SLOT_SIZE);
        let slots = AlignedSlotAllocator::num_slots_for_width(actual_width);
        let old_end = self.slot_allocator.size();
        let slot: i32 = if actual_width == actual_alignment {
            // Simple allocation, alignment equal to width.
            self.slot_allocator.allocate(slots)
        } else {
            // Complex allocation, alignment different from width.
            if actual_alignment > AlignedSlotAllocator::SLOT_SIZE {
                // Alignment required.
                let alignment_in_slots = AlignedSlotAllocator::num_slots_for_width(actual_alignment);
                self.slot_allocator.align(alignment_in_slots);
            }
            self.slot_allocator.allocate_unaligned(slots)
        };
        let end = self.slot_allocator.size();
        self.m().spill_slot_count = self.spill_slot_count.wrapping_add(end.wrapping_sub(old_end));
        let result_slot = slot.wrapping_add(slots).wrapping_sub(1);
        if is_tagged {
            self.tagged_slots_bits.add(result_slot, self.zone);
        }
        result_slot
    }

    #[inline]
    pub unsafe fn ensure_return_slots(&self, count: i32) {
        // DCHECK(!frame_aligned);
        self.m().return_slot_count = self.return_slot_count.max(count);
    }

    #[inline]
    pub unsafe fn reserve_spill_slots(&self, slot_count: usize) -> i32 {
        rt::dcheck!(0 == self.spill_slot_count);
        // DCHECK(!frame_aligned);
        self.m().spill_slot_count = self.spill_slot_count.wrapping_add(slot_count as i32);
        self.slot_allocator.allocate_unaligned(slot_count as i32);
        self.slot_allocator.size().wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn tagged_slots(&self) -> Ptr<GrowableBitVector> { self.tagged_slots_bits.p() }

    #[inline]
    pub unsafe fn set_invalidates_sp(&self) { self.m().invalidates_sp = true; }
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
    pub unsafe fn from_stack_pointer(&self) -> bool { (self.offset & 1) == Self::FROM_SP }

    #[inline]
    pub unsafe fn offset(&self) -> i32 { self.offset & !1 }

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
    pub frame: Ptr<Frame>,
    pub access_frame_with_fp: bool,
    pub sp_delta: i32,
    pub has_frame: bool,
}

impl FrameAccessState {
    #[inline]
    pub unsafe fn new(frame: Ptr<Frame>) -> Self {
        Self { frame, access_frame_with_fp: false, sp_delta: 0, has_frame: false }
    }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<Frame> { self.frame }

    #[inline]
    pub unsafe fn sp_delta(&self) -> i32 { self.sp_delta }

    #[inline]
    pub unsafe fn clear_sp_delta(&self) { self.m().sp_delta = 0; }

    #[inline]
    pub unsafe fn increase_sp_delta(&self, amount: i32) { self.m().sp_delta = self.sp_delta.wrapping_add(amount); }

    #[inline]
    pub unsafe fn access_frame_with_fp(&self) -> bool { self.access_frame_with_fp }

    /// Regardless of how we access slots on the stack - using sp or fp - do we
    /// have a frame, at the current stage in code generation.
    #[inline]
    pub unsafe fn has_frame(&self) -> bool { self.has_frame }

    #[inline]
    pub unsafe fn set_frame_access_to_fp(&self) { self.m().access_frame_with_fp = true; }

    #[inline]
    pub unsafe fn set_frame_access_to_sp(&self) { self.m().access_frame_with_fp = false; }

    #[inline]
    pub unsafe fn get_sp_to_fp_slot_count(&self) -> i32 {
        let frame_slot_count: i32 =
            (if self.has_frame() { self.frame().get_total_frame_slot_count() } else { ELIDED_FRAME_SLOTS })
                .wrapping_sub(CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP);
        frame_slot_count.wrapping_add(self.sp_delta())
    }

    #[inline]
    pub unsafe fn get_sp_to_fp_offset(&self) -> i32 { self.get_sp_to_fp_slot_count().wrapping_mul(SYSTEM_POINTER_SIZE) }
}

impl Frame {
    pub unsafe fn construct(&self, fixed_frame_size_in_slots: i32, zone: Ptr<Zone>) {
        self.m().fixed_slot_count = fixed_frame_size_in_slots;
        self.m().spill_slot_count = 0;
        self.m().return_slot_count = 0;
        self.m().slot_allocator = AlignedSlotAllocator::new();
        self.m().allocated_registers = Ptr::null();
        self.m().allocated_double_registers = Ptr::null();
        self.m().zone = zone;
        self.tagged_slots_bits.construct();
        self.m().invalidates_sp = false;
        self.slot_allocator.allocate_unaligned(fixed_frame_size_in_slots);
    }

    pub unsafe fn align_frame(&self, alignment: i32) {
        // In the calculations below we assume that alignment is a power of 2.
        rt::dcheck!(is_power_of_two_i32(alignment));
        let alignment_in_slots = AlignedSlotAllocator::num_slots_for_width(alignment);
        // We have to align return slots separately, because they are claimed
        // separately on the stack.
        let mask = alignment_in_slots.wrapping_sub(1);
        let return_delta = alignment_in_slots.wrapping_sub(self.return_slot_count & mask);
        if return_delta != alignment_in_slots {
            self.m().return_slot_count = self.return_slot_count.wrapping_add(return_delta);
        }
        let delta = alignment_in_slots.wrapping_sub(self.slot_allocator.size() & mask);
        if delta != alignment_in_slots {
            self.slot_allocator.align(alignment_in_slots);
            if self.spill_slot_count != 0 {
                self.m().spill_slot_count = self.spill_slot_count.wrapping_add(delta);
            }
        }
    }
}

impl FrameAccessState {
    pub unsafe fn mark_has_frame(&self, state: bool) {
        self.m().has_frame = state;
        self.set_frame_access_to_default();
    }

    pub unsafe fn set_frame_access_to_default(&self) {
        if self.has_frame() {
            self.set_frame_access_to_fp();
        } else {
            self.set_frame_access_to_sp();
        }
    }

    /// Get the frame offset for a given spill slot. The location depends on the
    /// calling convention and the specific frame layout, and may thus be
    /// architecture-specific. Negative spill slots indicate arguments on the
    /// caller's frame.
    pub unsafe fn get_frame_offset(&self, spill_slot: i32) -> FrameOffset {
        let frame_offset = frame_slot_to_fp_offset(spill_slot);
        if self.access_frame_with_fp() && spill_slot < self.frame.get_total_frame_slot_count() {
            FrameOffset::from_frame_pointer(frame_offset)
        } else {
            // Either there is no frame (or we are accessing relative to SP), or this is
            // a temporary stack slot pushed below the frame (e.g., by GapResolver).
            // Temporary stack slots must always be addressed relative to SP because SP
            // may have been dynamically adjusted (e.g., aligned by prepare_call_c_function
            // or switched by set_stack_pointer), in which case FP-relative addressing
            // would not reach the pushed slot.
            rt::dcheck!(!self.access_frame_with_fp() || self.has_frame());
            let sp_offset = frame_offset.wrapping_add(self.get_sp_to_fp_offset());
            rt::dcheck!(sp_offset >= 0);
            FrameOffset::from_stack_pointer_with_offset(sp_offset)
        }
    }

    pub unsafe fn get_sp_slot_count(&self) -> i32 {
        (if self.has_frame() { self.frame.get_total_frame_slot_count() } else { ELIDED_FRAME_SLOTS })
            .wrapping_add(self.sp_delta())
    }
}
