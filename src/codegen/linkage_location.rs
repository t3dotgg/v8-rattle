// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/linkage-location.h

use crate::src::base::bit_field::{BIT_FIELD_MASK_1, BIT_FIELD_SHIFT_1, BitFieldLocationType};
use crate::src::codegen::machine_type::{MachineType, element_size_in_pointers, is_subtype};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};

/// Describes the location for a parameter or a return value to a call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageLocation {
    pub bit_field: i32,
    pub machine_type: MachineType,
}

impl LinkageLocation {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).bit_field = (*p1).bit_field;
        (*this).machine_type = (*p1).machine_type;
        this
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocationType {
    REGISTER,
    STACK_SLOT,
}

impl LinkageLocation {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.bit_field == other.bit_field && self.machine_type.op_eq(other.machine_type)
    }

    #[inline]
    pub unsafe fn is_same_location(a: *const Self, b: *const Self) -> bool {
        // Different MachineTypes may end up at the same physical location. With the
        // sub-type check we make sure that types like {any_tagged} and
        // {tagged_pointer} which would end up with the same physical location are
        // considered equal here.
        (*a).bit_field == (*b).bit_field
            && (is_subtype((*a).machine_type.representation(), (*b).machine_type.representation())
                || is_subtype((*b).machine_type.representation(), (*a).machine_type.representation()))
    }

    #[inline]
    pub unsafe fn for_any_register(type_: MachineType) -> Self {
        Self::new(LocationType::REGISTER, Self::ANY_REGISTER, type_)
    }

    #[inline]
    pub unsafe fn for_register(reg: i32, type_: MachineType) -> Self { Self::new(LocationType::REGISTER, reg, type_) }

    #[inline]
    pub unsafe fn for_caller_frame_slot(slot: i32, type_: MachineType) -> Self {
        Self::new(LocationType::STACK_SLOT, slot, type_)
    }

    #[inline]
    pub unsafe fn for_callee_frame_slot(slot: i32, type_: MachineType) -> Self {
        // TODO(titzer): bailout instead of crashing here.
        Self::new(LocationType::STACK_SLOT, slot, type_)
    }

    /// TODO(ahaas): Extract these TurboFan-specific functions from the
    /// LinkageLocation.
    #[inline]
    pub unsafe fn for_saved_caller_return_address() -> Self {
        Self::for_callee_frame_slot(
            (CommonFrameConstants::CALLER_PC_OFFSET - CommonFrameConstants::CALLER_PC_OFFSET) / SYSTEM_POINTER_SIZE,
            MachineType::Pointer(),
        )
    }

    #[inline]
    pub unsafe fn for_saved_caller_function() -> Self {
        Self::for_callee_frame_slot(
            (CommonFrameConstants::CALLER_PC_OFFSET - StandardFrameConstants::FUNCTION_OFFSET) / SYSTEM_POINTER_SIZE,
            MachineType::AnyTagged(),
        )
    }

    #[inline]
    pub unsafe fn convert_to_tail_caller_location(caller_location: Self, stack_param_delta: i32) -> Self {
        if !caller_location.is_register() {
            return Self::new(
                LocationType::STACK_SLOT,
                caller_location.get_location().wrapping_add(stack_param_delta),
                caller_location.get_type(),
            );
        }
        caller_location
    }

    #[inline]
    pub unsafe fn get_type(self) -> MachineType { self.machine_type }

    #[inline]
    pub unsafe fn get_size_in_pointers(self) -> i32 { element_size_in_pointers(self.get_type().representation()) }

    #[inline]
    pub unsafe fn get_location(self) -> i32 {
        // We can't use LocationField::decode here because it doesn't work for
        // negative values!
        (self.bit_field & BIT_FIELD_MASK_1 as i32) >> BIT_FIELD_SHIFT_1
    }

    #[inline]
    pub unsafe fn is_null_register(self) -> bool { self.is_register() && self.get_location() < Self::ANY_REGISTER }

    #[inline]
    pub unsafe fn is_register(self) -> bool {
        matches!(BitFieldLocationType::decode_location_type(self.bit_field as u32), LocationType::REGISTER)
    }

    #[inline]
    pub unsafe fn is_any_register(self) -> bool { self.is_register() && self.get_location() == Self::ANY_REGISTER }

    #[inline]
    pub unsafe fn is_caller_frame_slot(self) -> bool { !self.is_register() && self.get_location() < 0 }

    #[inline]
    pub unsafe fn is_callee_frame_slot(self) -> bool { !self.is_register() && self.get_location() >= 0 }

    #[inline]
    pub unsafe fn as_register(self) -> i32 { self.get_location() }

    #[inline]
    pub unsafe fn as_caller_frame_slot(self) -> i32 { self.get_location() }

    #[inline]
    pub unsafe fn as_callee_frame_slot(self) -> i32 { self.get_location() }
}

impl LocationType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn location_type(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LinkageLocation {
    pub const ANY_REGISTER: i32 = -1;

    #[inline]
    pub unsafe fn new(type_: LocationType, location: i32, machine_type: MachineType) -> Self {
        let mut this = Self { bit_field: 0, machine_type: MachineType::new() };
        // {location} can be -1 (ANY_REGISTER).
        this.bit_field = (BitFieldLocationType::encode_location_type(type_)
            | (((location as u32) << BIT_FIELD_SHIFT_1) & BIT_FIELD_MASK_1)) as i32;
        this.machine_type = machine_type;
        this
    }
}
