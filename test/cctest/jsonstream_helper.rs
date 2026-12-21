// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/jsonstream-helper.h

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder};
use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, WriteResult};
use crate::src::base::logging::{check_gt, unreachable};
use crate::src::base::vector::Vector;
use crate::src::utils::memcopy::mem_copy;
use crate::test_::common::collector::{Collector, MIN_CAPACITY};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSONStream {
    pub base: OutputStream,
    pub buffer: Collector<i8>,
    pub eos_signaled: i32,
    pub abort_countdown: i32,
}

rt::derives!(TestJSONStream, base: OutputStream);

impl TestJSONStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            buffer: Collector::<i8>::new(MIN_CAPACITY),
            eos_signaled: 0,
            abort_countdown: -1,
        };
        this.vptr = Ptr::new(rt::table!(TEST_JSON_STREAM_VTABLE));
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
        this.vptr = Ptr::new(rt::table!(TEST_JSON_STREAM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_JSON_STREAM_VTABLE));
        self.buffer.destroy();
        OutputStream::destroy(self);
    }

    #[inline]
    pub unsafe fn end_of_stream(&self) { self.m().eos_signaled = self.eos_signaled.wrapping_add(1); }

    #[inline]
    pub unsafe fn write_ascii_chunk(&self, buffer: Ptr<i8>, chars_written: i32) -> WriteResult {
        if self.abort_countdown > 0 {
            self.m().abort_countdown = self.abort_countdown.wrapping_sub(1);
        }
        if self.abort_countdown == 0 {
            return WriteResult::Abort;
        }
        check_gt!(chars_written, 0, c"chars_written > 0");
        let chunk = self.buffer.add_block_i32(chars_written, 0);
        mem_copy(chunk.begin().cast(), buffer.cast(), chars_written as usize);
        WriteResult::Continue
    }

    #[inline]
    pub unsafe fn write_uint32_chunk(&self, buffer: Ptr<u32>, chars_written: i32) -> WriteResult { unreachable!() }

    #[inline]
    pub unsafe fn write_to(&self, dest: Vector<i8>) { self.buffer.write_to(dest); }

    #[inline]
    pub unsafe fn eos_signaled(&self) -> i32 { self.eos_signaled }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.buffer.size() }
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
    unsafe fn destroy(this: *mut TestJSONStream) { TestJSONStream::destroy(&*this) }
}

pub static TEST_JSON_STREAM_VTABLE: rt::Const<(rt::VTable<TestJSONStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestJSONStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        end_of_stream: |p0| unsafe { (*p0).end_of_stream() },
        get_chunk_size: |p0| unsafe { Ptr::new(p0 as *mut OutputStream).get_chunk_size() },
        write_ascii_chunk: |p0, p1, p2| unsafe { (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut OutputStream).write_heap_stats_chunk(Ptr::new(p1), p2) as u32
        },
        write_uint32_chunk: |p0, p1, p2| unsafe { (*p0).write_uint32_chunk(Ptr::new(p1), p2) as u32 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: Ptr<i8>,
    pub length: usize,
}

rt::derives!(OneByteResource, base: ExternalOneByteStringResource);

impl OneByteResource {
    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn new(string: Vector<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data: string.begin(), length: 0 };
        this.vptr = Ptr::new(rt::table!(ONE_BYTE_RESOURCE_VTABLE));
        this.length = string.length() as usize;
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }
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
    type_info: ptr::null(),
    slots: OneByteResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const i8 },
        length: |p0| unsafe { (*p0).length() },
    },
},));
