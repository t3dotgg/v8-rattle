// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/streaming-decoder-unittest.cc

use crate::experimental::redline::fast::scope::New;
use crate::include::v8_isolate;
use crate::include::v8_isolate::ContextDependants;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    UniquePtrMockStreamingProcessor, UniquePtrStreamingDecoder, UniquePtrStreamingProcessor,
    UniquePtrWasmStreamingCompilationTestContextDisposeDuringValidationTest,
    UniquePtrWasmStreamingDecoderTestBadMagicTest, UniquePtrWasmStreamingDecoderTestBadVersionTest,
    UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighTest,
    UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest,
    UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest,
    UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest,
    UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowTest,
    UniquePtrWasmStreamingDecoderTestCodeSectionLengthZeroTest, UniquePtrWasmStreamingDecoderTestEmptyFunctionTest,
    UniquePtrWasmStreamingDecoderTestEmptyStreamTest, UniquePtrWasmStreamingDecoderTestIncompleteModuleHeaderTest,
    UniquePtrWasmStreamingDecoderTestInvalidSectionCodeTest, UniquePtrWasmStreamingDecoderTestMagicAndVersionTest,
    UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooHighTest,
    UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooLowTest, UniquePtrWasmStreamingDecoderTestOneEmptySectionTest,
    UniquePtrWasmStreamingDecoderTestOneFunctionTest, UniquePtrWasmStreamingDecoderTestOneSectionBTest,
    UniquePtrWasmStreamingDecoderTestOneSectionInvalidLengthTest,
    UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload1Test,
    UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload2Test, UniquePtrWasmStreamingDecoderTestOneSectionTest,
    UniquePtrWasmStreamingDecoderTestOneShortFunctionTest, UniquePtrWasmStreamingDecoderTestOneShortSectionBTest,
    UniquePtrWasmStreamingDecoderTestOneShortSectionTest, UniquePtrWasmStreamingDecoderTestTwoCodeSectionsTest,
    UniquePtrWasmStreamingDecoderTestTwoEmptySectionsTest, UniquePtrWasmStreamingDecoderTestTwoFunctionsBTest,
    UniquePtrWasmStreamingDecoderTestTwoFunctionsTest, UniquePtrWasmStreamingDecoderTestTwoLongSectionsTest,
    UniquePtrWasmStreamingDecoderTestTwoSectionsShortLongTest, UniquePtrWasmStreamingDecoderTestTwoShortSectionsTest,
    UniquePtrWasmStreamingDecoderTestUnknownSectionSandwichTest, UniquePtrWasmStreamingDecoderTestUnknownSectionTest,
    allocator, make_shared_2, make_unique, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, array_vector_const, vector_of_array_2, vector_of_with_size};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::decoder::{Decoder, NO_TRACE};
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingProcessor};
use crate::src::wasm::wasm_constants::{CODE_SECTION_CODE, SectionCode, UNKNOWN_SECTION_CODE, WASM_MAGIC, WASM_VERSION};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::WasmError;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_native_context, get_type_id_wasm_streaming_decoder_test,
};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingResult {
    pub num_sections: usize,
    pub num_functions: usize,
    pub error: bool,
    pub received_bytes: UniqueArray<u8, *const u8>,
}

impl MockStreamingResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniqueArray::<u8, *const u8>::destroy(&raw mut (*this).received_bytes); }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !(*this).error }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { num_sections: 0, num_functions: 0, error: false, received_bytes: UniqueArray::<u8, *const u8>::new() }
    }
}

