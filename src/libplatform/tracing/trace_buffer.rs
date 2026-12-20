// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-buffer.cc, src/libplatform/tracing/trace-buffer.h

use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceBufferChunk, TraceObject, TraceWriter, TraceWriter_vtable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_TraceBufferChunk, unique_ptr_TraceWriter};
use crate::src::copies::lib::__vector::vector::vector_unique_ptr_TraceBufferChunk;

impl TraceBufferRingBuffer {
    pub unsafe fn ctor(this: *mut Self, max_chunks: usize, trace_writer: *mut TraceWriter) {
        *(this as *mut TraceBuffer) = TraceBuffer::new();
        (*this).base.vptr = &raw const TraceBufferRingBuffer_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).max_chunks_ = max_chunks;
        (*this).trace_writer_ = unique_ptr_TraceWriter::new_default_delete_TraceWriter_0();
        (*this).chunks_ = vector_unique_ptr_TraceBufferChunk::new();
        (*this).is_empty_ = true;
        (*this).current_chunk_seq_ = 1;
        unique_ptr_TraceWriter::reset(&raw mut (*this).trace_writer_, trace_writer);
        vector_unique_ptr_TraceBufferChunk::resize(&raw mut (*this).chunks_, max_chunks);
    }

    pub unsafe fn AddTraceEvent(this: *mut Self, handle: *mut usize) -> *mut TraceObject {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if (*this).is_empty_
            || TraceBufferChunk::IsFull(
                (*vector_unique_ptr_TraceBufferChunk::op_index(&raw mut (*this).chunks_, (*this).chunk_index_))
                    .op_arrow(),
            )
        {
            (*this).chunk_index_ = if (*this).is_empty_ { 0 } else { Self::NextChunkIndex(this, (*this).chunk_index_) };
            (*this).is_empty_ = false;
            let chunk: *mut unique_ptr_TraceBufferChunk =
                vector_unique_ptr_TraceBufferChunk::op_index(&raw mut (*this).chunks_, (*this).chunk_index_);
            if (*chunk).to_bool() {
                TraceBufferChunk::Reset((*chunk).op_arrow(), {
                    let v_1 = (*this).current_chunk_seq_;
                    (*this).current_chunk_seq_ = v_1.wrapping_add(1);
                    v_1
                });
            } else {
                let p_2 = rt::operator_new(size_of::<TraceBufferChunk>()) as *mut TraceBufferChunk;
                let v_3 = (*this).current_chunk_seq_;
                (*this).current_chunk_seq_ = v_3.wrapping_add(1);
                TraceBufferChunk::ctor(p_2, v_3);
                unique_ptr_TraceBufferChunk::reset(chunk, p_2);
            }
        }
        let chunk: *mut unique_ptr_TraceBufferChunk =
            vector_unique_ptr_TraceBufferChunk::op_index(&raw mut (*this).chunks_, (*this).chunk_index_);
        let mut event_index: usize = 0;
        let trace_object = TraceBufferChunk::AddTraceEvent((*chunk).op_arrow(), &raw mut event_index);
        *handle = Self::MakeHandle(this, (*this).chunk_index_, TraceBufferChunk::seq((*chunk).op_arrow()), event_index);
        trace_object
    }

    pub unsafe fn GetEventByHandle(this: *mut Self, handle: usize) -> *mut TraceObject {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let mut chunk_index: usize = 0;
        let mut event_index: usize = 0;
        let mut chunk_seq: u32 = 0;
        Self::ExtractHandle(this, handle, &raw mut chunk_index, &raw mut chunk_seq, &raw mut event_index);
        if chunk_index >= vector_unique_ptr_TraceBufferChunk::size(&raw const (*this).chunks_) {
            return std::ptr::null_mut::<TraceObject>();
        }
        let chunk: *mut unique_ptr_TraceBufferChunk =
            vector_unique_ptr_TraceBufferChunk::op_index(&raw mut (*this).chunks_, chunk_index);
        if !(*chunk).to_bool() || TraceBufferChunk::seq((*chunk).op_arrow()) != chunk_seq {
            return std::ptr::null_mut::<TraceObject>();
        }
        TraceBufferChunk::GetEventAt((*chunk).op_arrow(), event_index)
    }

    pub unsafe fn Flush(this: *mut Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        // This flushes all the traces stored in the buffer.
        if !(*this).is_empty_ {
            let mut i = Self::NextChunkIndex(this, (*this).chunk_index_);
            loop {
                let chunk: *mut unique_ptr_TraceBufferChunk =
                    vector_unique_ptr_TraceBufferChunk::op_index(&raw mut (*this).chunks_, i);
                if (*chunk).to_bool() {
                    let mut j: usize = 0;
                    while j < TraceBufferChunk::size((*chunk).op_arrow()) {
                        let this_1 = (*this).trace_writer_.op_arrow();
                        ((**(this_1 as *const *const TraceWriter_vtable)).AppendTraceEvent)(
                            this_1,
                            TraceBufferChunk::GetEventAt((*chunk).op_arrow(), j),
                        );
                        j = j.wrapping_add(1);
                    }
                }
                if i == (*this).chunk_index_ {
                    break;
                }
                i = Self::NextChunkIndex(this, i);
            }
        }
        let this_2 = (*this).trace_writer_.op_arrow();
        ((**(this_2 as *const *const TraceWriter_vtable)).Flush)(this_2);
        // This resets the trace buffer.
        (*this).is_empty_ = true;
        true
    }

    pub unsafe fn MakeHandle(this: *const Self, chunk_index: usize, chunk_seq: u32, event_index: usize) -> usize {
        (chunk_seq as usize)
            .wrapping_mul(Self::Capacity(this))
            .wrapping_add(chunk_index.wrapping_mul(TraceBufferChunk::kChunkSize))
            .wrapping_add(event_index)
    }

    pub unsafe fn ExtractHandle(
        this: *const Self,
        handle: usize,
        chunk_index: *mut usize,
        chunk_seq: *mut u32,
        event_index: *mut usize,
    ) {
        *chunk_seq = rt::div(handle, Self::Capacity(this)) as u32;
        let indices: usize = rt::rem(handle, Self::Capacity(this));
        *chunk_index = indices / TraceBufferChunk::kChunkSize;
        *event_index = indices % TraceBufferChunk::kChunkSize;
    }

    pub unsafe fn NextChunkIndex(this: *const Self, mut index: usize) -> usize {
        index = index.wrapping_add(1);
        if index >= (*this).max_chunks_ {
            index = 0;
        }
        index
    }
}

