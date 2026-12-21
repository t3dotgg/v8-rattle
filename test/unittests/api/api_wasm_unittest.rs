// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-wasm-unittest.cc

use std::ptr;
use crate::imports::{join, strcmp};
use crate::include::v8_isolate;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::{V8, WasmMemoryType};
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_promise::{Promise, PromiseState};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    CompileOptionsBuiltins, CompiledWasmModule, ModuleCachingInterface, OwnedBuffer, WasmModuleCompilation,
    WasmModuleObject, WasmModuleObjectCompileOptions, WasmStreaming,
};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::algorithm::{EQUAL, copy};
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::lib::functional::{RangesEqualTo, __policy_storage, function, identity};
use crate::lib::iterator::{begin, end};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrApiWasmTestGetWasmMemoryReservationSizeInBytesTest,
    UniquePtrApiWasmTestOwnedBufferSpanAndMoveSemanticsTest,
    UniquePtrApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest,
    UniquePtrApiWasmTestWasmCompileToWasmModuleObjectTest,
    UniquePtrApiWasmTestWasmCompileWithImportedStringConstantsTest,
    UniquePtrApiWasmTestWasmCompileWithJsStringBuiltinsTest, UniquePtrApiWasmTestWasmCompileWithSourceUrlTest,
    UniquePtrApiWasmTestWasmEnableDisableCustomDescriptorsTest, UniquePtrApiWasmTestWasmErrorIsSharedCrossOriginTest,
    UniquePtrApiWasmTestWasmMemoryObjectGetBufferTest, UniquePtrApiWasmTestWasmModuleCompilationBasicTest,
    UniquePtrApiWasmTestWasmModuleCompilationCompileOptionsTest,
    UniquePtrApiWasmTestWasmModuleCompilationMultiThreadedTest, UniquePtrApiWasmTestWasmModuleCompilationSourceUrlTest,
    UniquePtrApiWasmTestWasmStreamingAbortWithRejectTest, UniquePtrApiWasmTestWasmStreamingAbortWithoutRejectTest,
    UniquePtrApiWasmTestWasmStreamingCallbackTest, UniquePtrApiWasmTestWasmStreamingFinishDefersJsCallbacksTest,
    UniquePtrApiWasmTestWasmStreamingFinishWithFailureTest, UniquePtrApiWasmTestWasmStreamingFinishWithSuccessTest,
    UniquePtrApiWasmTestWasmStreamingOnBytesReceivedTest, UniquePtrApiWasmTestWasmStreamingSetCallbackTest,
    UniquePtrArray, allocator, default_delete, eq_value_ptrrtcvoid, make_unique, make_unique_with_n, shared_ptr,
    unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::lib::utility::pair;
use crate::lib::variant::{VariantWasmModuleObject, get_mut_2, holds_alternative};
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, check_not_null, v8_fatal};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::wasm::wasm_objects;
use crate::src::wasm::streaming_decoder::CachingInterface;
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERN_REF_CODE, FUNCTION_SECTION_CODE, I32_CODE, I64_CODE,
    IMPORT_SECTION_CODE, TYPE_SECTION_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::wasm::wasm_module::get_imports;
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_CONST};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::wasm_macro_gen::{entry_count, sig_index};
use crate::test_::unittests::copies::lib::memory::make_unique_wasm_module_compilation;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_api_wasm_test;
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, expect_eq, expect_eq_2,
    expect_false, expect_false_2, expect_ge_3, expect_ge_5, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static WASM_STREAMING_CALLBACK_GOT_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static WASM_STREAMING_DATA_GOT_COLLECTED: rt::Global<bool> = rt::Global::new(false);

/// The bytes of a minimal WebAssembly module.
pub static MINIMAL_WASM_MODULE_BYTES: rt::Const<[u8; 8]> = rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest {
    pub base: TestWithIsolate,
}

rt::derives!(ApiWasmTest, base: TestWithIsolate);

