// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::torque::constants::{AbstractTypeFlag, ClassFlag, StructFlag};
use crate::src::torque::cpp_builder::Function_FunctionFlag;
use crate::src::torque::declarable::Builtin_Flag;
use crate::src::torque::implementation_visitor::FieldSectionType;
use crate::src::torque::types::StructType_ClassificationFlag;

// The Flags class provides a type-safe way of storing OR-combinations of enum
// values.
//
// The traditional C++ approach for storing OR-combinations of enum values is to
// use an int or unsigned int variable. The inconvenience with this approach is
// that there's no type checking at all; any enum value can be OR'd with any
// other enum value and passed on to a function that takes an int or unsigned
// int.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldSections {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractTypeFlags {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_Flag_i32 {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFlags {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructFlags {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_ClassificationFlag_i32 {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_FunctionFlag_u32 {
    pub mask_: u32,
}

impl Flags_FunctionFlag_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl FieldSections {
    #[inline]
    pub unsafe fn new_FieldSectionType(flag: FieldSectionType) -> Self { Self { mask_: flag } }
}

impl AbstractTypeFlags {
    #[inline]
    pub unsafe fn new_AbstractTypeFlag(flag: AbstractTypeFlag) -> Self { Self { mask_: flag } }
}

impl Flags_Flag_i32 {
    #[inline]
    pub unsafe fn new_Flag(flag: Builtin_Flag) -> Self { Self { mask_: flag } }
}

impl ClassFlags {
    #[inline]
    pub unsafe fn new_ClassFlag(flag: ClassFlag) -> Self { Self { mask_: flag } }
}

impl StructFlags {
    #[inline]
    pub unsafe fn new_StructFlag(flag: StructFlag) -> Self { Self { mask_: flag } }
}

impl Flags_ClassificationFlag_i32 {
    #[inline]
    pub unsafe fn new_ClassificationFlag(flag: StructType_ClassificationFlag) -> Self { Self { mask_: flag } }
}

impl Flags_FunctionFlag_u32 {
    #[inline]
    pub unsafe fn new_FunctionFlag(flag: Function_FunctionFlag) -> Self { Self { mask_: flag } }
}

impl FieldSections {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl AbstractTypeFlags {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl Flags_Flag_i32 {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl ClassFlags {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl StructFlags {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl Flags_ClassificationFlag_i32 {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl Flags_FunctionFlag_u32 {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags_ClassificationFlag_i32 {
    #[inline]
    pub unsafe fn op_eq(self, flag: StructType_ClassificationFlag) -> bool { self.mask_ == flag }
}

impl Flags_FunctionFlag_u32 {
    #[inline]
    pub unsafe fn op_eq(self, flag: Function_FunctionFlag) -> bool { self.mask_ == flag }

    // Sets or clears given flag.
    #[inline]
    pub unsafe fn set(this: *mut Self, flag: Function_FunctionFlag, value: bool) -> *mut Self {
        Self::set_Flags_FunctionFlag_u32_ref(this, &Self::new_FunctionFlag(flag), value)
    }

