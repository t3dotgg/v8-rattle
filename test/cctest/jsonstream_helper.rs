// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/jsonstream-helper.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, OutputStream_WriteResult};
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal};
use crate::src::base::vector::base_Vector_02473;
use crate::src::utils::memcopy::MemCopy;
use crate::test_::common::collector::{Collector, kMinCapacity};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSONStream {
    pub base: OutputStream,
    pub buffer_: Collector<i8>,
    pub eos_signaled_: i32,
    pub abort_countdown_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSONStream_vtable {
    pub destroy: unsafe fn(*mut TestJSONStream),
    pub delete: unsafe fn(*mut TestJSONStream),
    pub EndOfStream: unsafe fn(*mut TestJSONStream),
    pub GetChunkSize: unsafe fn(*mut TestJSONStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut TestJSONStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk: unsafe fn(*mut TestJSONStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
    pub WriteUint32Chunk: unsafe fn(*mut TestJSONStream, *mut u32, i32) -> OutputStream_WriteResult,
}

impl rt::Destroy for TestJSONStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestJSONStream) { TestJSONStream::dtor(this) }
}

pub static TestJSONStream_VTABLE: rt::Const<(rt::VTable<TestJSONStream_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSONStream_vtable {
        destroy: TestJSONStream::dtor,
        delete: |p0| unsafe {
            TestJSONStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        EndOfStream: TestJSONStream::EndOfStream,
        GetChunkSize: |p0| unsafe { OutputStream::GetChunkSize(p0 as *mut OutputStream) },
        WriteAsciiChunk: TestJSONStream::WriteAsciiChunk,
        WriteHeapStatsChunk: |p0, p1, p2| unsafe { OutputStream::WriteHeapStatsChunk(p0 as *mut OutputStream, p1, p2) },
        WriteUint32Chunk: TestJSONStream::WriteUint32Chunk,
    },
},));

impl TestJSONStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            buffer_: Collector::<i8>::internal_new_i32_d1d3e(kMinCapacity),
            eos_signaled_: 0,
            abort_countdown_: -1,
        };
        this.base.vptr = &raw const TestJSONStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_i32(abort_countdown: i32) -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            buffer_: Collector::<i8>::internal_new_i32_d1d3e(kMinCapacity),
            eos_signaled_: 0,
            abort_countdown_: abort_countdown,
        };
        this.base.vptr = &raw const TestJSONStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestJSONStream_VTABLE.0.0.slots as *const rt::Table;
        Collector::<i8>::internal_dtor_54dc9(&raw mut (*this).buffer_);
        OutputStream::dtor(this as *mut OutputStream);
    }

    #[inline]
    pub unsafe fn EndOfStream(this: *mut Self) { (*this).eos_signaled_ = (*this).eos_signaled_.wrapping_add(1); }

    #[inline]
    pub unsafe fn WriteAsciiChunk(this: *mut Self, buffer: *mut i8, chars_written: i32) -> OutputStream_WriteResult {
        if (*this).abort_countdown_ > 0 {
            (*this).abort_countdown_ = (*this).abort_countdown_.wrapping_sub(1);
        }
        if (*this).abort_countdown_ == 0 {
            return OutputStream::kAbort;
        }
        let _cmp = CmpGTImpl_i32_i32(chars_written, 0);
        rt::check!(_cmp, V8_Fatal, c"chars_written > 0");
        let chunk = Collector::<i8>::AddBlock_i32(&raw mut (*this).buffer_, chars_written, 0);
        MemCopy(chunk.begin() as *mut rt::c_void, buffer as *const rt::c_void, chars_written as usize);
        OutputStream::kContinue
    }

    #[inline]
    pub unsafe fn WriteUint32Chunk(this: *mut Self, buffer: *mut u32, chars_written: i32) -> OutputStream_WriteResult {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn WriteTo(this: *mut Self, dest: base_Vector_02473<i8>) {
        Collector::<i8>::WriteTo(&raw mut (*this).buffer_, dest);
    }

    #[inline]
    pub unsafe fn eos_signaled(this: *mut Self) -> i32 { (*this).eos_signaled_ }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { Collector::<i8>::size(&raw mut (*this).buffer_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: *const i8,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource_vtable {
    pub destroy: unsafe fn(*mut OneByteResource),
    pub delete: unsafe fn(*mut OneByteResource),
    pub IsCacheable: unsafe fn(*const OneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut OneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OneByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const OneByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut OneByteResource),
    pub Lock: unsafe fn(*const OneByteResource),
    pub Unlock: unsafe fn(*const OneByteResource),
    pub data: unsafe fn(*const OneByteResource) -> *const i8,
    pub length: unsafe fn(*const OneByteResource) -> usize,
}

pub static OneByteResource_VTABLE: rt::Const<(rt::VTable<OneByteResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OneByteResource_vtable {
        destroy: OneByteResource::dtor,
        delete: |p0| unsafe {
            OneByteResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: OneByteResource::data,
        length: OneByteResource::length,
    },
},));

impl OneByteResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(string: base_Vector_02473<i8>) -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new(), data_: string.begin(), length_: 0 };
        this.base.base.vptr = &raw const OneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this.length_ = string.length() as usize;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}