impl ApiWasmTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_WASM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn test_wasm_streaming(
        &self,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        expected_state: PromiseState,
    ) {
        self.isolate().set_wasm_streaming_callback(callback);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Call {WebAssembly.compileStreaming} with {null} as parameter. The
        // parameter is only really processed by the embedder, so for this test the
        // value is irrelevant.
        let promise = Local::<Promise>::cast(self.run_js(c"WebAssembly.compileStreaming(null)".p()));
        self.empty_message_queues();
        check_eq!(expected_state, promise.state(), c"expected_state == promise->State()");
    }

    #[inline]
    pub unsafe fn finish_module_compilation(
        &self,
        compilation: Ptr<WasmModuleCompilation>,
        bytes: span<u8>,
    ) -> Local<WasmModuleObject> {
        compilation.on_bytes_received(bytes.data(), bytes.size());
        // The resolution callback runs within a separate task with its own
        // HandleScope, so persist the result in a Global.
        rt::scoped!(Global<WasmModuleObject>, module_object = Global::<WasmModuleObject>::new());
        compilation.finish(
            self.isolate(),
            Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut VariantWasmModuleObject>>(rt::function!({
                    let module_object = module_object.p();
                    move |module_or_error: *mut VariantWasmModuleObject| {
                        let mut module_or_error = *module_or_error;
                        check!(
                            holds_alternative::<_, 0>(module_or_error),
                            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
                        );
                        module_object.reset_with_isolate(
                            self.isolate(),
                            get_mut_2::<Local<WasmModuleObject>, _, 0, ()>(module_or_error.p()),
                        );
                    }
                }))
                .0,
            ),
        );
        self.empty_message_queues();
        check!(!module_object.is_empty(), c"!module_object.IsEmpty()");
        module_object.get(self.isolate())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTest),
    pub delete: unsafe fn(*mut ApiWasmTest),
    pub set_up: unsafe fn(*mut ApiWasmTest),
    pub tear_down: unsafe fn(*mut ApiWasmTest),
    pub test_body: unsafe fn(*mut ApiWasmTest),
    pub setup: unsafe fn(*mut ApiWasmTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_VTABLE: rt::Const<(rt::VTable<ApiWasmTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestVtable {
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

pub unsafe fn wasm_streaming_test_finalizer(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
    check!(!*WASM_STREAMING_DATA_GOT_COLLECTED.p(), c"!wasm_streaming_data_got_collected");
    *WASM_STREAMING_DATA_GOT_COLLECTED.p().m() = true;
    GlobalHandles::destroy_with_location(data.get_parameter().cast());
}

pub unsafe fn wasm_streaming_test_finalizer_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
    wasm_streaming_test_finalizer(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_callback_test_callback_is_called(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(!*WASM_STREAMING_CALLBACK_GOT_CALLED.p(), c"!wasm_streaming_callback_got_called");
    *WASM_STREAMING_CALLBACK_GOT_CALLED.p().m() = true;
    let global_handle = info
        .get_isolate()
        .cast::<Isolate>()
        .global_handles()
        .create_object(Utils::open_direct_handle_data(info.data_v2().deref()).deref_object());
    GlobalHandles::make_weak_usize(
        global_handle.location(),
        global_handle.location().cast(),
        Some(wasm_streaming_test_finalizer_plain),
        WeakCallbackType::Parameter,
    );
}

pub unsafe fn wasm_streaming_callback_test_callback_is_called_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_test_callback_is_called(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_callback_test_finish_with_success(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    streaming.on_bytes_received(MINIMAL_WASM_MODULE_BYTES.p().cast(), rt::len(MINIMAL_WASM_MODULE_BYTES.p()));
    streaming
        .finish(Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0));
}

pub unsafe fn wasm_streaming_callback_test_finish_with_success_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_test_finish_with_success(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_callback_test_finish_with_failure(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    streaming
        .finish(Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0));
}

pub unsafe fn wasm_streaming_callback_test_finish_with_failure_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_test_finish_with_failure(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_callback_test_abort_with_reject(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    streaming.abort(MaybeLocal::from_local_2(Object::make(info.get_isolate())));
}

pub unsafe fn wasm_streaming_callback_test_abort_with_reject_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_test_abort_with_reject(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_callback_test_abort_no_reject(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    streaming.abort(MaybeLocal::new());
}

pub unsafe fn wasm_streaming_callback_test_abort_no_reject_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_test_abort_no_reject(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_callback_test_on_bytes_received(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    // The first bytes of the WebAssembly magic word.
    streaming.on_bytes_received(
        WASM_STREAMING_CALLBACK_TEST_ON_BYTES_RECEIVED_BYTES.p().cast(),
        rt::len(WASM_STREAMING_CALLBACK_TEST_ON_BYTES_RECEIVED_BYTES.p()),
    );
}

pub unsafe fn wasm_streaming_callback_test_on_bytes_received_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_test_on_bytes_received(Ptr::new(p0))
}

/// The first bytes of the WebAssembly magic word.
pub static WASM_STREAMING_CALLBACK_TEST_ON_BYTES_RECEIVED_BYTES: rt::Const<[u8; 3]> = rt::Const::new([0, 0x61, 0x73]);

pub unsafe fn wasm_streaming_more_functions_can_be_serialized_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    rt::temp!(t, function<*const __policy_storage, *mut CompiledWasmModule>);
    streaming.set_more_functions_can_be_serialized_callback({
        t.p().construct(WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure { _empty: 0 });
        t.live()
    });
}

pub unsafe fn wasm_streaming_more_functions_can_be_serialized_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_more_functions_can_be_serialized_callback(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure {
    pub _empty: u8,
}

impl WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<CompiledWasmModule>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingCallbackTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingCallbackTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingCallbackTest {
    pub unsafe fn test_body(&self) {
        self.test_wasm_streaming(Some(wasm_streaming_callback_test_callback_is_called_plain), PromiseState::Pending);
        check!(*WASM_STREAMING_CALLBACK_GOT_CALLED.p(), c"wasm_streaming_callback_got_called");
        {
            // We need to invoke GC without stack, otherwise the WasmStreaming data may
            // not be reclaimed.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(self.i_isolate().heap_mut())
            );
            invoke_memory_reducing_major_gcs(self.i_isolate());
        }
        check!(*WASM_STREAMING_DATA_GOT_COLLECTED.p(), c"wasm_streaming_data_got_collected");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 151), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingCallbackTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingCallbackTest>::new_api_wasm_test_wasm_streaming_callback_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmStreamingCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingCallbackTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingCallbackTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingCallbackTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingCallbackTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingCallbackTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingCallbackTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmStreamingCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingCallbackTestVtable {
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
pub struct ApiWasmTestWasmStreamingOnBytesReceivedTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingOnBytesReceivedTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingOnBytesReceivedTest {
    pub unsafe fn test_body(&self) {
        self.test_wasm_streaming(Some(wasm_streaming_callback_test_on_bytes_received_plain), PromiseState::Pending);
    }
}

pub static API_WASM_TEST_WASM_STREAMING_ON_BYTES_RECEIVED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_on_bytes_received_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_ON_BYTES_RECEIVED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingOnBytesReceived".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 165), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingOnBytesReceivedTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingOnBytesReceivedTest>::new_api_wasm_test_wasm_streaming_on_bytes_received_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmStreamingOnBytesReceivedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_ON_BYTES_RECEIVED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingOnBytesReceivedTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingOnBytesReceivedTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingOnBytesReceivedTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingOnBytesReceivedTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingOnBytesReceivedTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingOnBytesReceivedTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmStreamingOnBytesReceivedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_ON_BYTES_RECEIVED_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingOnBytesReceivedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingOnBytesReceivedTestVtable {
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
pub struct ApiWasmTestWasmStreamingFinishWithSuccessTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingFinishWithSuccessTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingFinishWithSuccessTest {
    pub unsafe fn test_body(&self) {
        self.test_wasm_streaming(Some(wasm_streaming_callback_test_finish_with_success_plain), PromiseState::Fulfilled);
    }
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_WITH_SUCCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_finish_with_success_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_FINISH_WITH_SUCCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingFinishWithSuccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 170)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 170), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingFinishWithSuccessTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingFinishWithSuccessTest>::new_api_wasm_test_wasm_streaming_finish_with_success_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmStreamingFinishWithSuccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_FINISH_WITH_SUCCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishWithSuccessTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithSuccessTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithSuccessTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithSuccessTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithSuccessTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithSuccessTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithSuccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_WITH_SUCCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingFinishWithSuccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingFinishWithSuccessTestVtable {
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
pub struct ApiWasmTestWasmStreamingFinishWithFailureTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingFinishWithFailureTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingFinishWithFailureTest {
    pub unsafe fn test_body(&self) {
        self.test_wasm_streaming(Some(wasm_streaming_callback_test_finish_with_failure_plain), PromiseState::Rejected);
    }
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_WITH_FAILURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_finish_with_failure_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_FINISH_WITH_FAILURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingFinishWithFailure".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 175), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingFinishWithFailureTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingFinishWithFailureTest>::new_api_wasm_test_wasm_streaming_finish_with_failure_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmStreamingFinishWithFailureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_FINISH_WITH_FAILURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishWithFailureTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithFailureTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithFailureTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithFailureTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithFailureTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithFailureTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmStreamingFinishWithFailureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_WITH_FAILURE_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingFinishWithFailureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingFinishWithFailureTestVtable {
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
pub struct ApiWasmTestWasmStreamingAbortWithRejectTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingAbortWithRejectTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingAbortWithRejectTest {
    pub unsafe fn test_body(&self) {
        self.test_wasm_streaming(Some(wasm_streaming_callback_test_abort_with_reject_plain), PromiseState::Rejected);
    }
}

pub static API_WASM_TEST_WASM_STREAMING_ABORT_WITH_REJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_abort_with_reject_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_ABORT_WITH_REJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingAbortWithReject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 180)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 180), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 180), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingAbortWithRejectTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingAbortWithRejectTest>::new_api_wasm_test_wasm_streaming_abort_with_reject_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmStreamingAbortWithRejectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_ABORT_WITH_REJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingAbortWithRejectTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithRejectTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithRejectTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithRejectTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithRejectTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithRejectTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithRejectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_ABORT_WITH_REJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingAbortWithRejectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingAbortWithRejectTestVtable {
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
pub struct ApiWasmTestWasmStreamingAbortWithoutRejectTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingAbortWithoutRejectTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingAbortWithoutRejectTest {
    pub unsafe fn test_body(&self) {
        self.test_wasm_streaming(Some(wasm_streaming_callback_test_abort_no_reject_plain), PromiseState::Pending);
    }
}

pub static API_WASM_TEST_WASM_STREAMING_ABORT_WITHOUT_REJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_abort_without_reject_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_ABORT_WITHOUT_REJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingAbortWithoutReject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 185)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 185), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 185), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingAbortWithoutRejectTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingAbortWithoutRejectTest>::new_api_wasm_test_wasm_streaming_abort_without_reject_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmStreamingAbortWithoutRejectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_ABORT_WITHOUT_REJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingAbortWithoutRejectTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithoutRejectTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithoutRejectTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithoutRejectTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithoutRejectTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithoutRejectTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmStreamingAbortWithoutRejectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_ABORT_WITHOUT_REJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingAbortWithoutRejectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingAbortWithoutRejectTestVtable {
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

pub static G_CAPTURED_STREAMING: rt::Global<Ptr<shared_ptr<WasmStreaming>>> = rt::Global::new(Ptr::null());

pub unsafe fn capture_wasm_streaming_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    check_not_null!(*G_CAPTURED_STREAMING.p(), c"(g_captured_streaming) != nullptr");
    rt::check!(
        eq_value_ptrrtcvoid(**G_CAPTURED_STREAMING.p(), Ptr::null()),
        v8_fatal,
        c"(*g_captured_streaming) == nullptr"
    );
    rt::scoped!(shared_ptr<WasmStreaming>, t = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    (*G_CAPTURED_STREAMING.p()).assign_move(t.p());
}

pub unsafe fn capture_wasm_streaming_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    capture_wasm_streaming_callback(Ptr::new(p0))
}

/// Regression test for crbug.com/590127500: v8::WasmStreaming::finish must
/// always defer completion (and any user JS callbacks such as import getters or
/// WebAssembly.Module.prototype.then getters) to a foreground task, even when
/// called with JavaScript execution allowed on the Isolate (e.g. inside Blink's
/// ScriptForbiddenScope).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_cache = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_native_module_cache.p(), false));
        self.isolate().set_wasm_streaming_callback(Some(capture_wasm_streaming_callback_plain));
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let start_streaming = move |js: Ptr<i8>| -> pair<Local<Promise>, shared_ptr<WasmStreaming>> {
            rt::scoped!(shared_ptr<WasmStreaming>, captured = <shared_ptr<WasmStreaming>>::new());
            *G_CAPTURED_STREAMING.p().m() = captured.p();
            let promise = Local::<Promise>::cast(self.run_js(js));
            self.isolate().perform_microtask_checkpoint();
            *G_CAPTURED_STREAMING.p().m() = Ptr::null();
            rt::check!(!eq_value_ptrrtcvoid(captured, Ptr::null()), v8_fatal, c"(captured) != nullptr");
            pair::<Local<Promise>, shared_ptr<WasmStreaming>>::with_u1_4::<_, false, (), (), ()>(promise, captured.p())
        };
        // 1. WebAssembly.instantiateStreaming (OnFinishedStream): import getter must
        // not run synchronously inside WasmStreaming::finish.
        {
            self.run_js(c"globalThis.ranImportGetter = false;".p());
            rt::scoped!(pair<Local<Promise>, shared_ptr<WasmStreaming>>, parts = start_streaming(c"WebAssembly.instantiateStreaming(null, {a: {get x() { globalThis.ranImportGetter = true; return () => {}; }}})".p()));
            let promise = parts.first.p();
            let streaming = parts.second.p();
            streaming.on_bytes_received(
                CODELESS_MODULE_WITH_IMPORT_BYTES.p().cast(),
                rt::len(CODELESS_MODULE_WITH_IMPORT_BYTES.p()),
            );
            streaming.finish(Ptr::to(
                &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            ));
            expect_false!(
                self.run_js(c"globalThis.ranImportGetter".p()).boolean_value(self.isolate()),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"RunJS(\"globalThis.ranImportGetter\")->BooleanValue(isolate())",
                240
            );
            expect_eq!(
                Ptr::to(&mut PromiseState::Pending),
                Ptr::to(&mut promise.state()),
                PromiseState,
                PromiseState,
                c"v8::Promise::kPending",
                c"promise->State()",
                c"../../test/unittests/api/api-wasm-unittest.cc",
                241
            );
            self.empty_message_queues();
            expect_true!(
                self.run_js(c"globalThis.ranImportGetter".p()).boolean_value(self.isolate()),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"RunJS(\"globalThis.ranImportGetter\")->BooleanValue(isolate())",
                244
            );
            expect_eq_2!(
                Ptr::to(&mut PromiseState::Fulfilled),
                Ptr::to(&mut promise.state()),
                PromiseState,
                PromiseState,
                c"v8::Promise::kFulfilled",
                c"promise->State()",
                c"../../test/unittests/api/api-wasm-unittest.cc",
                245
            );
        }
        // 2. WebAssembly.instantiateStreaming (Deserialize): import getter must not
        // run synchronously inside WasmStreaming::finish on a cached module hit.
        if !FlagValues::WASM_JITLESS.to_value() {
            rt::object!(no_liftoff = FlagScope::<bool>::construct(V8_FLAGS.p().liftoff.p(), false));
            rt::object!(
                no_lazy_compilation = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false)
            );
            let precompiled_module = Ptr::to(&mut WasmModuleObject::compile(
                self.isolate(),
                span::from_arr::<33>(MODULE_WITH_CODE_AND_IMPORT_BYTES.p()),
            ))
            .to_local_checked();
            rt::local!(serialized_module, OwnedBuffer);
            {
                rt::object!(CompiledWasmModule, t = precompiled_module.get_compiled_module());
                t.serialize(serialized_module);
            }
            let _serialized_module = rt::guard(serialized_module);
            assert_false!(
                serialized_module.empty(),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"serialized_module.empty()",
                265
            );
            self.run_js(c"globalThis.ranCachedImportGetter = false;".p());
            rt::scoped!(pair<Local<Promise>, shared_ptr<WasmStreaming>>, parts = start_streaming(c"WebAssembly.instantiateStreaming(null, {a: {get x() { globalThis.ranCachedImportGetter = true; return () => {}; }}})".p()));
            let promise = parts.first.p();
            let streaming = parts.second.p();
            streaming.set_has_compiled_module_bytes();
            streaming.on_bytes_received(
                MODULE_WITH_CODE_AND_IMPORT_BYTES.p().cast(),
                rt::len(MODULE_WITH_CODE_AND_IMPORT_BYTES.p()),
            );
            let mut accepted_cache = false;
            streaming.finish(Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut ModuleCachingInterface>>(rt::function!({
                    let accepted_cache = accepted_cache.p();
                    move |caching_interface: Ptr<ModuleCachingInterface>| {
                        *accepted_cache.m() = caching_interface
                            .cast::<CachingInterface>()
                            .set_cached_compiled_module_bytes(serialized_module.as_span());
                    }
                }))
                .0,
            ));
            expect_true!(accepted_cache, c"../../test/unittests/api/api-wasm-unittest.cc", c"accepted_cache", 281);
            expect_false!(
                self.run_js(c"globalThis.ranCachedImportGetter".p()).boolean_value(self.isolate()),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"RunJS(\"globalThis.ranCachedImportGetter\")->BooleanValue(isolate())",
                283
            );
            expect_eq!(
                Ptr::to(&mut PromiseState::Pending),
                Ptr::to(&mut promise.state()),
                PromiseState,
                PromiseState,
                c"v8::Promise::kPending",
                c"promise->State()",
                c"../../test/unittests/api/api-wasm-unittest.cc",
                284
            );
            self.empty_message_queues();
            expect_true!(
                self.run_js(c"globalThis.ranCachedImportGetter".p()).boolean_value(self.isolate()),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"RunJS(\"globalThis.ranCachedImportGetter\")->BooleanValue(isolate())",
                288
            );
            expect_eq_2!(
                Ptr::to(&mut PromiseState::Fulfilled),
                Ptr::to(&mut promise.state()),
                PromiseState,
                PromiseState,
                c"v8::Promise::kFulfilled",
                c"promise->State()",
                c"../../test/unittests/api/api-wasm-unittest.cc",
                289
            );
        }
        // 3. WebAssembly.compileStreaming: WebAssembly.Module.prototype.then getter
        // must not run synchronously inside WasmStreaming::finish.
        self.run_js(c"globalThis.ranThenGetter = false;Object.defineProperty(WebAssembly.Module.prototype, 'then', {  configurable: true,  get() { globalThis.ranThenGetter = true; return undefined; }});".p());
        rt::scoped!(
            pair<Local<Promise>, shared_ptr<WasmStreaming>>,
            parts = start_streaming(c"WebAssembly.compileStreaming(null)".p())
        );
        let promise = parts.first.p();
        let streaming = parts.second.p();
        streaming.on_bytes_received(MINIMAL_WASM_MODULE_BYTES.p().cast(), rt::len(MINIMAL_WASM_MODULE_BYTES.p()));
        streaming.finish(Ptr::to(
            &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
        ));
        expect_false!(
            self.run_js(c"globalThis.ranThenGetter".p()).boolean_value(self.isolate()),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"RunJS(\"globalThis.ranThenGetter\")->BooleanValue(isolate())",
            306
        );
        expect_eq!(
            Ptr::to(&mut PromiseState::Pending),
            Ptr::to(&mut promise.state()),
            PromiseState,
            PromiseState,
            c"v8::Promise::kPending",
            c"promise->State()",
            c"../../test/unittests/api/api-wasm-unittest.cc",
            307
        );
        self.empty_message_queues();
        expect_true!(
            self.run_js(c"globalThis.ranThenGetter".p()).boolean_value(self.isolate()),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"RunJS(\"globalThis.ranThenGetter\")->BooleanValue(isolate())",
            310
        );
        expect_eq!(
            Ptr::to(&mut PromiseState::Fulfilled),
            Ptr::to(&mut promise.state()),
            PromiseState,
            PromiseState,
            c"v8::Promise::kFulfilled",
            c"promise->State()",
            c"../../test/unittests/api/api-wasm-unittest.cc",
            311
        );
        self.run_js(c"delete WebAssembly.Module.prototype.then;".p());
    }
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_DEFERS_JS_CALLBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_finish_defers_js_callbacks_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_FINISH_DEFERS_JS_CALLBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingFinishDefersJsCallbacks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 205), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingFinishDefersJsCallbacksTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest>::new_api_wasm_test_wasm_streaming_finish_defers_js_callbacks_test())).0).release().cast())
    };
}