    // Sets or clears given flags.
    #[inline]
    pub unsafe fn set_Flags_FunctionFlag_u32_ref(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::op_or_assign(this, *flags);
        }
        Self::op_and_assign(this, (*flags).op_not())
    }
}

impl ClassFlags {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

impl Flags_ClassificationFlag_i32 {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

impl Flags_FunctionFlag_u32 {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

#[inline]
pub unsafe fn op_and_StructFlags_ref_StructFlags_ref(flags1: StructFlags, flags2: StructFlags) -> StructFlags {
    StructFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_FieldSections_ref_FieldSectionType(flags: FieldSections, flag: FieldSectionType) -> FieldSections {
    op_and_FieldSections_ref_FieldSections_ref(flags, FieldSections::new_FieldSectionType(flag))
}

#[inline]
pub unsafe fn op_and_ClassFlags_ref_ClassFlags_ref(flags1: ClassFlags, flags2: ClassFlags) -> ClassFlags {
    ClassFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_ClassFlags_ref_ClassFlag(flags: ClassFlags, flag: ClassFlag) -> ClassFlags {
    op_and_ClassFlags_ref_ClassFlags_ref(flags, ClassFlags::new_ClassFlag(flag))
}

#[inline]
pub unsafe fn op_and_Flags_ClassificationFlag_i32_ref_Classification(
    flags: Flags_ClassificationFlag_i32,
    flag: StructType_ClassificationFlag,
) -> Flags_ClassificationFlag_i32 {
    op_and_Flags_ClassificationFlag_i32_ref_Flags_Classifi(
        flags,
        Flags_ClassificationFlag_i32::new_ClassificationFlag(flag),
    )
}

#[inline]
pub unsafe fn op_and_Flags_FunctionFlag_u32_ref_Flags_FunctionFlag_u(
    flags1: Flags_FunctionFlag_u32,
    flags2: Flags_FunctionFlag_u32,
) -> Flags_FunctionFlag_u32 {
    Flags_FunctionFlag_u32::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_AbstractTypeFlags_ref_AbstractTypeFlag(
    flags: AbstractTypeFlags,
    flag: AbstractTypeFlag,
) -> AbstractTypeFlags {
    op_and_AbstractTypeFlags_ref_AbstractTypeFlags_ref(flags, AbstractTypeFlags::new_AbstractTypeFlag(flag))
}

#[inline]
pub unsafe fn op_and_FieldSections_ref_FieldSections_ref(
    flags1: FieldSections,
    flags2: FieldSections,
) -> FieldSections {
    FieldSections::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and(flags: Flags_Flag_i32, flag: Builtin_Flag) -> Flags_Flag_i32 {
    op_and_Flags_Flag_i32_ref(flags, Flags_Flag_i32::new_Flag(flag))
}

#[inline]
pub unsafe fn op_and_Flags_FunctionFlag_u32_ref_FunctionFlag(
    flags: Flags_FunctionFlag_u32,
    flag: Function_FunctionFlag,
) -> Flags_FunctionFlag_u32 {
    op_and_Flags_FunctionFlag_u32_ref_Flags_FunctionFlag_u(flags, Flags_FunctionFlag_u32::new_FunctionFlag(flag))
}

#[inline]
pub unsafe fn op_and_StructFlags_ref_StructFlag(flags: StructFlags, flag: StructFlag) -> StructFlags {
    op_and_StructFlags_ref_StructFlags_ref(flags, StructFlags::new_StructFlag(flag))
}

#[inline]
pub unsafe fn op_and_AbstractTypeFlags_ref_AbstractTypeFlags_ref(
    flags1: AbstractTypeFlags,
    flags2: AbstractTypeFlags,
) -> AbstractTypeFlags {
    AbstractTypeFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_Flag_i32_ref(flags1: Flags_Flag_i32, flags2: Flags_Flag_i32) -> Flags_Flag_i32 {
    Flags_Flag_i32::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_ClassificationFlag_i32_ref_Flags_Classifi(
    flags1: Flags_ClassificationFlag_i32,
    flags2: Flags_ClassificationFlag_i32,
) -> Flags_ClassificationFlag_i32 {
    Flags_ClassificationFlag_i32::new(flags1.mask_ & flags2.mask_)
}

impl FieldSections {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: FieldSectionType) -> *mut Self {
        Self::op_or_assign_FieldSections_ref(this, Self::new_FieldSectionType(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_FieldSections_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl AbstractTypeFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: AbstractTypeFlag) -> *mut Self {
        Self::op_or_assign_AbstractTypeFlags_ref(this, Self::new_AbstractTypeFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_AbstractTypeFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_Flag_i32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Builtin_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_i32_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_i32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl ClassFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: ClassFlag) -> *mut Self {
        Self::op_or_assign_ClassFlags_ref(this, Self::new_ClassFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_ClassFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl StructFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: StructFlag) -> *mut Self {
        Self::op_or_assign_StructFlags_ref(this, Self::new_StructFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_StructFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_ClassificationFlag_i32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: StructType_ClassificationFlag) -> *mut Self {
        Self::op_or_assign_Flags_ClassificationFlag_i32_ref(this, Self::new_ClassificationFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_ClassificationFlag_i32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_FunctionFlag_u32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

#[inline]
pub unsafe fn op_or(flags: AbstractTypeFlags, flag: AbstractTypeFlag) -> AbstractTypeFlags {
    op_or_AbstractTypeFlags_ref(flags, AbstractTypeFlags::new_AbstractTypeFlag(flag))
}

#[inline]
pub unsafe fn op_or_AbstractTypeFlags_ref(flags1: AbstractTypeFlags, flags2: AbstractTypeFlags) -> AbstractTypeFlags {
    AbstractTypeFlags::new(flags1.mask_ | flags2.mask_)
}

impl ClassFlags {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new(!self.mask_) }
}

impl Flags_ClassificationFlag_i32 {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new(!self.mask_) }
}

impl Flags_FunctionFlag_u32 {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new_u32(!self.mask_) }
}

impl FieldSections {
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl AbstractTypeFlags {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl Flags_Flag_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl ClassFlags {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl StructFlags {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl Flags_ClassificationFlag_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl FieldSections {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl AbstractTypeFlags {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl ClassFlags {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}
