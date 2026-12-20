// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/base-page-handle.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::api_constants::PAGE_SIZE;

/// The class is needed in the header to allow for fast access to HeapHandle in
/// the write barrier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePageHandle {
    pub heap_handle: *mut HeapHandle,
}

impl BasePageHandle {
    #[inline(always)]
    pub unsafe fn from_payload_mut(payload: *mut rt::c_void) -> *mut Self {
        (payload as usize & !(PAGE_SIZE - 1)) as *mut Self
    }

    #[inline(always)]
    pub unsafe fn from_payload(payload: *const rt::c_void) -> *const Self {
        Self::from_payload_mut(payload as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn heap_handle_mut(this: *mut Self) -> *mut HeapHandle { (*this).heap_handle }

    #[inline]
    pub unsafe fn heap_handle(this: *const Self) -> *const HeapHandle { (*this).heap_handle }

    #[inline]
    pub unsafe fn new(heap_handle: *mut HeapHandle) -> Self { Self { heap_handle } }
}
