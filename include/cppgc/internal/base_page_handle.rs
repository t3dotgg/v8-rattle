// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/base-page-handle.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::api_constants::PAGE_SIZE;
use rt::{Place as _, Ptr, Text as _};

/// The class is needed in the header to allow for fast access to HeapHandle in
/// the write barrier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePageHandle {
    pub heap_handle: Ptr<HeapHandle>,
}

impl BasePageHandle {
    #[inline(always)]
    pub unsafe fn from_payload_mut(payload: Ptr<rt::c_void>) -> Ptr<Self> {
        Ptr::new((payload.raw() as usize & !(PAGE_SIZE - 1)) as *mut Self)
    }

    #[inline(always)]
    pub unsafe fn from_payload(payload: Ptr<rt::c_void>) -> Ptr<Self> { Self::from_payload_mut(payload) }

    #[inline]
    pub unsafe fn heap_handle_mut(&self) -> Ptr<HeapHandle> { self.heap_handle }

    #[inline]
    pub unsafe fn heap_handle(&self) -> Ptr<HeapHandle> { self.heap_handle }

    #[inline]
    pub unsafe fn new(heap_handle: Ptr<HeapHandle>) -> Self { Self { heap_handle } }
}
