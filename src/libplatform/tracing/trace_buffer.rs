// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-buffer.cc, src/libplatform/tracing/trace-buffer.h

use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceBufferChunk, TraceObject, TraceWriter, TraceWriterVtable};
use crate::lib::memory::{UniquePtrTraceBufferChunk, UniquePtrTraceWriter};
use crate::lib::vector::VectorTraceBufferChunk;
use crate::src::base::platform::mutex::{LockGuard, Mutex};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBuffer {
    pub base: TraceBuffer,
    pub mutex: Mutex,
    pub max_chunks: usize,
    pub trace_writer: UniquePtrTraceWriter,
    pub chunks: VectorTraceBufferChunk,
    pub chunk_index: usize,
    pub is_empty: bool,
    pub current_chunk_seq: u32,
}

impl TraceBufferRingBuffer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TRACE_BUFFER_RING_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        VectorTraceBufferChunk::destroy_12(&raw mut (*this).chunks);
        UniquePtrTraceWriter::destroy::<(), (), ()>(&raw mut (*this).trace_writer);
        Mutex::destroy(&raw mut (*this).mutex);
        TraceBuffer::destroy(this as *mut TraceBuffer);
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).max_chunks.wrapping_mul(TraceBufferChunk::CHUNK_SIZE) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBufferVtable {
    pub destroy: unsafe fn(*mut TraceBufferRingBuffer),
    pub delete: unsafe fn(*mut TraceBufferRingBuffer),
    pub add_trace_event: unsafe fn(*mut TraceBufferRingBuffer, *mut usize) -> *mut TraceObject,
    pub get_event_by_handle: unsafe fn(*mut TraceBufferRingBuffer, usize) -> *mut TraceObject,
    pub flush: unsafe fn(*mut TraceBufferRingBuffer) -> bool,
}

pub static TRACE_BUFFER_RING_BUFFER_VTABLE: rt::Const<(rt::VTable<TraceBufferRingBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceBufferRingBufferVtable {
            destroy: TraceBufferRingBuffer::destroy,
            delete: |p0| unsafe {
                TraceBufferRingBuffer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add_trace_event: TraceBufferRingBuffer::add_trace_event,
            get_event_by_handle: TraceBufferRingBuffer::get_event_by_handle,
            flush: TraceBufferRingBuffer::flush,
        },
    },));

impl TraceBufferRingBuffer {
    /// Takes ownership of |trace_writer|.
    pub unsafe fn construct(this: *mut Self, max_chunks: usize, trace_writer: *mut TraceWriter) {
        *(this as *mut TraceBuffer) = TraceBuffer::new();
        (*this).base.vptr = &raw const TRACE_BUFFER_RING_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        Mutex::construct(&raw mut (*this).mutex);
        (*this).max_chunks = max_chunks;
        (*this).trace_writer = UniquePtrTraceWriter::new();
        (*this).chunks = VectorTraceBufferChunk::new();
        (*this).is_empty = true;
        (*this).current_chunk_seq = 1;
        UniquePtrTraceWriter::reset_trace_writer(&raw mut (*this).trace_writer, trace_writer);
        VectorTraceBufferChunk::resize_trace_buffer_chunk(&raw mut (*this).chunks, max_chunks);
    }

    pub unsafe fn add_trace_event(this: *mut Self, handle: *mut usize) -> *mut TraceObject {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if (*this).is_empty
            || TraceBufferChunk::is_full(
                (*VectorTraceBufferChunk::index(&raw mut (*this).chunks, (*this).chunk_index)).arrow(),
            )
        {
            (*this).chunk_index = if (*this).is_empty { 0 } else { Self::next_chunk_index(this, (*this).chunk_index) };
            (*this).is_empty = false;
            let chunk = VectorTraceBufferChunk::index(&raw mut (*this).chunks, (*this).chunk_index);
            if (*chunk).to_bool() {
                TraceBufferChunk::reset((*chunk).arrow(), {
                    let v = (*this).current_chunk_seq;
                    (*this).current_chunk_seq = v.wrapping_add(1);
                    v
                });
            } else {
                let p = rt::operator_new(size_of::<TraceBufferChunk>()) as *mut TraceBufferChunk;
                let v = (*this).current_chunk_seq;
                (*this).current_chunk_seq = v.wrapping_add(1);
                TraceBufferChunk::construct(p, v);
                UniquePtrTraceBufferChunk::reset::<()>(chunk, p);
            }
        }
        let chunk = VectorTraceBufferChunk::index(&raw mut (*this).chunks, (*this).chunk_index);
        let mut event_index: usize = 0;
        let trace_object = TraceBufferChunk::add_trace_event((*chunk).arrow(), &raw mut event_index);
        *handle = Self::make_handle(this, (*this).chunk_index, TraceBufferChunk::seq((*chunk).arrow()), event_index);
        trace_object
    }

