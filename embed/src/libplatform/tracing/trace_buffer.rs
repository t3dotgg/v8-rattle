// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-buffer.cc, src/libplatform/tracing/trace-buffer.h
// What libv8.so has in another form than src/libplatform/tracing/trace_buffer.rs, or alone.

use super::*;
use crate::include::libplatform::v8_tracing::TraceWriterVtable;

impl TraceBufferRingBuffer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TRACE_BUFFER_RING_BUFFER_VTABLE);
        VectorTraceBufferChunk::destroy_5(&raw mut (*this).chunks);
        unique_ptr::<TraceWriter, default_delete<TraceWriter>>::destroy_trace_writer(&raw mut (*this).trace_writer);
        Mutex::destroy(&raw mut (*this).mutex);
        TraceBuffer::destroy(this as *mut TraceBuffer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBufferVtable {
    pub destroy: unsafe extern "C" fn(*mut TraceBufferRingBuffer),
    pub delete: unsafe extern "C" fn(*mut TraceBufferRingBuffer),
    pub add_trace_event: unsafe extern "C" fn(*mut TraceBufferRingBuffer, *mut usize) -> *mut TraceObject,
    pub get_event_by_handle: unsafe extern "C" fn(*mut TraceBufferRingBuffer, usize) -> *mut TraceObject,
    pub flush: unsafe extern "C" fn(*mut TraceBufferRingBuffer) -> bool,
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_destroy(p0: *mut TraceBufferRingBuffer) {
    TraceBufferRingBuffer::destroy(p0)
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_delete(p0: *mut TraceBufferRingBuffer) {
    TraceBufferRingBuffer::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_add_trace_event(
    p0: *mut TraceBufferRingBuffer,
    p1: *mut usize,
) -> *mut TraceObject {
    TraceBufferRingBuffer::add_trace_event(p0, p1)
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_get_event_by_handle(
    p0: *mut TraceBufferRingBuffer,
    p1: usize,
) -> *mut TraceObject {
    TraceBufferRingBuffer::get_event_by_handle(p0, p1)
}

unsafe extern "C" fn trace_buffer_ring_buffer_vtable_flush(p0: *mut TraceBufferRingBuffer) -> bool {
    TraceBufferRingBuffer::flush(p0)
}

pub static TRACE_BUFFER_RING_BUFFER_VTABLE: rt::Const<(rt::VTable<TraceBufferRingBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceBufferRingBufferVtable {
            destroy: trace_buffer_ring_buffer_vtable_destroy,
            delete: trace_buffer_ring_buffer_vtable_delete,
            add_trace_event: trace_buffer_ring_buffer_vtable_add_trace_event,
            get_event_by_handle: trace_buffer_ring_buffer_vtable_get_event_by_handle,
            flush: trace_buffer_ring_buffer_vtable_flush,
        },
    },));

impl TraceBufferRingBuffer {
    /// Takes ownership of |trace_writer|.
    pub unsafe fn construct(this: *mut Self, max_chunks: usize, trace_writer: *mut TraceWriter) {
        *(this as *mut TraceBuffer) = TraceBuffer::new();
        (*this).base.vptr = rt::table!(TRACE_BUFFER_RING_BUFFER_VTABLE);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).max_chunks = max_chunks;
        (*this).trace_writer = unique_ptr::<TraceWriter, default_delete<TraceWriter>>::new();
        (*this).chunks = VectorTraceBufferChunk::new();
        (*this).is_empty = true;
        (*this).current_chunk_seq = 1;
        unique_ptr::<TraceWriter, default_delete<TraceWriter>>::reset_trace_writer(
            &raw mut (*this).trace_writer,
            trace_writer,
        );
        VectorTraceBufferChunk::resize_trace_buffer_chunk(&raw mut (*this).chunks, max_chunks);
    }

    pub unsafe fn flush(this: *mut Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // This flushes all the traces stored in the buffer.
        if !(*this).is_empty {
            let mut i = Self::next_chunk_index(this, (*this).chunk_index);
            loop {
                let chunk = VectorTraceBufferChunk::index_mut(&raw mut (*this).chunks, i);
                if (*chunk).to_bool() {
                    let mut j: usize = 0;
                    while j < TraceBufferChunk::size((*chunk).arrow()) {
                        let object = (*this).trace_writer.arrow();
                        ((**(object as *const *const TraceWriterVtable)).append_trace_event)(
                            object,
                            TraceBufferChunk::get_event_at((*chunk).arrow(), j),
                        );
                        j += 1;
                    }
                }
                if i == (*this).chunk_index {
                    break;
                }
                i = Self::next_chunk_index(this, i);
            }
        }
        let object = (*this).trace_writer.arrow();
        ((**(object as *const *const TraceWriterVtable)).flush)(object);
        // This resets the trace buffer.
        (*this).is_empty = true;
        true
    }
}

pub unsafe fn trace_buffer_chunk_construct_for_cxx(i0: usize, i1: usize) -> usize {
    TraceBufferChunk::construct(i0 as *mut TraceBufferChunk, i1 as u32);
    0
}

pub unsafe fn trace_buffer_chunk_reset_for_cxx(i0: usize, i1: usize) -> usize {
    TraceBufferChunk::reset(i0 as *mut TraceBufferChunk, i1 as u32);
    0
}

pub unsafe fn trace_buffer_chunk_add_trace_event_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TraceBufferChunk::add_trace_event(i0 as *mut TraceBufferChunk, i1 as *mut usize);
    r as usize
}

pub unsafe fn trace_buffer_create_trace_buffer_ring_buffer_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TraceBuffer::create_trace_buffer_ring_buffer(i0 as usize, i1 as *mut TraceWriter);
    r as usize
}
