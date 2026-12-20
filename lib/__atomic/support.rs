//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support.h

pub mod c11;

use crate::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_fn_3efbc, __Cr___cxx_atomic_base_impl_fn_5cd89, __Cr___cxx_atomic_base_impl_fn_809fc,
    __Cr___cxx_atomic_base_impl_fn_b909a, __cxx_atomic_base_impl_CordzInfo_ptr, __cxx_atomic_base_impl_ForceState,
    __cxx_atomic_base_impl_HashtablezInfo_ptr, __cxx_atomic_base_impl_State, __cxx_atomic_base_impl_WaitState,
    __cxx_atomic_base_impl_bool, __cxx_atomic_base_impl_i32, __cxx_atomic_base_impl_isize, __cxx_atomic_base_impl_u32,
    __cxx_atomic_base_impl_u8, __cxx_atomic_base_impl_usize, __cxx_atomic_base_impl_void_ptr,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::HashtablezInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_ForceState {
    pub base: __cxx_atomic_base_impl_ForceState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_State {
    pub base: __cxx_atomic_base_impl_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_WaitState {
    pub base: __cxx_atomic_base_impl_WaitState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_HashtablezInfo_ptr {
    pub base: __cxx_atomic_base_impl_HashtablezInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_CordzInfo_ptr {
    pub base: __cxx_atomic_base_impl_CordzInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_bool {
    pub base: __cxx_atomic_base_impl_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_i32 {
    pub base: __cxx_atomic_base_impl_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_isize {
    pub base: __cxx_atomic_base_impl_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_fn_634f4 {
    pub base: __Cr___cxx_atomic_base_impl_fn_5cd89,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_u8 {
    pub base: __cxx_atomic_base_impl_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_u32 {
    pub base: __cxx_atomic_base_impl_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_usize {
    pub base: __cxx_atomic_base_impl_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_fn_00102 {
    pub base: __Cr___cxx_atomic_base_impl_fn_b909a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_fn_c0861 {
    pub base: __Cr___cxx_atomic_base_impl_fn_809fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_fn_51b4b {
    pub base: __Cr___cxx_atomic_base_impl_fn_3efbc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_void_ptr {
    pub base: __cxx_atomic_base_impl_void_ptr,
}

impl __cxx_atomic_impl_HashtablezInfo_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut HashtablezInfo) -> Self {
        Self { base: __cxx_atomic_base_impl_HashtablezInfo_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_bool {
    #[inline]
    pub unsafe fn new(__value: bool) -> Self { Self { base: __cxx_atomic_base_impl_bool::new(__value) } }
}

impl __cxx_atomic_impl_i32 {
    #[inline]
    pub unsafe fn new(__value: i32) -> Self { Self { base: __cxx_atomic_base_impl_i32::new(__value) } }
}

impl __cxx_atomic_impl_isize {
    #[inline]
    pub unsafe fn new(__value: isize) -> Self { Self { base: __cxx_atomic_base_impl_isize::new(__value) } }
}

impl __cxx_atomic_impl_u32 {
    #[inline]
    pub unsafe fn new(__value: u32) -> Self { Self { base: __cxx_atomic_base_impl_u32::new(__value) } }
}

impl __cxx_atomic_impl_usize {
    #[inline]
    pub unsafe fn new(__value: usize) -> Self { Self { base: __cxx_atomic_base_impl_usize::new(__value) } }
}

impl __Cr___cxx_atomic_impl_fn_51b4b {
    #[inline]
    pub unsafe fn new(__value: Option<unsafe fn(*const HashtablezInfo)>) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_fn_3efbc::new(__value) }
    }
}
