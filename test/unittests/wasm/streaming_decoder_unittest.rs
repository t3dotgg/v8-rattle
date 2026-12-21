// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/streaming-decoder-unittest.cc

use std::ptr;
use crate::include::v8_isolate::ContextDependants;
use crate::include::v8_maybe::New;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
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
    allocator, default_delete, make_shared, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, array_vector, vector_of_2, vector_of_with_size};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::union::JSAny;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::decoder::{Decoder, NO_TRACE};
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingProcessor};
use crate::src::wasm::wasm_constants::{CODE_SECTION_CODE, SectionCode, UNKNOWN_SECTION_CODE, WASM_MAGIC, WASM_VERSION};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::WasmError;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_native_context, get_type_id_wasm_streaming_decoder_test,
};
use crate::test_::unittests::test_utils::{CountersMode, TestWithNativeContext, TestWithPlatform, WithIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingResult {
    pub num_sections: usize,
    pub num_functions: usize,
    pub error: bool,
    pub received_bytes: UniqueArray<u8>,
}

impl MockStreamingResult {
    #[inline]
    pub unsafe fn destroy(&self) { self.received_bytes.destroy(); }

    #[inline]
    pub unsafe fn ok(&self) -> bool { !self.error }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { num_sections: 0, num_functions: 0, error: false, received_bytes: UniqueArray::new() }
    }
}

impl rt::Destroy for MockStreamingResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockStreamingResult) { MockStreamingResult::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockStreamingProcessor {
    pub base: StreamingProcessor,
    pub result: Ptr<MockStreamingResult>,
}

rt::derives!(MockStreamingProcessor, base: StreamingProcessor);

impl MockStreamingProcessor {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockStreamingProcessorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { StreamingProcessor::destroy(self); }

