//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::experimental::redline::core_::builder::KnownKey;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__utility::in_place::{in_place, in_place_t};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_KnownKey_1 {
    pub __val_: KnownKey,
    pub __engaged_: bool,
}

impl __optional_destruct_base_KnownKey_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_KnownKey_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(KnownKey), __engaged_: false } }

    #[inline]
    pub unsafe fn new_KnownKey_ref(p1: in_place_t, __args: *const KnownKey) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_KnownKey {
    pub base: __optional_destruct_base_KnownKey_1,
}

impl __optional_storage_base_KnownKey {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const KnownKey) -> Self {
        Self { base: __optional_destruct_base_KnownKey_1::new_KnownKey_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_KnownKey_1::new() } }

    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }

    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut KnownKey { &raw mut (*this).base.__val_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_KnownKey_1 {
    pub base: __optional_storage_base_KnownKey,
}

impl __optional_copy_base_KnownKey_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_KnownKey::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const KnownKey) -> Self {
        Self { base: __optional_storage_base_KnownKey::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_KnownKey_1 {
    pub base: __optional_copy_base_KnownKey_1,
}

impl __optional_move_base_KnownKey_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const KnownKey) -> Self {
        Self { base: __optional_copy_base_KnownKey_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_KnownKey_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_KnownKey_1 {
    pub base: __optional_move_base_KnownKey_1,
}

impl __optional_copy_assign_base_KnownKey_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_KnownKey_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const KnownKey) -> Self {
        Self { base: __optional_move_base_KnownKey_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_KnownKey_1 {
    pub base: __optional_copy_assign_base_KnownKey_1,
}

impl __optional_move_assign_base_KnownKey_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const KnownKey) -> Self {
        Self { base: __optional_copy_assign_base_KnownKey_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_KnownKey_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_KnownKey {
    pub base: __optional_move_assign_base_KnownKey_1,
}

impl optional_KnownKey {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_KnownKey_1::new() } }

    #[inline]
    pub unsafe fn new_KnownKey_ref_0(__v: *const KnownKey) -> Self {
        Self { base: __optional_move_assign_base_KnownKey_1::new_in_place_t(in_place, __v) }
    }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut KnownKey {
        rt::check!(__optional_storage_base_KnownKey::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_KnownKey::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_KnownKey::has_value(&raw const (*this).base.base.base.base.base)
    }
}
