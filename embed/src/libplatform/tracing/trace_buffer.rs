// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-buffer.cc, src/libplatform/tracing/trace-buffer.h
// What libv8.so has in another form than src/libplatform/tracing/trace_buffer.rs, or alone.

use super::*;
use crate::include::libplatform::v8_tracing::TraceWriterVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBufferVtable {
    pub destroy: unsafe extern "C" fn(*mut TraceBufferRingBuffer),
    pub delete: unsafe extern "C" fn(*mut TraceBufferRingBuffer),
    pub add_trace_event: unsafe extern "C" fn(*mut TraceBufferRingBuffer, *mut usize) -> *mut TraceObject,
    pub get_event_by_handle: unsafe extern "C" fn(*mut TraceBufferRingBuffer, usize) -> *mut TraceObject,
    pub flush: unsafe extern "C" fn(*mut TraceBufferRingBuffer) -> bool,
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_destroy(p0: *mut TraceBufferRingBuffer) { (*p0).destroy() }

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_delete(p0: *mut TraceBufferRingBuffer) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_add_trace_event(
    p0: *mut TraceBufferRingBuffer,
    p1: *mut usize,
) -> *mut TraceObject {
    let p_ = (*p0).add_trace_event(Ptr::new(p1));
    p_.raw()
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_get_event_by_handle(
    p0: *mut TraceBufferRingBuffer,
    p1: usize,
) -> *mut TraceObject {
    let p_ = (*p0).get_event_by_handle(p1);
    p_.raw()
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_flush(p0: *mut TraceBufferRingBuffer) -> bool { (*p0).flush() }

pub static TRACE_BUFFER_RING_BUFFER_VTABLE: rt::Const<(rt::VTable<TraceBufferRingBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TraceBufferRingBufferVtable {
            destroy: trace_buffer_ring_buffer_vtable_destroy,
            delete: trace_buffer_ring_buffer_vtable_delete,
            add_trace_event: trace_buffer_ring_buffer_vtable_add_trace_event,
            get_event_by_handle: trace_buffer_ring_buffer_vtable_get_event_by_handle,
            flush: trace_buffer_ring_buffer_vtable_flush,
        },
    },));

impl TraceBufferRingBuffer {
    pub unsafe fn flush(&self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // This flushes all the traces stored in the buffer.
        if !self.is_empty {
            let mut i = self.next_chunk_index(self.chunk_index);
            loop {
                let chunk = self.chunks.index_mut(i);
                if chunk.to_bool() {
                    let mut j: usize = 0;
                    while j < chunk.size() {
                        let object = self.trace_writer.arrow();
                        ((*object.cast::<Ptr<TraceWriterVtable>>()).append_trace_event)(
                            object.raw(),
                            chunk.get_event_at(j).raw(),
                        );
                        j += 1;
                    }
                }
                if i == self.chunk_index {
                    break;
                }
                i = self.next_chunk_index(i);
            }
        }
        let object = self.trace_writer.arrow();
        ((*object.cast::<Ptr<TraceWriterVtable>>()).flush)(object.raw());
        // This resets the trace buffer.
        self.m().is_empty = true;
        true
    }
}

pub unsafe fn trace_buffer_chunk_construct_for_cxx(i0: usize, i1: usize) -> usize {
    TraceBufferChunk::construct(rt::this(Ptr::new(i0 as *mut TraceBufferChunk)), i1 as u32);
    0
}

pub unsafe fn trace_buffer_chunk_reset_for_cxx(i0: usize, i1: usize) -> usize {
    TraceBufferChunk::reset(rt::this(Ptr::new(i0 as *mut TraceBufferChunk)), i1 as u32);
    0
}

pub unsafe fn trace_buffer_chunk_add_trace_event_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        TraceBufferChunk::add_trace_event(rt::this(Ptr::new(i0 as *mut TraceBufferChunk)), Ptr::new(i1 as *mut usize));
    r.raw() as usize
}

pub unsafe fn trace_buffer_create_trace_buffer_ring_buffer_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TraceBuffer::create_trace_buffer_ring_buffer(i0 as usize, Ptr::new(i1 as *mut TraceWriter));
    r.raw() as usize
}