    #[inline]
    pub unsafe fn new(result: Ptr<MockStreamingResult>) -> Self {
        let mut this = Self { base: StreamingProcessor::new(), result };
        this.vptr = Ptr::new(rt::table!(MOCK_STREAMING_PROCESSOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn initialize_isolate_specific_info(&self, p1: Ptr<Isolate>) {}

    #[inline]
    pub unsafe fn process_module_header(&self, bytes: Vector<u8>) -> bool {
        rt::scoped!(Decoder, decoder = Decoder::with_start(bytes.begin(), bytes.end(), 0));
        let magic_word = decoder.consume_u32(c"wasm magic".p(), *NO_TRACE.p());
        if decoder.failed() || magic_word != WASM_MAGIC {
            self.result.m().error =
                rt::scoped(WasmError::with_offset_and_format(0, c"expected wasm magic".p(), rt::va!())).0.to_bool();
            return false;
        }
        let magic_version = decoder.consume_u32(c"wasm version".p(), *NO_TRACE.p());
        if decoder.failed() || magic_version != WASM_VERSION {
            self.result.m().error =
                rt::scoped(WasmError::with_offset_and_format(4, c"expected wasm version".p(), rt::va!())).0.to_bool();
            return false;
        }
        true
    }

    /// Process all sections but the code section.
    #[inline]
    pub unsafe fn process_section(&self, section_code: SectionCode, bytes: Vector<u8>, offset: u32) -> bool {
        self.result.m().num_sections = self.result.num_sections.wrapping_add(1);
        true
    }

    #[inline]
    pub unsafe fn process_code_section_header(
        &self,
        num_functions: i32,
        offset: u32,
        mut p3: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) -> bool {
        let _unnamed = rt::guard(p3.p());
        true
    }

    /// Process a function body.
    #[inline]
    pub unsafe fn process_function_body(&self, bytes: Vector<u8>, offset: u32) -> bool {
        self.result.m().num_functions = self.result.num_functions.wrapping_add(1);
        true
    }

    #[inline]
    pub unsafe fn on_finished_chunk(&self) {}

    /// Finish the processing of the stream.
    #[inline]
    pub unsafe fn on_finished_stream(&self, bytes: Ptr<UniqueArray<u8>>, after_error: bool) {
        self.result.received_bytes.assign(bytes);
        self.result.m().error = after_error;
    }

    #[inline]
    pub unsafe fn on_abort(&self) {}

    #[inline]
    pub unsafe fn deserialize(
        &self,
        module_bytes: Vector<u8>,
        wire_bytes: Ptr<UniqueArray<u8>>,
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
    pub process_module_header: unsafe fn(*mut MockStreamingProcessor, Vector<u8>) -> bool,
    pub process_section: unsafe fn(*mut MockStreamingProcessor, SectionCode, Vector<u8>, u32) -> bool,
    pub process_code_section_header:
        unsafe fn(*mut MockStreamingProcessor, i32, u32, shared_ptr<WireBytesStorage>, usize, usize) -> bool,
    pub process_function_body: unsafe fn(*mut MockStreamingProcessor, Vector<u8>, u32) -> bool,
    pub on_finished_chunk: unsafe fn(*mut MockStreamingProcessor),
    pub on_finished_stream: unsafe fn(*mut MockStreamingProcessor, *mut UniqueArray<u8>, bool),
    pub on_abort: unsafe fn(*mut MockStreamingProcessor),
    pub deserialize: unsafe fn(*mut MockStreamingProcessor, Vector<u8>, *mut UniqueArray<u8>, bool) -> bool,
}

pub static MOCK_STREAMING_PROCESSOR_VTABLE: rt::Const<(rt::VTable<MockStreamingProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockStreamingProcessorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            initialize_isolate_specific_info: |p0, p1| unsafe { (*p0).initialize_isolate_specific_info(Ptr::new(p1)) },
            process_module_header: |p0, p1| unsafe { (*p0).process_module_header(p1) },
            process_section: |p0, p1, p2, p3| unsafe { (*p0).process_section(p1, p2, p3) },
            process_code_section_header: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).process_code_section_header(p1, p2, p3, p4, p5)
            },
            process_function_body: |p0, p1, p2| unsafe { (*p0).process_function_body(p1, p2) },
            on_finished_chunk: |p0| unsafe { (*p0).on_finished_chunk() },
            on_finished_stream: |p0, p1, p2| unsafe { (*p0).on_finished_stream(Ptr::new(p1), p2) },
            on_abort: |p0| unsafe { (*p0).on_abort() },
            deserialize: |p0, p1, p2, p3| unsafe { (*p0).deserialize(p1, Ptr::new(p2), p3) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTest {
    pub base: Test,
}

rt::derives!(WasmStreamingDecoderTest, base: Test);

impl WasmStreamingDecoderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn expect_verifies(&self, data: Vector<u8>, expected_sections: usize, expected_functions: usize) {
        let mut split: usize = 0;
        while split <= data.size() {
            {
                rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
                rt::scoped!(unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>>, stream = StreamingDecoder::create(unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<MockStreamingProcessor, default_delete<MockStreamingProcessor>>>(MockStreamingProcessor::new(result.p()))).0))));
                stream.on_bytes_received(data.sub_vector(0, split));
                stream.on_bytes_received(data.sub_vector(split, data.size()));
                stream.finish(
                    Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
                    false,
                );
                expect_true!(
                    result.ok(),
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc",
                    c"result.ok()",
                    112
                );
                expect_eq!(
                    expected_sections.p(),
                    result.num_sections.p(),
                    usize,
                    usize,
                    c"expected_sections",
                    c"result.num_sections",
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc",
                    113
                );
                expect_eq!(
                    expected_functions.p(),
                    result.num_functions.p(),
                    usize,
                    usize,
                    c"expected_functions",
                    c"result.num_functions",
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc",
                    114
                );
                expect_eq_2!(
                    data.p(),
                    result.received_bytes.p(),
                    Vector<u8>,
                    UniqueArray<u8>,
                    c"data",
                    c"result.received_bytes",
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc",
                    115
                );
            }
            split = split.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn expect_failure(&self, data: Vector<u8>) {
        let mut split: usize = 0;
        while split <= data.size() {
            {
                rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
                rt::scoped!(unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>>, stream = StreamingDecoder::create(unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<MockStreamingProcessor, default_delete<MockStreamingProcessor>>>(MockStreamingProcessor::new(result.p()))).0))));
                stream.on_bytes_received(data.sub_vector(0, split));
                stream.on_bytes_received(data.sub_vector(split, data.size()));
                stream.finish(
                    Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
                    false,
                );
                expect_false!(
                    result.ok(),
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc",
                    c"result.ok()",
                    127
                );
                expect_true_2!(
                    result.error,
                    c"../../test/unittests/wasm/streaming-decoder-unittest.cc",
                    c"result.error",
                    128
                );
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
        type_info: ptr::null(),
        slots: WasmStreamingDecoderTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestEmptyStreamTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestEmptyStreamTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestEmptyStreamTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
        rt::scoped!(unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>>, stream = StreamingDecoder::create(unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<MockStreamingProcessor, default_delete<MockStreamingProcessor>>>(MockStreamingProcessor::new(result.p()))).0))));
        stream.finish(
            Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
            false,
        );
        expect_false_2!(result.ok(), c"../../test/unittests/wasm/streaming-decoder-unittest.cc", c"result.ok()", 138);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyStream".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 133), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestEmptyStreamTest>(TestFactoryImpl::<WasmStreamingDecoderTestEmptyStreamTest>::new_wasm_streaming_decoder_test_empty_stream_test())).0).release().cast())
    };
}

