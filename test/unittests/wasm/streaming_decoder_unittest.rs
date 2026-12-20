// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/streaming-decoder-unittest.cc

use crate::include::v8_isolate::context_dependants;
use crate::include::v8_wasm::WasmStreaming_ModuleCachingInterface;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_02f6_a02f6, __Cr_unique_ptr_085a_d085a, __Cr_unique_ptr_0ef4_20ef4, __Cr_unique_ptr_1357_a1357,
    __Cr_unique_ptr_2738_e2738, __Cr_unique_ptr_6f59_56f59, __Cr_unique_ptr_b675_fb675, __Cr_unique_ptr_c067_8c067,
    __Cr_unique_ptr_cb45_0cb45, make_unique_T_712, unique_ptr_0a6d, unique_ptr_1253, unique_ptr_223c, unique_ptr_35da,
    unique_ptr_444d, unique_ptr_4ae8, unique_ptr_52db, unique_ptr_6126, unique_ptr_6594, unique_ptr_6e7e,
    unique_ptr_7f74, unique_ptr_8118, unique_ptr_889e, unique_ptr_8ef0, unique_ptr_StreamingProcessor, unique_ptr_a082,
    unique_ptr_a221, unique_ptr_b6b6, unique_ptr_bc8e, unique_ptr_cd5f, unique_ptr_cea2, unique_ptr_d06d,
    unique_ptr_da6f, unique_ptr_da81, unique_ptr_e19a, unique_ptr_e28d, unique_ptr_ef15,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    base_ArrayVector_T_243_66e3b, base_VectorOf_T_256_28c37, base_VectorOf_T_usize_249_128b5, base_Vector_d161b,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::union::JSAny;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::decoder::{Decoder, ITracer_NoTrace};
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingProcessor};
use crate::src::wasm::wasm_constants::{SectionCode, kCodeSectionCode, kUnknownSectionCode, kWasmMagic, kWasmVersion};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::WasmError;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::make_shared_EmptyResolver_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContext, GetTypeId_WasmStreamingDecoderTest,
};
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingResult {
    pub num_sections: usize,
    pub num_functions: usize,
    pub error: bool,
    pub received_bytes: UniqueArray<u8, *const u8>,
}

impl rt::Destroy for MockStreamingResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockStreamingResult) { MockStreamingResult::dtor(this) }
}

