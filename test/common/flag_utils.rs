// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/flag-utils.h

use crate::src::flags::flags::{FindFlagByPointer, FlagValue};
use crate::src::flags::flags_impl::Flag;

/// TODO(clemensb): Replace whole-test usages of {FlagScope} with direct calls to
/// {FlagValue::Set} (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope<T> {
    pub flag_: *mut FlagValue<T>,
    pub previous_value_: T,
    pub flag_meta_: *mut Flag,
    pub saved_meta_: Flag,
}

impl rt::Destroy for FlagScope<bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope<bool>) { FlagScope::<bool>::internal_dtor_04877(this) }
}

impl rt::Destroy for FlagScope<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope<i32>) { FlagScope::<i32>::internal_dtor_cbb74(this) }
}

impl FlagScope<bool> {
    #[inline]
    pub unsafe fn ctor_FlagValue_bool_ptr(this: *mut Self, flag: *mut FlagValue<bool>, new_value: bool) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_bool();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue::<bool>::Set_bool(flag, new_value);
    }

    #[inline]
    pub unsafe fn internal_dtor_04877(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue::<bool>::Overwrite_bool((*this).flag_, (*this).previous_value_);
    }
}

impl FlagScope<i32> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut FlagValue<i32>, new_value: i32) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_i32();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue::<i32>::Set_i32(flag, new_value);
    }

    #[inline]
    pub unsafe fn internal_dtor_cbb74(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue::<i32>::Overwrite_i32((*this).flag_, (*this).previous_value_);
    }
}