impl WasmStreamingDecoderTestEmptyStreamTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_EMPTY_STREAM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestEmptyStreamTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestIncompleteModuleHeaderTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestIncompleteModuleHeaderTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestIncompleteModuleHeaderTest {
    pub unsafe fn test_body(&self) {
        {
            rt::scoped!(MockStreamingResult, result = MockStreamingResult::new());
            rt::scoped!(unique_ptr<StreamingDecoder, default_delete<StreamingDecoder>>, stream = StreamingDecoder::create(unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<MockStreamingProcessor, default_delete<MockStreamingProcessor>>>(MockStreamingProcessor::new(result.p()))).0))));
            stream.on_bytes_received(vector_of_with_size(TEST_BODY_DATA.p().cast(), 1));
            stream.finish(
                Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
                false,
            );
            expect_false_2!(
                result.ok(),
                c"../../test/unittests/wasm/streaming-decoder-unittest.cc",
                c"result.ok()",
                149
            );
        }
        for length in 1..rt::len(TEST_BODY_DATA.p()) as u32 {
            self.expect_failure(vector_of_with_size(TEST_BODY_DATA.p().cast(), length as usize));
        }
    }
}

pub static WASM_STREAMING_DECODER_TEST_INCOMPLETE_MODULE_HEADER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_incomplete_module_header_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_INCOMPLETE_MODULE_HEADER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncompleteModuleHeader".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 141), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestIncompleteModuleHeaderTest>(TestFactoryImpl::<WasmStreamingDecoderTestIncompleteModuleHeaderTest>::new_wasm_streaming_decoder_test_incomplete_module_header_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_INCOMPLETE_MODULE_HEADER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestIncompleteModuleHeaderTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestMagicAndVersionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestMagicAndVersionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestMagicAndVersionTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 8>(WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_TEST_BODY_DATA.p()),
            0,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_magic_and_version_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"MagicAndVersion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 156)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 156), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestMagicAndVersionTest>(TestFactoryImpl::<WasmStreamingDecoderTestMagicAndVersionTest>::new_wasm_streaming_decoder_test_magic_and_version_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_MAGIC_AND_VERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestMagicAndVersionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestBadMagicTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestBadMagicTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestBadMagicTest {
    pub unsafe fn test_body(&self) {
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
                self.expect_failure(array_vector(data.p()));
            }
            x <<= 1;
        }
    }
}

