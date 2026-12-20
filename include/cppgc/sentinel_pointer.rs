// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/sentinel-pointer.h

use crate::include::cppgc::internal::api_constants::POINTER_COMPRESSION_SHIFT;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::inspector::v8_console::V8Console;

/// Special tag type used to denote some sentinel member. The semantics of the
/// sentinel is defined by the embedder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SentinelPointer {
    pub _empty: u8,
}

impl SentinelPointer {
    pub const SENTINEL_VALUE: isize = (1i32 << POINTER_COMPRESSION_SHIFT) as isize;

    #[inline]
    pub unsafe fn to_derived_g_ced_ptr<T: Copy>(self) -> *const T { Self::SENTINEL_VALUE as usize as *const T }

    #[inline]
    pub unsafe fn to_g_ced_ptr_g_ced<T: Copy>(self) -> *const T { Self::SENTINEL_VALUE as usize as *const T }

    #[inline]
    pub unsafe fn to_mixin_ptr<T: Copy>(self) -> *const T { Self::SENTINEL_VALUE as usize as *const T }

    #[inline]
    pub unsafe fn to_microtask_queue_ptr_microtask_queue<T: Copy>(self) -> *const T {
        Self::SENTINEL_VALUE as usize as *const T
    }

    #[inline]
    pub unsafe fn to_g_ced_ptr<T: Copy>(self) -> *mut T { Self::SENTINEL_VALUE as usize as *mut T }

    #[inline]
    pub unsafe fn to_microtask_queue_ptr<T: Copy>(self) -> *mut T { Self::SENTINEL_VALUE as usize as *mut T }

    #[inline]
    pub unsafe fn to_void_ptr_void_const(self) -> *const rt::c_void {
        Self::SENTINEL_VALUE as usize as *const rt::c_void
    }

    #[inline]
    pub unsafe fn to_console_delegate_ptr(self) -> *mut ConsoleDelegate {
        Self::SENTINEL_VALUE as usize as *mut ConsoleDelegate
    }

    #[inline]
    pub unsafe fn to_v8_console_ptr(self) -> *mut V8Console { Self::SENTINEL_VALUE as usize as *mut V8Console }

    #[inline]
    pub unsafe fn to_void_ptr_void(self) -> *mut rt::c_void { Self::SENTINEL_VALUE as usize as *mut rt::c_void }
}

pub const SENTINEL_POINTER: SentinelPointer = SentinelPointer { _empty: 0 };

pub static SENTINEL_POINTER_STATIC: rt::Const<SentinelPointer> = rt::Const::new(SENTINEL_POINTER);
