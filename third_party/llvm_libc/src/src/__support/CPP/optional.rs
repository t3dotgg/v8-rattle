//===-- Standalone implementation of std::optional --------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/optional.h

use crate::third_party::llvm_libc::src::src::__support::CPP::utility::in_place::{IN_PLACE, in_place_t};
use rt::{Place as _, Ptr, Text as _};

/// Trivial nullopt_t struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct nullopt_t {
    pub _empty: u8,
}

/// nullopt that can be used and returned.
pub const NULLOPT: nullopt_t = nullopt_t { _empty: 0 };

/// This is very simple implementation of the std::optional class. It makes
/// several assumptions that the underlying type is trivially constructible,
/// copyable, or movable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional {
    pub storage: OptionalStorage,
}

/// The only difference is that this type U doesn't have a nontrivial
/// destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalStorage {
    pub stored_value: f64,
    pub in_use: bool,
}

impl OptionalStorage {
    #[inline(always)]
    pub unsafe fn empty(&self) -> Ptr<i8> { Ptr::new(&raw const self.stored_value as *mut i8) }
}

impl OptionalStorage {
    #[inline]
    pub unsafe fn new() -> Self { Self { stored_value: 0.0, in_use: false } }

    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t, args: f64) -> Self { Self { stored_value: args, in_use: false } }
}

impl optional {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { storage: OptionalStorage::new() } }

    #[inline]
    pub unsafe fn from_f64_copy(t: f64) -> Self {
        let mut this = Self { storage: OptionalStorage::with_in_place_t(IN_PLACE, t) };
        this.storage.in_use = true;
        this
    }

    #[inline]
    pub unsafe fn from_f64(t: f64) -> Self {
        let mut this = Self { storage: OptionalStorage::with_in_place_t(IN_PLACE, t) };
        this.storage.in_use = true;
        this
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<f64> {
        if !self.storage.in_use {
            rt::trap();
        }
        self.storage.stored_value.p()
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.storage.in_use }
}