impl rt::Destroy for MockStreamingResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockStreamingResult) { MockStreamingResult::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingProcessor {
    pub base: StreamingProcessor,
    pub result: *mut MockStreamingResult,
}

impl MockStreamingProcessor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StreamingProcessor::destroy(this as *mut StreamingProcessor); }

    #[inline]
    pub unsafe fn new(result: *mut MockStreamingResult) -> Self {
        let mut this = Self { base: StreamingProcessor::new(), result };
        this.base.vptr = &raw const MOCK_STREAMING_PROCESSOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn initialize_isolate_specific_info(this: *mut Self, p1: *mut Isolate) {}

    #[inline]
    pub unsafe fn process_module_header(this: *mut Self, bytes: ConstVector<u8>) -> bool {
        rt::object!(decoder = Decoder::construct_with_start(bytes.begin(), bytes.end(), 0));
        let magic_word = Decoder::consume_u32(decoder, c"wasm magic".as_ptr(), *NO_TRACE.p());
        if Decoder::failed(decoder) || magic_word != WASM_MAGIC {
            {
                rt::temp!(t, WasmError);
                WasmError::construct_with_offset_and_format(t.p(), 0, c"expected wasm magic".as_ptr(), rt::va!());
                (*(*this).result).error = WasmError::to_bool(t.live());
            }
            return false;
        }
        let magic_version = Decoder::consume_u32(decoder, c"wasm version".as_ptr(), *NO_TRACE.p());
        if Decoder::failed(decoder) || magic_version != WASM_VERSION {
            {
                rt::temp!(t, WasmError);
                WasmError::construct_with_offset_and_format(t.p(), 4, c"expected wasm version".as_ptr(), rt::va!());
                (*(*this).result).error = WasmError::to_bool(t.live());
            }
            return false;
        }
        true
    }

    /// Process all sections but the code section.
    #[inline]
    pub unsafe fn process_section(
        this: *mut Self,
        section_code: SectionCode,
        bytes: ConstVector<u8>,
        offset: u32,
    ) -> bool {
        (*(*this).result).num_sections = (*(*this).result).num_sections.wrapping_add(1);
        true
    }

    #[inline]
    pub unsafe fn process_code_section_header(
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
    pub unsafe fn process_function_body(this: *mut Self, bytes: ConstVector<u8>, offset: u32) -> bool {
        (*(*this).result).num_functions = (*(*this).result).num_functions.wrapping_add(1);
        true
    }

    #[inline]
    pub unsafe fn on_finished_chunk(this: *mut Self) {}

    /// Finish the processing of the stream.
    #[inline]
    pub unsafe fn on_finished_stream(this: *mut Self, bytes: *mut UniqueArray<u8, *const u8>, after_error: bool) {
        UniqueArray::<u8, *const u8>::assign(&raw mut (*(*this).result).received_bytes, bytes);
        (*(*this).result).error = after_error;
    }

    #[inline]
    pub unsafe fn on_abort(this: *mut Self) {}

    #[inline]
    pub unsafe fn deserialize(
        this: *mut Self,
        module_bytes: ConstVector<u8>,
        wire_bytes: *mut UniqueArray<u8, *const u8>,
        can_finish_synchronously: bool,
    ) -> bool {
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingProcessorVtable {
    pub destroy: unsafe fn(*mut MockStreamingProcessor),
    pub delete: unsafe fn(*mut MockStreamingProcessor),
    pub initialize_isolate_specific_info: unsafe fn(*mut MockStreamingProcessor, *mut Isolate),
    pub process_module_header: unsafe fn(*mut MockStreamingProcessor, ConstVector<u8>) -> bool,
    pub process_section: unsafe fn(*mut MockStreamingProcessor, SectionCode, ConstVector<u8>, u32) -> bool,
    pub process_code_section_header:
        unsafe fn(*mut MockStreamingProcessor, i32, u32, shared_ptr<WireBytesStorage>, usize, usize) -> bool,
    pub process_function_body: unsafe fn(*mut MockStreamingProcessor, ConstVector<u8>, u32) -> bool,
    pub on_finished_chunk: unsafe fn(*mut MockStreamingProcessor),
    pub on_finished_stream: unsafe fn(*mut MockStreamingProcessor, *mut UniqueArray<u8, *const u8>, bool),
    pub on_abort: unsafe fn(*mut MockStreamingProcessor),
    pub deserialize:
        unsafe fn(*mut MockStreamingProcessor, ConstVector<u8>, *mut UniqueArray<u8, *const u8>, bool) -> bool,
}

pub static MOCK_STREAMING_PROCESSOR_VTABLE: rt::Const<(rt::VTable<MockStreamingProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockStreamingProcessorVtable {
            destroy: MockStreamingProcessor::destroy,
            delete: |p0| unsafe {
                MockStreamingProcessor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            initialize_isolate_specific_info: MockStreamingProcessor::initialize_isolate_specific_info,
            process_module_header: MockStreamingProcessor::process_module_header,
            process_section: MockStreamingProcessor::process_section,
            process_code_section_header: MockStreamingProcessor::process_code_section_header,
            process_function_body: MockStreamingProcessor::process_function_body,
            on_finished_chunk: MockStreamingProcessor::on_finished_chunk,
            on_finished_stream: MockStreamingProcessor::on_finished_stream,
            on_abort: MockStreamingProcessor::on_abort,
            deserialize: MockStreamingProcessor::deserialize,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest {
    pub base: Test,
}

impl WasmStreamingDecoderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WASM_STREAMING_DECODER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn expect_verifies(
        this: *mut Self,
        data: ConstVector<u8>,
        expected_sections: usize,
        expected_functions: usize,
    ) {
        let mut split: usize = 0;
        while split <= data.size() {
            {
                rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
                rt::scoped!(
                    UniquePtrStreamingDecoder,
                    stream = StreamingDecoder::create(UniquePtrStreamingProcessor::from_unique_ptr::<
                        UniquePtrMockStreamingProcessor,
                        MockStreamingProcessor,
                    >(
                        &mut rt::scoped(make_unique::<MockStreamingProcessor>(MockStreamingProcessor::new(
                            &raw mut result
                        )))
                        .0
                    ))
                );
                StreamingDecoder::on_bytes_received(stream.arrow(), data.sub_vector(0, split));
                StreamingDecoder::on_bytes_received(stream.arrow(), data.sub_vector(split, data.size()));
                StreamingDecoder::finish(
                    stream.arrow(),
                    &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
                    false,
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(MockStreamingResult::ok(&raw const result)),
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
                                    __data: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                    __size: 55,
                                    _of: std::marker::PhantomData,
                                },
                                112,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.ok()".as_ptr(),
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
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"expected_sections".as_ptr(),
                        c"result.num_sections".as_ptr(),
                        &raw const expected_sections,
                        &raw const result.num_sections,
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
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                113,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"expected_functions".as_ptr(),
                        c"result.num_functions".as_ptr(),
                        &raw const expected_functions,
                        &raw const result.num_functions,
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
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                114,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ConstVector<u8>, UniqueArray<u8, *const u8>>(
                        &raw mut gtest_ar,
                        c"data".as_ptr(),
                        c"result.received_bytes".as_ptr(),
                        &raw const data,
                        &raw const result.received_bytes,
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
                                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                115,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            split = split.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn expect_failure(this: *mut Self, data: ConstVector<u8>) {
        let mut split: usize = 0;
        while split <= data.size() {
            {
                rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
                rt::scoped!(
                    UniquePtrStreamingDecoder,
                    stream = StreamingDecoder::create(UniquePtrStreamingProcessor::from_unique_ptr::<
                        UniquePtrMockStreamingProcessor,
                        MockStreamingProcessor,
                    >(
                        &mut rt::scoped(make_unique::<MockStreamingProcessor>(MockStreamingProcessor::new(
                            &raw mut result
                        )))
                        .0
                    ))
                );
                StreamingDecoder::on_bytes_received(stream.arrow(), data.sub_vector(0, split));
                StreamingDecoder::on_bytes_received(stream.arrow(), data.sub_vector(split, data.size()));
                StreamingDecoder::finish(
                    stream.arrow(),
                    &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
                    false,
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(MockStreamingResult::ok(&raw const result)),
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
                                    __data: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                    __size: 55,
                                    _of: std::marker::PhantomData,
                                },
                                127,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.ok()".as_ptr(),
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
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(result.error),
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
                                    __data: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                    __size: 55,
                                    _of: std::marker::PhantomData,
                                },
                                128,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.error".as_ptr(),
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
            }
            split = split.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_VTABLE: rt::Const<(rt::VTable<WasmStreamingDecoderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmStreamingDecoderTestVtable {
            destroy: WasmStreamingDecoderTest::destroy,
            delete: |p0| unsafe {
                WasmStreamingDecoderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestEmptyStreamTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestEmptyStreamTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
        rt::scoped!(
            UniquePtrStreamingDecoder,
            stream = StreamingDecoder::create(UniquePtrStreamingProcessor::from_unique_ptr::<
                UniquePtrMockStreamingProcessor,
                MockStreamingProcessor,
            >(
                &mut rt::scoped(make_unique::<MockStreamingProcessor>(MockStreamingProcessor::new(&raw mut result))).0
            ))
        );
        StreamingDecoder::finish(
            stream.arrow(),
            &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockStreamingResult::ok(&raw const result)),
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
                            __data: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.ok()".as_ptr(),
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
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestEmptyStreamTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyStream".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrWasmStreamingDecoderTestEmptyStreamTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestEmptyStreamTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestEmptyStreamTest>::new_wasm_streaming_decoder_test_empty_stream_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTestEmptyStreamTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_EMPTY_STREAM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestEmptyStreamTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestEmptyStreamTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestEmptyStreamTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestEmptyStreamTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestEmptyStreamTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestEmptyStreamTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestEmptyStreamTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_EMPTY_STREAM_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestEmptyStreamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestEmptyStreamTestVtable {
        destroy: WasmStreamingDecoderTestEmptyStreamTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestEmptyStreamTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestEmptyStreamTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestIncompleteModuleHeaderTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestIncompleteModuleHeaderTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
            rt::scoped!(
                UniquePtrStreamingDecoder,
                stream = StreamingDecoder::create(UniquePtrStreamingProcessor::from_unique_ptr::<
                    UniquePtrMockStreamingProcessor,
                    MockStreamingProcessor,
                >(
                    &mut rt::scoped(make_unique::<MockStreamingProcessor>(MockStreamingProcessor::new(
                        &raw mut result
                    )))
                    .0
                ))
            );
            StreamingDecoder::on_bytes_received(
                stream.arrow(),
                vector_of_with_size::<*const u8, ConstVector<u8>>(TEST_BODY_DATA.p() as *const u8, 1),
            );
            StreamingDecoder::finish(
                stream.arrow(),
                &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
                false,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(MockStreamingResult::ok(&raw const result)),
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
                                __data: c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            149,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.ok()".as_ptr(),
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
        }
        for length in 1..size_of::<[u8; 8]>() as u32 {
            WasmStreamingDecoderTest::expect_failure(
                this as *mut WasmStreamingDecoderTest,
                vector_of_with_size::<*const u8, ConstVector<u8>>(TEST_BODY_DATA.p() as *const u8, length as usize),
            );
        }
    }
}

pub static WASM_STREAMING_DECODER_TEST_INCOMPLETE_MODULE_HEADER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_incomplete_module_header_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_INCOMPLETE_MODULE_HEADER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestIncompleteModuleHeaderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncompleteModuleHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrWasmStreamingDecoderTestIncompleteModuleHeaderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestIncompleteModuleHeaderTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestIncompleteModuleHeaderTest>::new_wasm_streaming_decoder_test_incomplete_module_header_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_DATA: rt::Const<[u8; 8]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
]);

impl WasmStreamingDecoderTestIncompleteModuleHeaderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_INCOMPLETE_MODULE_HEADER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestIncompleteModuleHeaderTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestIncompleteModuleHeaderTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestIncompleteModuleHeaderTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestIncompleteModuleHeaderTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestIncompleteModuleHeaderTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestIncompleteModuleHeaderTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestIncompleteModuleHeaderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_INCOMPLETE_MODULE_HEADER_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestIncompleteModuleHeaderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestIncompleteModuleHeaderTestVtable {
        destroy: WasmStreamingDecoderTestIncompleteModuleHeaderTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestIncompleteModuleHeaderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestIncompleteModuleHeaderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestMagicAndVersionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestMagicAndVersionTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 8>(WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_TEST_BODY_DATA.p()),
            0,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_magic_and_version_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestMagicAndVersionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MagicAndVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrWasmStreamingDecoderTestMagicAndVersionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestMagicAndVersionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestMagicAndVersionTest>::new_wasm_streaming_decoder_test_magic_and_version_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_TEST_BODY_DATA: rt::Const<[u8; 8]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
]);

impl WasmStreamingDecoderTestMagicAndVersionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestMagicAndVersionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestMagicAndVersionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestMagicAndVersionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestMagicAndVersionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestMagicAndVersionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestMagicAndVersionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestMagicAndVersionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestMagicAndVersionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestMagicAndVersionTestVtable {
        destroy: WasmStreamingDecoderTestMagicAndVersionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestMagicAndVersionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestMagicAndVersionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestBadMagicTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestBadMagicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut x: u32 = 1;
        while x != 0 {
            {
                let data: [u8; 8] = [
                    (WASM_MAGIC ^ x) as u8,
                    ((WASM_MAGIC ^ x) >> 8) as u8,
                    ((WASM_MAGIC ^ x) >> 16) as u8,
                    ((WASM_MAGIC ^ x) >> 24) as u8,
                    WASM_VERSION as u8,
                    (WASM_VERSION >> 8) as u8,
                    (WASM_VERSION >> 16) as u8,
                    (WASM_VERSION >> 24) as u8,
                ];
                WasmStreamingDecoderTest::expect_failure(
                    this as *mut WasmStreamingDecoderTest,
                    array_vector_const::<u8, 8>(&raw const data),
                );
            }
            x <<= 1;
        }
    }
}

pub static WASM_STREAMING_DECODER_TEST_BAD_MAGIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_bad_magic_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_BAD_MAGIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestBadMagicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BadMagic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                161,
            ),
            UniquePtrWasmStreamingDecoderTestBadMagicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestBadMagicTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestBadMagicTest>::new_wasm_streaming_decoder_test_bad_magic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTestBadMagicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_BAD_MAGIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestBadMagicTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestBadMagicTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestBadMagicTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestBadMagicTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestBadMagicTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestBadMagicTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestBadMagicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_BAD_MAGIC_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestBadMagicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestBadMagicTestVtable {
        destroy: WasmStreamingDecoderTestBadMagicTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestBadMagicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestBadMagicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestBadVersionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestBadVersionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut x: u32 = 1;
        while x != 0 {
            {
                let data: [u8; 8] = [
                    WASM_MAGIC as u8,
                    (WASM_MAGIC >> 8) as u8,
                    (WASM_MAGIC >> 16) as u8,
                    (WASM_MAGIC >> 24) as u8,
                    (WASM_VERSION ^ x) as u8,
                    ((WASM_VERSION ^ x) >> 8) as u8,
                    ((WASM_VERSION ^ x) >> 16) as u8,
                    ((WASM_VERSION ^ x) >> 24) as u8,
                ];
                WasmStreamingDecoderTest::expect_failure(
                    this as *mut WasmStreamingDecoderTest,
                    array_vector_const::<u8, 8>(&raw const data),
                );
            }
            x <<= 1;
        }
    }
}

pub static WASM_STREAMING_DECODER_TEST_BAD_VERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_bad_version_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_BAD_VERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestBadVersionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BadVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrWasmStreamingDecoderTestBadVersionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestBadVersionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestBadVersionTest>::new_wasm_streaming_decoder_test_bad_version_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTestBadVersionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_BAD_VERSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestBadVersionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestBadVersionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestBadVersionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestBadVersionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestBadVersionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestBadVersionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestBadVersionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_BAD_VERSION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestBadVersionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestBadVersionTestVtable {
        destroy: WasmStreamingDecoderTestBadVersionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestBadVersionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestBadVersionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 16>(WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneSectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrWasmStreamingDecoderTestOneSectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneSectionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneSectionTest>::new_wasm_streaming_decoder_test_one_section_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_TEST_BODY_DATA: rt::Const<[u8; 16]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    1,
    6,
    0,
    0,
    0,
    0,
    0,
    0,
]);

impl WasmStreamingDecoderTestOneSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneSectionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneSectionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneSectionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneSectionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneSectionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestOneSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionTestVtable {
        destroy: WasmStreamingDecoderTestOneSectionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionBTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneSectionBTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 17>(WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_b_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneSectionBTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneSection_b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrWasmStreamingDecoderTestOneSectionBTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneSectionBTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneSectionBTest>::new_wasm_streaming_decoder_test_one_section_b_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_TEST_BODY_DATA: rt::Const<[u8; 17]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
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

impl WasmStreamingDecoderTestOneSectionBTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionBTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneSectionBTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneSectionBTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneSectionBTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneSectionBTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneSectionBTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestOneSectionBTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneSectionBTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionBTestVtable {
        destroy: WasmStreamingDecoderTestOneSectionBTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneSectionBTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneSectionBTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortSectionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneShortSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Short section means that section length + payload is less than 5 bytes,
        // which is the maximum size of the length field.
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 12>(WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_short_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneShortSectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneShortSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrWasmStreamingDecoderTestOneShortSectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneShortSectionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneShortSectionTest>::new_wasm_streaming_decoder_test_one_short_section_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Short section means that section length + payload is less than 5 bytes,
/// which is the maximum size of the length field.
pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_TEST_BODY_DATA: rt::Const<[u8; 12]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    1,
    2,
    0,
    0,
]);

impl WasmStreamingDecoderTestOneShortSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortSectionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneShortSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneShortSectionTestVtable {
        destroy: WasmStreamingDecoderTestOneShortSectionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneShortSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneShortSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortSectionBTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneShortSectionBTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 14>(WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_short_section_b_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneShortSectionBTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneShortSection_b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                222,
            ),
            UniquePtrWasmStreamingDecoderTestOneShortSectionBTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneShortSectionBTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneShortSectionBTest>::new_wasm_streaming_decoder_test_one_short_section_b_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_TEST_BODY_DATA: rt::Const<[u8; 14]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    1,
    0x82,
    0x80,
    0,
    0,
    0,
]);

impl WasmStreamingDecoderTestOneShortSectionBTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortSectionBTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionBTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionBTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionBTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionBTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionBTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestOneShortSectionBTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneShortSectionBTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneShortSectionBTestVtable {
        destroy: WasmStreamingDecoderTestOneShortSectionBTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneShortSectionBTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneShortSectionBTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneEmptySectionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneEmptySectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 10>(WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_empty_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneEmptySectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneEmptySection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                236,
            ),
            UniquePtrWasmStreamingDecoderTestOneEmptySectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneEmptySectionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneEmptySectionTest>::new_wasm_streaming_decoder_test_one_empty_section_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_TEST_BODY_DATA: rt::Const<[u8; 10]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    1,
    0,
]);

impl WasmStreamingDecoderTestOneEmptySectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneEmptySectionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneEmptySectionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneEmptySectionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneEmptySectionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneEmptySectionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneEmptySectionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestOneEmptySectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneEmptySectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneEmptySectionTestVtable {
        destroy: WasmStreamingDecoderTestOneEmptySectionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneEmptySectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneEmptySectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 15>(
                WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_not_enough_payload1_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneSectionNotEnoughPayload1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                246,
            ),
            UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test>::new_wasm_streaming_decoder_test_one_section_not_enough_payload1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_TEST_BODY_DATA: rt::Const<[u8; 15]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        1,
        6,
        0,
        0,
        0,
        0,
        0,
    ]);

impl WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionNotEnoughPayload1TestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test),
    pub setup:
        unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneSectionNotEnoughPayload1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionNotEnoughPayload1TestVtable {
        destroy: WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 11>(
                WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_not_enough_payload2_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneSectionNotEnoughPayload2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test>::new_wasm_streaming_decoder_test_one_section_not_enough_payload2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_TEST_BODY_DATA: rt::Const<[u8; 11]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        1,
        6,
        0,
    ]);

impl WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionNotEnoughPayload2TestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test),
    pub setup:
        unsafe fn(*mut WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneSectionNotEnoughPayload2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionNotEnoughPayload2TestVtable {
        destroy: WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionInvalidLengthTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneSectionInvalidLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 14>(
                WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_invalid_length_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneSectionInvalidLengthTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneSectionInvalidLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                272,
            ),
            UniquePtrWasmStreamingDecoderTestOneSectionInvalidLengthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneSectionInvalidLengthTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneSectionInvalidLengthTest>::new_wasm_streaming_decoder_test_one_section_invalid_length_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_TEST_BODY_DATA: rt::Const<[u8; 14]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        1,
        0x80,
        0x80,
        0x80,
        0x80,
        0x80,
    ]);

impl WasmStreamingDecoderTestOneSectionInvalidLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionInvalidLengthTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneSectionInvalidLengthTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneSectionInvalidLengthTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneSectionInvalidLengthTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneSectionInvalidLengthTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneSectionInvalidLengthTest),
    pub setup:
        unsafe fn(*mut WasmStreamingDecoderTestOneSectionInvalidLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneSectionInvalidLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionInvalidLengthTestVtable {
        destroy: WasmStreamingDecoderTestOneSectionInvalidLengthTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneSectionInvalidLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneSectionInvalidLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoLongSectionsTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestTwoLongSectionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 25>(WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_long_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestTwoLongSectionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoLongSections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                286,
            ),
            UniquePtrWasmStreamingDecoderTestTwoLongSectionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestTwoLongSectionsTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestTwoLongSectionsTest>::new_wasm_streaming_decoder_test_two_long_sections_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_TEST_BODY_DATA: rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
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

impl WasmStreamingDecoderTestTwoLongSectionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoLongSectionsTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestTwoLongSectionsTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestTwoLongSectionsTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestTwoLongSectionsTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestTwoLongSectionsTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestTwoLongSectionsTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestTwoLongSectionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestTwoLongSectionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestTwoLongSectionsTestVtable {
        destroy: WasmStreamingDecoderTestTwoLongSectionsTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestTwoLongSectionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestTwoLongSectionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoShortSectionsTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestTwoShortSectionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 15>(WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_short_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestTwoShortSectionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoShortSections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrWasmStreamingDecoderTestTwoShortSectionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestTwoShortSectionsTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestTwoShortSectionsTest>::new_wasm_streaming_decoder_test_two_short_sections_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_TEST_BODY_DATA: rt::Const<[u8; 15]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    1,
    1,
    0,
    2,
    2,
    0,
    0,
]);

impl WasmStreamingDecoderTestTwoShortSectionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoShortSectionsTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestTwoShortSectionsTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestTwoShortSectionsTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestTwoShortSectionsTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestTwoShortSectionsTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestTwoShortSectionsTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestTwoShortSectionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestTwoShortSectionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestTwoShortSectionsTestVtable {
        destroy: WasmStreamingDecoderTestTwoShortSectionsTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestTwoShortSectionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestTwoShortSectionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoSectionsShortLongTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestTwoSectionsShortLongTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 20>(WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_sections_short_long_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestTwoSectionsShortLongTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoSectionsShortLong".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                326,
            ),
            UniquePtrWasmStreamingDecoderTestTwoSectionsShortLongTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestTwoSectionsShortLongTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestTwoSectionsShortLongTest>::new_wasm_streaming_decoder_test_two_sections_short_long_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_TEST_BODY_DATA: rt::Const<[u8; 20]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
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

impl WasmStreamingDecoderTestTwoSectionsShortLongTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoSectionsShortLongTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestTwoSectionsShortLongTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestTwoSectionsShortLongTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestTwoSectionsShortLongTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestTwoSectionsShortLongTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestTwoSectionsShortLongTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestTwoSectionsShortLongTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestTwoSectionsShortLongTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestTwoSectionsShortLongTestVtable {
        destroy: WasmStreamingDecoderTestTwoSectionsShortLongTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestTwoSectionsShortLongTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestTwoSectionsShortLongTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoEmptySectionsTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestTwoEmptySectionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 12>(WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_empty_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestTwoEmptySectionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoEmptySections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                346,
            ),
            UniquePtrWasmStreamingDecoderTestTwoEmptySectionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestTwoEmptySectionsTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestTwoEmptySectionsTest>::new_wasm_streaming_decoder_test_two_empty_sections_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_TEST_BODY_DATA: rt::Const<[u8; 12]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    1,
    0,
    2,
    0,
]);

impl WasmStreamingDecoderTestTwoEmptySectionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoEmptySectionsTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestTwoEmptySectionsTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestTwoEmptySectionsTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestTwoEmptySectionsTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestTwoEmptySectionsTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestTwoEmptySectionsTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestTwoEmptySectionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestTwoEmptySectionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestTwoEmptySectionsTestVtable {
        destroy: WasmStreamingDecoderTestTwoEmptySectionsTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestTwoEmptySectionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestTwoEmptySectionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneFunctionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 18>(WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_TEST_BODY_DATA.p()),
            0,
            1,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_function_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                358,
            ),
            UniquePtrWasmStreamingDecoderTestOneFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneFunctionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneFunctionTest>::new_wasm_streaming_decoder_test_one_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_TEST_BODY_DATA: rt::Const<[u8; 18]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestOneFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneFunctionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneFunctionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneFunctionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneFunctionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneFunctionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneFunctionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestOneFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneFunctionTestVtable {
        destroy: WasmStreamingDecoderTestOneFunctionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortFunctionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestOneShortFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 13>(WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_TEST_BODY_DATA.p()),
            0,
            1,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_short_function_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestOneShortFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneShortFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                376,
            ),
            UniquePtrWasmStreamingDecoderTestOneShortFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestOneShortFunctionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestOneShortFunctionTest>::new_wasm_streaming_decoder_test_one_short_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_TEST_BODY_DATA: rt::Const<[u8; 13]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
    3,
    1,
    1,
    0,
]);

impl WasmStreamingDecoderTestOneShortFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortFunctionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestOneShortFunctionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestOneShortFunctionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestOneShortFunctionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestOneShortFunctionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestOneShortFunctionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestOneShortFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestOneShortFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestOneShortFunctionTestVtable {
        destroy: WasmStreamingDecoderTestOneShortFunctionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestOneShortFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestOneShortFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestEmptyFunctionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestEmptyFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 12>(WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_TEST_BODY_DATA.p()),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_empty_function_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestEmptyFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrWasmStreamingDecoderTestEmptyFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestEmptyFunctionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestEmptyFunctionTest>::new_wasm_streaming_decoder_test_empty_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_TEST_BODY_DATA: rt::Const<[u8; 12]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
    2,
    1,
    0,
]);

impl WasmStreamingDecoderTestEmptyFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestEmptyFunctionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestEmptyFunctionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestEmptyFunctionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestEmptyFunctionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestEmptyFunctionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestEmptyFunctionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestEmptyFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestEmptyFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestEmptyFunctionTestVtable {
        destroy: WasmStreamingDecoderTestEmptyFunctionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestEmptyFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestEmptyFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoFunctionsTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestTwoFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 26>(WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_TEST_BODY_DATA.p()),
            0,
            2,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_functions_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestTwoFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                401,
            ),
            UniquePtrWasmStreamingDecoderTestTwoFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestTwoFunctionsTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestTwoFunctionsTest>::new_wasm_streaming_decoder_test_two_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_TEST_BODY_DATA: rt::Const<[u8; 26]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestTwoFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoFunctionsTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestTwoFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestTwoFunctionsTestVtable {
        destroy: WasmStreamingDecoderTestTwoFunctionsTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestTwoFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestTwoFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoFunctionsBTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestTwoFunctionsBTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 21>(WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_TEST_BODY_DATA.p()),
            0,
            2,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_functions_b_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestTwoFunctionsBTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoFunctions_b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                427,
            ),
            UniquePtrWasmStreamingDecoderTestTwoFunctionsBTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestTwoFunctionsBTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestTwoFunctionsBTest>::new_wasm_streaming_decoder_test_two_functions_b_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_TEST_BODY_DATA: rt::Const<[u8; 21]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestTwoFunctionsBTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoFunctionsBTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsBTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsBTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsBTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsBTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsBTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestTwoFunctionsBTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestTwoFunctionsBTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestTwoFunctionsBTestVtable {
        destroy: WasmStreamingDecoderTestTwoFunctionsBTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestTwoFunctionsBTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestTwoFunctionsBTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthZeroTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestCodeSectionLengthZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 10>(WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_TEST_BODY_DATA.p()),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_zero_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestCodeSectionLengthZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeSectionLengthZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                448,
            ),
            UniquePtrWasmStreamingDecoderTestCodeSectionLengthZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestCodeSectionLengthZeroTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestCodeSectionLengthZeroTest>::new_wasm_streaming_decoder_test_code_section_length_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_TEST_BODY_DATA: rt::Const<[u8; 10]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        CODE_SECTION_CODE as u8,
        0,
    ]);