impl TraceBufferChunk {
    pub unsafe fn ctor(this: *mut Self, seq: u32) {
        (*this).next_free_ = 0;
        rt::construct_array(&raw mut (*this).chunk_ as *mut TraceObject, 64usize, |e_1| TraceObject::ctor(e_1));
        (*this).seq_ = seq;
    }

    pub unsafe fn Reset(this: *mut Self, new_seq: u32) {
        (*this).next_free_ = 0;
        (*this).seq_ = new_seq;
    }

    pub unsafe fn AddTraceEvent(this: *mut Self, event_index: *mut usize) -> *mut TraceObject {
        let v_1 = (*this).next_free_;
        (*this).next_free_ = v_1.wrapping_add(1);
        *event_index = v_1;
        (&raw mut (*this).chunk_ as *mut TraceObject).add(*event_index)
    }
}

impl TraceBuffer {
    pub unsafe fn CreateTraceBufferRingBuffer(max_chunks: usize, trace_writer: *mut TraceWriter) -> *mut Self {
        let p_1 = rt::operator_new(size_of::<TraceBufferRingBuffer>()) as *mut TraceBufferRingBuffer;
        TraceBufferRingBuffer::ctor(p_1, max_chunks, trace_writer);
        p_1 as *mut Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBuffer {
    pub base: TraceBuffer,
    pub mutex_: Mutex,
    pub max_chunks_: usize,
    pub trace_writer_: unique_ptr_TraceWriter,
    pub chunks_: vector_unique_ptr_TraceBufferChunk,
    pub chunk_index_: usize,
    pub is_empty_: bool,
    pub current_chunk_seq_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferRingBuffer_vtable {
    pub destroy: unsafe fn(*mut TraceBufferRingBuffer),
    pub delete: unsafe fn(*mut TraceBufferRingBuffer),
    pub AddTraceEvent: unsafe fn(*mut TraceBufferRingBuffer, *mut usize) -> *mut TraceObject,
    pub GetEventByHandle: unsafe fn(*mut TraceBufferRingBuffer, usize) -> *mut TraceObject,
    pub Flush: unsafe fn(*mut TraceBufferRingBuffer) -> bool,
}

pub static TraceBufferRingBuffer_VTABLE: rt::Const<(rt::VTable<TraceBufferRingBuffer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceBufferRingBuffer_vtable {
            destroy: TraceBufferRingBuffer::dtor,
            delete: |p0| unsafe {
                TraceBufferRingBuffer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AddTraceEvent: TraceBufferRingBuffer::AddTraceEvent,
            GetEventByHandle: TraceBufferRingBuffer::GetEventByHandle,
            Flush: TraceBufferRingBuffer::Flush,
        },
    },));

impl TraceBufferRingBuffer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TraceBufferRingBuffer_VTABLE.0.0.slots as *const rt::Table;
        vector_unique_ptr_TraceBufferChunk::dtor(&raw mut (*this).chunks_);
        unique_ptr_TraceWriter::dtor(&raw mut (*this).trace_writer_);
        Mutex::dtor(&raw mut (*this).mutex_);
        TraceBuffer::dtor(this as *mut TraceBuffer);
    }

    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> usize {
        (*this).max_chunks_.wrapping_mul(TraceBufferChunk::kChunkSize)
    }
}
