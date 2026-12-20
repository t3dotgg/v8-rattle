// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/flag-utils.h

use crate::src::flags::flags::{FlagValue, Overwrite, find_flag_by_pointer};
use crate::src::flags::flags_impl::Flag;

/// TODO(clemensb): Replace whole-test usages of {FlagScope} with direct calls to
/// {FlagValue::Set} (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope<T> {
    pub flag: *mut FlagValue<T>,
    pub previous_value: T,
    pub flag_meta: *mut Flag,
    pub saved_meta: Flag,
}

impl<T: Copy> FlagScope<T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, flag: *mut FlagValue<T>, new_value: T)
    where
        FlagValue<T>: Set<T>,
    {
        (*this).flag = flag;
        (*this).previous_value = (*flag).to_value();
        (*this).flag_meta = find_flag_by_pointer(flag as *const rt::c_void);
        (*this).saved_meta = *(*this).flag_meta;
        (*(*this).flag_meta).owns_ptr = false;
        <FlagValue<T> as Set<T>>::set(flag, new_value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        FlagValue<T>: Overwrite<T>,
    {
        Flag::release_dynamic_allocations((*this).flag_meta);
        *(*this).flag_meta = (*this).saved_meta;
        <FlagValue<T> as Overwrite<T>>::overwrite((*this).flag, (*this).previous_value);
    }
}

impl<T: Copy> rt::Destroy for FlagScope<T>
where
    FlagValue<T>: Overwrite<T>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope<T>) { FlagScope::<T>::destroy(this) }
}

pub trait Set<T>: Sized {
    unsafe fn set(this: *mut Self, new_value: T);
}
