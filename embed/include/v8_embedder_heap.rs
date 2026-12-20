// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-embedder-heap.h
// What libv8.so has in another form than include/v8_embedder_heap.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerVtable {
    pub destroy: unsafe extern "C" fn(*mut EmbedderRootsHandler),
    pub delete: unsafe extern "C" fn(*mut EmbedderRootsHandler),
    pub reset_root: unsafe extern "C" fn(*mut EmbedderRootsHandler, *const TracedReference<Value>),
    pub try_reset_root: unsafe extern "C" fn(*mut EmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

unsafe extern "C" fn embedder_roots_handler_vtable_destroy(p0: *mut EmbedderRootsHandler) {
    EmbedderRootsHandler::destroy(p0)
}

unsafe extern "C" fn embedder_roots_handler_vtable_delete(p0: *mut EmbedderRootsHandler) {
    EmbedderRootsHandler::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn embedder_roots_handler_vtable_reset_root(
    p0: *mut EmbedderRootsHandler,
    p1: *const TracedReference<Value>,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn embedder_roots_handler_vtable_try_reset_root(
    p0: *mut EmbedderRootsHandler,
    p1: *const TracedReference<Value>,
) -> bool {
    EmbedderRootsHandler::try_reset_root(p0, p1)
}

pub static EMBEDDER_ROOTS_HANDLER_VTABLE: rt::Const<(rt::VTable<EmbedderRootsHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderRootsHandlerVtable {
            destroy: embedder_roots_handler_vtable_destroy,
            delete: embedder_roots_handler_vtable_delete,
            reset_root: embedder_roots_handler_vtable_reset_root,
            try_reset_root: embedder_roots_handler_vtable_try_reset_root,
        },
    },));
