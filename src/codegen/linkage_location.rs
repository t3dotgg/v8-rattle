// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/linkage-location.h

use crate::src::base::bit_field::{BitField_u32_0_1, base_kMask_e2ccc, base_kShift_185f4, base_kShift_41d33};
use crate::src::codegen::machine_type::{ElementSizeInPointers, IsSubtype, MachineType};
use crate::src::common::globals::kSystemPointerSize;
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};

/// Describes the location for a parameter or a return value to a call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageLocation {
    pub bit_field_: i32,
    pub machine_type_: MachineType,
}

impl LinkageLocation {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).bit_field_ = (*p1).bit_field_;
        (*this).machine_type_ = (*p1).machine_type_;
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.bit_field_ == other.bit_field_ && self.machine_type_.op_eq(other.machine_type_)
    }

    #[inline]
    pub unsafe fn IsSameLocation(a: *const Self, b: *const Self) -> bool {
        // Different MachineTypes may end up at the same physical location. With the
        // sub-type check we make sure that types like {AnyTagged} and
        // {TaggedPointer} which would end up with the same physical location are
        // considered equal here.
        (*a).bit_field_ == (*b).bit_field_
            && (IsSubtype((*a).machine_type_.representation(), (*b).machine_type_.representation())
                || IsSubtype((*b).machine_type_.representation(), (*a).machine_type_.representation()))
    }

    #[inline]
    pub unsafe fn ForAnyRegister(type_: MachineType) -> Self { Self::new(Self::REGISTER, Self::ANY_REGISTER, type_) }

    #[inline]
    pub unsafe fn ForRegister(reg: i32, type_: MachineType) -> Self { Self::new(Self::REGISTER, reg, type_) }

    #[inline]
    pub unsafe fn ForCallerFrameSlot(slot: i32, type_: MachineType) -> Self { Self::new(Self::STACK_SLOT, slot, type_) }

    #[inline]
    pub unsafe fn ForCalleeFrameSlot(slot: i32, type_: MachineType) -> Self {
        // TODO(titzer): bailout instead of crashing here.
        Self::new(Self::STACK_SLOT, slot, type_)
    }

    /// TODO(ahaas): Extract these TurboFan-specific functions from the
    /// LinkageLocation.
    #[inline]
    pub unsafe fn ForSavedCallerReturnAddress() -> Self {
        Self::ForCalleeFrameSlot(
            (CommonFrameConstants::kCallerPCOffset - CommonFrameConstants::kCallerPCOffset) / kSystemPointerSize,
            MachineType::Pointer(),
        )
    }

    #[inline]
    pub unsafe fn ForSavedCallerFunction() -> Self {
        Self::ForCalleeFrameSlot(
            (CommonFrameConstants::kCallerPCOffset - StandardFrameConstants::kFunctionOffset) / kSystemPointerSize,
            MachineType::AnyTagged(),
        )
    }

    #[inline]
    pub unsafe fn ConvertToTailCallerLocation(caller_location: Self, stack_param_delta: i32) -> Self {
        if !caller_location.IsRegister() {
            return Self::new(
                Self::STACK_SLOT,
                caller_location.GetLocation().wrapping_add(stack_param_delta),
                caller_location.GetType(),
            );
        }
        caller_location
    }

    #[inline]
    pub unsafe fn GetType(self) -> MachineType { self.machine_type_ }

    #[inline]
    pub unsafe fn GetSizeInPointers(self) -> i32 { ElementSizeInPointers(self.GetType().representation()) }

    #[inline]
    pub unsafe fn GetLocation(self) -> i32 {
        // We can't use LocationField::decode here because it doesn't work for
        // negative values!
        (self.bit_field_ & base_kMask_e2ccc as i32).wrapping_shr(base_kShift_41d33 as u32)
    }

    #[inline]
    pub unsafe fn IsNullRegister(self) -> bool { self.IsRegister() && self.GetLocation() < Self::ANY_REGISTER }

    #[inline]
    pub unsafe fn IsRegister(self) -> bool {
        BitField_u32_0_1::base_decode_u32_f0a0f::<{ BitField_u32_0_1::base_kMask_82a6b }, { base_kShift_185f4 }>(
            self.bit_field_ as u32,
        ) == Self::REGISTER
    }

    #[inline]
    pub unsafe fn IsAnyRegister(self) -> bool { self.IsRegister() && self.GetLocation() == Self::ANY_REGISTER }

    #[inline]
    pub unsafe fn IsCallerFrameSlot(self) -> bool { !self.IsRegister() && self.GetLocation() < 0 }

    #[inline]
    pub unsafe fn IsCalleeFrameSlot(self) -> bool { !self.IsRegister() && self.GetLocation() >= 0 }

    #[inline]
    pub unsafe fn AsRegister(self) -> i32 { self.GetLocation() }

    #[inline]
    pub unsafe fn AsCallerFrameSlot(self) -> i32 { self.GetLocation() }

    #[inline]
    pub unsafe fn AsCalleeFrameSlot(self) -> i32 { self.GetLocation() }
}

pub type LinkageLocation_LocationType = u32;
impl LinkageLocation {
    pub const REGISTER: LinkageLocation_LocationType = 0;
    pub const STACK_SLOT: LinkageLocation_LocationType = 1;

    pub const ANY_REGISTER: i32 = -1;

    #[inline]
    pub unsafe fn new(type_: LinkageLocation_LocationType, location: i32, machine_type: MachineType) -> Self {
        let mut this = Self { bit_field_: 0, machine_type_: MachineType::new() };
        // {location} can be -1 (ANY_REGISTER).
        this.bit_field_ = (BitField_u32_0_1::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(type_)
            | ((location as u32).wrapping_shl(base_kShift_41d33 as u32) & base_kMask_e2ccc))
            as i32;
        this.machine_type_ = machine_type;
        this
    }
}