pub static CODELESS_MODULE_WITH_IMPORT_BYTES: rt::Const<[u8; 23]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    4,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    0,
    0,
    IMPORT_SECTION_CODE as u8,
    7,
    1 & ((1 << 7) - 1),
    1,
    b'a',
    1,
    b'x',
    EXTERNAL_FUNCTION,
    0,
]);

pub static MODULE_WITH_CODE_AND_IMPORT_BYTES: rt::Const<[u8; 33]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    4,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    0,
    0,
    IMPORT_SECTION_CODE as u8,
    7,
    1 & ((1 << 7) - 1),
    1,
    b'a',
    1,
    b'x',
    EXTERNAL_FUNCTION,
    0,
    FUNCTION_SECTION_CODE as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    CODE_SECTION_CODE as u8,
    4,
    1 & ((1 << 7) - 1),
    2,
    0,
    EXPR_END as u8,
]);

impl ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_FINISH_DEFERS_JS_CALLBACKS_TEST_VTABLE));
        // Regression test for crbug.com/590127500: v8::WasmStreaming::finish must
        // always defer completion (and any user JS callbacks such as import getters or
        // WebAssembly.Module.prototype.then getters) to a foreground task, even when
        // called with JavaScript execution allowed on the Isolate (e.g. inside Blink's
        // ScriptForbiddenScope).
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest),
    pub setup:
        unsafe fn(*mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_DEFERS_JS_CALLBACKS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestVtable {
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
pub struct ApiWasmTestWasmCompileToWasmModuleObjectTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmCompileToWasmModuleObjectTest, base: ApiWasmTest);

impl ApiWasmTestWasmCompileToWasmModuleObjectTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let maybe_module =
            WasmModuleObject::compile(self.isolate(), span::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()));
        check!(!maybe_module.is_empty(), c"!maybe_module.IsEmpty()");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_TO_WASM_MODULE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_to_wasm_module_object_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_TO_WASM_MODULE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmCompileToWasmModuleObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 316)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 316), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 316), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmCompileToWasmModuleObjectTest>(TestFactoryImpl::<ApiWasmTestWasmCompileToWasmModuleObjectTest>::new_api_wasm_test_wasm_compile_to_wasm_module_object_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmCompileToWasmModuleObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_COMPILE_TO_WASM_MODULE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileToWasmModuleObjectTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmCompileToWasmModuleObjectTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmCompileToWasmModuleObjectTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmCompileToWasmModuleObjectTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmCompileToWasmModuleObjectTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmCompileToWasmModuleObjectTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmCompileToWasmModuleObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_COMPILE_TO_WASM_MODULE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmCompileToWasmModuleObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmCompileToWasmModuleObjectTestVtable {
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

/// Number of imports reflected by `WebAssembly.Module.imports`. Compile-time
/// imports are bound during compilation and are not reflected here.
pub unsafe fn reflected_import_count(isolate: Ptr<v8_isolate::Isolate>, module: Local<WasmModuleObject>) -> i32 {
    let i_isolate = isolate.cast::<Isolate>();
    let module_object =
        cast::<wasm_objects::WasmModuleObject, JSReceiver, _, DirectHandle<wasm_objects::WasmModuleObject>>(
            Utils::open_direct_handle_object(module.deref().cast()),
        );
    let imports = get_imports(i_isolate, module_object);
    rt::f64_to_i32(objects::Object::number_value(imports.length()))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileWithJsStringBuiltinsTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmCompileWithJsStringBuiltinsTest, base: ApiWasmTest);

impl ApiWasmTestWasmCompileWithJsStringBuiltinsTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Imports `charCodeAt` from the "wasm:js-string" builtins module with the
        // signature (externref, i32) -> i32, matching the builtin.
        // The same import but declaring an i64 result, which no builtin provides.
        let options = WasmModuleObjectCompileOptions {
            builtins: CompileOptionsBuiltins::JS_STRING as i32,
            imported_string_constants_module: Ptr::null(),
            source_url: string_view::new(),
        };
        // Without compile-time imports the "wasm:js-string" import is an ordinary
        // import resolved at instantiation, so it is reflected and both modules
        // compile.
        let plain = Ptr::to(&mut WasmModuleObject::compile(self.isolate(), span::from_arr::<48>(VALID_MODULE.p())))
            .to_local_checked();
        check_eq!(1, reflected_import_count(self.isolate(), plain), c"1 == ReflectedImportCount(isolate(), plain)");
        check!(
            !WasmModuleObject::compile(self.isolate(), span::from_arr::<48>(INVALID_MODULE.p())).is_empty(),
            c"!WasmModuleObject::Compile(isolate(), invalid_module).IsEmpty()"
        );
        // With the builtins enabled the valid import is bound at compile time, so it
        // is no longer reflected.
        let bound = Ptr::to(&mut WasmModuleObject::compile_with_options(
            self.isolate(),
            span::from_arr::<48>(VALID_MODULE.p()),
            options.p(),
        ))
        .to_local_checked();
        check_eq!(0, reflected_import_count(self.isolate(), bound), c"0 == ReflectedImportCount(isolate(), bound)");
        // The invalid signature is rejected at compile time.
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        check!(
            WasmModuleObject::compile_with_options(
                self.isolate(),
                span::from_arr::<48>(INVALID_MODULE.p()),
                options.p()
            )
            .is_empty(),
            c"WasmModuleObject::Compile(isolate(), invalid_module, options) .IsEmpty()"
        );
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_JS_STRING_BUILTINS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_with_js_string_builtins_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_WITH_JS_STRING_BUILTINS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmCompileWithJsStringBuiltins".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 337), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmCompileWithJsStringBuiltinsTest>(TestFactoryImpl::<ApiWasmTestWasmCompileWithJsStringBuiltinsTest>::new_api_wasm_test_wasm_compile_with_js_string_builtins_test())).0).release().cast())
    };
}

