// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/flag-utils.h

use crate::src::flags::flags::{FindFlagByPointer, FlagValue_const_i8_ptr, FlagValue_u32, FlagValue_usize};
use crate::src::flags::flags_impl::Flag;

// TODO(clemensb): Replace whole-test usages of {FlagScope} with direct calls to
// {FlagValue::Set} (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope_const_i8_ptr {
    pub flag_: *mut FlagValue_const_i8_ptr,
    pub previous_value_: *const i8,
    pub flag_meta_: *mut Flag,
    pub saved_meta_: Flag,
}

impl rt::Destroy for FlagScope_const_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope_const_i8_ptr) { FlagScope_const_i8_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope_u32 {
    pub flag_: *mut FlagValue_u32,
    pub previous_value_: u32,
    pub flag_meta_: *mut Flag,
    pub saved_meta_: Flag,
}

impl rt::Destroy for FlagScope_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope_u32) { FlagScope_u32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope_usize {
    pub flag_: *mut FlagValue_usize,
    pub previous_value_: usize,
    pub flag_meta_: *mut Flag,
    pub saved_meta_: Flag,
}

impl rt::Destroy for FlagScope_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope_usize) { FlagScope_usize::dtor(this) }
}

impl FlagScope_const_i8_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut FlagValue_const_i8_ptr, new_value: *const i8) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_i8_ptr();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue_const_i8_ptr::Set(flag, new_value);
    }
}

impl FlagScope_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut FlagValue_u32, new_value: u32) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_u32();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue_u32::Set(flag, new_value);
    }
}

impl FlagScope_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut FlagValue_usize, new_value: usize) {
        (*this).flag_ = flag;
        (*this).previous_value_ = (*flag).to_usize();
        (*this).flag_meta_ = FindFlagByPointer(flag as *const rt::c_void);
        (*this).saved_meta_ = *(*this).flag_meta_;
        (*(*this).flag_meta_).owns_ptr_ = false;
        FlagValue_usize::Set(flag, new_value);
    }
}

impl FlagScope_const_i8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue_const_i8_ptr::Overwrite((*this).flag_, (*this).previous_value_);
    }
}

impl FlagScope_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue_u32::Overwrite((*this).flag_, (*this).previous_value_);
    }
}

impl FlagScope_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Flag::ReleaseDynamicAllocations((*this).flag_meta_);
        *(*this).flag_meta_ = (*this).saved_meta_;
        FlagValue_usize::Overwrite((*this).flag_, (*this).previous_value_);
    }
}
