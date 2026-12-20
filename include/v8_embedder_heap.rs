// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-embedder-heap.h

use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_value::Value;

/// *
/// Handler for embedder roots on non-unified heap garbage collections.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandler {
    pub vptr: *const rt::Table,
}

impl EmbedderRootsHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const EMBEDDER_ROOTS_HANDLER_VTABLE.0.0.slots as *const rt::Table }
    }

    /// *
    /// Similar to |reset_root()|, but opportunistic. The function is called in
    /// parallel for different handles and as such must be thread-safe. In case,
    /// |false| is returned, |reset_root()| will be recalled for the same handle.
    #[inline]
    pub unsafe fn try_reset_root(this: *mut Self, handle: *const TracedReference<Value>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerVtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandler),
    pub delete: unsafe fn(*mut EmbedderRootsHandler),
    pub reset_root: unsafe fn(*mut EmbedderRootsHandler, *const TracedReference<Value>),
    pub try_reset_root: unsafe fn(*mut EmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

pub static EMBEDDER_ROOTS_HANDLER_VTABLE: rt::Const<(rt::VTable<EmbedderRootsHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderRootsHandlerVtable {
            destroy: EmbedderRootsHandler::destroy,
            delete: |p0| unsafe {
                EmbedderRootsHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reset_root: |p0, p1| rt::pure_virtual(),
            try_reset_root: EmbedderRootsHandler::try_reset_root,
        },
    },));
