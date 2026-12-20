// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/manually-externalized-buffer.h

use crate::include::v8_array_buffer::{ArrayBufferBase, BackingStore};
use crate::include::v8_local_handle::Local;
use crate::lib::memory::shared_ptr;
use crate::src::api::api::Utils;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_array_buffer::JSArrayBuffer;

/// Utility to free the allocated memory for a buffer that is manually
/// externalized in a test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManuallyExternalizedBuffer {
    pub buffer: DirectHandle<JSArrayBuffer>,
    pub backing_store: shared_ptr<BackingStore>,
}

impl ManuallyExternalizedBuffer {
    #[inline]
    pub unsafe fn new(buffer: DirectHandle<JSArrayBuffer>) -> Self {
        let mut this = Self { buffer, backing_store: rt::room!(shared_ptr<BackingStore>) };
        this.backing_store = ArrayBufferBase::get_backing_store(Local::<ArrayBufferBase>::arrow(
            &Utils::to_local_js_array_buffer(this.buffer),
        ));
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<BackingStore>>::destroy(&raw mut (*this).backing_store); }

    #[inline]
    pub unsafe fn backing_store(this: *mut Self) -> *mut rt::c_void {
        BackingStore::data((*this).backing_store.arrow())
    }
}

impl rt::Destroy for ManuallyExternalizedBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManuallyExternalizedBuffer) { ManuallyExternalizedBuffer::destroy(this) }
}
