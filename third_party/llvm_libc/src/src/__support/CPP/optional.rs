//===-- Standalone implementation of std::optional --------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/optional.h

use crate::third_party::llvm_libc::src::src::__support::CPP::utility::forward::{forward_f64, forward_f64_ref};
use crate::third_party::llvm_libc::src::src::__support::CPP::utility::in_place::{in_place, in_place_t};
use crate::third_party::llvm_libc::src::src::__support::CPP::utility::move_::move__f64_ref;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;

// Trivial nullopt_t struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct nullopt_t {
    pub _empty: u8,
}

pub const nullopt: nullopt_t = nullopt_t { _empty: 0 };

// This is very simple implementation of the std::optional class. It makes
// several assumptions that the underlying type is trivially constructible,
// copyable, or movable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_f64 {
    pub storage: optional_f64_OptionalStorage_f64_0,
}

// The only difference is that this type U doesn't have a nontrivial
// destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_f64_OptionalStorage_f64_0 {
    pub stored_value: f64,
    pub in_use: bool,
}

impl optional_f64_OptionalStorage_f64_0 {
    #[inline(always)]
    pub unsafe fn empty(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl optional_f64_OptionalStorage_f64_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { stored_value: 0.0, in_use: false } }

    #[inline]
    pub unsafe fn new_f64_ref(p1: in_place_t, args: *const f64) -> Self {
        Self { stored_value: *forward_f64_ref(args), in_use: false }
    }

    #[inline]
    pub unsafe fn new_f64(p1: in_place_t, args: *mut f64) -> Self {
        Self { stored_value: *forward_f64(args), in_use: false }
    }
}

impl optional_f64 {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self { storage: optional_f64_OptionalStorage_f64_0::new() } }

    #[inline]
    pub unsafe fn cpp_new_f64_ref_52aad(t: *const f64) -> Self {
        let mut this = Self { storage: optional_f64_OptionalStorage_f64_0::new_f64_ref(in_place, t) };
        this.storage.in_use = true;
        this
    }

    #[inline]
    pub unsafe fn cpp_new_f64_ref_246da(t: *mut f64) -> Self {
        let mut this = Self { storage: optional_f64_OptionalStorage_f64_0::new_f64(in_place, move__f64_ref(t)) };
        this.storage.in_use = true;
        this
    }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut f64 {
        if expects_bool_condition_bool(!(*this).storage.in_use) {
            rt::trap();
        }
        &raw mut (*this).storage.stored_value
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.storage.in_use }
}