/// Imports `charCodeAt` from the "wasm:js-string" builtins module with the
/// signature (externref, i32) -> i32, matching the builtin.
pub static VALID_MODULE: rt::Const<[u8; 48]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    7,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    2,
    EXTERN_REF_CODE,
    I32_CODE,
    1,
    I32_CODE,
    IMPORT_SECTION_CODE as u8,
    29,
    1 & ((1 << 7) - 1),
    14,
    b'w',
    b'a',
    b's',
    b'm',
    b':',
    b'j',
    b's',
    b'-',
    b's',
    b't',
    b'r',
    b'i',
    b'n',
    b'g',
    10,
    b'c',
    b'h',
    b'a',
    b'r',
    b'C',
    b'o',
    b'd',
    b'e',
    b'A',
    b't',
    EXTERNAL_FUNCTION,
    0,
]);

/// The same import but declaring an i64 result, which no builtin provides.
pub static INVALID_MODULE: rt::Const<[u8; 48]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    7,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    2,
    EXTERN_REF_CODE,
    I32_CODE,
    1,
    I64_CODE,
    IMPORT_SECTION_CODE as u8,
    29,
    1 & ((1 << 7) - 1),
    14,
    b'w',
    b'a',
    b's',
    b'm',
    b':',
    b'j',
    b's',
    b'-',
    b's',
    b't',
    b'r',
    b'i',
    b'n',
    b'g',
    10,
    b'c',
    b'h',
    b'a',
    b'r',
    b'C',
    b'o',
    b'd',
    b'e',
    b'A',
    b't',
    EXTERNAL_FUNCTION,
    0,
]);

impl ApiWasmTestWasmCompileWithJsStringBuiltinsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_COMPILE_WITH_JS_STRING_BUILTINS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileWithJsStringBuiltinsTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmCompileWithJsStringBuiltinsTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmCompileWithJsStringBuiltinsTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmCompileWithJsStringBuiltinsTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmCompileWithJsStringBuiltinsTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmCompileWithJsStringBuiltinsTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmCompileWithJsStringBuiltinsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_JS_STRING_BUILTINS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmCompileWithJsStringBuiltinsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmCompileWithJsStringBuiltinsTestVtable {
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
pub struct ApiWasmTestWasmCompileWithImportedStringConstantsTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmCompileWithImportedStringConstantsTest, base: ApiWasmTest);

impl ApiWasmTestWasmCompileWithImportedStringConstantsTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Imports an externref global "foo" from the "strings" module, which is
        // turned into a string constant when the constants module is provided.
        // Without a constants module the global is an ordinary reflected import.
        let plain = Ptr::to(&mut WasmModuleObject::compile(self.isolate(), span::from_arr::<26>(TEST_BODY_MODULE.p())))
            .to_local_checked();
        check_eq!(1, reflected_import_count(self.isolate(), plain), c"1 == ReflectedImportCount(isolate(), plain)");
        // Naming "strings" as the constants module binds the import at compile time,
        // so it is no longer reflected.
        let bound = Ptr::to(&mut WasmModuleObject::compile_with_options(
            self.isolate(),
            span::from_arr::<26>(TEST_BODY_MODULE.p()),
            Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: c"strings".p(),
                source_url: string_view::new(),
            }),
        ))
        .to_local_checked();
        check_eq!(0, reflected_import_count(self.isolate(), bound), c"0 == ReflectedImportCount(isolate(), bound)");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_IMPORTED_STRING_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_with_imported_string_constants_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_WITH_IMPORTED_STRING_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmCompileWithImportedStringConstants".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 391)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 391), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmCompileWithImportedStringConstantsTest>(TestFactoryImpl::<ApiWasmTestWasmCompileWithImportedStringConstantsTest>::new_api_wasm_test_wasm_compile_with_imported_string_constants_test())).0).release().cast())
    };
}

/// Imports an externref global "foo" from the "strings" module, which is
/// turned into a string constant when the constants module is provided.
pub static TEST_BODY_MODULE: rt::Const<[u8; 26]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    IMPORT_SECTION_CODE as u8,
    16,
    1 & ((1 << 7) - 1),
    7,
    b's',
    b't',
    b'r',
    b'i',
    b'n',
    b'g',
    b's',
    3,
    b'f',
    b'o',
    b'o',
    EXTERNAL_GLOBAL,
    EXTERN_REF_CODE,
    0,
]);

impl ApiWasmTestWasmCompileWithImportedStringConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_COMPILE_WITH_IMPORTED_STRING_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileWithImportedStringConstantsTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmCompileWithImportedStringConstantsTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmCompileWithImportedStringConstantsTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmCompileWithImportedStringConstantsTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmCompileWithImportedStringConstantsTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmCompileWithImportedStringConstantsTest),
    pub setup:
        unsafe fn(*mut ApiWasmTestWasmCompileWithImportedStringConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_IMPORTED_STRING_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmCompileWithImportedStringConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmCompileWithImportedStringConstantsTestVtable {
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
pub struct ApiWasmTestWasmCompileWithSourceUrlTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmCompileWithSourceUrlTest, base: ApiWasmTest);

impl ApiWasmTestWasmCompileWithSourceUrlTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let with_url1 = Ptr::to(&mut WasmModuleObject::compile_with_options(
            self.isolate(),
            span::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
            Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: Ptr::null(),
                source_url: *TEST_BODY_URL1.p(),
            }),
        ))
        .to_local_checked();
        let _cmp: bool = {
            let a = *TEST_BODY_URL1.p();
            rt::object!(CompiledWasmModule, t = with_url1.get_compiled_module());
            cmp_eq_impl_string(a, t.source_url())
        };
        rt::check!(_cmp, v8_fatal, c"kUrl1 == with_url1->GetCompiledModule().source_url()");
        // Compiling the same module bytes with a different source URL creates a
        // separate script with its own URL rather than reusing the previous URL.
        let with_url2 = Ptr::to(&mut WasmModuleObject::compile_with_options(
            self.isolate(),
            span::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
            Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: Ptr::null(),
                source_url: *TEST_BODY_URL2.p(),
            }),
        ))
        .to_local_checked();
        let _cmp: bool = {
            let a = *TEST_BODY_URL2.p();
            rt::object!(CompiledWasmModule, t = with_url2.get_compiled_module());
            cmp_eq_impl_string(a, t.source_url())
        };
        rt::check!(_cmp, v8_fatal, c"kUrl2 == with_url2->GetCompiledModule().source_url()");
        // Without a source URL, a wasm:// URL is synthesized even when a script with
        // an explicit URL already exists for the same module bytes.
        let plain =
            Ptr::to(&mut WasmModuleObject::compile(self.isolate(), span::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p())))
                .to_local_checked();
        let _cmp: bool = {
            rt::temp!(t, CompiledWasmModule);
            plain.get_compiled_module(t.p());
            0 == t.live().source_url().find_str(c"wasm://wasm/".p(), 0)
        };
        rt::check!(_cmp, v8_fatal, c"0u == plain->GetCompiledModule().source_url().find(\"wasm://wasm/\")");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_SOURCE_URL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_with_source_url_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_WITH_SOURCE_URL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmCompileWithSourceUrl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 420), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmCompileWithSourceUrlTest>(TestFactoryImpl::<ApiWasmTestWasmCompileWithSourceUrlTest>::new_api_wasm_test_wasm_compile_with_source_url_test())).0).release().cast())
    };
}

pub static TEST_BODY_URL1: rt::Const<string_view> = rt::Const::new(string_view::of(c"file:///test/module1.wasm"));

/// Compiling the same module bytes with a different source URL creates a
/// separate script with its own URL rather than reusing the previous URL.
pub static TEST_BODY_URL2: rt::Const<string_view> = rt::Const::new(string_view::of(c"file:///test/module2.wasm"));