    pub unsafe fn get_event_by_handle(this: *mut Self, handle: usize) -> *mut TraceObject {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let mut chunk_index: usize = 0;
        let mut event_index: usize = 0;
        let mut chunk_seq: u32 = 0;
        Self::extract_handle(this, handle, &raw mut chunk_index, &raw mut chunk_seq, &raw mut event_index);
        if chunk_index >= VectorTraceBufferChunk::size(&raw const (*this).chunks) {
            return std::ptr::null_mut::<TraceObject>();
        }
        let chunk = VectorTraceBufferChunk::index(&raw mut (*this).chunks, chunk_index);
        if !(*chunk).to_bool() || TraceBufferChunk::seq((*chunk).arrow()) != chunk_seq {
            return std::ptr::null_mut::<TraceObject>();
        }
        TraceBufferChunk::get_event_at((*chunk).arrow(), event_index)
    }

    pub unsafe fn flush(this: *mut Self) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        // This flushes all the traces stored in the buffer.
        if !(*this).is_empty {
            let mut i = Self::next_chunk_index(this, (*this).chunk_index);
            loop {
                let chunk = VectorTraceBufferChunk::index(&raw mut (*this).chunks, i);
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

    pub unsafe fn make_handle(this: *const Self, chunk_index: usize, chunk_seq: u32, event_index: usize) -> usize {
        (chunk_seq as usize)
            .wrapping_mul(Self::capacity(this))
            .wrapping_add(chunk_index.wrapping_mul(TraceBufferChunk::CHUNK_SIZE))
            .wrapping_add(event_index)
    }

    pub unsafe fn extract_handle(
        this: *const Self,
        handle: usize,
        chunk_index: *mut usize,
        chunk_seq: *mut u32,
        event_index: *mut usize,
    ) {
        *chunk_seq = rt::div(handle, Self::capacity(this)) as u32;
        let indices: usize = rt::rem(handle, Self::capacity(this));
        *chunk_index = indices / TraceBufferChunk::CHUNK_SIZE;
        *event_index = indices % TraceBufferChunk::CHUNK_SIZE;
    }

    pub unsafe fn next_chunk_index(this: *const Self, mut index: usize) -> usize {
        index = index.wrapping_add(1);
        if index >= (*this).max_chunks {
            index = 0;
        }
        index
    }
}

impl TraceBufferChunk {
    pub unsafe fn construct(this: *mut Self, seq: u32) {
        (*this).next_free = 0;
        rt::construct_array(&raw mut (*this).chunk as *mut TraceObject, rt::len(&raw const (*this).chunk), |e_1| {
            TraceObject::construct(e_1)
        });
        (*this).seq = seq;
    }

    pub unsafe fn reset(this: *mut Self, new_seq: u32) {
        (*this).next_free = 0;
        (*this).seq = new_seq;
    }

    pub unsafe fn add_trace_event(this: *mut Self, event_index: *mut usize) -> *mut TraceObject {
        let v = (*this).next_free;
        (*this).next_free = v.wrapping_add(1);
        *event_index = v;
        (&raw mut (*this).chunk as *mut TraceObject).add(*event_index)
    }
}

impl TraceBuffer {
    pub unsafe fn create_trace_buffer_ring_buffer(max_chunks: usize, trace_writer: *mut TraceWriter) -> *mut Self {
        let p = rt::operator_new(size_of::<TraceBufferRingBuffer>()) as *mut TraceBufferRingBuffer;
        TraceBufferRingBuffer::construct(p, max_chunks, trace_writer);
        p as *mut Self
    }
}
