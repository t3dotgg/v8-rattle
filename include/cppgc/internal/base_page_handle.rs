// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/base-page-handle.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::api_constants::kPageSize;

/// The class is needed in the header to allow for fast access to HeapHandle in
/// the write barrier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePageHandle {
    pub heap_handle_: *mut HeapHandle,
}

impl BasePageHandle {
    #[inline(always)]
    pub unsafe fn internal_FromPayload_void_ptr_7e59e(payload: *mut rt::c_void) -> *mut Self {
        (payload as usize & !(kPageSize - 1)) as *mut Self
    }

    #[inline(always)]
    pub unsafe fn internal_FromPayload_void_ptr_a359b(payload: *const rt::c_void) -> *const Self {
        Self::internal_FromPayload_void_ptr_7e59e(payload as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn heap_handle(this: *mut Self) -> *mut HeapHandle { (*this).heap_handle_ }

    #[inline]
    pub unsafe fn heap_handle_const(this: *const Self) -> *const HeapHandle { (*this).heap_handle_ }

    #[inline]
    pub unsafe fn new(heap_handle: *mut HeapHandle) -> Self { Self { heap_handle_: heap_handle } }
}
