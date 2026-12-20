// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::compiler::node_matchers::AddressOption;
use crate::src::copies::base::flags::{Flags_DependencyGroup_u32, Flags_Property_u8, base_Flags_Flag_u32_bca5a};
use crate::test_::unittests::base::flags_unittest::{Flag1, Foo_Enum, Option_};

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
pub struct Flags1 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_Enum_u32 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressOptions {
    pub mask_: u8,
}

impl Flags1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_Enum_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Options {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl base_Flags_Flag_u32_bca5a {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags1 {
    #[inline]
    pub unsafe fn new_Flag1(flag: Flag1) -> Self { Self { mask_: flag } }
}

impl Flags_Enum_u32 {
    #[inline]
    pub unsafe fn new_Enum(flag: Foo_Enum) -> Self { Self { mask_: flag } }
}

impl Options {
    #[inline]
    pub unsafe fn new_Option_(flag: Option_) -> Self { Self { mask_: flag } }
}

impl AddressOptions {
    #[inline]
    pub unsafe fn new_AddressOption(flag: AddressOption) -> Self { Self { mask_: flag } }
}

impl Flags1 {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags_Enum_u32 {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl Options {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl AddressOptions {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl Flags1 {
    #[inline]
    pub unsafe fn op_eq(self, flags: Self) -> bool { self.mask_ == flags.mask_ }
}

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn op_eq(self, flags: Self) -> bool { self.mask_ == flags.mask_ }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn op_eq_Flags_Property_u8_ref(self, flags: Self) -> bool { self.mask_ == flags.mask_ }
}

impl Flags1 {
    #[inline]
    pub unsafe fn op_ne(self, flags: Self) -> bool { !self.op_eq(flags) }

    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flag: Flag1) -> *mut Self {
        Self::op_and_assign_Flags1_ref(this, Self::new_Flag1(flag))
    }

    #[inline]
    pub unsafe fn op_and_assign_Flags1_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

#[inline]
pub unsafe fn op_and(flag: Flag1, flags: Flags1) -> Flags1 { op_and_Flags1_ref(Flags1::new_Flag1(flag), flags) }

#[inline]
pub unsafe fn op_and_AddressOptions_ref_AddressOptions_ref(
    flags1: AddressOptions,
    flags2: AddressOptions,
) -> AddressOptions {
    AddressOptions::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_Enum_u32_ref_Flags_Enum_u32_ref(
    flags1: Flags_Enum_u32,
    flags2: Flags_Enum_u32,
) -> Flags_Enum_u32 {
    Flags_Enum_u32::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags1_ref(flags1: Flags1, flags2: Flags1) -> Flags1 {
    Flags1::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_AddressOptions_ref_AddressOption(flags: AddressOptions, flag: AddressOption) -> AddressOptions {
    op_and_AddressOptions_ref_AddressOptions_ref(flags, AddressOptions::new_AddressOption(flag))
}

#[inline]
pub unsafe fn op_and_Flags_Enum_u32_ref_Enum(flags: Flags_Enum_u32, flag: Foo_Enum) -> Flags_Enum_u32 {
    op_and_Flags_Enum_u32_ref_Flags_Enum_u32_ref(flags, Flags_Enum_u32::new_Enum(flag))
}

impl Flags1 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Flag1) -> *mut Self {
        Self::op_or_assign_Flags1_ref(this, Self::new_Flag1(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags1_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_Enum_u32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Foo_Enum) -> *mut Self {
        Self::op_or_assign_Flags_Enum_u32_ref(this, Self::new_Enum(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Enum_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Options {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

#[inline]
pub unsafe fn op_or_AddressOptions_ref_AddressOptions_ref(
    flags1: AddressOptions,
    flags2: AddressOptions,
) -> AddressOptions {
    AddressOptions::new(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_Options_ref_Options_ref(flags1: Options, flags2: Options) -> Options {
    Options::new_u32(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_Flags1_ref(flags1: Flags1, flags2: Flags1) -> Flags1 {
    Flags1::new_u32(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_AddressOptions_ref_AddressOption(flags: AddressOptions, flag: AddressOption) -> AddressOptions {
    op_or_AddressOptions_ref_AddressOptions_ref(flags, AddressOptions::new_AddressOption(flag))
}

#[inline]
pub unsafe fn op_or_Options_ref_Option_(flags: Options, flag: Option_) -> Options {
    op_or_Options_ref_Options_ref(flags, Options::new_Option_(flag))
}

#[inline]
pub unsafe fn op_or(flags: Flags1, flag: Flag1) -> Flags1 { op_or_Flags1_ref(flags, Flags1::new_Flag1(flag)) }

impl Flags1 {
    #[inline]
    pub unsafe fn op_xor_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ ^= flags.mask_;
        this
    }
}

impl Options {
    #[inline]
    pub unsafe fn op_xor_assign(this: *mut Self, flag: Option_) -> *mut Self {
        Self::op_xor_assign_Options_ref(this, Self::new_Option_(flag))
    }

    #[inline]
    pub unsafe fn op_xor_assign_Options_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ ^= flags.mask_;
        this
    }
}

impl Flags1 {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new_u32(!self.mask_) }

    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags_Enum_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Options {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl AddressOptions {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }

    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}
