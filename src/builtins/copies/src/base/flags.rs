// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler_AllocationFlag, CodeStubAssembler_ExtractFixedArrayFlag, PrototypeCheckAssembler_Flag,
    ToDirectStringAssembler_Flag,
};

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
pub struct Flags_AllocationFlag_u8 {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_ExtractFixedArrayFlag_i32 {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_4ebe6 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_94056 {
    pub mask_: u32,
}

impl Flags_ExtractFixedArrayFlag_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl base_Flags_Flag_u32_94056 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_AllocationFlag_u8 {
    #[inline]
    pub unsafe fn new_AllocationFlag(flag: CodeStubAssembler_AllocationFlag) -> Self { Self { mask_: flag } }
}

impl Flags_ExtractFixedArrayFlag_i32 {
    #[inline]
    pub unsafe fn new_ExtractFixedArrayFlag(flag: CodeStubAssembler_ExtractFixedArrayFlag) -> Self {
        Self { mask_: flag }
    }
}

impl base_Flags_Flag_u32_4ebe6 {
    #[inline]
    pub unsafe fn new_Flag(flag: PrototypeCheckAssembler_Flag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_94056 {
    #[inline]
    pub unsafe fn new_Flag(flag: ToDirectStringAssembler_Flag) -> Self { Self { mask_: flag } }
}

impl Flags_AllocationFlag_u8 {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl Flags_ExtractFixedArrayFlag_i32 {
    #[inline]
    pub unsafe fn new_i32(mask: i32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_4ebe6 {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_94056 {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags_AllocationFlag_u8 {
    #[inline]
    pub unsafe fn op_eq(self, flag: CodeStubAssembler_AllocationFlag) -> bool { self.mask_ == flag }
}

#[inline]
pub unsafe fn op_and_Flags_AllocationFlag_u8_ref_Flags_AllocationFla(
    flags1: Flags_AllocationFlag_u8,
    flags2: Flags_AllocationFlag_u8,
) -> Flags_AllocationFlag_u8 {
    Flags_AllocationFlag_u8::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_7c8fd(
    flags1: base_Flags_Flag_u32_4ebe6,
    flags2: base_Flags_Flag_u32_4ebe6,
) -> base_Flags_Flag_u32_4ebe6 {
    base_Flags_Flag_u32_4ebe6::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_ExtractFixedArrayFlag_i32_ref_Flags_Extra(
    flags1: Flags_ExtractFixedArrayFlag_i32,
    flags2: Flags_ExtractFixedArrayFlag_i32,
) -> Flags_ExtractFixedArrayFlag_i32 {
    Flags_ExtractFixedArrayFlag_i32::new_i32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_b21be(
    flags1: base_Flags_Flag_u32_94056,
    flags2: base_Flags_Flag_u32_94056,
) -> base_Flags_Flag_u32_94056 {
    base_Flags_Flag_u32_94056::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_AllocationFlag_u8_ref_AllocationFlag(
    flags: Flags_AllocationFlag_u8,
    flag: CodeStubAssembler_AllocationFlag,
) -> Flags_AllocationFlag_u8 {
    op_and_Flags_AllocationFlag_u8_ref_Flags_AllocationFla(flags, Flags_AllocationFlag_u8::new_AllocationFlag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_518fa(
    flags: base_Flags_Flag_u32_4ebe6,
    flag: PrototypeCheckAssembler_Flag,
) -> base_Flags_Flag_u32_4ebe6 {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_7c8fd(flags, base_Flags_Flag_u32_4ebe6::new_Flag(flag))
}

#[inline]
pub unsafe fn op_and_Flags_ExtractFixedArrayFlag_i32_ref_ExtractFixe(
    flags: Flags_ExtractFixedArrayFlag_i32,
    flag: CodeStubAssembler_ExtractFixedArrayFlag,
) -> Flags_ExtractFixedArrayFlag_i32 {
    op_and_Flags_ExtractFixedArrayFlag_i32_ref_Flags_Extra(
        flags,
        Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(flag),
    )
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_4297a(
    flags: base_Flags_Flag_u32_94056,
    flag: ToDirectStringAssembler_Flag,
) -> base_Flags_Flag_u32_94056 {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_b21be(flags, base_Flags_Flag_u32_94056::new_Flag(flag))
}

impl Flags_AllocationFlag_u8 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: CodeStubAssembler_AllocationFlag) -> *mut Self {
        Self::op_or_assign_Flags_AllocationFlag_u8_ref(this, Self::new_AllocationFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_AllocationFlag_u8_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_ExtractFixedArrayFlag_i32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: CodeStubAssembler_ExtractFixedArrayFlag) -> *mut Self {
        Self::op_or_assign_Flags_ExtractFixedArrayFlag_i32_ref(this, Self::new_ExtractFixedArrayFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_ExtractFixedArrayFlag_i32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_AllocationFlag_u8 {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new(!self.mask_) }

    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl Flags_ExtractFixedArrayFlag_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl base_Flags_Flag_u32_4ebe6 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl base_Flags_Flag_u32_94056 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags_AllocationFlag_u8 {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}