pub static WASM_STREAMING_DECODER_TEST_BAD_MAGIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_bad_magic_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_BAD_MAGIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"BadMagic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 161), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestBadMagicTest>(TestFactoryImpl::<WasmStreamingDecoderTestBadMagicTest>::new_wasm_streaming_decoder_test_bad_magic_test())).0).release().cast())
    };
}

impl WasmStreamingDecoderTestBadMagicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_BAD_MAGIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestBadMagicTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestBadVersionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestBadVersionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestBadVersionTest {
    pub unsafe fn test_body(&self) {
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
                self.expect_failure(array_vector(data.p()));
            }
            x <<= 1;
        }
    }
}

pub static WASM_STREAMING_DECODER_TEST_BAD_VERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_bad_version_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_BAD_VERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"BadVersion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 168), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestBadVersionTest>(TestFactoryImpl::<WasmStreamingDecoderTestBadVersionTest>::new_wasm_streaming_decoder_test_bad_version_test())).0).release().cast())
    };
}

impl WasmStreamingDecoderTestBadVersionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_BAD_VERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestBadVersionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneSectionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneSectionTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 16>(WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 175), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneSectionTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneSectionTest>::new_wasm_streaming_decoder_test_one_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionBTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneSectionBTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneSectionBTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 17>(WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_b_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSection_b".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 191), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneSectionBTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneSectionBTest>::new_wasm_streaming_decoder_test_one_section_b_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SECTION_B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionBTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortSectionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneShortSectionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneShortSectionTest {
    pub unsafe fn test_body(&self) {
        // Short section means that section length + payload is less than 5 bytes,
        // which is the maximum size of the length field.
        self.expect_verifies(
            array_vector::<_, 12>(WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_short_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneShortSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 208), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 208), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneShortSectionTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneShortSectionTest>::new_wasm_streaming_decoder_test_one_short_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneShortSectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortSectionBTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneShortSectionBTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneShortSectionBTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 14>(WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_short_section_b_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneShortSection_b".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 222), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneShortSectionBTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneShortSectionBTest>::new_wasm_streaming_decoder_test_one_short_section_b_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SHORT_SECTION_B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneShortSectionBTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneEmptySectionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneEmptySectionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneEmptySectionTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 10>(WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_empty_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneEmptySection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 236)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 236), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 236), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneEmptySectionTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneEmptySectionTest>::new_wasm_streaming_decoder_test_one_empty_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_EMPTY_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneEmptySectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 15>(
            WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_not_enough_payload1_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSectionNotEnoughPayload1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 246)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 246), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload1Test>(TestFactoryImpl::<WasmStreamingDecoderTestOneSectionNotEnoughPayload1Test>::new_wasm_streaming_decoder_test_one_section_not_enough_payload1_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionNotEnoughPayload1TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 11>(
            WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_not_enough_payload2_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSectionNotEnoughPayload2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 261), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneSectionNotEnoughPayload2Test>(TestFactoryImpl::<WasmStreamingDecoderTestOneSectionNotEnoughPayload2Test>::new_wasm_streaming_decoder_test_one_section_not_enough_payload2_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SECTION_NOT_ENOUGH_PAYLOAD2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionNotEnoughPayload2TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneSectionInvalidLengthTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneSectionInvalidLengthTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneSectionInvalidLengthTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 14>(
            WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_section_invalid_length_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSectionInvalidLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 272)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 272), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 272), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneSectionInvalidLengthTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneSectionInvalidLengthTest>::new_wasm_streaming_decoder_test_one_section_invalid_length_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SECTION_INVALID_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneSectionInvalidLengthTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoLongSectionsTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestTwoLongSectionsTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestTwoLongSectionsTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 25>(WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_long_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoLongSections".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 286)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 286), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 286), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestTwoLongSectionsTest>(TestFactoryImpl::<WasmStreamingDecoderTestTwoLongSectionsTest>::new_wasm_streaming_decoder_test_two_long_sections_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_TWO_LONG_SECTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestTwoLongSectionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoShortSectionsTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestTwoShortSectionsTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestTwoShortSectionsTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 15>(WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_short_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoShortSections".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 311)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 311), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestTwoShortSectionsTest>(TestFactoryImpl::<WasmStreamingDecoderTestTwoShortSectionsTest>::new_wasm_streaming_decoder_test_two_short_sections_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_TWO_SHORT_SECTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestTwoShortSectionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoSectionsShortLongTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestTwoSectionsShortLongTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestTwoSectionsShortLongTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 20>(WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_sections_short_long_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSectionsShortLong".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 326)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 326), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 326), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestTwoSectionsShortLongTest>(TestFactoryImpl::<WasmStreamingDecoderTestTwoSectionsShortLongTest>::new_wasm_streaming_decoder_test_two_sections_short_long_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_TWO_SECTIONS_SHORT_LONG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestTwoSectionsShortLongTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoEmptySectionsTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestTwoEmptySectionsTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestTwoEmptySectionsTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 12>(WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_TEST_BODY_DATA.p()),
            2,
            0,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_empty_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoEmptySections".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 346)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 346), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 346), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestTwoEmptySectionsTest>(TestFactoryImpl::<WasmStreamingDecoderTestTwoEmptySectionsTest>::new_wasm_streaming_decoder_test_two_empty_sections_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_TWO_EMPTY_SECTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestTwoEmptySectionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneFunctionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneFunctionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneFunctionTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 18>(WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_TEST_BODY_DATA.p()),
            0,
            1,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_function_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 358)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 358), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 358), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneFunctionTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneFunctionTest>::new_wasm_streaming_decoder_test_one_function_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneFunctionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestOneShortFunctionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestOneShortFunctionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestOneShortFunctionTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 13>(WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_TEST_BODY_DATA.p()),
            0,
            1,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_one_short_function_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneShortFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 376)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 376), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 376), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestOneShortFunctionTest>(TestFactoryImpl::<WasmStreamingDecoderTestOneShortFunctionTest>::new_wasm_streaming_decoder_test_one_short_function_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_ONE_SHORT_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestOneShortFunctionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestEmptyFunctionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestEmptyFunctionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestEmptyFunctionTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 12>(WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_TEST_BODY_DATA.p()));
    }
}

