// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-embedder-heap.h

use std::ptr;
use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

/// Handler for embedder roots on non-unified heap garbage collections.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandler {
    pub vptr: Ptr<rt::Table>,
}

impl EmbedderRootsHandler {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(EMBEDDER_ROOTS_HANDLER_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    /// Used in combination with |IsRoot|. Called by V8 when an
    /// object that is backed by a handle is reclaimed by a non-tracing garbage
    /// collection. It is up to the embedder to reset the original handle.
    ///
    /// Note that the |handle| is different from the handle that the embedder holds
    /// for retaining the object. It is up to the embedder to find the original
    /// handle via the object or class id.
    #[inline(always)]
    pub unsafe fn reset_root(&self, handle: Ptr<TracedReference<Value>>) {
        ((*self.p().cast::<Ptr<EmbedderRootsHandlerVtable>>()).reset_root)(self.p().raw(), handle.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_try_reset_root(&self, handle: Ptr<TracedReference<Value>>) -> bool {
        ((*self.p().cast::<Ptr<EmbedderRootsHandlerVtable>>()).try_reset_root)(self.p().raw(), handle.raw())
    }

    /// Similar to |reset_root()|, but opportunistic. The function is called in
    /// parallel for different handles and as such must be thread-safe. In case,
    /// |false| is returned, |reset_root()| will be recalled for the same handle.
    #[inline]
    pub unsafe fn try_reset_root(&self, handle: Ptr<TracedReference<Value>>) -> bool { false }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerVtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandler),
    pub delete: unsafe fn(*mut EmbedderRootsHandler),
    pub reset_root: unsafe fn(*mut EmbedderRootsHandler, *const TracedReference<Value>),
    pub try_reset_root: unsafe fn(*mut EmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static EMBEDDER_ROOTS_HANDLER_VTABLE: rt::Const<(rt::VTable<EmbedderRootsHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderRootsHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reset_root: |p0, p1| rt::pure_virtual(),
            try_reset_root: |p0, p1| unsafe { (*p0).try_reset_root(Ptr::new(p1)) },
        },
    },));

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_embedder_heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
