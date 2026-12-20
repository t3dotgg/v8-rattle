// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::src::common::globals::IsolateExecutionModeFlag;

/// The Flags class provides a type-safe way of storing OR-combinations of enum
/// values.
///
/// The traditional C++ approach for storing OR-combinations of enum values is to
/// use an int or unsigned int variable. The inconvenience with this approach is
/// that there's no type checking at all; any enum value can be OR'd with any
/// other enum value and passed on to a function that takes an int or unsigned
/// int.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags<EnumT, BitfieldStorageT> {
    pub mask_: BitfieldStorageT,
    pub _of: std::marker::PhantomData<EnumT>,
}

pub type Flags_63e2 = Flags<IsolateExecutionModeFlag, __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>>;

impl Flags<u32, u32> {
    #[inline]
    pub unsafe fn base_new_fa6b1() -> Self { Self { mask_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_op_eq_T_const_3938b(self, flags: Self) -> bool { self.mask_ == flags.mask_ }

    #[inline]
    pub unsafe fn base_op_and_assign_T_6de1b(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_or_assign_T_1775b(this: *mut Self, flag: u32) -> *mut Self {
        Self::base_op_or_assign_T_81149(this, Self::base_new_T_a7beb(flag))
    }

    #[inline]
    pub unsafe fn base_op_or_assign_T_81149(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_xor_assign_T_bf6b3(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ ^= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_xor_assign_T_8c923(this: *mut Self, flag: u32) -> *mut Self {
        Self::base_op_xor_assign_T_bf6b3(this, Self::base_new_T_a7beb(flag))
    }

    #[inline]
    pub unsafe fn base_op_not_const_0d4b9(self) -> Self { Self::base_new_T_8f479(!self.mask_) }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }

    #[inline]
    pub unsafe fn base_op_lnot_const_bdfd3(self) -> bool { self.mask_ == 0 }
}

impl Flags<i32, i32> {
    #[inline]
    pub unsafe fn base_new_c6769() -> Self { Self { mask_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_op_and_assign_T_668a9(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_or_assign_T_4c4fb(this: *mut Self, flag: i32) -> *mut Self {
        Self::base_op_or_assign_T_f2a39(this, Self::base_new_T_a7beb(flag))
    }

    #[inline]
    pub unsafe fn base_op_or_assign_T_f2a39(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_not_const_c5b67(self) -> Self { Self::base_new_T_8f479(!self.mask_) }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }

    #[inline]
    pub unsafe fn base_op_lnot_const_daed5(self) -> bool { self.mask_ == 0 }
}

impl Flags<u8, u8> {
    #[inline]
    pub unsafe fn base_new_c7c33() -> Self { Self { mask_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_op_eq_T_const_291fb(self, flags: Self) -> bool { self.mask_ == flags.mask_ }

    #[inline]
    pub unsafe fn base_op_eq_T_const_847c7(self, flag: u8) -> bool { self.mask_ == flag }

    #[inline]
    pub unsafe fn base_op_and_assign_T_5406d(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_or_assign_T_c7051(this: *mut Self, flag: u8) -> *mut Self {
        Self::base_op_or_assign_T_da8c5(this, Self::base_new_T_a7beb(flag))
    }

    #[inline]
    pub unsafe fn base_op_or_assign_T_da8c5(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_not_const_9256f(self) -> Self { Self::base_new_T_8f479(!self.mask_) }

    #[inline]
    pub unsafe fn base_to_u8_const_a53a3(self) -> u8 { self.mask_ }

    #[inline]
    pub unsafe fn base_op_lnot_const_f94f3(self) -> bool { self.mask_ == 0 }
}

impl<EnumT: Copy> Flags<EnumT, EnumT> {
    #[inline]
    pub unsafe fn base_new_T_a7beb(flag: EnumT) -> Self { Self { mask_: flag, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_new_T_8f479(mask: EnumT) -> Self { Self { mask_: mask, _of: std::marker::PhantomData } }
}

#[inline]
pub unsafe fn hash_value(flags: Flags<u8, u8>) -> usize { flags.mask_ as usize }

#[inline]
pub unsafe fn base_op_and_T_T_701e5(flags1: Flags<i32, i32>, flags2: Flags<i32, i32>) -> Flags<i32, i32> {
    Flags::<i32, i32>::base_new_T_8f479(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_T_T_26ac5(flags: Flags<u32, u32>, flag: u32) -> Flags<u32, u32> {
    base_op_and_T_T_4be21(flags, Flags::<u32, u32>::base_new_T_a7beb(flag))
}

#[inline]
pub unsafe fn base_op_and_T_T_10d27(flags: Flags<i32, i32>, flag: i32) -> Flags<i32, i32> {
    base_op_and_T_T_701e5(flags, Flags::<i32, i32>::base_new_T_a7beb(flag))
}

#[inline]
pub unsafe fn base_op_and_T_T_4be21(flags1: Flags<u32, u32>, flags2: Flags<u32, u32>) -> Flags<u32, u32> {
    Flags::<u32, u32>::base_new_T_8f479(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_T_T_19eff(flags1: Flags<u8, u8>, flags2: Flags<u8, u8>) -> Flags<u8, u8> {
    Flags::<u8, u8>::base_new_T_8f479(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_T_T_da37f(flags: Flags<u8, u8>, flag: u8) -> Flags<u8, u8> {
    base_op_and_T_T_19eff(flags, Flags::<u8, u8>::base_new_T_a7beb(flag))
}

#[inline]
pub unsafe fn base_op_or_T_T_7d793(flags1: Flags<u8, u8>, flags2: Flags<u8, u8>) -> Flags<u8, u8> {
    Flags::<u8, u8>::base_new_T_8f479(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn base_op_or_T_T_53507(flags1: Flags<u32, u32>, flags2: Flags<u32, u32>) -> Flags<u32, u32> {
    Flags::<u32, u32>::base_new_T_8f479(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn base_op_or_T_T_62dcf(flags: Flags<u8, u8>, flag: u8) -> Flags<u8, u8> {
    base_op_or_T_T_7d793(flags, Flags::<u8, u8>::base_new_T_a7beb(flag))
}

#[inline]
pub unsafe fn base_op_or_T_T_bc933(flags: Flags<u32, u32>, flag: u32) -> Flags<u32, u32> {
    base_op_or_T_T_53507(flags, Flags::<u32, u32>::base_new_T_a7beb(flag))
}
