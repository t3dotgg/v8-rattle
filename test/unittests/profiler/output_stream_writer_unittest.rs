// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/output-stream-writer-unittest.cc

use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, OutputStream_WriteResult};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_d8da};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortingOutputStream {
    pub base: OutputStream,
    pub eos_count_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortingOutputStream_vtable {
    pub destroy: unsafe fn(*mut AbortingOutputStream),
    pub delete: unsafe fn(*mut AbortingOutputStream),
    pub EndOfStream: unsafe fn(*mut AbortingOutputStream),
    pub GetChunkSize: unsafe fn(*mut AbortingOutputStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut AbortingOutputStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk:
        unsafe fn(*mut AbortingOutputStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
}

pub static AbortingOutputStream_VTABLE: rt::Const<(rt::VTable<AbortingOutputStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AbortingOutputStream_vtable {
            destroy: AbortingOutputStream::dtor,
            delete: |p0| unsafe {
                AbortingOutputStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EndOfStream: AbortingOutputStream::EndOfStream,
            GetChunkSize: AbortingOutputStream::GetChunkSize,
            WriteAsciiChunk: AbortingOutputStream::WriteAsciiChunk,
            WriteHeapStatsChunk: |p0, p1, p2| unsafe {
                OutputStream::WriteHeapStatsChunk(p0 as *mut OutputStream, p1, p2)
            },
        },
    },));

impl AbortingOutputStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: OutputStream::new(), eos_count_: 0 };
        this.base.vptr = &raw const AbortingOutputStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OutputStream::dtor(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn EndOfStream(this: *mut Self) { (*this).eos_count_ = (*this).eos_count_.wrapping_add(1); }

    #[inline]
    pub unsafe fn GetChunkSize(this: *mut Self) -> i32 { 8 }

    #[inline]
    pub unsafe fn WriteAsciiChunk(this: *mut Self, p1: *mut i8, p2: i32) -> OutputStream_WriteResult {
        OutputStream::kAbort
    }

    #[inline]
    pub unsafe fn eos_count(this: *const Self) -> i32 { (*this).eos_count_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_vtable {
    pub destroy: unsafe fn(*mut OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test),
    pub delete: unsafe fn(*mut OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test),
    pub SetUp: unsafe fn(*mut OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test),
    pub TearDown: unsafe fn(*mut OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test),
    pub TestBody: unsafe fn(*mut OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test),
    pub Setup: unsafe fn(
        *mut OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_VTABLE: rt::Const<(
    rt::VTable<OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_vtable {
        destroy: OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test::dtor,
        delete: |p0| unsafe {
            OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut stream = AbortingOutputStream::new();
        let mut writer = OutputStreamWriter::new(&raw mut stream as *mut OutputStream);
        let _writer = rt::guard(&raw mut writer);
        OutputStreamWriter::AddString(&raw mut writer, c"abc".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OutputStreamWriter::aborted(&raw mut writer)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        34,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer.aborted()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        OutputStreamWriter::Finalize(&raw mut writer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OutputStreamWriter::aborted(&raw mut writer)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer.aborted()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stream.eos_count()".as_ptr(),
                &0,
                &AbortingOutputStream::eos_count(&raw const stream),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_test_info_() {
    *OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d8da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OutputStreamWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AbortOnFinalPartialChunkSuppressesEndOfStream".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/output-stream-writer-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_d8da::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test>,
                >(TestFactoryImpl::<
                    OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test,
                >::internal_new_78531());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OutputStreamWriterTest_AbortOnFinalPartialChunkSuppressesEndOfStream_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