impl ApiWasmTestWasmCompileWithSourceUrlTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_COMPILE_WITH_SOURCE_URL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileWithSourceUrlTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmCompileWithSourceUrlTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmCompileWithSourceUrlTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmCompileWithSourceUrlTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmCompileWithSourceUrlTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmCompileWithSourceUrlTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmCompileWithSourceUrlTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_SOURCE_URL_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmCompileWithSourceUrlTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmCompileWithSourceUrlTestVtable {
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

/// Regression test for https://crbug.com/564190098.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest, base: ApiWasmTest);

impl ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest {
    pub unsafe fn test_body(&self) {
        let _iscope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // Minimal Wasm module exporting `boom()` which traps with `unreachable`.
        let victim_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let victim_module: Local<WasmModuleObject>;
        {
            rt::object!(victim_scope = ContextScope::construct(victim_context));
            victim_module = Ptr::to(&mut WasmModuleObject::compile_with_options(
                self.isolate(),
                span::from_arr::<35>(TRAPPING_MODULE_BYTES.p()),
                Ptr::to(&mut WasmModuleObjectCompileOptions {
                    builtins: CompileOptionsBuiltins::NONE as i32,
                    imported_string_constants_module: Ptr::null(),
                    source_url: *VICTIM_URL.p(),
                }),
            ))
            .to_local_checked();
            let _cmp: bool = {
                let a = *VICTIM_URL.p();
                rt::object!(CompiledWasmModule, t = victim_module.get_compiled_module());
                cmp_eq_impl_string(a, t.source_url())
            };
            rt::check!(_cmp, v8_fatal, c"kVictimUrl == victim_module->GetCompiledModule().source_url()");
        }
        let attacker_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(attacker_scope = ContextScope::construct(attacker_context));
        let attacker_module = Ptr::to(&mut WasmModuleObject::compile_with_options(
            self.isolate(),
            span::from_arr::<35>(TRAPPING_MODULE_BYTES.p()),
            Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: Ptr::null(),
                source_url: *ATTACKER_URL.p(),
            }),
        ))
        .to_local_checked();
        let _cmp: bool = {
            let a = *ATTACKER_URL.p();
            rt::object!(CompiledWasmModule, t = attacker_module.get_compiled_module());
            cmp_eq_impl_string(a, t.source_url())
        };
        rt::check!(_cmp, v8_fatal, c"kAttackerUrl == attacker_module->GetCompiledModule().source_url()");
        check!(Ptr::to(&mut attacker_context.global().set(attacker_context, Local::from_local(String::new_from_utf8_literal_with_type::<4, 4>(self.isolate(), Ptr::new(rt::literal(b"mod\0")), NewStringType::Normal)), Local::from_local_wasm_module_object(attacker_module))).from_just_move(), c"attacker_context->Global() ->Set(attacker_context, String::NewFromUtf8Literal(isolate(), \"mod\"), attacker_module) .FromJust()");
        let stack_val =
            self.run_js(c"try {\n  new WebAssembly.Instance(mod).exports.boom();\n} catch (e) {\n  e.stack;\n}".p());
        rt::object!(stack_utf8 = Utf8Value::construct(self.isolate(), stack_val));
        let stack = string_view::with_value((*stack_utf8).deref_mut(), stack_utf8.length());
        let _cmp = usize::MAX != stack.find(*ATTACKER_URL.p(), 0);
        rt::check!(_cmp, v8_fatal, c"std::string_view::npos != stack.find(kAttackerUrl)");
        let _cmp = usize::MAX == stack.find_str_2(c"VICTIM_SECRET".p(), 0);
        rt::check!(_cmp, v8_fatal, c"std::string_view::npos == stack.find(\"VICTIM_SECRET\")");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_SOURCE_URL_NOT_LEAKED_ACROSS_TRAP_STACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_source_url_not_leaked_across_trap_stacks_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_SOURCE_URL_NOT_LEAKED_ACROSS_TRAP_STACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmCompileSourceUrlNotLeakedAcrossTrapStacks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 449)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 449), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 449), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest>(TestFactoryImpl::<ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest>::new_api_wasm_test_wasm_compile_source_url_not_leaked_across_trap_stacks_test())).0).release().cast())
    };
}

/// Minimal Wasm module exporting `boom()` which traps with `unreachable`.
pub static TRAPPING_MODULE_BYTES: rt::Const<[u8; 35]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 7, 8, 1, 4, 0x62, 0x6f, 0x6f, 0x6d, 0, 0, 0x0a,
    5, 1, 3, 0, 0, 0x0b,
]);

pub static VICTIM_URL: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"https://victim.example/module.wasm?secret=VICTIM_SECRET"));

pub static ATTACKER_URL: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"https://attacker.example/module.wasm"));

impl ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_COMPILE_SOURCE_URL_NOT_LEAKED_ACROSS_TRAP_STACKS_TEST_VTABLE));
        // Regression test for https://crbug.com/564190098.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest),
    pub setup: unsafe fn(
        *mut ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_COMPILE_SOURCE_URL_NOT_LEAKED_ACROSS_TRAP_STACKS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTestVtable {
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
pub struct ApiWasmTestWasmStreamingSetCallbackTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmStreamingSetCallbackTest, base: ApiWasmTest);

impl ApiWasmTestWasmStreamingSetCallbackTest {
    pub unsafe fn test_body(&self) {
        self.test_wasm_streaming(
            Some(wasm_streaming_more_functions_can_be_serialized_callback_plain),
            PromiseState::Pending,
        );
    }
}

pub static API_WASM_TEST_WASM_STREAMING_SET_CALLBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_set_callback_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_SET_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStreamingSetCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 501)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 501), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 501), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmStreamingSetCallbackTest>(TestFactoryImpl::<ApiWasmTestWasmStreamingSetCallbackTest>::new_api_wasm_test_wasm_streaming_set_callback_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmStreamingSetCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_STREAMING_SET_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingSetCallbackTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmStreamingSetCallbackTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmStreamingSetCallbackTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmStreamingSetCallbackTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmStreamingSetCallbackTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmStreamingSetCallbackTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmStreamingSetCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_STREAMING_SET_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmStreamingSetCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmStreamingSetCallbackTestVtable {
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
pub struct ApiWasmTestWasmErrorIsSharedCrossOriginTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmErrorIsSharedCrossOriginTest, base: ApiWasmTest);

impl ApiWasmTestWasmErrorIsSharedCrossOriginTest {
    pub unsafe fn test_body(&self) {
        let _iscope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        // A fairly minimal Wasm module that produces an error at runtime:
        // it returns {null} from an imported function that's typed to return
        // a non-null reference.
        let expected_message = c"Uncaught TypeError: type incompatibility when transforming from/to JS".p();
        let src = c"let raw = new Uint8Array([  0x00, 0x61, 0x73, 0x6d,  // wasm magic                            \n  0x01, 0x00, 0x00, 0x00,  // wasm version                          \n  0x01, 0x06,              // Type section, length 6                \n  0x01, 0x60,              // 1 type, kind: func                    \n  0x00, 0x01, 0x64, 0x6f,  // 0 params, 1 result: (ref extern)      \n  0x02, 0x07, 0x01,        // Import section, length 7, 1 import    \n  0x01, 0x6d, 0x01, 0x6e,  // 'm' 'n'                               \n  0x00, 0x00,              // kind: function $type0                 \n  0x03, 0x02,              // Function section, length 2            \n  0x01, 0x00,              // 1 function, $type0                    \n  0x07, 0x05, 0x01,        // Export section, length 5, 1 export    \n  0x01, 0x66, 0x00, 0x01,  // 'f': function #1                      \n  0x0a, 0x06, 0x01,        // Code section, length 6, 1 function    \n  0x04, 0x00,              // body size 4, 0 locals                 \n  0x10, 0x00, 0x0b,        // call $m.n; end                        \n]);                                                                 \nlet mod = new WebAssembly.Module(raw.buffer);                       \nlet instance = new WebAssembly.Instance(mod, {m: {n: () => null}}); \ninstance.exports.f();".p();
        self.try_run_js(src);
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"try_catch.HasCaught()",
            547
        );
        let message = try_catch.message();
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(self.isolate(), Local::from_local(message.get()));
            0 == strcmp((*t.live()).deref_mut().raw(), expected_message.raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(*String::Utf8Value(isolate(), message->Get()), expected_message)");
        expect_true_2!(
            message.is_shared_cross_origin(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"message->IsSharedCrossOrigin()",
            551
        );
    }
}

pub static API_WASM_TEST_WASM_ERROR_IS_SHARED_CROSS_ORIGIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_error_is_shared_cross_origin_test_test_info() {
    *API_WASM_TEST_WASM_ERROR_IS_SHARED_CROSS_ORIGIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmErrorIsSharedCrossOrigin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 506)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 506), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 506), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmErrorIsSharedCrossOriginTest>(TestFactoryImpl::<ApiWasmTestWasmErrorIsSharedCrossOriginTest>::new_api_wasm_test_wasm_error_is_shared_cross_origin_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmErrorIsSharedCrossOriginTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_ERROR_IS_SHARED_CROSS_ORIGIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmErrorIsSharedCrossOriginTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmErrorIsSharedCrossOriginTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmErrorIsSharedCrossOriginTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmErrorIsSharedCrossOriginTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmErrorIsSharedCrossOriginTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmErrorIsSharedCrossOriginTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmErrorIsSharedCrossOriginTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_ERROR_IS_SHARED_CROSS_ORIGIN_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmErrorIsSharedCrossOriginTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmErrorIsSharedCrossOriginTestVtable {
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
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmEnableDisableCustomDescriptorsTest, base: ApiWasmTest);

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTest {
    pub unsafe fn test_body(&self) {
        let context_local = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context_local));
        let context = Utils::open_direct_handle_context(context_local.deref());
        // Test enabling/disabling via flag.
        {
            rt::object!(
                flag_descriptors = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_custom_descriptors.p(), true)
            );
            expect_true!(
                self.i_isolate().is_wasm_custom_descriptors_enabled(context),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)",
                563
            );
            // When flag is on, callback return value has no effect.
            self.isolate().set_wasm_custom_descriptors_enabled_callback(
                ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure { _empty: 0 }.to_ptr(),
            );
            expect_true!(
                self.i_isolate().is_wasm_custom_descriptors_enabled(context),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)",
                568
            );
            expect_true!(
                WasmEnabledFeatures::from_isolate(self.i_isolate()).has_custom_descriptors(),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()",
                570
            );
            self.isolate().set_wasm_custom_descriptors_enabled_callback(
                ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_2 { _empty: 0 }.to_ptr(),
            );
            expect_true!(
                self.i_isolate().is_wasm_custom_descriptors_enabled(context),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)",
                573
            );
            expect_true_2!(
                WasmEnabledFeatures::from_isolate(self.i_isolate()).has_custom_descriptors(),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()",
                575
            );
        }
        rt::object!(flag_descriptors = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_custom_descriptors.p(), false));
        expect_false!(
            self.i_isolate().is_wasm_custom_descriptors_enabled(context),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)",
            580
        );
        // Test enabling/disabling via callback.
        self.isolate().set_wasm_custom_descriptors_enabled_callback(
            ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_3 { _empty: 0 }.to_ptr(),
        );
        expect_true!(
            self.i_isolate().is_wasm_custom_descriptors_enabled(context),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)",
            585
        );
        expect_true!(
            WasmEnabledFeatures::from_isolate(self.i_isolate()).has_custom_descriptors(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()",
            587
        );
        {
            // Test that the kill switch overrides any Origin Trial.
            rt::object!(
                flag_kill_switch =
                    FlagScope::<bool>::construct(V8_FLAGS.p().wasm_custom_descriptors_permitted.p(), false)
            );
            expect_false!(
                self.i_isolate().is_wasm_custom_descriptors_enabled(context),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)",
                592
            );
            expect_false_2!(
                WasmEnabledFeatures::from_isolate(self.i_isolate()).has_custom_descriptors(),
                c"../../test/unittests/api/api-wasm-unittest.cc",
                c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()",
                594
            );
        }
        self.isolate().set_wasm_custom_descriptors_enabled_callback(
            ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_4 { _empty: 0 }.to_ptr(),
        );
        expect_false!(
            self.i_isolate().is_wasm_custom_descriptors_enabled(context),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)",
            598
        );
        expect_false_2!(
            WasmEnabledFeatures::from_isolate(self.i_isolate()).has_custom_descriptors(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()",
            600
        );
    }
}

