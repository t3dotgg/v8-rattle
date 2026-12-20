// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/output-stream-writer-unittest.cc

use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, WriteResult};
use crate::lib::memory::{
    UniquePtrOutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortingOutputStream {
    pub base: OutputStream,
    pub eos_count: i32,
}

impl AbortingOutputStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: OutputStream::new(), eos_count: 0 };
        this.base.vptr = &raw const ABORTING_OUTPUT_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OutputStream::destroy(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn end_of_stream(this: *mut Self) { (*this).eos_count = (*this).eos_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn get_chunk_size(this: *mut Self) -> i32 { 8 }

    #[inline]
    pub unsafe fn write_ascii_chunk(this: *mut Self, p1: *mut i8, p2: i32) -> WriteResult { WriteResult::Abort }

    #[inline]
    pub unsafe fn eos_count(this: *const Self) -> i32 { (*this).eos_count }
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
        type_info: std::ptr::null(),
        slots: AbortingOutputStreamVtable {
            destroy: AbortingOutputStream::destroy,
            delete: |p0| unsafe {
                AbortingOutputStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            end_of_stream: AbortingOutputStream::end_of_stream,
            get_chunk_size: AbortingOutputStream::get_chunk_size,
            write_ascii_chunk: |p0, p1, p2| unsafe { AbortingOutputStream::write_ascii_chunk(p0, p1, p2) as u32 },
            write_heap_stats_chunk: |p0, p1, p2| unsafe {
                OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest {
    pub base: Test,
}

impl OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut stream = AbortingOutputStream::new();
        rt::scoped!(OutputStreamWriter, writer = OutputStreamWriter::new(&raw mut stream as *mut OutputStream));
        OutputStreamWriter::add_string(&raw mut writer, c"abc".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OutputStreamWriter::aborted(&raw mut writer)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        34,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer.aborted()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        OutputStreamWriter::finalize(&raw mut writer);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OutputStreamWriter::aborted(&raw mut writer)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer.aborted()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stream.eos_count()".as_ptr(),
                &0,
                &AbortingOutputStream::eos_count(&raw const stream),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OutputStreamWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AbortOnFinalPartialChunkSuppressesEndOfStream".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrOutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest>>(TestFactoryImplVtable::<OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest>::new_output_stream_writer_test_abort_on_final_partial_chunk_suppresses_end_of_stream_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OUTPUT_STREAM_WRITER_TEST_ABORT_ON_FINAL_PARTIAL_CHUNK_SUPPRESSES_END_OF_STREAM_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTestVtable {
        destroy: OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest::destroy,
        delete: |p0| unsafe {
            OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OutputStreamWriterTestAbortOnFinalPartialChunkSuppressesEndOfStreamTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