impl WasmStreamingDecoderTestCodeSectionLengthZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthZeroTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthZeroTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthZeroTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthZeroTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthZeroTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthZeroTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestCodeSectionLengthZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthZeroTestVtable {
        destroy: WasmStreamingDecoderTestCodeSectionLengthZeroTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestCodeSectionLengthZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestCodeSectionLengthZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooHighTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestCodeSectionLengthTooHighTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 21>(
                WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_high_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeSectionLengthTooHigh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                458,
            ),
            UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestCodeSectionLengthTooHighTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestCodeSectionLengthTooHighTest>::new_wasm_streaming_decoder_test_code_section_length_too_high_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_TEST_BODY_DATA: rt::Const<[u8; 21]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestCodeSectionLengthTooHighTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooHighTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighTest),
    pub setup:
        unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestCodeSectionLengthTooHighTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooHighTestVtable {
        destroy: WasmStreamingDecoderTestCodeSectionLengthTooHighTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestCodeSectionLengthTooHighTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestCodeSectionLengthTooHighTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 11>(
                WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_high_zero_functions_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeSectionLengthTooHighZeroFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                479,
            ),
            UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest>::new_wasm_streaming_decoder_test_code_section_length_too_high_zero_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_TEST_BODY_DATA: rt::Const<
    [u8; 11],
> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
    0xD,
    0,
]);