pub static WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_empty_function_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 389)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 389), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestEmptyFunctionTest>(TestFactoryImpl::<WasmStreamingDecoderTestEmptyFunctionTest>::new_wasm_streaming_decoder_test_empty_function_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_EMPTY_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestEmptyFunctionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoFunctionsTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestTwoFunctionsTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestTwoFunctionsTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 26>(WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_TEST_BODY_DATA.p()),
            0,
            2,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_functions_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 401), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestTwoFunctionsTest>(TestFactoryImpl::<WasmStreamingDecoderTestTwoFunctionsTest>::new_wasm_streaming_decoder_test_two_functions_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestTwoFunctionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoFunctionsBTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestTwoFunctionsBTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestTwoFunctionsBTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 21>(WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_TEST_BODY_DATA.p()),
            0,
            2,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_functions_b_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoFunctions_b".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 427)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 427), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 427), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestTwoFunctionsBTest>(TestFactoryImpl::<WasmStreamingDecoderTestTwoFunctionsBTest>::new_wasm_streaming_decoder_test_two_functions_b_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_TWO_FUNCTIONS_B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestTwoFunctionsBTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthZeroTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestCodeSectionLengthZeroTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestCodeSectionLengthZeroTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 10>(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_zero_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeSectionLengthZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 448)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 448), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 448), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestCodeSectionLengthZeroTest>(TestFactoryImpl::<WasmStreamingDecoderTestCodeSectionLengthZeroTest>::new_wasm_streaming_decoder_test_code_section_length_zero_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthZeroTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooHighTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestCodeSectionLengthTooHighTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestCodeSectionLengthTooHighTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 21>(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_high_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeSectionLengthTooHigh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 458)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 458), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 458), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighTest>(TestFactoryImpl::<WasmStreamingDecoderTestCodeSectionLengthTooHighTest>::new_wasm_streaming_decoder_test_code_section_length_too_high_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooHighTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 11>(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_high_zero_functions_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeSectionLengthTooHighZeroFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 479)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 479), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 479), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest>(TestFactoryImpl::<WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTest>::new_wasm_streaming_decoder_test_code_section_length_too_high_zero_functions_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_HIGH_ZERO_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooHighZeroFunctionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestCodeSectionLengthTooLowTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestCodeSectionLengthTooLowTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 21>(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_low_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeSectionLengthTooLow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 490), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowTest>(TestFactoryImpl::<WasmStreamingDecoderTestCodeSectionLengthTooLowTest>::new_wasm_streaming_decoder_test_code_section_length_too_low_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooLowTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 23>(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_num_functions_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeSectionLengthTooLowEndsInNumFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 511)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 511), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 511), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest>(TestFactoryImpl::<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTest>::new_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_num_functions_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_NUM_FUNCTIONS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInNumFunctionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 25>(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_function_length_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeSectionLengthTooLowEndsInFunctionLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 534)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 534), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 534), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest>(TestFactoryImpl::<WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTest>::new_wasm_streaming_decoder_test_code_section_length_too_low_ends_in_function_length_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            WASM_STREAMING_DECODER_TEST_CODE_SECTION_LENGTH_TOO_LOW_ENDS_IN_FUNCTION_LENGTH_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestCodeSectionLengthTooLowEndsInFunctionLengthTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestNumberOfFunctionsTooHighTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestNumberOfFunctionsTooHighTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestNumberOfFunctionsTooHighTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 21>(
            WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_number_of_functions_too_high_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberOfFunctionsTooHigh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 559)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 559), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 559), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooHighTest>(TestFactoryImpl::<WasmStreamingDecoderTestNumberOfFunctionsTooHighTest>::new_wasm_streaming_decoder_test_number_of_functions_too_high_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_HIGH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestNumberOfFunctionsTooHighTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestNumberOfFunctionsTooLowTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestNumberOfFunctionsTooLowTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestNumberOfFunctionsTooLowTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 18>(
            WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_number_of_functions_too_low_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberOfFunctionsTooLow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 580)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 580), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 580), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestNumberOfFunctionsTooLowTest>(TestFactoryImpl::<WasmStreamingDecoderTestNumberOfFunctionsTooLowTest>::new_wasm_streaming_decoder_test_number_of_functions_too_low_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_NUMBER_OF_FUNCTIONS_TOO_LOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestNumberOfFunctionsTooLowTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestTwoCodeSectionsTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestTwoCodeSectionsTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestTwoCodeSectionsTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 18>(
            WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_two_code_sections_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoCodeSections".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 598), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestTwoCodeSectionsTest>(TestFactoryImpl::<WasmStreamingDecoderTestTwoCodeSectionsTest>::new_wasm_streaming_decoder_test_two_code_sections_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_TWO_CODE_SECTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestTwoCodeSectionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestUnknownSectionTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestUnknownSectionTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestUnknownSectionTest {
    pub unsafe fn test_body(&self) {
        self.expect_verifies(
            array_vector::<_, 18>(WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_TEST_BODY_DATA.p()),
            1,
            1,
        );
    }
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_unknown_section_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnknownSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 616)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 616), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 616), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestUnknownSectionTest>(TestFactoryImpl::<WasmStreamingDecoderTestUnknownSectionTest>::new_wasm_streaming_decoder_test_unknown_section_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestUnknownSectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestUnknownSectionSandwichTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestUnknownSectionSandwichTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestUnknownSectionSandwichTest {
    pub unsafe fn test_body(&self) {
        self.expect_failure(array_vector::<_, 23>(
            WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_TEST_BODY_DATA.p(),
        ));
    }
}

pub static WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_unknown_section_sandwich_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnknownSectionSandwich".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 634)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 634), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 634), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestUnknownSectionSandwichTest>(TestFactoryImpl::<WasmStreamingDecoderTestUnknownSectionSandwichTest>::new_wasm_streaming_decoder_test_unknown_section_sandwich_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_UNKNOWN_SECTION_SANDWICH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestUnknownSectionSandwichTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingDecoderTestInvalidSectionCodeTest {
    pub base: WasmStreamingDecoderTest,
}

