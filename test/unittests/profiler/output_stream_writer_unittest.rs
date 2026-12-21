// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/output-stream-writer-unittest.cc

use std::ptr;
use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, WriteResult};
use crate::lib::memory::{
    UniquePtrOutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortingOutputStream {
    pub base: OutputStream,
    pub eos_count: i32,
}

rt::derives!(AbortingOutputStream, base: OutputStream);

impl AbortingOutputStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: OutputStream::new(), eos_count: 0 };
        this.vptr = Ptr::new(rt::table!(ABORTING_OUTPUT_STREAM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { OutputStream::destroy(self); }

    #[inline]
    pub unsafe fn end_of_stream(&self) { self.m().eos_count = self.eos_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn get_chunk_size(&self) -> i32 { 8 }

    #[inline]
    pub unsafe fn write_ascii_chunk(&self, p1: Ptr<i8>, p2: i32) -> WriteResult { WriteResult::Abort }

    #[inline]
    pub unsafe fn eos_count(&self) -> i32 { self.eos_count }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortingOutputStreamVtable {
    pub destroy: unsafe fn(*mut AbortingOutputStream),
    pub delete: unsafe fn(*mut AbortingOutputStream),
    pub end_of_stream: unsafe fn(*mut AbortingOutputStream),
    pub get_chunk_size: unsafe fn(*mut AbortingOutputStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut AbortingOutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut AbortingOutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

pub static ABORTING_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<AbortingOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AbortingOutputStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            end_of_stream: |p0| unsafe { (*p0).end_of_stream() },
            get_chunk_size: |p0| unsafe { (*p0).get_chunk_size() },
            write_ascii_chunk: |p0, p1, p2| unsafe { (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32 },
            write_heap_stats_chunk: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut OutputStream).write_heap_stats_chunk(Ptr::new(p1), p2) as u32
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest {
    pub base: Test,
}

rt::derives!(OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest, base: Test);

impl OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest {
    pub unsafe fn test_body(&self) {
        let mut stream = AbortingOutputStream::new();
        rt::scoped!(OutputStreamWriter, writer = OutputStreamWriter::new(stream.p().cast()));
        writer.add_string(c"abc".p());
        expect_false!(
            writer.aborted(),
            c"../../test/unittests/profiler/output-stream-writer-unittest.cc",
            c"writer.aborted()",
            34
        );
        writer.finalize();
        expect_true!(
            writer.aborted(),
            c"../../test/unittests/profiler/output-stream-writer-unittest.cc",
            c"writer.aborted()",
            38
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut stream.eos_count()),
            i32,
            i32,
            c"0",
            c"stream.eos_count()",
            c"../../test/unittests/profiler/output-stream-writer-unittest.cc",
            39
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OutputStreamWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"AbortOnFinalPartialChunkSuppressesEndOfStream".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/output-stream-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 30)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/profiler/output-stream-writer-unittest.cc".p(), 30), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/output-stream-writer-unittest.cc".p(), 30), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest>(TestFactoryImpl::<OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest>::new_output_stream_writer_test_abort_on_final_partial_chunk_suppresses_end_of_stream_test())).0).release().cast())
    };
}

impl OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            OUTPUT_STREAM_WRITER_TEST_ABORT_ON_FINAL_PARTIAL_CHUNK_SUPPRESSES_END_OF_STREAM_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTestVtable {
    pub destroy: unsafe fn(*mut OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest),
    pub delete: unsafe fn(*mut OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest),
    pub set_up: unsafe fn(*mut OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest),
    pub tear_down: unsafe fn(*mut OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest),
    pub test_body: unsafe fn(*mut OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest),
    pub setup: unsafe fn(
        *mut OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OUTPUT_STREAM_WRITER_TEST_ABORT_ON_FINAL_PARTIAL_CHUNK_SUPPRESSES_END_OF_STREAM_TEST_VTABLE: rt::Const<(
    rt::VTable<OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