pub static API_WASM_TEST_WASM_ENABLE_DISABLE_CUSTOM_DESCRIPTORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_enable_disable_custom_descriptors_test_test_info() {
    *API_WASM_TEST_WASM_ENABLE_DISABLE_CUSTOM_DESCRIPTORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmEnableDisableCustomDescriptors".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 554)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 554), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 554), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmEnableDisableCustomDescriptorsTest>(TestFactoryImpl::<ApiWasmTestWasmEnableDisableCustomDescriptorsTest>::new_api_wasm_test_wasm_enable_disable_custom_descriptors_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { rt::zeroed!(Self).call(p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_ptr(&self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { rt::zeroed!(Self).call(p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_ptr(&self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Context>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { rt::zeroed!(Self).call(p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_ptr(&self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_4 {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { rt::zeroed!(Self).call(p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_ptr(&self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Context>) -> bool { false }
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_ENABLE_DISABLE_CUSTOM_DESCRIPTORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmEnableDisableCustomDescriptorsTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmEnableDisableCustomDescriptorsTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmEnableDisableCustomDescriptorsTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmEnableDisableCustomDescriptorsTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmEnableDisableCustomDescriptorsTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmEnableDisableCustomDescriptorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_ENABLE_DISABLE_CUSTOM_DESCRIPTORS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmEnableDisableCustomDescriptorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmEnableDisableCustomDescriptorsTestVtable {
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
pub struct ApiWasmTestWasmModuleCompilationBasicTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmModuleCompilationBasicTest, base: ApiWasmTest);

impl ApiWasmTestWasmModuleCompilationBasicTest {
    pub unsafe fn test_body(&self) {
        let _iscope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        // Start compilation.
        rt::object!(
            compilation = WasmModuleCompilation::construct(Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: Ptr::null(),
                source_url: string_view::new()
            }))
        );
        // Pass minimal bytes.
        compilation.on_bytes_received(MINIMAL_WASM_MODULE_BYTES.p().cast(), rt::len(MINIMAL_WASM_MODULE_BYTES.p()));
        // Finish compilation.
        rt::scoped!(
            function<*const __policy_storage, *mut ModuleCachingInterface>,
            no_caching_callback = function::<*const __policy_storage, *mut ModuleCachingInterface>::new()
        );
        let mut module_object = MaybeLocal::<WasmModuleObject>::new();
        compilation.finish(
            self.isolate(),
            no_caching_callback.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut VariantWasmModuleObject>>(rt::function!({
                    let module_object = module_object.p();
                    move |module_or_error: *mut VariantWasmModuleObject| {
                        let mut module_or_error = *module_or_error;
                        check!(
                            holds_alternative::<_, 0>(module_or_error),
                            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
                        );
                        check!(module_object.is_empty(), c"module_object.IsEmpty()");
                        *module_object.m() = MaybeLocal::from_local(*get_mut_2::<Local<WasmModuleObject>, _, 0, ()>(
                            module_or_error.p(),
                        ));
                    }
                }))
                .0,
            ),
        );
        // Execute pending tasks.
        self.empty_message_queues();
        // The callback must have been called without any exception.
        check!(!module_object.is_empty(), c"!module_object.IsEmpty()");
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(!self.isolate().has_pending_exception(), c"!isolate()->HasPendingException()");
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_basic_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmModuleCompilation_Basic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 604)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 604), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 604), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmModuleCompilationBasicTest>(TestFactoryImpl::<ApiWasmTestWasmModuleCompilationBasicTest>::new_api_wasm_test_wasm_module_compilation_basic_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmModuleCompilationBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_MODULE_COMPILATION_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationBasicTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmModuleCompilationBasicTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmModuleCompilationBasicTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmModuleCompilationBasicTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmModuleCompilationBasicTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmModuleCompilationBasicTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmModuleCompilationBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmModuleCompilationBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationBasicTestVtable {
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
pub struct ApiWasmTestWasmModuleCompilationCompileOptionsTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmModuleCompilationCompileOptionsTest, base: ApiWasmTest);

impl ApiWasmTestWasmModuleCompilationCompileOptionsTest {
    pub unsafe fn test_body(&self) {
        let _iscope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        // Imports `charCodeAt` from the "wasm:js-string" builtins module, matching
        // the builtin signature, so it binds at compile time when enabled.
        rt::object!(
            compilation = WasmModuleCompilation::construct(Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::JS_STRING as i32,
                imported_string_constants_module: Ptr::null(),
                source_url: *TEST_BODY_URL.p()
            }))
        );
        let module = self.finish_module_compilation(compilation, span::from_arr::<48>(MODULE_BYTES.p()));
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check_eq!(0, reflected_import_count(self.isolate(), module), c"0 == ReflectedImportCount(isolate(), module)");
        let _cmp: bool = {
            let a = *TEST_BODY_URL.p();
            rt::object!(CompiledWasmModule, t = module.get_compiled_module());
            cmp_eq_impl_string(a, t.source_url())
        };
        rt::check!(_cmp, v8_fatal, c"kUrl == module->GetCompiledModule().source_url()");
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_COMPILE_OPTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_compile_options_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_COMPILE_OPTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmModuleCompilation_CompileOptions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 640)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 640), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 640), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmModuleCompilationCompileOptionsTest>(TestFactoryImpl::<ApiWasmTestWasmModuleCompilationCompileOptionsTest>::new_api_wasm_test_wasm_module_compilation_compile_options_test())).0).release().cast())
    };
}

/// Imports `charCodeAt` from the "wasm:js-string" builtins module, matching
/// the builtin signature, so it binds at compile time when enabled.
pub static MODULE_BYTES: rt::Const<[u8; 48]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    7,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    2,
    EXTERN_REF_CODE,
    I32_CODE,
    1,
    I32_CODE,
    IMPORT_SECTION_CODE as u8,
    29,
    1 & ((1 << 7) - 1),
    14,
    b'w',
    b'a',
    b's',
    b'm',
    b':',
    b'j',
    b's',
    b'-',
    b's',
    b't',
    b'r',
    b'i',
    b'n',
    b'g',
    10,
    b'c',
    b'h',
    b'a',
    b'r',
    b'C',
    b'o',
    b'd',
    b'e',
    b'A',
    b't',
    EXTERNAL_FUNCTION,
    0,
]);

pub static TEST_BODY_URL: rt::Const<string_view> = rt::Const::new(string_view::of(c"file:///test/async-module.wasm"));

impl ApiWasmTestWasmModuleCompilationCompileOptionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_MODULE_COMPILATION_COMPILE_OPTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationCompileOptionsTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmModuleCompilationCompileOptionsTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmModuleCompilationCompileOptionsTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmModuleCompilationCompileOptionsTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmModuleCompilationCompileOptionsTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmModuleCompilationCompileOptionsTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmModuleCompilationCompileOptionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_COMPILE_OPTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmModuleCompilationCompileOptionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationCompileOptionsTestVtable {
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
pub struct ApiWasmTestWasmModuleCompilationSourceUrlTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmModuleCompilationSourceUrlTest, base: ApiWasmTest);

impl ApiWasmTestWasmModuleCompilationSourceUrlTest {
    pub unsafe fn test_body(&self) {
        let _iscope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        // set_url cleanly replaces a URL provided via compile options.
        {
            rt::object!(
                compilation = WasmModuleCompilation::construct(Ptr::to(&mut WasmModuleObjectCompileOptions {
                    builtins: CompileOptionsBuiltins::NONE as i32,
                    imported_string_constants_module: Ptr::null(),
                    source_url: string_view::of(c"file:///test/original.wasm")
                }))
            );
            compilation.set_url(SET_URL.p().data(), 26);
            let module =
                self.finish_module_compilation(compilation, span::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()));
            let _cmp: bool = {
                let a = *SET_URL.p();
                rt::object!(CompiledWasmModule, t = module.get_compiled_module());
                cmp_eq_impl_string(a, t.source_url())
            };
            rt::check!(_cmp, v8_fatal, c"kSetUrl == module->GetCompiledModule().source_url()");
        }
        // Without a URL, a wasm:// URL is synthesized even for the same module bytes.
        {
            rt::object!(
                compilation = WasmModuleCompilation::construct(Ptr::to(&mut WasmModuleObjectCompileOptions {
                    builtins: CompileOptionsBuiltins::NONE as i32,
                    imported_string_constants_module: Ptr::null(),
                    source_url: string_view::new()
                }))
            );
            let module =
                self.finish_module_compilation(compilation, span::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()));
            let _cmp: bool = {
                rt::temp!(t, CompiledWasmModule);
                module.get_compiled_module(t.p());
                0 == t.live().source_url().find_str(c"wasm://wasm/".p(), 0)
            };
            rt::check!(_cmp, v8_fatal, c"0u == module->GetCompiledModule().source_url().find(\"wasm://wasm/\")");
        }
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_SOURCE_URL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_source_url_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_SOURCE_URL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmModuleCompilation_SourceUrl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 669)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 669), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 669), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmModuleCompilationSourceUrlTest>(TestFactoryImpl::<ApiWasmTestWasmModuleCompilationSourceUrlTest>::new_api_wasm_test_wasm_module_compilation_source_url_test())).0).release().cast())
    };
}

pub static SET_URL: rt::Const<string_view> = rt::Const::new(string_view::of(c"file:///test/replaced.wasm"));

impl ApiWasmTestWasmModuleCompilationSourceUrlTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_MODULE_COMPILATION_SOURCE_URL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationSourceUrlTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmModuleCompilationSourceUrlTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmModuleCompilationSourceUrlTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmModuleCompilationSourceUrlTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmModuleCompilationSourceUrlTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmModuleCompilationSourceUrlTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmModuleCompilationSourceUrlTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_SOURCE_URL_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmModuleCompilationSourceUrlTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationSourceUrlTestVtable {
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
pub struct ApiWasmTestGetWasmMemoryReservationSizeInBytesTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestGetWasmMemoryReservationSizeInBytesTest, base: ApiWasmTest);

