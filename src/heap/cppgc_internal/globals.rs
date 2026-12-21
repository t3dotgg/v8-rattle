// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/globals.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub const KB: usize = 1024;

pub const MB: usize = KB * 1024;

impl AccessMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Atomic as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessMode {
    NonAtomic,
    Atomic,
}

// See 6.7.6 (http://eel.is/c++draft/basic.align) for alignment restrictions. We
// do not fully support all alignment restrictions (following
// alignof(std​::​max­align­t)) but limit to alignof(double).
//
// This means that any scalar type with stricter alignment requirements (in
// practice: long double) cannot be used unrestricted in garbage-collected
// objects.

pub const ALLOCATION_GRANULARITY: usize = 8;

pub const ALLOCATION_MASK: usize = ALLOCATION_GRANULARITY - 1;

pub const PAGE_SIZE_LOG2: usize = 17;

pub static PAGE_SIZE_LOG2_STATIC: rt::Const<usize> = rt::Const::new(PAGE_SIZE_LOG2);

pub const PAGE_SIZE: usize = (1i32 << PAGE_SIZE_LOG2) as usize;

pub static PAGE_SIZE_STATIC: rt::Const<usize> = rt::Const::new(PAGE_SIZE);

pub const PAGE_OFFSET_MASK: usize = PAGE_SIZE - 1;

pub const PAGE_BASE_MASK: usize = !PAGE_OFFSET_MASK;

pub const LARGE_OBJECT_SIZE_THRESHOLD: usize = PAGE_SIZE / 2;

pub const FREE_LIST_GC_INFO_INDEX: u16 = 0;

pub const FREE_LIST_ENTRY_SIZE: usize = 2 * size_of::<usize>();
