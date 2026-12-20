// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/jsonstream-helper.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder};
use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, WriteResult};
use crate::src::base::logging::{check_gt, unreachable};
use crate::src::base::vector::Vector;
use crate::src::utils::memcopy::mem_copy;
use crate::test_::common::collector::{Collector, MIN_CAPACITY};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSONStream {
    pub base: OutputStream,
    pub buffer: Collector<i8>,
    pub eos_signaled: i32,
    pub abort_countdown: i32,
}

impl TestJSONStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            buffer: Collector::<i8>::new(MIN_CAPACITY),
            eos_signaled: 0,
            abort_countdown: -1,
        };
        this.base.vptr = &raw const TEST_JSON_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn with_abort_countdown(abort_countdown: i32) -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            buffer: Collector::<i8>::new(MIN_CAPACITY),
            eos_signaled: 0,
            abort_countdown,
        };
        this.base.vptr = &raw const TEST_JSON_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_JSON_STREAM_VTABLE.0.0.slots as *const rt::Table;
        Collector::<i8>::destroy(&raw mut (*this).buffer);
        OutputStream::destroy(this as *mut OutputStream);
    }

    #[inline]
    pub unsafe fn end_of_stream(this: *mut Self) { (*this).eos_signaled = (*this).eos_signaled.wrapping_add(1); }

    #[inline]
    pub unsafe fn write_ascii_chunk(this: *mut Self, buffer: *mut i8, chars_written: i32) -> WriteResult {
        if (*this).abort_countdown > 0 {
            (*this).abort_countdown = (*this).abort_countdown.wrapping_sub(1);
        }
        if (*this).abort_countdown == 0 {
            return WriteResult::Abort;
        }
        check_gt!(chars_written, 0, c"chars_written > 0");
        let chunk = Collector::<i8>::add_block_i32(&raw mut (*this).buffer, chars_written, 0);
        mem_copy(chunk.begin() as *mut rt::c_void, buffer as *const rt::c_void, chars_written as usize);
        WriteResult::Continue
    }

    #[inline]
    pub unsafe fn write_uint32_chunk(this: *mut Self, buffer: *mut u32, chars_written: i32) -> WriteResult {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_to(this: *mut Self, dest: Vector<i8>) {
        Collector::<i8>::write_to(&raw mut (*this).buffer, dest);
    }

    #[inline]
    pub unsafe fn eos_signaled(this: *mut Self) -> i32 { (*this).eos_signaled }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { Collector::<i8>::size(&raw mut (*this).buffer) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSONStreamVtable {
    pub destroy: unsafe fn(*mut TestJSONStream),
    pub delete: unsafe fn(*mut TestJSONStream),
    pub end_of_stream: unsafe fn(*mut TestJSONStream),
    pub get_chunk_size: unsafe fn(*mut TestJSONStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut TestJSONStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut TestJSONStream, *mut HeapStatsUpdate, i32) -> u32,
    pub write_uint32_chunk: unsafe fn(*mut TestJSONStream, *mut u32, i32) -> u32,
}

impl rt::Destroy for TestJSONStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestJSONStream) { TestJSONStream::destroy(this) }
}

pub static TEST_JSON_STREAM_VTABLE: rt::Const<(rt::VTable<TestJSONStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSONStreamVtable {
        destroy: TestJSONStream::destroy,
        delete: |p0| unsafe {
            TestJSONStream::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        end_of_stream: TestJSONStream::end_of_stream,
        get_chunk_size: |p0| unsafe { OutputStream::get_chunk_size(p0 as *mut OutputStream) },
        write_ascii_chunk: |p0, p1, p2| unsafe { TestJSONStream::write_ascii_chunk(p0, p1, p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe {
            OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
        },
        write_uint32_chunk: |p0, p1, p2| unsafe { TestJSONStream::write_uint32_chunk(p0, p1, p2) as u32 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: *const i8,
    pub length: usize,
}

impl OneByteResource {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(string: Vector<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data: string.begin(), length: 0 };
        this.base.base.vptr = &raw const ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this.length = string.length() as usize;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResourceVtable {
    pub destroy: unsafe fn(*mut OneByteResource),
    pub delete: unsafe fn(*mut OneByteResource),
    pub is_cacheable: unsafe fn(*const OneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut OneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const OneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const OneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut OneByteResource),
    pub lock: unsafe fn(*const OneByteResource),
    pub unlock: unsafe fn(*const OneByteResource),
    pub data: unsafe fn(*const OneByteResource) -> *const i8,
    pub length: unsafe fn(*const OneByteResource) -> usize,
}

pub static ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<OneByteResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OneByteResourceVtable {
        destroy: OneByteResource::destroy,
        delete: |p0| unsafe {
            OneByteResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: OneByteResource::data,
        length: OneByteResource::length,
    },
},));
