// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/flag-utils.h

use crate::src::flags::flags::{FlagValue, find_flag_by_pointer};
use crate::test_::common::flag_utils::FlagScope;

impl FlagScope<*const i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, flag: *mut FlagValue<*const i8>, new_value: *const i8) {
        (*this).flag = flag;
        (*this).previous_value = (*flag).to_str();
        (*this).flag_meta = find_flag_by_pointer(flag as *const rt::c_void);
        (*this).saved_meta = *(*this).flag_meta;
        (*(*this).flag_meta).owns_ptr = false;
        FlagValue::<*const i8>::set(flag, new_value);
    }
}

impl FlagScope<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, flag: *mut FlagValue<u32>, new_value: u32) {
        (*this).flag = flag;
        (*this).previous_value = (*flag).to_u32();
        (*this).flag_meta = find_flag_by_pointer(flag as *const rt::c_void);
        (*this).saved_meta = *(*this).flag_meta;
        (*(*this).flag_meta).owns_ptr = false;
        FlagValue::<u32>::set(flag, new_value);
    }
}

impl FlagScope<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, flag: *mut FlagValue<usize>, new_value: usize) {
        (*this).flag = flag;
        (*this).previous_value = (*flag).to_usize();
        (*this).flag_meta = find_flag_by_pointer(flag as *const rt::c_void);
        (*this).saved_meta = *(*this).flag_meta;
        (*(*this).flag_meta).owns_ptr = false;
        FlagValue::<usize>::set(flag, new_value);
    }
}