rt::derives!(WasmStreamingDecoderTestInvalidSectionCodeTest, base: WasmStreamingDecoderTest);

impl WasmStreamingDecoderTestInvalidSectionCodeTest {
    pub unsafe fn test_body(&self) {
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
        self.expect_failure(array_vector(data.p()));
    }
}

pub static WASM_STREAMING_DECODER_TEST_INVALID_SECTION_CODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_decoder_test_invalid_section_code_test_test_info() {
    *WASM_STREAMING_DECODER_TEST_INVALID_SECTION_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidSectionCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 657)).0), get_type_id_wasm_streaming_decoder_test(), SuiteApiResolver::<WasmStreamingDecoderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 657), SuiteApiResolver::<WasmStreamingDecoderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 657), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingDecoderTestInvalidSectionCodeTest>(TestFactoryImpl::<WasmStreamingDecoderTestInvalidSectionCodeTest>::new_wasm_streaming_decoder_test_invalid_section_code_test())).0).release().cast())
    };
}

impl WasmStreamingDecoderTestInvalidSectionCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmStreamingDecoderTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STREAMING_DECODER_TEST_INVALID_SECTION_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmStreamingDecoderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingDecoderTestInvalidSectionCodeTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyResolver {
    pub base: CompilationResultResolver,
}

