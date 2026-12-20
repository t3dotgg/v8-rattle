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
pub struct EmbedderRootsHandler_vtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandler),
    pub delete: unsafe fn(*mut EmbedderRootsHandler),
    pub ResetRoot: unsafe fn(*mut EmbedderRootsHandler, *const TracedReference<Value>),
    pub TryResetRoot: unsafe fn(*mut EmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandler {
    pub vptr: *const rt::Table,
}

pub static EmbedderRootsHandler_VTABLE: rt::Const<(rt::VTable<EmbedderRootsHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderRootsHandler_vtable {
            destroy: EmbedderRootsHandler::dtor,
            delete: |p0| unsafe {
                EmbedderRootsHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ResetRoot: |p0, p1| rt::pure_virtual(),
            TryResetRoot: EmbedderRootsHandler::TryResetRoot,
        },
    },));

impl EmbedderRootsHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const EmbedderRootsHandler_VTABLE.0.0.slots as *const rt::Table } }

    /// *
    /// Similar to |ResetRoot()|, but opportunistic. The function is called in
    /// parallel for different handles and as such must be thread-safe. In case,
    /// |false| is returned, |ResetRoot()| will be recalled for the same handle.
    #[inline]
    pub unsafe fn TryResetRoot(this: *mut Self, handle: *const TracedReference<Value>) -> bool { false }
}