impl MockStreamingResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray::<u8, *const u8>::base_dtor_e54b7(&raw mut (*this).received_bytes);
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !(*this).error }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            num_sections: 0,
            num_functions: 0,
            error: false,
            received_bytes: UniqueArray::<u8, *const u8>::base_new_b2129(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingProcessor {
    pub base: StreamingProcessor,
    pub result_: *mut MockStreamingResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingProcessor_vtable {
    pub destroy: unsafe fn(*mut MockStreamingProcessor),
    pub delete: unsafe fn(*mut MockStreamingProcessor),
    pub InitializeIsolateSpecificInfo: unsafe fn(*mut MockStreamingProcessor, *mut Isolate),
    pub ProcessModuleHeader: unsafe fn(*mut MockStreamingProcessor, base_Vector_d161b<u8>) -> bool,
    pub ProcessSection: unsafe fn(*mut MockStreamingProcessor, SectionCode, base_Vector_d161b<u8>, u32) -> bool,
    pub ProcessCodeSectionHeader:
        unsafe fn(*mut MockStreamingProcessor, i32, u32, shared_ptr<WireBytesStorage>, usize, usize) -> bool,
    pub ProcessFunctionBody: unsafe fn(*mut MockStreamingProcessor, base_Vector_d161b<u8>, u32) -> bool,
    pub OnFinishedChunk: unsafe fn(*mut MockStreamingProcessor),
    pub OnFinishedStream: unsafe fn(*mut MockStreamingProcessor, *mut UniqueArray<u8, *const u8>, bool),
    pub OnAbort: unsafe fn(*mut MockStreamingProcessor),
    pub Deserialize:
        unsafe fn(*mut MockStreamingProcessor, base_Vector_d161b<u8>, *mut UniqueArray<u8, *const u8>, bool) -> bool,
}

pub static MockStreamingProcessor_VTABLE: rt::Const<(rt::VTable<MockStreamingProcessor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockStreamingProcessor_vtable {
            destroy: MockStreamingProcessor::dtor,
            delete: |p0| unsafe {
                MockStreamingProcessor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            InitializeIsolateSpecificInfo: MockStreamingProcessor::InitializeIsolateSpecificInfo,
            ProcessModuleHeader: MockStreamingProcessor::ProcessModuleHeader,
            ProcessSection: MockStreamingProcessor::ProcessSection,
            ProcessCodeSectionHeader: MockStreamingProcessor::ProcessCodeSectionHeader,
            ProcessFunctionBody: MockStreamingProcessor::ProcessFunctionBody,
            OnFinishedChunk: MockStreamingProcessor::OnFinishedChunk,
            OnFinishedStream: MockStreamingProcessor::OnFinishedStream,
            OnAbort: MockStreamingProcessor::OnAbort,
            Deserialize: MockStreamingProcessor::Deserialize,
        },
    },));

impl MockStreamingProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StreamingProcessor::dtor(this as *mut StreamingProcessor); }

    #[inline]
    pub unsafe fn new(result: *mut MockStreamingResult) -> Self {
        let mut this = Self { base: StreamingProcessor::new(), result_: result };
        this.base.vptr = &raw const MockStreamingProcessor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn InitializeIsolateSpecificInfo(this: *mut Self, p1: *mut Isolate) {}

    #[inline]
    pub unsafe fn ProcessModuleHeader(this: *mut Self, bytes: base_Vector_d161b<u8>) -> bool {
        rt::local!(decoder, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u32(decoder, bytes.begin(), bytes.end(), 0);
        let _decoder = rt::guard(decoder);
        let magic_word = Decoder::consume_u32(decoder, c"wasm magic".as_ptr(), *ITracer_NoTrace.p());
        if Decoder::failed(decoder) || magic_word != kWasmMagic {
            {
                rt::temp!(t_1, WasmError);
                WasmError::ctor_u32_i8_ptr(t_1.p(), 0, c"expected wasm magic".as_ptr(), rt::va!());
                (*(*this).result_).error = WasmError::to_bool(t_1.live());
            }
            return false;
        }
        let magic_version = Decoder::consume_u32(decoder, c"wasm version".as_ptr(), *ITracer_NoTrace.p());
        if Decoder::failed(decoder) || magic_version != kWasmVersion {
            {
                rt::temp!(t_2, WasmError);
                WasmError::ctor_u32_i8_ptr(t_2.p(), 4, c"expected wasm version".as_ptr(), rt::va!());
                (*(*this).result_).error = WasmError::to_bool(t_2.live());
            }
            return false;
        }
        true
    }

    /// Process all sections but the code section.
    #[inline]
    pub unsafe fn ProcessSection(
        this: *mut Self,
        section_code: SectionCode,
        bytes: base_Vector_d161b<u8>,
        offset: u32,
    ) -> bool {
        (*(*this).result_).num_sections = (*(*this).result_).num_sections.wrapping_add(1);
        true
    }

    #[inline]
    pub unsafe fn ProcessCodeSectionHeader(
        this: *mut Self,
        num_functions: i32,
        offset: u32,
        mut p3: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) -> bool {
        let _unnamed = rt::guard(&raw mut p3);
        true
    }

    /// Process a function body.
    #[inline]
    pub unsafe fn ProcessFunctionBody(this: *mut Self, bytes: base_Vector_d161b<u8>, offset: u32) -> bool {
        (*(*this).result_).num_functions = (*(*this).result_).num_functions.wrapping_add(1);
        true
    }

    #[inline]
    pub unsafe fn OnFinishedChunk(this: *mut Self) {}

    /// Finish the processing of the stream.
    #[inline]
    pub unsafe fn OnFinishedStream(this: *mut Self, bytes: *mut UniqueArray<u8, *const u8>, after_error: bool) {
        UniqueArray::<u8, *const u8>::base_op_assign_T_85_47bdb(&raw mut (*(*this).result_).received_bytes, bytes);
        (*(*this).result_).error = after_error;
    }

    #[inline]
    pub unsafe fn OnAbort(this: *mut Self) {}

    #[inline]
    pub unsafe fn Deserialize(
        this: *mut Self,
        module_bytes: base_Vector_d161b<u8>,
        wire_bytes: *mut UniqueArray<u8, *const u8>,
        can_finish_synchronously: bool,
    ) -> bool {
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_VTABLE: rt::Const<(rt::VTable<WasmStreamingDecoderTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmStreamingDecoderTest_vtable {
            destroy: WasmStreamingDecoderTest::dtor,
            delete: |p0| unsafe {
                WasmStreamingDecoderTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmStreamingDecoderTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WasmStreamingDecoderTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn ExpectVerifies(
        this: *mut Self,
        data: base_Vector_d161b<u8>,
        expected_sections: usize,
        expected_functions: usize,
    ) {
        let mut split: usize = 0;
        while split <= data.size() {
            {
                let mut result = MockStreamingResult::new();
                let _result = rt::guard(&raw mut result);
                let mut stream = StreamingDecoder::Create(unique_ptr_StreamingProcessor::__Cr_new_T_192_5224d::<
                    MockStreamingProcessor,
                >(
                    &mut rt::scoped(make_unique_T_712::<MockStreamingProcessor>(MockStreamingProcessor::new(
                        &raw mut result,
                    )))
                    .0,
                ));
                let _stream = rt::guard(&raw mut stream);
                StreamingDecoder::OnBytesReceived(stream.op_arrow(), data.SubVector(0, split));
                StreamingDecoder::OnBytesReceived(stream.op_arrow(), data.SubVector(split, data.size()));
                StreamingDecoder::Finish(
                    stream.op_arrow(),
                    &mut rt::scoped(__Cr_function_703b7::<
                        *const __policy_storage,
                        *mut WasmStreaming_ModuleCachingInterface,
                    >::__Cr_new_5da57())
                    .0,
                    false,
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(MockStreamingResult::ok(&raw const result)),
                        expected_result: true,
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
                                    __data_: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                    __size_: 55,
                                    _of: std::marker::PhantomData,
                                },
                                112,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.ok()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"expected_sections".as_ptr(),
                        c"result.num_sections".as_ptr(),
                        &raw const expected_sections,
                        &raw const result.num_sections,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                113,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"expected_functions".as_ptr(),
                        c"result.num_functions".as_ptr(),
                        &raw const expected_functions,
                        &raw const result.num_functions,
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_8, Message);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                114,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_Vector_const_u8_9ef1(
                        &raw mut gtest_ar,
                        c"data".as_ptr(),
                        c"result.received_bytes".as_ptr(),
                        &raw const data,
                        &raw const result.received_bytes,
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                115,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
            }
            split = split.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ExpectFailure(this: *mut Self, data: base_Vector_d161b<u8>) {
        let mut split: usize = 0;
        while split <= data.size() {
            {
                let mut result = MockStreamingResult::new();
                let _result = rt::guard(&raw mut result);
                let mut stream = StreamingDecoder::Create(unique_ptr_StreamingProcessor::__Cr_new_T_192_5224d::<
                    MockStreamingProcessor,
                >(
                    &mut rt::scoped(make_unique_T_712::<MockStreamingProcessor>(MockStreamingProcessor::new(
                        &raw mut result,
                    )))
                    .0,
                ));
                let _stream = rt::guard(&raw mut stream);
                StreamingDecoder::OnBytesReceived(stream.op_arrow(), data.SubVector(0, split));
                StreamingDecoder::OnBytesReceived(stream.op_arrow(), data.SubVector(split, data.size()));
                StreamingDecoder::Finish(
                    stream.op_arrow(),
                    &mut rt::scoped(__Cr_function_703b7::<
                        *const __policy_storage,
                        *mut WasmStreaming_ModuleCachingInterface,
                    >::__Cr_new_5da57())
                    .0,
                    false,
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(MockStreamingResult::ok(&raw const result)),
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
                                    __data_: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                    __size_: 55,
                                    _of: std::marker::PhantomData,
                                },
                                127,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.ok()".as_ptr(),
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
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(result.error),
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
                                    __data_: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                    __size_: 55,
                                    _of: std::marker::PhantomData,
                                },
                                128,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.error".as_ptr(),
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
            }
            split = split.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_EmptyStream_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_EmptyStream_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_EmptyStream_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_EmptyStream_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_EmptyStream_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_EmptyStream_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_EmptyStream_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_EmptyStream_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_EmptyStream_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_EmptyStream_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_EmptyStream_Test_vtable {
        destroy: WasmStreamingDecoderTest_EmptyStream_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_EmptyStream_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_EmptyStream_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_EmptyStream_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut result = MockStreamingResult::new();
        let _result = rt::guard(&raw mut result);
        let mut stream = StreamingDecoder::Create(unique_ptr_StreamingProcessor::__Cr_new_T_192_5224d::<
            MockStreamingProcessor,
        >(
            &mut rt::scoped(make_unique_T_712::<MockStreamingProcessor>(MockStreamingProcessor::new(&raw mut result)))
                .0,
        ));
        let _stream = rt::guard(&raw mut stream);
        StreamingDecoder::Finish(stream.op_arrow(), &mut rt::scoped(__Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57()).0, false);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockStreamingResult::ok(&raw const result)),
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
                            __data_: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.ok()".as_ptr(),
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
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_EmptyStream_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_EmptyStream_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_EmptyStream_Test_test_info_() {
    *WasmStreamingDecoderTest_EmptyStream_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_c067_8c067);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"EmptyStream".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        133,
                    );
                    t_2.live()
                },
                GetTypeId_WasmStreamingDecoderTest(),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    133,
                ),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    133,
                ),
                __Cr_unique_ptr_c067_8c067::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_EmptyStream_Test>>(
                        TestFactoryImpl::<WasmStreamingDecoderTest_EmptyStream_Test>::internal_new_6353b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmStreamingDecoderTest_EmptyStream_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_IncompleteModuleHeader_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_IncompleteModuleHeader_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_IncompleteModuleHeader_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_IncompleteModuleHeader_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_IncompleteModuleHeader_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_IncompleteModuleHeader_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_IncompleteModuleHeader_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_IncompleteModuleHeader_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_IncompleteModuleHeader_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_IncompleteModuleHeader_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_IncompleteModuleHeader_Test_vtable {
        destroy: WasmStreamingDecoderTest_IncompleteModuleHeader_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_IncompleteModuleHeader_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_IncompleteModuleHeader_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_IncompleteModuleHeader_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut result = MockStreamingResult::new();
            let _result = rt::guard(&raw mut result);
            let mut stream = StreamingDecoder::Create(unique_ptr_StreamingProcessor::__Cr_new_T_192_5224d::<
                MockStreamingProcessor,
            >(
                &mut rt::scoped(make_unique_T_712::<MockStreamingProcessor>(MockStreamingProcessor::new(
                    &raw mut result,
                )))
                .0,
            ));
            let _stream = rt::guard(&raw mut stream);
            StreamingDecoder::OnBytesReceived(
                stream.op_arrow(),
                base_VectorOf_T_usize_249_128b5::<u8>(
                    WasmStreamingDecoderTest_IncompleteModuleHeader_Test_TestBody_data.p() as *const u8,
                    1,
                ),
            );
            StreamingDecoder::Finish(
                stream.op_arrow(),
                &mut rt::scoped(__Cr_function_703b7::<
                    *const __policy_storage,
                    *mut WasmStreaming_ModuleCachingInterface,
                >::__Cr_new_5da57())
                .0,
                false,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(MockStreamingResult::ok(&raw const result)),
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
                                __data_: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            149,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.ok()".as_ptr(),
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
        }
        for length in 1..size_of::<[u8; 8]>() as u32 {
            WasmStreamingDecoderTest::ExpectFailure(
                this as *mut WasmStreamingDecoderTest,
                base_VectorOf_T_usize_249_128b5::<u8>(
                    WasmStreamingDecoderTest_IncompleteModuleHeader_Test_TestBody_data.p() as *const u8,
                    length as usize,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_IncompleteModuleHeader_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_IncompleteModuleHeader_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_IncompleteModuleHeader_Test_test_info_() {
    *WasmStreamingDecoderTest_IncompleteModuleHeader_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8118);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncompleteModuleHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_8118::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_IncompleteModuleHeader_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_IncompleteModuleHeader_Test>::internal_new_4762e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_IncompleteModuleHeader_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_IncompleteModuleHeader_Test_TestBody_data: rt::Const<[u8; 8]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_MagicAndVersion_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_MagicAndVersion_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_MagicAndVersion_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_MagicAndVersion_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_MagicAndVersion_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_MagicAndVersion_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_MagicAndVersion_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_MagicAndVersion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_MagicAndVersion_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_MagicAndVersion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_MagicAndVersion_Test_vtable {
        destroy: WasmStreamingDecoderTest_MagicAndVersion_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_MagicAndVersion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_MagicAndVersion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_MagicAndVersion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 8>(WasmStreamingDecoderTest_MagicAndVersion_Test_TestBody_data.p()),
            0,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_MagicAndVersion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_MagicAndVersion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_MagicAndVersion_Test_test_info_() {
    *WasmStreamingDecoderTest_MagicAndVersion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ef0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MagicAndVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_8ef0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_MagicAndVersion_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_MagicAndVersion_Test>::internal_new_d1c1b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_MagicAndVersion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_MagicAndVersion_Test_TestBody_data: rt::Const<[u8; 8]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_BadMagic_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_BadMagic_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_BadMagic_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_BadMagic_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_BadMagic_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_BadMagic_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_BadMagic_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_BadMagic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_BadMagic_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_BadMagic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_BadMagic_Test_vtable {
        destroy: WasmStreamingDecoderTest_BadMagic_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_BadMagic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_BadMagic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_BadMagic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut x: u32 = 1;
        while x != 0 {
            {
                let data: [u8; 8] = [
                    (kWasmMagic ^ x) as u8,
                    ((kWasmMagic ^ x) >> 8) as u8,
                    ((kWasmMagic ^ x) >> 16) as u8,
                    ((kWasmMagic ^ x) >> 24) as u8,
                    kWasmVersion as u8,
                    (kWasmVersion >> 8) as u8,
                    (kWasmVersion >> 16) as u8,
                    (kWasmVersion >> 24) as u8,
                ];
                WasmStreamingDecoderTest::ExpectFailure(
                    this as *mut WasmStreamingDecoderTest,
                    base_ArrayVector_T_243_66e3b::<u8, 8>(&raw const data),
                );
            }
            x <<= 1;
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr = &raw const WasmStreamingDecoderTest_BadMagic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_BadMagic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_BadMagic_Test_test_info_() {
    *WasmStreamingDecoderTest_BadMagic_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e19a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BadMagic".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        161,
                    );
                    t_2.live()
                },
                GetTypeId_WasmStreamingDecoderTest(),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    161,
                ),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    161,
                ),
                unique_ptr_e19a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_BadMagic_Test>>(
                        TestFactoryImpl::<WasmStreamingDecoderTest_BadMagic_Test>::internal_new_429c9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmStreamingDecoderTest_BadMagic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_BadVersion_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_BadVersion_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_BadVersion_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_BadVersion_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_BadVersion_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_BadVersion_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_BadVersion_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_BadVersion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_BadVersion_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_BadVersion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_BadVersion_Test_vtable {
        destroy: WasmStreamingDecoderTest_BadVersion_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_BadVersion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_BadVersion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_BadVersion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut x: u32 = 1;
        while x != 0 {
            {
                let data: [u8; 8] = [
                    kWasmMagic as u8,
                    (kWasmMagic >> 8) as u8,
                    (kWasmMagic >> 16) as u8,
                    (kWasmMagic >> 24) as u8,
                    (kWasmVersion ^ x) as u8,
                    ((kWasmVersion ^ x) >> 8) as u8,
                    ((kWasmVersion ^ x) >> 16) as u8,
                    ((kWasmVersion ^ x) >> 24) as u8,
                ];
                WasmStreamingDecoderTest::ExpectFailure(
                    this as *mut WasmStreamingDecoderTest,
                    base_ArrayVector_T_243_66e3b::<u8, 8>(&raw const data),
                );
            }
            x <<= 1;
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_BadVersion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_BadVersion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_BadVersion_Test_test_info_() {
    *WasmStreamingDecoderTest_BadVersion_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_2738_e2738);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BadVersion".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        168,
                    );
                    t_2.live()
                },
                GetTypeId_WasmStreamingDecoderTest(),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    168,
                ),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    168,
                ),
                __Cr_unique_ptr_2738_e2738::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_BadVersion_Test>>(
                        TestFactoryImpl::<WasmStreamingDecoderTest_BadVersion_Test>::internal_new_99ca6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmStreamingDecoderTest_BadVersion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSection_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSection_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneSection_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneSection_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneSection_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneSection_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 16>(WasmStreamingDecoderTest_OneSection_Test_TestBody_data.p()),
            1,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneSection_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneSection_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneSection_Test_test_info_() {
    *WasmStreamingDecoderTest_OneSection_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bc8e);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OneSection".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        175,
                    );
                    t_2.live()
                },
                GetTypeId_WasmStreamingDecoderTest(),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    175,
                ),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    175,
                ),
                unique_ptr_bc8e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneSection_Test>>(
                        TestFactoryImpl::<WasmStreamingDecoderTest_OneSection_Test>::internal_new_9fd09(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmStreamingDecoderTest_OneSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneSection_Test_TestBody_data: rt::Const<[u8; 16]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    6,
    0,
    0,
    0,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSection_b_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSection_b_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_b_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_b_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_b_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_b_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_b_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_OneSection_b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneSection_b_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneSection_b_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneSection_b_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneSection_b_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneSection_b_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneSection_b_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneSection_b_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 17>(WasmStreamingDecoderTest_OneSection_b_Test_TestBody_data.p()),
            1,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneSection_b_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneSection_b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneSection_b_Test_test_info_() {
    *WasmStreamingDecoderTest_OneSection_b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6b6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSection_b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_b6b6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneSection_b_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_OneSection_b_Test>::internal_new_2df39(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneSection_b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneSection_b_Test_TestBody_data: rt::Const<[u8; 17]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    0x86,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneShortSection_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneShortSection_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneShortSection_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneShortSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneShortSection_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneShortSection_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneShortSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneShortSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneShortSection_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Short section means that section length + payload is less than 5 bytes,
        // which is the maximum size of the length field.
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 12>(WasmStreamingDecoderTest_OneShortSection_Test_TestBody_data.p()),
            1,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneShortSection_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneShortSection_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneShortSection_Test_test_info_() {
    *WasmStreamingDecoderTest_OneShortSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneShortSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_cd5f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneShortSection_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_OneShortSection_Test>::internal_new_a3d24(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneShortSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

/// Short section means that section length + payload is less than 5 bytes,
/// which is the maximum size of the length field.
pub static WasmStreamingDecoderTest_OneShortSection_Test_TestBody_data: rt::Const<[u8; 12]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    2,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneShortSection_b_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneShortSection_b_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_b_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_b_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_b_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_b_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_b_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_OneShortSection_b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneShortSection_b_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneShortSection_b_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneShortSection_b_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneShortSection_b_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneShortSection_b_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneShortSection_b_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneShortSection_b_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 14>(WasmStreamingDecoderTest_OneShortSection_b_Test_TestBody_data.p()),
            1,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneShortSection_b_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneShortSection_b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneShortSection_b_Test_test_info_() {
    *WasmStreamingDecoderTest_OneShortSection_b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_52db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneShortSection_b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                222,
            ),
            unique_ptr_52db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneShortSection_b_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_OneShortSection_b_Test>::internal_new_0e377(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneShortSection_b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneShortSection_b_Test_TestBody_data: rt::Const<[u8; 14]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    0x82,
    0x80,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneEmptySection_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneEmptySection_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneEmptySection_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneEmptySection_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneEmptySection_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneEmptySection_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneEmptySection_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_OneEmptySection_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneEmptySection_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneEmptySection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneEmptySection_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneEmptySection_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneEmptySection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneEmptySection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneEmptySection_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 10>(WasmStreamingDecoderTest_OneEmptySection_Test_TestBody_data.p()),
            1,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneEmptySection_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneEmptySection_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneEmptySection_Test_test_info_() {
    *WasmStreamingDecoderTest_OneEmptySection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_085a_d085a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneEmptySection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                236,
            ),
            __Cr_unique_ptr_085a_d085a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneEmptySection_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_OneEmptySection_Test>::internal_new_1e398(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneEmptySection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneEmptySection_Test_TestBody_data: rt::Const<[u8; 10]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 15>(
                WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_test_info_() {
    *WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_889e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSectionNotEnoughPayload1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_889e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test>,
                >(TestFactoryImpl::<
                    WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test,
                >::internal_new_23dde());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneSectionNotEnoughPayload1_Test_TestBody_data: rt::Const<[u8; 15]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        1,
        6,
        0,
        0,
        0,
        0,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 11>(
                WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_test_info_() {
    *WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f59_56f59);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSectionNotEnoughPayload2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                261,
            ),
            __Cr_unique_ptr_6f59_56f59::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test>,
                >(TestFactoryImpl::<
                    WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test,
                >::internal_new_2b1c5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneSectionNotEnoughPayload2_Test_TestBody_data: rt::Const<[u8; 11]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        1,
        6,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSectionInvalidLength_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneSectionInvalidLength_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionInvalidLength_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionInvalidLength_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionInvalidLength_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionInvalidLength_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneSectionInvalidLength_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_OneSectionInvalidLength_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneSectionInvalidLength_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneSectionInvalidLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneSectionInvalidLength_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneSectionInvalidLength_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneSectionInvalidLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneSectionInvalidLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneSectionInvalidLength_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 14>(
                WasmStreamingDecoderTest_OneSectionInvalidLength_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneSectionInvalidLength_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneSectionInvalidLength_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneSectionInvalidLength_Test_test_info_() {
    *WasmStreamingDecoderTest_OneSectionInvalidLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0ef4_20ef4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSectionInvalidLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    272,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                272,
            ),
            __Cr_unique_ptr_0ef4_20ef4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneSectionInvalidLength_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_OneSectionInvalidLength_Test>::internal_new_30a97(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneSectionInvalidLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneSectionInvalidLength_Test_TestBody_data: rt::Const<[u8; 14]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    0x80,
    0x80,
    0x80,
    0x80,
    0x80,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoLongSections_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoLongSections_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_TwoLongSections_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_TwoLongSections_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_TwoLongSections_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_TwoLongSections_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_TwoLongSections_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_TwoLongSections_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_TwoLongSections_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_TwoLongSections_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_TwoLongSections_Test_vtable {
        destroy: WasmStreamingDecoderTest_TwoLongSections_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_TwoLongSections_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_TwoLongSections_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_TwoLongSections_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 25>(WasmStreamingDecoderTest_TwoLongSections_Test_TestBody_data.p()),
            2,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_TwoLongSections_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_TwoLongSections_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_TwoLongSections_Test_test_info_() {
    *WasmStreamingDecoderTest_TwoLongSections_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a6d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoLongSections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    286,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                286,
            ),
            unique_ptr_0a6d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_TwoLongSections_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_TwoLongSections_Test>::internal_new_70369(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_TwoLongSections_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_TwoLongSections_Test_TestBody_data: rt::Const<[u8; 25]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    6,
    0,
    0,
    0,
    0,
    0,
    0,
    2,
    7,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoShortSections_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoShortSections_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_TwoShortSections_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_TwoShortSections_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_TwoShortSections_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_TwoShortSections_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_TwoShortSections_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_TwoShortSections_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_TwoShortSections_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_TwoShortSections_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_TwoShortSections_Test_vtable {
        destroy: WasmStreamingDecoderTest_TwoShortSections_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_TwoShortSections_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_TwoShortSections_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_TwoShortSections_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 15>(WasmStreamingDecoderTest_TwoShortSections_Test_TestBody_data.p()),
            2,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_TwoShortSections_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_TwoShortSections_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_TwoShortSections_Test_test_info_() {
    *WasmStreamingDecoderTest_TwoShortSections_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7f74);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoShortSections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                311,
            ),
            unique_ptr_7f74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_TwoShortSections_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_TwoShortSections_Test>::internal_new_61342(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_TwoShortSections_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_TwoShortSections_Test_TestBody_data: rt::Const<[u8; 15]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    1,
    0,
    2,
    2,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoSectionsShortLong_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoSectionsShortLong_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_TwoSectionsShortLong_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_TwoSectionsShortLong_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_TwoSectionsShortLong_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_TwoSectionsShortLong_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_TwoSectionsShortLong_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_TwoSectionsShortLong_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_TwoSectionsShortLong_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_TwoSectionsShortLong_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_TwoSectionsShortLong_Test_vtable {
        destroy: WasmStreamingDecoderTest_TwoSectionsShortLong_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_TwoSectionsShortLong_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_TwoSectionsShortLong_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_TwoSectionsShortLong_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 20>(
                WasmStreamingDecoderTest_TwoSectionsShortLong_Test_TestBody_data.p(),
            ),
            2,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_TwoSectionsShortLong_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_TwoSectionsShortLong_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_TwoSectionsShortLong_Test_test_info_() {
    *WasmStreamingDecoderTest_TwoSectionsShortLong_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1357_a1357);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSectionsShortLong".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                326,
            ),
            __Cr_unique_ptr_1357_a1357::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_TwoSectionsShortLong_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_TwoSectionsShortLong_Test>::internal_new_10baa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_TwoSectionsShortLong_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_TwoSectionsShortLong_Test_TestBody_data: rt::Const<[u8; 20]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    1,
    0,
    2,
    7,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoEmptySections_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoEmptySections_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_TwoEmptySections_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_TwoEmptySections_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_TwoEmptySections_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_TwoEmptySections_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_TwoEmptySections_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_TwoEmptySections_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_TwoEmptySections_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_TwoEmptySections_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_TwoEmptySections_Test_vtable {
        destroy: WasmStreamingDecoderTest_TwoEmptySections_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_TwoEmptySections_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_TwoEmptySections_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_TwoEmptySections_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 12>(WasmStreamingDecoderTest_TwoEmptySections_Test_TestBody_data.p()),
            2,
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_TwoEmptySections_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_TwoEmptySections_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_TwoEmptySections_Test_test_info_() {
    *WasmStreamingDecoderTest_TwoEmptySections_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cb45_0cb45);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoEmptySections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    346,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                346,
            ),
            __Cr_unique_ptr_cb45_0cb45::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_TwoEmptySections_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_TwoEmptySections_Test>::internal_new_78c77(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_TwoEmptySections_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_TwoEmptySections_Test_TestBody_data: rt::Const<[u8; 12]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    1,
    0,
    2,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneFunction_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneFunction_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneFunction_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneFunction_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneFunction_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneFunction_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneFunction_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_OneFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneFunction_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneFunction_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneFunction_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneFunction_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 18>(WasmStreamingDecoderTest_OneFunction_Test_TestBody_data.p()),
            0,
            1,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneFunction_Test_test_info_() {
    *WasmStreamingDecoderTest_OneFunction_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d06d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OneFunction".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        358,
                    );
                    t_2.live()
                },
                GetTypeId_WasmStreamingDecoderTest(),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    358,
                ),
                SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                    358,
                ),
                unique_ptr_d06d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneFunction_Test>>(
                        TestFactoryImpl::<WasmStreamingDecoderTest_OneFunction_Test>::internal_new_63de3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmStreamingDecoderTest_OneFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneFunction_Test_TestBody_data: rt::Const<[u8; 18]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    8,
    1,
    6,
    0,
    0,
    0,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneShortFunction_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_OneShortFunction_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_OneShortFunction_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_OneShortFunction_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_OneShortFunction_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_OneShortFunction_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_OneShortFunction_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_OneShortFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_OneShortFunction_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_OneShortFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_OneShortFunction_Test_vtable {
        destroy: WasmStreamingDecoderTest_OneShortFunction_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_OneShortFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_OneShortFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_OneShortFunction_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 13>(WasmStreamingDecoderTest_OneShortFunction_Test_TestBody_data.p()),
            0,
            1,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_OneShortFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_OneShortFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_OneShortFunction_Test_test_info_() {
    *WasmStreamingDecoderTest_OneShortFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b675_fb675);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneShortFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    376,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                376,
            ),
            __Cr_unique_ptr_b675_fb675::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_OneShortFunction_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_OneShortFunction_Test>::internal_new_d76be(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_OneShortFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_OneShortFunction_Test_TestBody_data: rt::Const<[u8; 13]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    3,
    1,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_EmptyFunction_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_EmptyFunction_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_EmptyFunction_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_EmptyFunction_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_EmptyFunction_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_EmptyFunction_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_EmptyFunction_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_EmptyFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_EmptyFunction_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_EmptyFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_EmptyFunction_Test_vtable {
        destroy: WasmStreamingDecoderTest_EmptyFunction_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_EmptyFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_EmptyFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_EmptyFunction_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 12>(WasmStreamingDecoderTest_EmptyFunction_Test_TestBody_data.p()),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_EmptyFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_EmptyFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_EmptyFunction_Test_test_info_() {
    *WasmStreamingDecoderTest_EmptyFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a221);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_a221::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_EmptyFunction_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_EmptyFunction_Test>::internal_new_01d10(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_EmptyFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_EmptyFunction_Test_TestBody_data: rt::Const<[u8; 12]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    2,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoFunctions_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_TwoFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_TwoFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_TwoFunctions_Test_vtable {
        destroy: WasmStreamingDecoderTest_TwoFunctions_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_TwoFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_TwoFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_TwoFunctions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 26>(WasmStreamingDecoderTest_TwoFunctions_Test_TestBody_data.p()),
            0,
            2,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_TwoFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_TwoFunctions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_TwoFunctions_Test_test_info_() {
    *WasmStreamingDecoderTest_TwoFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cea2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                401,
            ),
            unique_ptr_cea2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_TwoFunctions_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_TwoFunctions_Test>::internal_new_a15b2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_TwoFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_TwoFunctions_Test_TestBody_data: rt::Const<[u8; 26]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    0x10,
    2,
    6,
    0,
    0,
    0,
    0,
    0,
    0,
    7,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoFunctions_b_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoFunctions_b_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_b_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_b_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_b_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_b_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_b_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_TwoFunctions_b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_TwoFunctions_b_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_TwoFunctions_b_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_TwoFunctions_b_Test_vtable {
        destroy: WasmStreamingDecoderTest_TwoFunctions_b_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_TwoFunctions_b_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_TwoFunctions_b_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_TwoFunctions_b_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 21>(WasmStreamingDecoderTest_TwoFunctions_b_Test_TestBody_data.p()),
            0,
            2,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_TwoFunctions_b_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_TwoFunctions_b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_TwoFunctions_b_Test_test_info_() {
    *WasmStreamingDecoderTest_TwoFunctions_b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoFunctions_b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                427,
            ),
            unique_ptr_35da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_TwoFunctions_b_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_TwoFunctions_b_Test>::internal_new_85af7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_TwoFunctions_b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_TwoFunctions_b_Test_TestBody_data: rt::Const<[u8; 21]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    0xB,
    2,
    1,
    0,
    7,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthZero_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthZero_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthZero_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthZero_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthZero_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthZero_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthZero_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthZero_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_CodeSectionLengthZero_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_CodeSectionLengthZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_CodeSectionLengthZero_Test_vtable {
        destroy: WasmStreamingDecoderTest_CodeSectionLengthZero_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_CodeSectionLengthZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_CodeSectionLengthZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_CodeSectionLengthZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 10>(
                WasmStreamingDecoderTest_CodeSectionLengthZero_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_CodeSectionLengthZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthZero_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_CodeSectionLengthZero_Test_test_info_() {
    *WasmStreamingDecoderTest_CodeSectionLengthZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeSectionLengthZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    448,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                448,
            ),
            unique_ptr_ef15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_CodeSectionLengthZero_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_CodeSectionLengthZero_Test>::internal_new_fad38(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_CodeSectionLengthZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthZero_Test_TestBody_data: rt::Const<[u8; 10]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_vtable {
        destroy: WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 21>(
                WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_test_info_() {
    *WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e7e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeSectionLengthTooHigh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_6e7e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test>::internal_new_5433b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooHigh_Test_TestBody_data: rt::Const<[u8; 21]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kCodeSectionCode as u8,
        0xD,
        2,
        7,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        1,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_vtable {
        destroy: WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 11>(
                WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_test_info_() {
    *WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_02f6_a02f6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeSectionLengthTooHighZeroFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                479,
            ),
            __Cr_unique_ptr_02f6_a02f6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test>,
                >(TestFactoryImpl::<
                    WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test,
                >::internal_new_44bdc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooHighZeroFunctions_Test_TestBody_data: rt::Const<[u8; 11]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kCodeSectionCode as u8,
        0xD,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_vtable {
        destroy: WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 21>(
                WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_test_info_() {
    *WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ae8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeSectionLengthTooLow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_4ae8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test>::internal_new_4694d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLow_Test_TestBody_data: rt::Const<[u8; 21]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    9,
    2,
    7,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_vtable {
        destroy: WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 23>(
                WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_test_info_() {
    *WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e28d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeSectionLengthTooLowEndsInNumFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_e28d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test>,
                >(TestFactoryImpl::<
                    WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test,
                >::internal_new_77189());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInNumFunctions_Test_TestBody_data: rt::Const<[u8; 23]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kCodeSectionCode as u8,
        1,
        0x82,
        0x80,
        0,
        7,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        1,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_vtable {
        destroy: WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 25>(
                WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_test_info_() {
    *WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_444d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeSectionLengthTooLowEndsInFunctionLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    534,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                534,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                534,
            ),
            unique_ptr_444d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test>,
                >(TestFactoryImpl::<
                    WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test,
                >::internal_new_4a563());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_CodeSectionLengthTooLowEndsInFunctionLength_Test_TestBody_data: rt::Const<
    [u8; 25],
> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    5,
    0x82,
    0x80,
    0,
    0x87,
    0x80,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_vtable {
        destroy: WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 21>(
                WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_test_info_() {
    *WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da81);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberOfFunctionsTooHigh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    559,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                559,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                559,
            ),
            unique_ptr_da81::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test>::internal_new_fe1dd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_NumberOfFunctionsTooHigh_Test_TestBody_data: rt::Const<[u8; 21]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kCodeSectionCode as u8,
        0xB,
        4,
        7,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        1,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_vtable {
        destroy: WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 18>(
                WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_test_info_() {
    *WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberOfFunctionsTooLow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    580,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                580,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                580,
            ),
            unique_ptr_da6f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test>::internal_new_bf739(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_NumberOfFunctionsTooLow_Test_TestBody_data: rt::Const<[u8; 18]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    8,
    2,
    1,
    0,
    2,
    0,
    0,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoCodeSections_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_TwoCodeSections_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_TwoCodeSections_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_TwoCodeSections_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_TwoCodeSections_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_TwoCodeSections_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_TwoCodeSections_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_TwoCodeSections_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_TwoCodeSections_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_TwoCodeSections_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_TwoCodeSections_Test_vtable {
        destroy: WasmStreamingDecoderTest_TwoCodeSections_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_TwoCodeSections_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_TwoCodeSections_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_TwoCodeSections_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 18>(WasmStreamingDecoderTest_TwoCodeSections_Test_TestBody_data.p()),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_TwoCodeSections_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_TwoCodeSections_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_TwoCodeSections_Test_test_info_() {
    *WasmStreamingDecoderTest_TwoCodeSections_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6126);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoCodeSections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_6126::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_TwoCodeSections_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_TwoCodeSections_Test>::internal_new_ee975(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_TwoCodeSections_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_TwoCodeSections_Test_TestBody_data: rt::Const<[u8; 18]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    3,
    1,
    1,
    0,
    kCodeSectionCode as u8,
    3,
    1,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_UnknownSection_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_UnknownSection_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSection_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSection_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSection_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSection_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSection_Test),
    pub Setup: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSection_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_UnknownSection_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_UnknownSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_UnknownSection_Test_vtable {
        destroy: WasmStreamingDecoderTest_UnknownSection_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_UnknownSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_UnknownSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_UnknownSection_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectVerifies(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 18>(WasmStreamingDecoderTest_UnknownSection_Test_TestBody_data.p()),
            1,
            1,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_UnknownSection_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_UnknownSection_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_UnknownSection_Test_test_info_() {
    *WasmStreamingDecoderTest_UnknownSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a082);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnknownSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    616,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                616,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                616,
            ),
            unique_ptr_a082::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_UnknownSection_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_UnknownSection_Test>::internal_new_a581d875aa962289(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_UnknownSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_UnknownSection_Test_TestBody_data: rt::Const<[u8; 18]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    3,
    1,
    1,
    0,
    kUnknownSectionCode as u8,
    3,
    1,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_UnknownSectionSandwich_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_UnknownSectionSandwich_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSectionSandwich_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSectionSandwich_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSectionSandwich_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSectionSandwich_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_UnknownSectionSandwich_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_UnknownSectionSandwich_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_UnknownSectionSandwich_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_UnknownSectionSandwich_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_UnknownSectionSandwich_Test_vtable {
        destroy: WasmStreamingDecoderTest_UnknownSectionSandwich_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_UnknownSectionSandwich_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_UnknownSectionSandwich_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_UnknownSectionSandwich_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 23>(
                WasmStreamingDecoderTest_UnknownSectionSandwich_Test_TestBody_data.p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_UnknownSectionSandwich_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_UnknownSectionSandwich_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_UnknownSectionSandwich_Test_test_info_() {
    *WasmStreamingDecoderTest_UnknownSectionSandwich_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_223c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnknownSectionSandwich".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    634,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                634,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                634,
            ),
            unique_ptr_223c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_UnknownSectionSandwich_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_UnknownSectionSandwich_Test>::internal_new_da0f4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_UnknownSectionSandwich_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

pub static WasmStreamingDecoderTest_UnknownSectionSandwich_Test_TestBody_data: rt::Const<[u8; 23]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kCodeSectionCode as u8,
    3,
    1,
    1,
    0,
    kUnknownSectionCode as u8,
    3,
    1,
    1,
    0,
    kCodeSectionCode as u8,
    3,
    1,
    1,
    0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_InvalidSectionCode_Test {
    pub base: WasmStreamingDecoderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest_InvalidSectionCode_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest_InvalidSectionCode_Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest_InvalidSectionCode_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingDecoderTest_InvalidSectionCode_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingDecoderTest_InvalidSectionCode_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingDecoderTest_InvalidSectionCode_Test),
    pub Setup:
        unsafe fn(*mut WasmStreamingDecoderTest_InvalidSectionCode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingDecoderTest_InvalidSectionCode_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTest_InvalidSectionCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTest_InvalidSectionCode_Test_vtable {
        destroy: WasmStreamingDecoderTest_InvalidSectionCode_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingDecoderTest_InvalidSectionCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingDecoderTest_InvalidSectionCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingDecoderTest_InvalidSectionCode_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kInvalidSectionCode: u8 = 61;
        let data: [u8; 10] = [
            kWasmMagic as u8,
            (kWasmMagic >> 8) as u8,
            (kWasmMagic >> 16) as u8,
            (kWasmMagic >> 24) as u8,
            kWasmVersion as u8,
            (kWasmVersion >> 8) as u8,
            (kWasmVersion >> 16) as u8,
            (kWasmVersion >> 24) as u8,
            kInvalidSectionCode,
            0,
        ];
        WasmStreamingDecoderTest::ExpectFailure(
            this as *mut WasmStreamingDecoderTest,
            base_ArrayVector_T_243_66e3b::<u8, 10>(&raw const data),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmStreamingDecoderTest::ctor(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WasmStreamingDecoderTest_InvalidSectionCode_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStreamingDecoderTest_InvalidSectionCode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStreamingDecoderTest_InvalidSectionCode_Test_test_info_() {
    *WasmStreamingDecoderTest_InvalidSectionCode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1253);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidSectionCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    657,
                );
                t_2.live()
            },
            GetTypeId_WasmStreamingDecoderTest(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                657,
            ),
            unique_ptr_1253::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStreamingDecoderTest_InvalidSectionCode_Test>>(
                    TestFactoryImpl::<WasmStreamingDecoderTest_InvalidSectionCode_Test>::internal_new_5a57e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTest_InvalidSectionCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmStreamingDecoderTest::dtor(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut EmptyResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut EmptyResolver, usize),
    pub destroy: unsafe fn(*mut EmptyResolver),
    pub delete: unsafe fn(*mut EmptyResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyResolver {
    pub base: CompilationResultResolver,
}

pub static EmptyResolver_VTABLE: rt::Const<(rt::VTable<EmptyResolver_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmptyResolver_vtable {
        OnCompilationSucceeded: |p0, p1| unsafe { EmptyResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1)) },
        OnCompilationFailed: |p0, p1| unsafe { EmptyResolver::OnCompilationFailed(p0, rt::same_bytes(p1)) },
        destroy: EmptyResolver::dtor,
        delete: |p0| unsafe {
            EmptyResolver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl EmptyResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompilationResultResolver::new() };
        this.base.vptr = &raw const EmptyResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationResultResolver::dtor(this as *mut CompilationResultResolver); }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {}

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test),
    pub delete: unsafe fn(*mut WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test),
    pub SetUp: unsafe fn(*mut WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test),
    pub TearDown: unsafe fn(*mut WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test),
    pub TestBody: unsafe fn(*mut WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test),
    pub Setup: unsafe fn(
        *mut WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_vtable {
        destroy: WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test::dtor,
        delete: |p0| unsafe {
            WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(lazy_compilation, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            lazy_compilation,
            &raw mut (*v8_flags.p()).wasm_lazy_compilation,
            true,
        );
        let _lazy_compilation = rt::guard(lazy_compilation);
        let mut resolver = make_shared_EmptyResolver_0();
        let _resolver = rt::guard(&raw mut resolver);
        let features =
            WasmEnabledFeatures::FromIsolate(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ));
        let mut stream: shared_ptr<StreamingDecoder> = {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::StartStreamingCompilation(
                GetWasmEngine(),
                features,
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                c"WebAssembly.compileStreaming()".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::__Cr_new_T_407_d4e4d::<EmptyResolver>(resolver),
            )
        };
        let _stream = rt::guard(&raw mut stream);
        StreamingDecoder::InitializeIsolateSpecificInfo(
            stream.op_arrow(),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        StreamingDecoder::OnBytesReceived(
            stream.op_arrow(),
            base_VectorOf_T_256_28c37::<u8, 24>(
                WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_TestBody_data.p(),
            ),
        );
        // Dispose context. This triggered crbug.com/523030583 before the fix.
        crate::include::v8_isolate::Isolate::ContextDisposedNotification_ContextDependants(
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            context_dependants::kNoDependants,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_test_info_() {
    *WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6594);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStreamingCompilationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextDisposeDuringValidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    671,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                671,
            ),
            unique_ptr_6594::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test>,
                >(TestFactoryImpl::<
                    WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test,
                >::internal_new_d10b2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

pub static WasmStreamingCompilationTest_ContextDisposeDuringValidation_Test_TestBody_data: rt::Const<[u8; 24]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 0x0a, 4, 1, 2, 0, 0x0b]);
