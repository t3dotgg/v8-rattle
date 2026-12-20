// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_WaitState_0};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::flags::{Flags, Flags_63e2, base_op_and_T_T_19eff};
use crate::src::common::globals::{IsolateExecutionModeFlag, IsolateMarkingFlag};
use crate::src::heap::memory_chunk::MemoryChunk_Flag;
use crate::src::regexp::regexp_flags::Flag;

impl Flags_63e2 {
    #[inline]
    pub unsafe fn base_new_38cc5() -> Self {
        Self {
            mask_: __Cr_atomic_d82f7::<u8, __Cr___atomic_base_b8bb1<u8>>::__Cr_new_T_c444d(0),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_IsolateExecutionModeFlag(flag: IsolateExecutionModeFlag) -> Self {
        Self {
            mask_: __Cr_atomic_d82f7::<u8, __Cr___atomic_base_b8bb1<u8>>::__Cr_new_T_c444d(flag),
            _of: std::marker::PhantomData,
        }
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flags: initializer_list<u8>) {
        *this = Self::base_new_38cc5();
        for flag in rt::values(flags.begin(), flags.end()) {
            __Cr___atomic_base_b8bb1::<u8>::op_or_assign(
                &raw mut (*this).mask_ as *mut __Cr___atomic_base_b8bb1<u8>,
                flag,
            );
        }
    }

    #[inline]
    pub unsafe fn new_u8(mask: u8) -> Self {
        Self {
            mask_: __Cr_atomic_d82f7::<u8, __Cr___atomic_base_b8bb1<u8>>::__Cr_new_T_c444d(mask),
            _of: std::marker::PhantomData,
        }
    }

    /// Sets or clears given flag.
    #[inline]
    pub unsafe fn set_IsolateExecutionModeFlag(
        this: *mut Self,
        flag: IsolateExecutionModeFlag,
        value: bool,
    ) -> *mut Self {
        Self::set_Flags_63e2_ref(this, &mut Self::new_IsolateExecutionModeFlag(flag), value)
    }

    /// Sets or clears given flags.
    #[inline]
    pub unsafe fn set_Flags_63e2_ref(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::op_or_assign_Flags_63e2_ref(this, flags);
        }
        {
            let mut t_1 = rt::room!(Self);
            Self::base_op_not_const_63517(&raw mut t_1, flags);
            Self::op_and_assign_Flags_63e2_ref(this, &raw mut t_1)
        }
    }

    #[inline]
    pub unsafe fn op_and_assign_Flags_63e2_ref(this: *mut Self, flags: *const Self) -> *mut Self {
        __Cr___atomic_base_b8bb1::<u8>::op_and_assign(
            &raw mut (*this).mask_ as *mut __Cr___atomic_base_b8bb1<u8>,
            __atomic_base_WaitState_0::to_u8(&raw const (*flags).mask_ as *const __atomic_base_WaitState_0),
        );
        this
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_63e2_ref(this: *mut Self, flags: *const Self) -> *mut Self {
        __Cr___atomic_base_b8bb1::<u8>::op_or_assign(
            &raw mut (*this).mask_ as *mut __Cr___atomic_base_b8bb1<u8>,
            __atomic_base_WaitState_0::to_u8(&raw const (*flags).mask_ as *const __atomic_base_WaitState_0),
        );
        this
    }

    #[inline]
    pub unsafe fn base_op_not_const_63517(ret: *mut Self, this: *const Self) {
        *ret = Self::new_u8(!__atomic_base_WaitState_0::to_u8(
            &raw const (*this).mask_ as *const __atomic_base_WaitState_0,
        ));
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn base_to_u8_const_e224c(this: *const Self) -> u8 {
        __atomic_base_WaitState_0::to_u8(&raw const (*this).mask_ as *const __atomic_base_WaitState_0)
    }
}

impl Flags<MemoryChunk_Flag, usize> {
    #[inline]
    pub unsafe fn base_new_c3c67() -> Self { Self { mask_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_eq_Flags_Flag_usize_ref(self, flags: Self) -> bool { self.mask_ == flags.mask_ }

    #[inline]
    pub unsafe fn without_Flags_Flag_usize(this: *const Self, flags: Self) -> Self {
        op_and_Flags_Flag_usize_ref(*this, flags.base_op_not_const_9e93c())
    }

    #[inline]
    pub unsafe fn op_and_assign_Flags_Flag_usize_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn op_or_assign_Flag(this: *mut Self, flag: MemoryChunk_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_usize_ref(this, Self::base_new_T_a7beb(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_usize_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }

    #[inline]
    pub unsafe fn base_op_not_const_9e93c(self) -> Self { Self::base_new_T_8f479(!self.mask_) }

    #[inline]
    pub unsafe fn to_usize(self) -> usize { self.mask_ }
}

impl Flags<i32, i32> {
    #[inline]
    pub unsafe fn op_eq_Flags_ref(self, flags: Self) -> bool { self.mask_ == flags.mask_ }

    #[inline]
    pub unsafe fn op_ne(self, flags: Self) -> bool { !self.op_eq_Flags_ref(flags) }

    #[inline]
    pub unsafe fn set(this: *mut Self, flag: Flag, value: bool) -> *mut Self {
        Self::set_Flags_ref(this, &Self::base_new_T_a7beb(flag), value)
    }

    #[inline]
    pub unsafe fn set_Flags_ref(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::base_op_or_assign_T_f2a39(this, *flags);
        }
        Self::base_op_and_assign_T_668a9(this, (*flags).base_op_not_const_c5b67())
    }
}

impl Flags<u8, u8> {
    #[inline]
    pub unsafe fn set_IsolateMarkingFlag(this: *mut Self, flag: IsolateMarkingFlag, value: bool) -> *mut Self {
        Self::set_IsolateMarkingFlags_ref(this, &Self::base_new_T_a7beb(flag), value)
    }

    #[inline]
    pub unsafe fn set_IsolateMarkingFlags_ref(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::base_op_or_assign_T_da8c5(this, *flags);
        }
        Self::base_op_and_assign_T_5406d(this, (*flags).base_op_not_const_9256f())
    }

    #[inline]
    pub unsafe fn contains(self, flags: Self) -> bool { (self.mask_ & flags.mask_) == flags.mask_ }

    #[inline]
    pub unsafe fn without(this: *const Self, flags: Self) -> Self {
        base_op_and_T_T_19eff(*this, flags.base_op_not_const_9256f())
    }
}

#[inline]
pub unsafe fn hash_value(flags: Flags<u32, u32>) -> usize { flags.mask_ as usize }

#[inline]
pub unsafe fn op_and_Flags_Flag_usize_ref(
    flags1: Flags<MemoryChunk_Flag, usize>,
    flags2: Flags<MemoryChunk_Flag, usize>,
) -> Flags<MemoryChunk_Flag, usize> {
    Flags::<MemoryChunk_Flag, usize>::base_new_T_8f479(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and(flags: Flags<MemoryChunk_Flag, usize>, flag: MemoryChunk_Flag) -> Flags<MemoryChunk_Flag, usize> {
    op_and_Flags_Flag_usize_ref(flags, Flags::<MemoryChunk_Flag, usize>::base_new_T_a7beb(flag))
}

#[inline]
pub unsafe fn op_and_Flags_63e2_ref_Flags_63e2_ref(
    ret: *mut Flags_63e2,
    flags1: *const Flags_63e2,
    flags2: *const Flags_63e2,
) {
    *ret = Flags_63e2::new_u8(
        __atomic_base_WaitState_0::to_u8(&raw const (*flags1).mask_ as *const __atomic_base_WaitState_0)
            & __atomic_base_WaitState_0::to_u8(&raw const (*flags2).mask_ as *const __atomic_base_WaitState_0),
    );
}

#[inline]
pub unsafe fn op_and_Flags_63e2_ref_IsolateExecutionModeFlag(
    ret: *mut Flags_63e2,
    flags: *const Flags_63e2,
    flag: IsolateExecutionModeFlag,
) {
    op_and_Flags_63e2_ref_Flags_63e2_ref(ret, flags, &mut Flags_63e2::new_IsolateExecutionModeFlag(flag));
}

#[inline]
pub unsafe fn op_or_Flags_Flag_usize_ref(
    flags1: Flags<MemoryChunk_Flag, usize>,
    flags2: Flags<MemoryChunk_Flag, usize>,
) -> Flags<MemoryChunk_Flag, usize> {
    Flags::<MemoryChunk_Flag, usize>::base_new_T_8f479(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or(flags: Flags<MemoryChunk_Flag, usize>, flag: MemoryChunk_Flag) -> Flags<MemoryChunk_Flag, usize> {
    op_or_Flags_Flag_usize_ref(flags, Flags::<MemoryChunk_Flag, usize>::base_new_T_a7beb(flag))
}
