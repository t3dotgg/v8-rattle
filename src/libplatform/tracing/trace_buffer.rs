// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-buffer.cc, src/libplatform/tracing/trace-buffer.h

use std::ptr;
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceBufferChunk, TraceObject, TraceWriter};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::vector::VectorTraceBufferChunk;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBuffer {
    pub base: TraceBuffer,
    pub mutex: Mutex,
    pub max_chunks: usize,
    pub trace_writer: unique_ptr<TraceWriter, default_delete<TraceWriter>>,
    pub chunks: VectorTraceBufferChunk,
    pub chunk_index: usize,
    pub is_empty: bool,
    pub current_chunk_seq: u32,
}

rt::derives!(TraceBufferRingBuffer, base: TraceBuffer);

impl TraceBufferRingBuffer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TRACE_BUFFER_RING_BUFFER_VTABLE));
        self.chunks.destroy_2();
        self.trace_writer.destroy::<(), (), (), ()>();
        self.mutex.destroy();
        TraceBuffer::destroy(self);
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.max_chunks.wrapping_mul(TraceBufferChunk::CHUNK_SIZE) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBufferVtable {
    pub destroy: unsafe fn(*mut TraceBufferRingBuffer),
    pub delete: unsafe fn(*mut TraceBufferRingBuffer),
    pub add_trace_event: unsafe fn(*mut TraceBufferRingBuffer, *mut usize) -> *mut TraceObject,
    pub get_event_by_handle: unsafe fn(*mut TraceBufferRingBuffer, usize) -> *mut TraceObject,
    pub flush: unsafe fn(*mut TraceBufferRingBuffer) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static TRACE_BUFFER_RING_BUFFER_VTABLE: rt::Const<(rt::VTable<TraceBufferRingBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TraceBufferRingBufferVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            add_trace_event: |p0, p1| unsafe {
                let p_ = (*p0).add_trace_event(Ptr::new(p1));
                p_.raw()
            },
            get_event_by_handle: |p0, p1| unsafe {
                let p_ = (*p0).get_event_by_handle(p1);
                p_.raw()
            },
            flush: |p0| unsafe { (*p0).flush() },
        },
    },));

impl TraceBufferRingBuffer {
    /// Takes ownership of |trace_writer|.
    pub unsafe fn construct(&self, max_chunks: usize, trace_writer: Ptr<TraceWriter>) {
        *self.p().cast::<TraceBuffer>().m() = TraceBuffer::new();
        self.m().vptr = Ptr::new(rt::table!(TRACE_BUFFER_RING_BUFFER_VTABLE));
        self.mutex.construct();
        self.m().max_chunks = max_chunks;
        self.m().trace_writer = unique_ptr::<TraceWriter, default_delete<TraceWriter>>::new();
        self.m().chunks = VectorTraceBufferChunk::new();
        self.m().is_empty = true;
        self.m().current_chunk_seq = 1;
        self.trace_writer.reset::<(), (), (), ()>(trace_writer);
        self.chunks.resize_usize(max_chunks);
    }

    pub unsafe fn add_trace_event(&self, handle: Ptr<usize>) -> Ptr<TraceObject> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.is_empty || self.chunks.index_mut(self.chunk_index).is_full() {
            self.m().chunk_index = if self.is_empty { 0 } else { self.next_chunk_index(self.chunk_index) };
            self.m().is_empty = false;
            let chunk = self.chunks.index_mut(self.chunk_index);
            if chunk.to_bool() {
                chunk.arrow().reset({
                    let v = self.current_chunk_seq;
                    self.m().current_chunk_seq = v.wrapping_add(1);
                    v
                });
            } else {
                chunk.reset::<(), (), (), ()>({
                    let p = rt::operator_new(size_of::<TraceBufferChunk>()).cast::<TraceBufferChunk>();
                    p.construct({
                        let v = self.current_chunk_seq;
                        self.m().current_chunk_seq = v.wrapping_add(1);
                        v
                    });
                    p
                });
            }
        }
        let chunk = self.chunks.index_mut(self.chunk_index);
        let mut event_index: usize = 0;
        let trace_object = chunk.add_trace_event(event_index.p());
        *handle.m() = self.make_handle(self.chunk_index, chunk.seq(), event_index);
        trace_object
    }

    pub unsafe fn get_event_by_handle(&self, handle: usize) -> Ptr<TraceObject> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut chunk_index: usize = 0;
        let mut event_index: usize = 0;
        let mut chunk_seq: u32 = 0;
        self.extract_handle(handle, chunk_index.p(), chunk_seq.p(), event_index.p());
        if chunk_index >= self.chunks.size() {
            return Ptr::null();
        }
        let chunk = self.chunks.index_mut(chunk_index);
        if !chunk.to_bool() || chunk.seq() != chunk_seq {
            return Ptr::null();
        }
        chunk.get_event_at(event_index)
    }

    #[cfg(not(feature = "libv8.so"))]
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
                        self.trace_writer.append_trace_event(chunk.get_event_at(j));
                        j += 1;
                    }
                }
                if i == self.chunk_index {
                    break;
                }
                i = self.next_chunk_index(i);
            }
        }
        self.trace_writer.flush();
        // This resets the trace buffer.
        self.m().is_empty = true;
        true
    }

    pub unsafe fn make_handle(&self, chunk_index: usize, chunk_seq: u32, event_index: usize) -> usize {
        (chunk_seq as usize)
            .wrapping_mul(self.capacity())
            .wrapping_add(chunk_index.wrapping_mul(TraceBufferChunk::CHUNK_SIZE))
            .wrapping_add(event_index)
    }

    pub unsafe fn extract_handle(
        &self,
        handle: usize,
        chunk_index: Ptr<usize>,
        chunk_seq: Ptr<u32>,
        event_index: Ptr<usize>,
    ) {
        *chunk_seq.m() = rt::div(handle, self.capacity()) as u32;
        let indices: usize = rt::rem(handle, self.capacity());
        *chunk_index.m() = indices / TraceBufferChunk::CHUNK_SIZE;
        *event_index.m() = indices % TraceBufferChunk::CHUNK_SIZE;
    }

    pub unsafe fn next_chunk_index(&self, mut index: usize) -> usize {
        index = index.wrapping_add(1);
        if index >= self.max_chunks {
            index = 0;
        }
        index
    }
}

impl TraceBufferChunk {
    pub unsafe fn construct(&self, seq: u32) {
        self.m().next_free = 0;
        rt::construct_array(self.chunk.p().cast::<TraceObject>(), rt::len(self.chunk.p()), |e_1| e_1.construct());
        self.m().seq = seq;
    }

    pub unsafe fn reset(&self, new_seq: u32) {
        self.m().next_free = 0;
        self.m().seq = new_seq;
    }

    pub unsafe fn add_trace_event(&self, event_index: Ptr<usize>) -> Ptr<TraceObject> {
        let v = self.next_free;
        self.m().next_free = v.wrapping_add(1);
        *event_index.m() = v;
        self.chunk.p().cast::<TraceObject>().add(*event_index)
    }
}

impl TraceBuffer {
    pub unsafe fn create_trace_buffer_ring_buffer(max_chunks: usize, trace_writer: Ptr<TraceWriter>) -> Ptr<Self> {
        let p = rt::operator_new(size_of::<TraceBufferRingBuffer>()).cast::<TraceBufferRingBuffer>();
        p.construct(max_chunks, trace_writer);
        p.cast()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/trace_buffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