impl ApiWasmTestGetWasmMemoryReservationSizeInBytesTest {
    pub unsafe fn test_body(&self) {
        let capacity: usize = 64 * 1024; // 64 KiB
        let reservation = V8::get_wasm_memory_reservation_size_in_bytes(WasmMemoryType::Memory32, capacity);
        let reservation64 = V8::get_wasm_memory_reservation_size_in_bytes(WasmMemoryType::Memory64, capacity);
        expect_ge_3!(
            reservation.p(),
            capacity.p(),
            c"reservation",
            c"kCapacity",
            c"../../test/unittests/api/api-wasm-unittest.cc",
            705
        );
        expect_ge_5!(
            reservation64.p(),
            capacity.p(),
            c"reservation64",
            c"kCapacity",
            c"../../test/unittests/api/api-wasm-unittest.cc",
            706
        );
    }
}

pub static API_WASM_TEST_GET_WASM_MEMORY_RESERVATION_SIZE_IN_BYTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_get_wasm_memory_reservation_size_in_bytes_test_test_info() {
    *API_WASM_TEST_GET_WASM_MEMORY_RESERVATION_SIZE_IN_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetWasmMemoryReservationSizeInBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 697)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 697), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 697), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestGetWasmMemoryReservationSizeInBytesTest>(TestFactoryImpl::<ApiWasmTestGetWasmMemoryReservationSizeInBytesTest>::new_api_wasm_test_get_wasm_memory_reservation_size_in_bytes_test())).0).release().cast())
    };
}

impl ApiWasmTestGetWasmMemoryReservationSizeInBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_GET_WASM_MEMORY_RESERVATION_SIZE_IN_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestGetWasmMemoryReservationSizeInBytesTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestGetWasmMemoryReservationSizeInBytesTest),
    pub delete: unsafe fn(*mut ApiWasmTestGetWasmMemoryReservationSizeInBytesTest),
    pub set_up: unsafe fn(*mut ApiWasmTestGetWasmMemoryReservationSizeInBytesTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestGetWasmMemoryReservationSizeInBytesTest),
    pub test_body: unsafe fn(*mut ApiWasmTestGetWasmMemoryReservationSizeInBytesTest),
    pub setup: unsafe fn(*mut ApiWasmTestGetWasmMemoryReservationSizeInBytesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_GET_WASM_MEMORY_RESERVATION_SIZE_IN_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestGetWasmMemoryReservationSizeInBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestGetWasmMemoryReservationSizeInBytesTestVtable {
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
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmModuleCompilationMultiThreadedTest, base: ApiWasmTest);

impl ApiWasmTestWasmModuleCompilationMultiThreadedTest {
    pub unsafe fn test_body(&self) {
        // The module we are about to compile. It contains two functions, each
        // returning a constant.
        if MODULE_BYTES_GUARD.begin() {
            *TEST_BODY_MODULE_BYTES.start().m() = [
                WASM_MAGIC as u8,
                (WASM_MAGIC >> 8) as u8,
                (WASM_MAGIC >> 16) as u8,
                (WASM_MAGIC >> 24) as u8,
                WASM_VERSION as u8,
                (WASM_VERSION >> 8) as u8,
                (WASM_VERSION >> 16) as u8,
                (WASM_VERSION >> 24) as u8,
                TYPE_SECTION_CODE as u8,
                5,
                entry_count!(),
                WASM_FUNCTION_TYPE_CODE,
                0,
                1,
                I32_CODE,
                FUNCTION_SECTION_CODE as u8,
                3,
                2 & (1u8 << 7).wrapping_sub(1),
                sig_index!(),
                sig_index!(),
                CODE_SECTION_CODE as u8,
                11,
                2 & (1u8 << 7).wrapping_sub(1),
                4,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
                4,
                0,
                EXPR_I32_CONST as u8,
                2 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
            ];
            MODULE_BYTES_GUARD.end();
        }
        let mut remaining_bytes = vector_of_2::<u8, 33>(TEST_BODY_MODULE_BYTES.p());
        let mut next_split = rt::room!(ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5);
        next_split.remaining_bytes = remaining_bytes.p();
        next_split.rng.construct_with_seed(V8_FLAGS.random_seed.to_value() as isize);
        let mut bytes_0 = next_split.call();
        let mut bytes_1 = next_split.call();
        // We spawn multiple threads to start compilation and deliver the bytes in
        // pieces from multiple threads. Eventually the foreground task will finish
        // compilation.
        let mut next_step = atomic::<i32, __atomic_base<i32>>::from_value(0);
        rt::scoped!(unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>, compilation = unique_ptr::<WasmModuleCompilation, default_delete<WasmModuleCompilation>>::new());
        let mut threads = rt::room!([thread; 4]);
        {
            let mut t = rt::room!(ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure);
            let mut t_2 = rt::room!(ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2);
            let mut t_3 = rt::room!(ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3);
            threads.p().cast::<thread>().construct_from_test_body_closure({
                t = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure {
                    compilation: compilation.p(),
                    next_step: next_step.p(),
                };
                t.p()
            });
            threads.p().cast::<thread>().add(1).construct_from_test_body_closure_2({
                t_2 = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
                    next_step: next_step.p(),
                    compilation: compilation.p(),
                    bytes_0: bytes_0.p(),
                };
                t_2.p()
            });
            threads.p().cast::<thread>().add(2).construct_from_test_body_closure_3({
                t_3 = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
                    next_step: next_step.p(),
                    compilation: compilation.p(),
                    bytes_1: bytes_1.p(),
                };
                t_3.p()
            });
            threads.p().cast::<thread>().add(3).construct_from_test_body_closure_4(Ptr::to(
                &mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
                    next_step: next_step.p(),
                    compilation: compilation.p(),
                    remaining_bytes: remaining_bytes.p(),
                },
            ));
        }
        let _threads = rt::guard(threads.p());
        // Wait for background work to finish.
        while next_step.load(MEMORY_ORDER_ACQUIRE) != 4 {}
        let _iscope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        // Finish compilation from foreground.
        rt::scoped!(
            function<*const __policy_storage, *mut ModuleCachingInterface>,
            no_caching_callback = function::<*const __policy_storage, *mut ModuleCachingInterface>::new()
        );
        let mut module_object = MaybeLocal::<WasmModuleObject>::new();
        compilation.finish(
            self.isolate(),
            no_caching_callback.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut VariantWasmModuleObject>>(rt::function!({
                    let module_object = module_object.p();
                    move |module_or_error: *mut VariantWasmModuleObject| {
                        let mut module_or_error = *module_or_error;
                        check!(
                            holds_alternative::<_, 0>(module_or_error),
                            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
                        );
                        check!(module_object.is_empty(), c"module_object.IsEmpty()");
                        *module_object.m() = MaybeLocal::from_local(*get_mut_2::<Local<WasmModuleObject>, _, 0, ()>(
                            module_or_error.p(),
                        ));
                    }
                }))
                .0,
            ),
        );
        // Execute pending tasks.
        self.empty_message_queues();
        // The callback must have been called without any exception.
        check!(!module_object.is_empty(), c"!module_object.IsEmpty()");
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(!self.isolate().has_pending_exception(), c"!isolate()->HasPendingException()");
        // Join all background threads before finishing.
        for t in rt::each_in(threads.p()) {
            join(t.raw());
        }
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_MULTI_THREADED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_multi_threaded_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_MULTI_THREADED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmModuleCompilation_MultiThreaded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 713)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 713), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 713), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmModuleCompilationMultiThreadedTest>(TestFactoryImpl::<ApiWasmTestWasmModuleCompilationMultiThreadedTest>::new_api_wasm_test_wasm_module_compilation_multi_threaded_test())).0).release().cast())
    };
}

/// The module we are about to compile. It contains two functions, each
/// returning a constant.
pub static TEST_BODY_MODULE_BYTES: rt::Late<[u8; 33]> = rt::Late::zeroed();

