// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/flag-utils.h

use crate::src::flags::flags::{FindFlagByPointer, FlagValue_bool, FlagValue_i32};
use crate::src::flags::flags_impl::Flag;

// TODO(clemensb): Replace whole-test usages of {FlagScope} with direct calls to
// {FlagValue::Set} (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope_bool {
    pub flag_: *mut FlagValue_bool,
    pub previous_value_: bool,
    pub flag_meta_: *mut Flag,
    pub saved_meta_: Flag,
}

impl rt::Destroy for FlagScope_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope_bool) { FlagScope_bool::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope_i32 {
    pub flag_: *mut FlagValue_i32,
    pub previous_value_: i32,
    pub flag_meta_: *mut Flag,
    pub saved_meta_: Flag,
}

impl rt::Destroy for FlagScope_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope_i32) { FlagScope_i32::dtor(this) }
}

impl FlagScope_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut FlagValue_bool, new_value: bool) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_bool();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue_bool::Set(flag, new_value);
    }
}

impl FlagScope_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut FlagValue_i32, new_value: i32) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_i32();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue_i32::Set(flag, new_value);
    }
}

impl FlagScope_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue_bool::Overwrite((*this).flag_, (*this).previous_value_);
    }
}

impl FlagScope_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue_i32::Overwrite((*this).flag_, (*this).previous_value_);
    }
}
