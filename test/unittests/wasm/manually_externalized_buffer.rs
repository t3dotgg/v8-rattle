// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/manually-externalized-buffer.h

use crate::include::v8_array_buffer::{ArrayBufferBase, BackingStore};
use crate::include::v8_local_handle::Local;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::src::api::api::Utils;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_array_buffer::JSArrayBuffer;

/// Utility to free the allocated memory for a buffer that is manually
/// externalized in a test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManuallyExternalizedBuffer {
    pub buffer_: DirectHandle<JSArrayBuffer>,
    pub backing_store_: shared_ptr<BackingStore, *mut BackingStore>,
}

impl rt::Destroy for ManuallyExternalizedBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManuallyExternalizedBuffer) { ManuallyExternalizedBuffer::dtor(this) }
}

impl ManuallyExternalizedBuffer {
    #[inline]
    pub unsafe fn new(buffer: DirectHandle<JSArrayBuffer>) -> Self {
        let mut this = Self { buffer_: buffer, backing_store_: rt::room!(shared_ptr<BackingStore, *mut BackingStore>) };
        this.backing_store_ = ArrayBufferBase::GetBackingStore(Local::<ArrayBufferBase>::op_arrow(
            &Utils::ToLocal_DirectHandle_JSArrayBuffer(this.buffer_),
        ));
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<BackingStore, *mut BackingStore>::dtor(&raw mut (*this).backing_store_);
    }

    #[inline]
    pub unsafe fn backing_store(this: *mut Self) -> *mut rt::c_void {
        BackingStore::Data((*this).backing_store_.op_arrow())
    }
}