pub static MODULE_BYTES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5 {
    pub remaining_bytes: Ptr<Vector<u8>>,
    pub rng: RandomNumberGenerator,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(&self) -> Vector<u8> {
        if self.remaining_bytes.empty() {
            return Vector::new();
        }
        let split = self.rng.next_int_with_max(self.remaining_bytes.size() as i32) as usize;
        let split_bytes = self.remaining_bytes.sub_vector(0, split);
        self.remaining_bytes.add_assign(split);
        split_bytes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure {
    /// Start compilation.
    pub compilation: Ptr<unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>>,
    pub next_step: Ptr<atomic<i32, __atomic_base<i32>>>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        // Start compilation.
        self.compilation.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_wasm_module_compilation(Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: Ptr::null(),
                source_url: string_view::new(),
            })))
            .0,
        ));
        self.next_step.store(1, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
    pub next_step: Ptr<atomic<i32, __atomic_base<i32>>>,
    /// Deliver first split of the module bytes.
    pub compilation: Ptr<unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>>,
    pub bytes_0: Ptr<Vector<u8>>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        while self.next_step.load(MEMORY_ORDER_ACQUIRE) != 1 {}
        // Deliver first split of the module bytes.
        self.compilation.on_bytes_received(self.bytes_0.data(), self.bytes_0.size());
        self.next_step.store(2, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
    pub next_step: Ptr<atomic<i32, __atomic_base<i32>>>,
    /// Deliver second split of the module bytes.
    pub compilation: Ptr<unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>>,
    pub bytes_1: Ptr<Vector<u8>>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        while self.next_step.load(MEMORY_ORDER_ACQUIRE) != 2 {}
        // Deliver second split of the module bytes.
        self.compilation.on_bytes_received(self.bytes_1.data(), self.bytes_1.size());
        self.next_step.store(3, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
    pub next_step: Ptr<atomic<i32, __atomic_base<i32>>>,
    /// Deliver remaining module bytes.
    pub compilation: Ptr<unique_ptr<WasmModuleCompilation, default_delete<WasmModuleCompilation>>>,
    pub remaining_bytes: Ptr<Vector<u8>>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(&self) {
        while self.next_step.load(MEMORY_ORDER_ACQUIRE) != 3 {}
        // Deliver remaining module bytes.
        self.compilation.on_bytes_received(self.remaining_bytes.data(), self.remaining_bytes.size());
        self.next_step.store(4, MEMORY_ORDER_RELEASE);
    }
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_MODULE_COMPILATION_MULTI_THREADED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmModuleCompilationMultiThreadedTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmModuleCompilationMultiThreadedTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmModuleCompilationMultiThreadedTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmModuleCompilationMultiThreadedTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmModuleCompilationMultiThreadedTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmModuleCompilationMultiThreadedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_MULTI_THREADED_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmModuleCompilationMultiThreadedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationMultiThreadedTestVtable {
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
pub struct ApiWasmTestWasmMemoryObjectGetBufferTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestWasmMemoryObjectGetBufferTest, base: ApiWasmTest);

impl ApiWasmTestWasmMemoryObjectGetBufferTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let unshared_memory = self.run_js(c"new WebAssembly.Memory({initial: 1})".p()).as_wasm_memory_object();
        let unshared_buffer = unshared_memory.get_buffer();
        expect_true!(
            unshared_buffer.is_array_buffer_base(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"unshared_buffer->IsArrayBufferBase()",
            813
        );
        expect_true!(
            unshared_buffer.is_array_buffer(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"unshared_buffer->IsArrayBuffer()",
            814
        );
        expect_false!(
            unshared_buffer.is_shared_array_buffer(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"unshared_buffer->IsSharedArrayBuffer()",
            815
        );
        expect_false!(
            unshared_buffer.is_shared(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"unshared_buffer->IsShared()",
            816
        );
        let shared_memory =
            self.run_js(c"new WebAssembly.Memory({initial: 1, maximum: 1, shared: true})".p()).as_wasm_memory_object();
        let shared_buffer = shared_memory.get_buffer();
        expect_true!(
            shared_buffer.is_array_buffer_base(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"shared_buffer->IsArrayBufferBase()",
            822
        );
        expect_false!(
            shared_buffer.is_array_buffer(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"shared_buffer->IsArrayBuffer()",
            823
        );
        expect_true!(
            shared_buffer.is_shared_array_buffer(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"shared_buffer->IsSharedArrayBuffer()",
            824
        );
        expect_true!(
            shared_buffer.is_shared(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"shared_buffer->IsShared()",
            825
        );
        expect_true!(
            unshared_memory.buffer().is_array_buffer(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"unshared_memory->Buffer()->IsArrayBuffer()",
            828
        );
        expect_true_2!(
            shared_memory.buffer().is_shared_array_buffer(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"shared_memory->Buffer()->IsSharedArrayBuffer()",
            829
        );
    }
}

pub static API_WASM_TEST_WASM_MEMORY_OBJECT_GET_BUFFER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_memory_object_get_buffer_test_test_info() {
    *API_WASM_TEST_WASM_MEMORY_OBJECT_GET_BUFFER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmMemoryObjectGetBuffer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 805)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 805), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 805), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestWasmMemoryObjectGetBufferTest>(TestFactoryImpl::<ApiWasmTestWasmMemoryObjectGetBufferTest>::new_api_wasm_test_wasm_memory_object_get_buffer_test())).0).release().cast())
    };
}

impl ApiWasmTestWasmMemoryObjectGetBufferTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_WASM_MEMORY_OBJECT_GET_BUFFER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmMemoryObjectGetBufferTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestWasmMemoryObjectGetBufferTest),
    pub delete: unsafe fn(*mut ApiWasmTestWasmMemoryObjectGetBufferTest),
    pub set_up: unsafe fn(*mut ApiWasmTestWasmMemoryObjectGetBufferTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestWasmMemoryObjectGetBufferTest),
    pub test_body: unsafe fn(*mut ApiWasmTestWasmMemoryObjectGetBufferTest),
    pub setup: unsafe fn(*mut ApiWasmTestWasmMemoryObjectGetBufferTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_WASM_MEMORY_OBJECT_GET_BUFFER_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestWasmMemoryObjectGetBufferTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestWasmMemoryObjectGetBufferTestVtable {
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
pub struct ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest {
    pub base: ApiWasmTest,
}

rt::derives!(ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest, base: ApiWasmTest);

impl ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(OwnedBuffer, empty_buffer = OwnedBuffer::new());
        expect_true!(
            empty_buffer.empty(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"empty_buffer.empty()",
            835
        );
        expect_true!(
            empty_buffer.as_span().empty(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"empty_buffer.as_span().empty()",
            836
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8_const(c"nullptr".p(), c"empty_buffer.as_span().data()".p(), Ptr::null(), empty_buffer.as_span().data()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".p(),
                        837,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            backing = make_unique_with_n::<u8>(rt::len(TEST_BODY_PAYLOAD.p()))
        );
        copy::<_, _, u8>(begin::<u8, 4>(TEST_BODY_PAYLOAD.p()), end::<u8, 4>(TEST_BODY_PAYLOAD.p()), backing.get());
        let raw_ptr = backing.get();
        rt::scoped!(
            OwnedBuffer,
            owned = OwnedBuffer::with_buffer(
                UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::from_u8(backing.p()),
                rt::len(TEST_BODY_PAYLOAD.p())
            )
        );
        expect_false!(owned.empty(), c"../../test/unittests/api/api-wasm-unittest.cc", c"owned.empty()", 849);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_str_str(c"raw_ptr".p(), c"owned.as_span().data()".p(), raw_ptr.p(), Ptr::to(&mut owned.as_span().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".p(),
                        850,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut rt::len(TEST_BODY_PAYLOAD.p())),
            Ptr::to(&mut owned.as_span().size()),
            usize,
            usize,
            c"sizeof(kPayload)",
            c"owned.as_span().size()",
            c"../../test/unittests/api/api-wasm-unittest.cc",
            851
        );
        expect_true!(
            EQUAL.call(
                TEST_BODY_PAYLOAD.p(),
                owned.as_span(),
                RangesEqualTo { _empty: 0 },
                identity { _empty: 0 },
                identity { _empty: 0 }
            ),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"std::ranges::equal(kPayload, owned.as_span())",
            852
        );
        // Move construction transfers ownership and leaves the source empty.
        rt::scoped!(OwnedBuffer, move_constructed = OwnedBuffer::new_move(owned.p()));
        expect_true!(owned.empty(), c"../../test/unittests/api/api-wasm-unittest.cc", c"owned.empty()", 856);
        expect_true!(
            owned.as_span().empty(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"owned.as_span().empty()",
            857
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8_const(c"nullptr".p(), c"owned.as_span().data()".p(), Ptr::null(), owned.as_span().data()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".p(),
                        858,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_str_str(c"raw_ptr".p(), c"move_constructed.as_span().data()".p(), raw_ptr.p(), Ptr::to(&mut move_constructed.as_span().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".p(),
                        859,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut rt::len(TEST_BODY_PAYLOAD.p())),
            Ptr::to(&mut move_constructed.as_span().size()),
            usize,
            usize,
            c"sizeof(kPayload)",
            c"move_constructed.as_span().size()",
            c"../../test/unittests/api/api-wasm-unittest.cc",
            860
        );
        // Move assignment also leaves the source empty.
        rt::scoped!(OwnedBuffer, move_assigned = OwnedBuffer::new());
        move_assigned.assign_move(move_constructed.p());
        expect_true!(
            move_constructed.empty(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"move_constructed.empty()",
            865
        );
        expect_true!(
            move_constructed.as_span().empty(),
            c"../../test/unittests/api/api-wasm-unittest.cc",
            c"move_constructed.as_span().empty()",
            866
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8_const(c"nullptr".p(), c"move_constructed.as_span().data()".p(), Ptr::null(), move_constructed.as_span().data()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".p(),
                        867,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_str_str(c"raw_ptr".p(), c"move_assigned.as_span().data()".p(), raw_ptr.p(), Ptr::to(&mut move_assigned.as_span().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".p(),
                        868,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut rt::len(TEST_BODY_PAYLOAD.p())),
            Ptr::to(&mut move_assigned.as_span().size()),
            usize,
            usize,
            c"sizeof(kPayload)",
            c"move_assigned.as_span().size()",
            c"../../test/unittests/api/api-wasm-unittest.cc",
            869
        );
    }
}

pub static API_WASM_TEST_OWNED_BUFFER_SPAN_AND_MOVE_SEMANTICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_owned_buffer_span_and_move_semantics_test_test_info() {
    *API_WASM_TEST_OWNED_BUFFER_SPAN_AND_MOVE_SEMANTICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiWasmTest".p(), rt::zeroed!(allocator<i8>))).0), c"OwnedBufferSpanAndMoveSemantics".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-wasm-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 833)).0), get_type_id_api_wasm_test(), SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 833), SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-wasm-unittest.cc".p(), 833), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiWasmTestOwnedBufferSpanAndMoveSemanticsTest>(TestFactoryImpl::<ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest>::new_api_wasm_test_owned_buffer_span_and_move_semantics_test())).0).release().cast())
    };
}

pub static TEST_BODY_PAYLOAD: rt::Const<[u8; 4]> = rt::Const::new([10, 20, 30, 40]);

impl ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiWasmTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_WASM_TEST_OWNED_BUFFER_SPAN_AND_MOVE_SEMANTICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiWasmTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestOwnedBufferSpanAndMoveSemanticsTestVtable {
    pub destroy: unsafe fn(*mut ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest),
    pub delete: unsafe fn(*mut ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest),
    pub set_up: unsafe fn(*mut ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest),
    pub tear_down: unsafe fn(*mut ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest),
    pub test_body: unsafe fn(*mut ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest),
    pub setup: unsafe fn(*mut ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_WASM_TEST_OWNED_BUFFER_SPAN_AND_MOVE_SEMANTICS_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTestOwnedBufferSpanAndMoveSemanticsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiWasmTestOwnedBufferSpanAndMoveSemanticsTestVtable {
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
