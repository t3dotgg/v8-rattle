// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/flag-utils.h

use crate::src::flags::flags::{FlagValue, Overwrite, find_flag_by_pointer};
use crate::src::flags::flags_impl::Flag;
use rt::{Place as _, Ptr, Text as _};

/// TODO(clemensb): Replace whole-test usages of {FlagScope} with direct calls to
/// {FlagValue::Set} (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagScope<T> {
    pub flag: Ptr<FlagValue<T>>,
    pub previous_value: T,
    pub flag_meta: Ptr<Flag>,
    pub saved_meta: Flag,
}

impl<T: Copy> FlagScope<T> {
    #[inline]
    pub unsafe fn construct(&self, flag: Ptr<FlagValue<T>>, new_value: T)
    where
        FlagValue<T>: Set<T>,
    {
        self.m().flag = flag;
        self.m().previous_value = flag.to_value();
        self.m().flag_meta = find_flag_by_pointer(flag.cast());
        self.m().saved_meta = *self.flag_meta;
        self.flag_meta.m().owns_ptr = false;
        <FlagValue<T> as Set<T>>::set(&flag, new_value);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        FlagValue<T>: Overwrite<T>,
    {
        self.flag_meta.release_dynamic_allocations();
        *self.flag_meta.m() = self.saved_meta;
        <FlagValue<T> as Overwrite<T>>::overwrite(&self.flag, self.previous_value);
    }
}

impl<T: Copy> rt::Destroy for FlagScope<T>
where
    FlagValue<T>: Overwrite<T>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagScope<T>) { FlagScope::<T>::destroy(&*this) }
}

pub trait Set<T>: Sized {
    unsafe fn set(&self, new_value: T);
}
