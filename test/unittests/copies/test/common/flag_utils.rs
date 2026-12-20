// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/flag-utils.h

use crate::src::flags::flags::{FindFlagByPointer, FlagValue};
use crate::src::flags::flags_impl::Flag;
use crate::test_::common::flag_utils::FlagScope;

/// TODO(clemensb): Replace whole-test usages of {FlagScope} with direct calls to
/// {FlagValue::Set} (since tests run in isolated processes).
impl rt::Destroy for FlagScope<*const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope<*const i8>) { FlagScope::<*const i8>::internal_dtor_6fb09(this) }
}

impl rt::Destroy for FlagScope<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope<u32>) { FlagScope::<u32>::internal_dtor_dd149(this) }
}

impl rt::Destroy for FlagScope<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope<usize>) { FlagScope::<usize>::internal_dtor_80402(this) }
}

impl FlagScope<*const i8> {
    #[inline]
    pub unsafe fn ctor_FlagValue_const_i8_ptr_ptr(
        this: *mut Self,
        flag: *mut FlagValue<*const i8>,
        new_value: *const i8,
    ) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_i8_ptr();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue::<*const i8>::Set_i8_ptr(flag, new_value);
    }

    #[inline]
    pub unsafe fn internal_dtor_6fb09(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue::<*const i8>::Overwrite_i8_ptr((*this).flag_, (*this).previous_value_);
    }
}

impl FlagScope<u32> {
    #[inline]
    pub unsafe fn ctor_FlagValue_u32_ptr(this: *mut Self, flag: *mut FlagValue<u32>, new_value: u32) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_u32();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue::<u32>::Set_u32(flag, new_value);
    }

    #[inline]
    pub unsafe fn internal_dtor_dd149(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue::<u32>::Overwrite_u32((*this).flag_, (*this).previous_value_);
    }
}

impl FlagScope<usize> {
    #[inline]
    pub unsafe fn ctor_FlagValue_usize_ptr(this: *mut Self, flag: *mut FlagValue<usize>, new_value: usize) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_usize();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue::<usize>::Set_usize(flag, new_value);
    }

    #[inline]
    pub unsafe fn internal_dtor_80402(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue::<usize>::Overwrite_usize((*this).flag_, (*this).previous_value_);
    }
}