impl WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest),
    pub setup: unsafe fn(
        *mut WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTestVtable {
        destroy: WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestCodeSectionLengthTooLowTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 21>(
                WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_low_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeSectionLengthTooLow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestCodeSectionLengthTooLowTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestCodeSectionLengthTooLowTest>::new_wasm_streaming_decoder_test_code_section_length_too_low_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_TEST_BODY_DATA: rt::Const<[u8; 21]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestCodeSectionLengthTooLowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowTest),
    pub setup:
        unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestCodeSectionLengthTooLowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooLowTestVtable {
        destroy: WasmStreamingDecoderTestCodeSectionLengthTooLowTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestCodeSectionLengthTooLowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestCodeSectionLengthTooLowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 23>(
                WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_num_functions_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeSectionLengthTooLowEndsInNumFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                511,
            ),
            UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest>::new_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_num_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_TEST_BODY_DATA:
    rt::Const<[u8; 23]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest),
    pub setup: unsafe fn(
        *mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTestVtable {
        destroy: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 25>(
                WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_function_length_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeSectionLengthTooLowEndsInFunctionLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                534,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                534,
            ),
            UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest>::new_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_function_length_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_TEST_BODY_DATA:
    rt::Const<[u8; 25]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest),
    pub setup: unsafe fn(
        *mut WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTestVtable {
        destroy: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestNumberOfFunctionsTooHighTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestNumberOfFunctionsTooHighTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 21>(
                WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_number_of_functions_too_high_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooHighTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberOfFunctionsTooHigh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                559,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                559,
            ),
            UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooHighTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestNumberOfFunctionsTooHighTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestNumberOfFunctionsTooHighTest>::new_wasm_streaming_decoder_test_number_of_functions_too_high_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_TEST_BODY_DATA: rt::Const<[u8; 21]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestNumberOfFunctionsTooHighTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestNumberOfFunctionsTooHighTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooHighTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooHighTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooHighTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooHighTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooHighTest),
    pub setup:
        unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooHighTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestNumberOfFunctionsTooHighTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestNumberOfFunctionsTooHighTestVtable {
        destroy: WasmStreamingDecoderTestNumberOfFunctionsTooHighTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestNumberOfFunctionsTooHighTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestNumberOfFunctionsTooHighTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestNumberOfFunctionsTooLowTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestNumberOfFunctionsTooLowTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 18>(
                WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_TEST_BODY_DATA.p(),
            ),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_number_of_functions_too_low_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooLowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberOfFunctionsTooLow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                580,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                580,
            ),
            UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooLowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestNumberOfFunctionsTooLowTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestNumberOfFunctionsTooLowTest>::new_wasm_streaming_decoder_test_number_of_functions_too_low_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_TEST_BODY_DATA: rt::Const<[u8; 18]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        CODE_SECTION_CODE as u8,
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

impl WasmStreamingDecoderTestNumberOfFunctionsTooLowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestNumberOfFunctionsTooLowTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooLowTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooLowTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooLowTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooLowTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooLowTest),
    pub setup:
        unsafe fn(*mut WasmStreamingDecoderTestNumberOfFunctionsTooLowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestNumberOfFunctionsTooLowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestNumberOfFunctionsTooLowTestVtable {
        destroy: WasmStreamingDecoderTestNumberOfFunctionsTooLowTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestNumberOfFunctionsTooLowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestNumberOfFunctionsTooLowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoCodeSectionsTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestTwoCodeSectionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 18>(WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_TEST_BODY_DATA.p()),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_code_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestTwoCodeSectionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoCodeSections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrWasmStreamingDecoderTestTwoCodeSectionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestTwoCodeSectionsTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestTwoCodeSectionsTest>::new_wasm_streaming_decoder_test_two_code_sections_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_TEST_BODY_DATA: rt::Const<[u8; 18]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
    3,
    1,
    1,
    0,
    CODE_SECTION_CODE as u8,
    3,
    1,
    1,
    0,
]);

impl WasmStreamingDecoderTestTwoCodeSectionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoCodeSectionsTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestTwoCodeSectionsTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestTwoCodeSectionsTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestTwoCodeSectionsTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestTwoCodeSectionsTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestTwoCodeSectionsTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestTwoCodeSectionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestTwoCodeSectionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestTwoCodeSectionsTestVtable {
        destroy: WasmStreamingDecoderTestTwoCodeSectionsTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestTwoCodeSectionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestTwoCodeSectionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestUnknownSectionTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestUnknownSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_verifies(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 18>(WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            1,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_unknown_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestUnknownSectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnknownSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                616,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                616,
            ),
            UniquePtrWasmStreamingDecoderTestUnknownSectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestUnknownSectionTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestUnknownSectionTest>::new_wasm_streaming_decoder_test_unknown_section_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_TEST_BODY_DATA: rt::Const<[u8; 18]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    CODE_SECTION_CODE as u8,
    3,
    1,
    1,
    0,
    UNKNOWN_SECTION_CODE as u8,
    3,
    1,
    1,
    0,
]);

impl WasmStreamingDecoderTestUnknownSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestUnknownSectionTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestUnknownSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestUnknownSectionTestVtable {
        destroy: WasmStreamingDecoderTestUnknownSectionTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestUnknownSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestUnknownSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestUnknownSectionSandwichTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestUnknownSectionSandwichTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 23>(WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_TEST_BODY_DATA.p()),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_unknown_section_sandwich_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestUnknownSectionSandwichTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnknownSectionSandwich".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                634,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                634,
            ),
            UniquePtrWasmStreamingDecoderTestUnknownSectionSandwichTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestUnknownSectionSandwichTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestUnknownSectionSandwichTest>::new_wasm_streaming_decoder_test_unknown_section_sandwich_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_TEST_BODY_DATA: rt::Const<[u8; 23]> =
    rt::Const::new([
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        CODE_SECTION_CODE as u8,
        3,
        1,
        1,
        0,
        UNKNOWN_SECTION_CODE as u8,
        3,
        1,
        1,
        0,
        CODE_SECTION_CODE as u8,
        3,
        1,
        1,
        0,
    ]);

impl WasmStreamingDecoderTestUnknownSectionSandwichTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestUnknownSectionSandwichTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionSandwichTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionSandwichTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionSandwichTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionSandwichTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionSandwichTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestUnknownSectionSandwichTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestUnknownSectionSandwichTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestUnknownSectionSandwichTestVtable {
        destroy: WasmStreamingDecoderTestUnknownSectionSandwichTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestUnknownSectionSandwichTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestUnknownSectionSandwichTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestInvalidSectionCodeTest {
    pub base: WasmStreamingDecoderTest,
}

impl WasmStreamingDecoderTestInvalidSectionCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let invalid_section_code: u8 = 61;
        let data: [u8; 10] = [
            WASM_MAGIC as u8,
            (WASM_MAGIC >> 8) as u8,
            (WASM_MAGIC >> 16) as u8,
            (WASM_MAGIC >> 24) as u8,
            WASM_VERSION as u8,
            (WASM_VERSION >> 8) as u8,
            (WASM_VERSION >> 16) as u8,
            (WASM_VERSION >> 24) as u8,
            invalid_section_code,
            0,
        ];
        WasmStreamingDecoderTest::expect_failure(
            this as *mut WasmStreamingDecoderTest,
            array_vector_const::<u8, 10>(&raw const data),
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_INVALID_SECTION_CODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_invalid_section_code_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_INVALID_SECTION_CODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingDecoderTestInvalidSectionCodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStreamingDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidSectionCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_streaming_decoder_test(),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                657,
            ),
            UniquePtrWasmStreamingDecoderTestInvalidSectionCodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingDecoderTestInvalidSectionCodeTest>>(TestFactoryImplVtable::<WasmStreamingDecoderTestInvalidSectionCodeTest>::new_wasm_streaming_decoder_test_invalid_section_code_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStreamingDecoderTestInvalidSectionCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmStreamingDecoderTest::construct(this as *mut WasmStreamingDecoderTest);
        (*this).base.base.vptr =
            &raw const WASM_STREAMING_DECODER_TEST_INVALID_SECTION_CODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmStreamingDecoderTest::destroy(this as *mut WasmStreamingDecoderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestInvalidSectionCodeTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingDecoderTestInvalidSectionCodeTest),
    pub delete: unsafe fn(*mut WasmStreamingDecoderTestInvalidSectionCodeTest),
    pub set_up: unsafe fn(*mut WasmStreamingDecoderTestInvalidSectionCodeTest),
    pub tear_down: unsafe fn(*mut WasmStreamingDecoderTestInvalidSectionCodeTest),
    pub test_body: unsafe fn(*mut WasmStreamingDecoderTestInvalidSectionCodeTest),
    pub setup: unsafe fn(*mut WasmStreamingDecoderTestInvalidSectionCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_DECODER_TEST_INVALID_SECTION_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingDecoderTestInvalidSectionCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingDecoderTestInvalidSectionCodeTestVtable {
        destroy: WasmStreamingDecoderTestInvalidSectionCodeTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingDecoderTestInvalidSectionCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingDecoderTestInvalidSectionCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyResolver {
    pub base: CompilationResultResolver,
}

impl EmptyResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompilationResultResolver::new() };
        this.base.vptr = &raw const EMPTY_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

impl New for EmptyResolver {
    #[inline(always)]
    unsafe fn new() -> Self { EmptyResolver::new() }
}

impl EmptyResolver {
    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {}

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut EmptyResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut EmptyResolver, usize),
    pub destroy: unsafe fn(*mut EmptyResolver),
    pub delete: unsafe fn(*mut EmptyResolver),
}

pub static EMPTY_RESOLVER_VTABLE: rt::Const<(rt::VTable<EmptyResolverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmptyResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { EmptyResolver::on_compilation_succeeded(p0, rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { EmptyResolver::on_compilation_failed(p0, rt::same_bytes(p1)) },
        destroy: EmptyResolver::destroy,
        delete: |p0| unsafe {
            EmptyResolver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingCompilationTestContextDisposeDuringValidationTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl WasmStreamingCompilationTestContextDisposeDuringValidationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            lazy_compilation = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, true)
        );
        rt::scoped!(shared_ptr<EmptyResolver>, resolver = make_shared_2::<EmptyResolver>());
        let features = WasmEnabledFeatures::from_isolate(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        ));
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            stream = {
                rt::temp!(t, CompileTimeImports);
                WasmEngine::start_streaming_compilation(
                    get_wasm_engine(),
                    features,
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    c"WebAssembly.compileStreaming()".as_ptr(),
                    <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<EmptyResolver>(resolver),
                )
            }
        );
        StreamingDecoder::initialize_isolate_specific_info(
            stream.arrow(),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        StreamingDecoder::on_bytes_received(
            stream.arrow(),
            vector_of_array_2::<u8, 24>(
                WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_BODY_DATA.p(),
            ),
        );
        // Dispose context. This triggered crbug.com/523030583 before the fix.
        v8_isolate::Isolate::context_disposed_notification_context_dependants(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            ContextDependants::NoDependants,
        );
    }
}

pub static WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_compilation_test_context_dispose_during_validation_test_test_info() {
    *WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStreamingCompilationTestContextDisposeDuringValidationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmStreamingCompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ContextDisposeDuringValidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc".as_ptr(),
                671,
            ),
            UniquePtrWasmStreamingCompilationTestContextDisposeDuringValidationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStreamingCompilationTestContextDisposeDuringValidationTest>>(TestFactoryImplVtable::<WasmStreamingCompilationTestContextDisposeDuringValidationTest>::new_wasm_streaming_compilation_test_context_dispose_during_validation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_BODY_DATA: rt::Const<[u8; 24]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 0x0a, 4, 1, 2, 0, 0x0b]);

impl WasmStreamingCompilationTestContextDisposeDuringValidationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingCompilationTestContextDisposeDuringValidationTestVtable {
    pub destroy: unsafe fn(*mut WasmStreamingCompilationTestContextDisposeDuringValidationTest),
    pub delete: unsafe fn(*mut WasmStreamingCompilationTestContextDisposeDuringValidationTest),
    pub set_up: unsafe fn(*mut WasmStreamingCompilationTestContextDisposeDuringValidationTest),
    pub tear_down: unsafe fn(*mut WasmStreamingCompilationTestContextDisposeDuringValidationTest),
    pub test_body: unsafe fn(*mut WasmStreamingCompilationTestContextDisposeDuringValidationTest),
    pub setup: unsafe fn(
        *mut WasmStreamingCompilationTestContextDisposeDuringValidationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStreamingCompilationTestContextDisposeDuringValidationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreamingCompilationTestContextDisposeDuringValidationTestVtable {
        destroy: WasmStreamingCompilationTestContextDisposeDuringValidationTest::destroy,
        delete: |p0| unsafe {
            WasmStreamingCompilationTestContextDisposeDuringValidationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStreamingCompilationTestContextDisposeDuringValidationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