rt::derives!(EmptyResolver, base: CompilationResultResolver);

impl EmptyResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompilationResultResolver::new() };
        this.vptr = Ptr::new(rt::table!(EMPTY_RESOLVER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<EmptyResolverVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationResultResolver::destroy(self); }
}

rt::forward!(EmptyResolver as New: new() -> Self = Self::new);

impl EmptyResolver {
    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, module: DirectHandle<WasmModuleObject>) {}

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {}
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
    type_info: ptr::null(),
    slots: EmptyResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingCompilationTestContextDisposeDuringValidationTest {
    pub base: TestWithNativeContext,
}

rt::derives!(WasmStreamingCompilationTestContextDisposeDuringValidationTest, base: TestWithNativeContext);

impl WasmStreamingCompilationTestContextDisposeDuringValidationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(lazy_compilation = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), true));
        rt::scoped!(shared_ptr<EmptyResolver>, resolver = make_shared::<EmptyResolver>());
        let features = WasmEnabledFeatures::from_isolate(self.isolate());
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            stream = get_wasm_engine().start_streaming_compilation(
                features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
                c"WebAssembly.compileStreaming()".p(),
                shared_ptr::from_shared_ptr_copy(resolver)
            )
        );
        stream.initialize_isolate_specific_info(self.isolate());
        stream.on_bytes_received(vector_of_2::<_, 24>(
            WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_BODY_DATA.p(),
        ));
        // Dispose context. This triggered crbug.com/523030583 before the fix.
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .context_disposed_notification_context_dependants(ContextDependants::NoDependants);
    }
}

pub static WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_streaming_compilation_test_context_dispose_during_validation_test_test_info() {
    *WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStreamingCompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextDisposeDuringValidation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 671)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 671), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/streaming-decoder-unittest.cc".p(), 671), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStreamingCompilationTestContextDisposeDuringValidationTest>(TestFactoryImpl::<WasmStreamingCompilationTestContextDisposeDuringValidationTest>::new_wasm_streaming_compilation_test_context_dispose_during_validation_test())).0).release().cast())
    };
}

pub static WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_TEST_BODY_DATA: rt::Const<[u8; 24]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 0x0a, 4, 1, 2, 0, 0x0b]);

impl WasmStreamingCompilationTestContextDisposeDuringValidationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_STREAMING_COMPILATION_TEST_CONTEXT_DISPOSE_DURING_VALIDATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStreamingCompilationTestContextDisposeDuringValidationTestVtable {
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
