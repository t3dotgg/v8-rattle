// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-wasm-unittest.cc

use crate::experimental::redline::commands::roundtrip_command;
use crate::imports::{join, strcmp};
use crate::include::v8_message;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::{V8, WasmMemoryType};
use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_promise::{Promise, PromiseState};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    CompileOptionsBuiltins, CompiledWasmModule, ModuleCachingInterface, OwnedBuffer, WasmMemoryObject,
    WasmModuleCompilation, WasmModuleObject, WasmModuleObjectCompileOptions, WasmStreaming,
};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::algorithm::{EQUAL, copy_ptr};
use crate::lib::atomic::{AtomicBaseI32, AtomicI32, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE};
use crate::lib::functional::{RangesEqualTo, __policy_storage, function, identity};
use crate::lib::iterator::{begin_const, end_const};
use crate::lib::memory::{
    UniquePtrApiWasmTestGetWasmMemoryReservationSizeInBytesTest,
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
    UniquePtrU8ArrayConst, UniquePtrU8ArrayU8, UniquePtrWasmModuleCompilation, allocator, eq_x, make_unique,
    make_unique_6, make_unique_with_n, shared_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::thread::thread;
use crate::lib::utility::PairPromise;
use crate::lib::variant::{VariantValue, get_3, holds_alternative_2};
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{
    check, check_eq, check_not_null, cmp_eq_impl_i32, cmp_eq_impl_usize, cmp_eq_impl_usize_2, cmp_ne_impl_usize,
    v8_fatal,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, vector_of_array_2};
use crate::src::builtins::builtins_array_gen;
use crate::src::copies::base::logging::cmp_eq_impl_promise_state;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::js_array::JSArray;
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
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_usize_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_api_wasm_test;
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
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

pub static WASM_STREAMING_CALLBACK_GOT_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static WASM_STREAMING_DATA_GOT_COLLECTED: rt::Global<bool> = rt::Global::new(false);

/// The bytes of a minimal WebAssembly module.
pub static MINIMAL_WASM_MODULE_BYTES: rt::Const<[u8; 8]> = rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl ApiWasmTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const API_WASM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn test_wasm_streaming(
        this: *mut Self,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        expected_state: PromiseState,
    ) {
        Isolate::set_wasm_streaming_callback(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            callback,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Call {WebAssembly.compileStreaming} with {null} as parameter. The
        // parameter is only really processed by the embedder, so for this test the
        // value is irrelevant.
        let promise = Local::<Promise>::cast(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"WebAssembly.compileStreaming(null)".as_ptr(),
        ));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _cmp =
            cmp_eq_impl_promise_state(expected_state, Promise::state(Local::<Promise>::arrow(&raw const promise)));
        rt::check!(_cmp, v8_fatal, c"expected_state == promise->State()");
    }

    #[inline]
    pub unsafe fn finish_module_compilation(
        this: *mut Self,
        compilation: *mut WasmModuleCompilation,
        bytes: span<u8, *const u8>,
    ) -> Local<WasmModuleObject> {
        WasmModuleCompilation::on_bytes_received(compilation, bytes.data(), bytes.size());
        // The resolution callback runs within a separate task with its own
        // HandleScope, so persist the result in a Global.
        rt::scoped!(Global<WasmModuleObject>, module_object = Global::<WasmModuleObject>::new());
        {
            rt::temp!(t, function<*const __policy_storage, *mut ModuleCachingInterface>);
            rt::temp!(t_2, function<*const __policy_storage, *mut VariantValue>);
            WasmModuleCompilation::finish(compilation, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
                *t.p() = function::<*const __policy_storage, *mut ModuleCachingInterface>::new();
                t.live()
            }, {
                function::<*const __policy_storage, *mut VariantValue>::construct::<FinishModuleCompilationClosure>(t_2.p(), FinishModuleCompilationClosure { this_: this, module_object: &raw mut module_object });
                t_2.live()
            });
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        check!(!module_object.base.base.is_empty(), c"!module_object.IsEmpty()");
        PersistentBase::<WasmModuleObject>::get(
            &raw const module_object.base,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishModuleCompilationClosure {
    pub this_: *mut ApiWasmTest,
    pub module_object: *mut Global<WasmModuleObject>,
}

impl FinishModuleCompilationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module_or_error: VariantValue) {
        check!(
            holds_alternative_2::<Local<WasmModuleObject>, Local<Value>, 0>(module_or_error),
            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
        );
        PersistentBase::<WasmModuleObject>::reset_with_isolate(
            (*this).module_object as *mut PersistentBase<WasmModuleObject>,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                (*this).this_
                    as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
            ),
            get_3::<Local<WasmModuleObject>, Local<Value>, Local<WasmModuleObject>, 0>(&raw mut module_or_error),
        );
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestVtable {
        destroy: ApiWasmTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl builtins_array_gen::Call<VariantValue, ()> for FinishModuleCompilationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, module_or_error: VariantValue) {
        FinishModuleCompilationClosure::call(this, module_or_error)
    }
}

pub unsafe fn wasm_streaming_test_finalizer(data: *const WeakCallbackInfo<(), rt::c_void>) {
    check!(!*WASM_STREAMING_DATA_GOT_COLLECTED.p(), c"!wasm_streaming_data_got_collected");
    *WASM_STREAMING_DATA_GOT_COLLECTED.p() = true;
    GlobalHandles::destroy_with_location(WeakCallbackInfo::<(), rt::c_void>::get_parameter(data) as *mut usize);
}

pub unsafe fn wasm_streaming_callback_test_callback_is_called(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(!*WASM_STREAMING_CALLBACK_GOT_CALLED.p(), c"!wasm_streaming_callback_got_called");
    *WASM_STREAMING_CALLBACK_GOT_CALLED.p() = true;
    let global_handle = GlobalHandles::create_object(
        isolate::Isolate::global_handles(FunctionCallbackInfo::<Value>::get_isolate(info) as *const isolate::Isolate),
        Utils::open_direct_handle_data(Local::<Data>::deref(&FunctionCallbackInfo::<Value>::data_v2(info)))
            .deref_object(),
    );
    GlobalHandles::make_weak_usize(
        global_handle.base.location(),
        global_handle.base.location() as *mut rt::c_void,
        Some(wasm_streaming_test_finalizer),
        WeakCallbackType::Parameter,
    );
}

pub unsafe fn wasm_streaming_callback_test_finish_with_success(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    WasmStreaming::on_bytes_received(
        streaming.arrow(),
        MINIMAL_WASM_MODULE_BYTES.p() as *const u8,
        rt::len(MINIMAL_WASM_MODULE_BYTES.p()),
    );
    WasmStreaming::finish(
        streaming.arrow(),
        &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
    );
}

pub unsafe fn wasm_streaming_callback_test_finish_with_failure(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    WasmStreaming::finish(
        streaming.arrow(),
        &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
    );
}

pub unsafe fn wasm_streaming_callback_test_abort_with_reject(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    WasmStreaming::abort(
        streaming.arrow(),
        MaybeLocal::<Value>::from_local_2::<Object>(Object::make(FunctionCallbackInfo::<Value>::get_isolate(info))),
    );
}

pub unsafe fn wasm_streaming_callback_test_abort_no_reject(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    WasmStreaming::abort(streaming.arrow(), MaybeLocal::<Value>::new());
}

pub unsafe fn wasm_streaming_callback_test_on_bytes_received(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    // The first bytes of the WebAssembly magic word.
    WasmStreaming::on_bytes_received(
        streaming.arrow(),
        WASM_STREAMING_CALLBACK_TEST_ON_BYTES_RECEIVED_BYTES.p() as *const u8,
        rt::len(WASM_STREAMING_CALLBACK_TEST_ON_BYTES_RECEIVED_BYTES.p()),
    );
}

/// The first bytes of the WebAssembly magic word.
pub static WASM_STREAMING_CALLBACK_TEST_ON_BYTES_RECEIVED_BYTES: rt::Const<[u8; 3]> = rt::Const::new([0, 0x61, 0x73]);

pub unsafe fn wasm_streaming_more_functions_can_be_serialized_callback(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    {
        rt::temp!(t, function<*const __policy_storage, *mut CompiledWasmModule>);
        WasmStreaming::set_more_functions_can_be_serialized_callback(streaming.arrow(), {
            function::<*const __policy_storage, *mut CompiledWasmModule>::construct::<
                WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure,
            >(t.p(), WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure { _empty: 0 });
            t.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure {
    pub _empty: u8,
}

impl WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut CompiledWasmModule) {}
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, p1: *mut T);
}

impl Call<CompiledWasmModule> for WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *mut CompiledWasmModule) {
        WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure::call(this, p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingCallbackTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmStreamingCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        ApiWasmTest::test_wasm_streaming(
            this as *mut ApiWasmTest,
            Some(wasm_streaming_callback_test_callback_is_called),
            PromiseState::Pending,
        );
        check!(*WASM_STREAMING_CALLBACK_GOT_CALLED.p(), c"wasm_streaming_callback_got_called");
        {
            // We need to invoke GC without stack, otherwise the WasmStreaming data may
            // not be reclaimed.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(
                    isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                )
            );
            invoke_memory_reducing_major_gcs(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ));
        }
        check!(*WASM_STREAMING_DATA_GOT_COLLECTED.p(), c"wasm_streaming_data_got_collected");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingCallbackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                151,
            ),
            UniquePtrApiWasmTestWasmStreamingCallbackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingCallbackTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingCallbackTest>::new_api_wasm_test_wasm_streaming_callback_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmStreamingCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_CALLBACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingCallbackTestVtable {
        destroy: ApiWasmTestWasmStreamingCallbackTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingOnBytesReceivedTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmStreamingOnBytesReceivedTest {
    pub unsafe fn test_body(this: *mut Self) {
        ApiWasmTest::test_wasm_streaming(
            this as *mut ApiWasmTest,
            Some(wasm_streaming_callback_test_on_bytes_received),
            PromiseState::Pending,
        );
    }
}

pub static API_WASM_TEST_WASM_STREAMING_ON_BYTES_RECEIVED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_on_bytes_received_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_ON_BYTES_RECEIVED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingOnBytesReceivedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingOnBytesReceived".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                165,
            ),
            UniquePtrApiWasmTestWasmStreamingOnBytesReceivedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingOnBytesReceivedTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingOnBytesReceivedTest>::new_api_wasm_test_wasm_streaming_on_bytes_received_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmStreamingOnBytesReceivedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_ON_BYTES_RECEIVED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingOnBytesReceivedTestVtable {
        destroy: ApiWasmTestWasmStreamingOnBytesReceivedTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingOnBytesReceivedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingOnBytesReceivedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishWithSuccessTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmStreamingFinishWithSuccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        ApiWasmTest::test_wasm_streaming(
            this as *mut ApiWasmTest,
            Some(wasm_streaming_callback_test_finish_with_success),
            PromiseState::Fulfilled,
        );
    }
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_WITH_SUCCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_finish_with_success_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_FINISH_WITH_SUCCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingFinishWithSuccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingFinishWithSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    170,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                170,
            ),
            UniquePtrApiWasmTestWasmStreamingFinishWithSuccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingFinishWithSuccessTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingFinishWithSuccessTest>::new_api_wasm_test_wasm_streaming_finish_with_success_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmStreamingFinishWithSuccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_FINISH_WITH_SUCCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingFinishWithSuccessTestVtable {
        destroy: ApiWasmTestWasmStreamingFinishWithSuccessTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingFinishWithSuccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingFinishWithSuccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishWithFailureTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmStreamingFinishWithFailureTest {
    pub unsafe fn test_body(this: *mut Self) {
        ApiWasmTest::test_wasm_streaming(
            this as *mut ApiWasmTest,
            Some(wasm_streaming_callback_test_finish_with_failure),
            PromiseState::Rejected,
        );
    }
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_WITH_FAILURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_finish_with_failure_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_FINISH_WITH_FAILURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingFinishWithFailureTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingFinishWithFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrApiWasmTestWasmStreamingFinishWithFailureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingFinishWithFailureTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingFinishWithFailureTest>::new_api_wasm_test_wasm_streaming_finish_with_failure_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmStreamingFinishWithFailureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_FINISH_WITH_FAILURE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingFinishWithFailureTestVtable {
        destroy: ApiWasmTestWasmStreamingFinishWithFailureTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingFinishWithFailureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingFinishWithFailureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingAbortWithRejectTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmStreamingAbortWithRejectTest {
    pub unsafe fn test_body(this: *mut Self) {
        ApiWasmTest::test_wasm_streaming(
            this as *mut ApiWasmTest,
            Some(wasm_streaming_callback_test_abort_with_reject),
            PromiseState::Rejected,
        );
    }
}

pub static API_WASM_TEST_WASM_STREAMING_ABORT_WITH_REJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_abort_with_reject_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_ABORT_WITH_REJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingAbortWithRejectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingAbortWithReject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                180,
            ),
            UniquePtrApiWasmTestWasmStreamingAbortWithRejectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingAbortWithRejectTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingAbortWithRejectTest>::new_api_wasm_test_wasm_streaming_abort_with_reject_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmStreamingAbortWithRejectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_ABORT_WITH_REJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingAbortWithRejectTestVtable {
        destroy: ApiWasmTestWasmStreamingAbortWithRejectTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingAbortWithRejectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingAbortWithRejectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingAbortWithoutRejectTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmStreamingAbortWithoutRejectTest {
    pub unsafe fn test_body(this: *mut Self) {
        ApiWasmTest::test_wasm_streaming(
            this as *mut ApiWasmTest,
            Some(wasm_streaming_callback_test_abort_no_reject),
            PromiseState::Pending,
        );
    }
}

pub static API_WASM_TEST_WASM_STREAMING_ABORT_WITHOUT_REJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_abort_without_reject_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_ABORT_WITHOUT_REJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingAbortWithoutRejectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingAbortWithoutReject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    185,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                185,
            ),
            UniquePtrApiWasmTestWasmStreamingAbortWithoutRejectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingAbortWithoutRejectTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingAbortWithoutRejectTest>::new_api_wasm_test_wasm_streaming_abort_without_reject_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmStreamingAbortWithoutRejectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_ABORT_WITHOUT_REJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingAbortWithoutRejectTestVtable {
        destroy: ApiWasmTestWasmStreamingAbortWithoutRejectTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingAbortWithoutRejectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingAbortWithoutRejectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static G_CAPTURED_STREAMING: rt::Global<*mut shared_ptr<WasmStreaming>> =
    rt::Global::new(std::ptr::null_mut::<shared_ptr<WasmStreaming>>());

pub unsafe fn capture_wasm_streaming_callback(info: *const FunctionCallbackInfo<Value>) {
    check_not_null!(*G_CAPTURED_STREAMING.p(), c"(g_captured_streaming) != nullptr");
    rt::check!(
        eq_x::<WasmStreaming>(**G_CAPTURED_STREAMING.p(), std::ptr::null_mut::<rt::c_void>()),
        v8_fatal,
        c"(*g_captured_streaming) == nullptr"
    );
    {
        rt::temp!(t, shared_ptr<WasmStreaming>);
        *t.p() = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info),
        );
        let a = t.live();
        <shared_ptr<WasmStreaming>>::assign_move(*G_CAPTURED_STREAMING.p(), a);
    }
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

impl ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_cache = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_native_module_cache, false));
        Isolate::set_wasm_streaming_callback(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(capture_wasm_streaming_callback),
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let start_streaming = ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure_2 { this_: this };
        // 1. WebAssembly.instantiateStreaming (OnFinishedStream): import getter must
        // not run synchronously inside WasmStreaming::finish.
        {
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"globalThis.ranImportGetter = false;".as_ptr(),
            );
            rt::scoped!(PairPromise, parts = ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure_2::call(&raw const start_streaming, c"WebAssembly.instantiateStreaming(null, {a: {get x() { globalThis.ranImportGetter = true; return () => {}; }}})".as_ptr()));
            let promise = &raw mut parts.first;
            let streaming = &raw mut parts.second;
            WasmStreaming::on_bytes_received(
                (*streaming).arrow(),
                CODELESS_MODULE_WITH_IMPORT_BYTES.p() as *const u8,
                size_of::<[u8; 23]>(),
            );
            WasmStreaming::finish(
                (*streaming).arrow(),
                &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::boolean_value(
                            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"globalThis.ranImportGetter".as_ptr()
                            )),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            240,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranImportGetter\")->BooleanValue(isolate())".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<PromiseState, PromiseState>(
                    &raw mut gtest_ar,
                    c"v8::Promise::kPending".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &PromiseState::Pending,
                    &Promise::state(Local::<Promise>::arrow(promise)),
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
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            241,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::boolean_value(
                            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"globalThis.ranImportGetter".as_ptr()
                            )),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            244,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranImportGetter\")->BooleanValue(isolate())".as_ptr(),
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
                EqHelper::compare::<PromiseState, PromiseState>(
                    &raw mut gtest_ar,
                    c"v8::Promise::kFulfilled".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &PromiseState::Fulfilled,
                    &Promise::state(Local::<Promise>::arrow(promise)),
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
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            245,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // 2. WebAssembly.instantiateStreaming (Deserialize): import getter must not
        // run synchronously inside WasmStreaming::finish on a cached module hit.
        if !FlagValues::WASM_JITLESS.to_bool() {
            rt::object!(no_liftoff = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).liftoff, false));
            rt::object!(
                no_lazy_compilation =
                    FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false)
            );
            let precompiled_module = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), span::<u8, *const u8>::from_arr::<33>(MODULE_WITH_CODE_AND_IMPORT_BYTES.p())));
            rt::local!(serialized_module, OwnedBuffer);
            {
                rt::temp!(t, CompiledWasmModule);
                WasmModuleObject::get_compiled_module(
                    t.p(),
                    Local::<WasmModuleObject>::arrow(&raw const precompiled_module),
                );
                CompiledWasmModule::serialize(serialized_module, t.live());
            }
            let _serialized_module = rt::guard(serialized_module);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(OwnedBuffer::empty(serialized_module)),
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            265,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"serialized_module.empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"globalThis.ranCachedImportGetter = false;".as_ptr(),
            );
            rt::scoped!(PairPromise, parts = ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure_2::call(&raw const start_streaming, c"WebAssembly.instantiateStreaming(null, {a: {get x() { globalThis.ranCachedImportGetter = true; return () => {}; }}})".as_ptr()));
            let promise = &raw mut parts.first;
            let streaming = &raw mut parts.second;
            WasmStreaming::set_has_compiled_module_bytes((*streaming).arrow());
            WasmStreaming::on_bytes_received(
                (*streaming).arrow(),
                MODULE_WITH_CODE_AND_IMPORT_BYTES.p() as *const u8,
                size_of::<[u8; 33]>(),
            );
            let mut accepted_cache = false;
            {
                rt::temp!(t, function<*const __policy_storage, *mut ModuleCachingInterface>);
                WasmStreaming::finish((*streaming).arrow(), {
                    function::<*const __policy_storage, *mut ModuleCachingInterface>::construct::<
                        ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure,
                    >(
                        t.p(),
                        ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure {
                            accepted_cache: &raw mut accepted_cache,
                            serialized_module,
                        },
                    );
                    t.live()
                });
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(accepted_cache),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            281,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"accepted_cache".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::boolean_value(
                            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"globalThis.ranCachedImportGetter".as_ptr()
                            )),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            283,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranCachedImportGetter\")->BooleanValue(isolate())".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<PromiseState, PromiseState>(
                    &raw mut gtest_ar,
                    c"v8::Promise::kPending".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &PromiseState::Pending,
                    &Promise::state(Local::<Promise>::arrow(promise)),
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
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            284,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::boolean_value(
                            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"globalThis.ranCachedImportGetter".as_ptr()
                            )),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            288,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranCachedImportGetter\")->BooleanValue(isolate())".as_ptr(),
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
                EqHelper::compare::<PromiseState, PromiseState>(
                    &raw mut gtest_ar,
                    c"v8::Promise::kFulfilled".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &PromiseState::Fulfilled,
                    &Promise::state(Local::<Promise>::arrow(promise)),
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
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            289,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // 3. WebAssembly.compileStreaming: WebAssembly.Module.prototype.then getter
        // must not run synchronously inside WasmStreaming::finish.
        {
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"globalThis.ranThenGetter = false;Object.defineProperty(WebAssembly.Module.prototype, 'then', {  configurable: true,  get() { globalThis.ranThenGetter = true; return undefined; }});".as_ptr());
            rt::scoped!(
                PairPromise,
                parts = ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure_2::call(
                    &raw const start_streaming,
                    c"WebAssembly.compileStreaming(null)".as_ptr()
                )
            );
            let promise = &raw mut parts.first;
            let streaming = &raw mut parts.second;
            WasmStreaming::on_bytes_received(
                (*streaming).arrow(),
                MINIMAL_WASM_MODULE_BYTES.p() as *const u8,
                size_of::<[u8; 8]>(),
            );
            WasmStreaming::finish(
                (*streaming).arrow(),
                &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::boolean_value(
                            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"globalThis.ranThenGetter".as_ptr()
                            )),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            306,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranThenGetter\")->BooleanValue(isolate())".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<PromiseState, PromiseState>(
                    &raw mut gtest_ar,
                    c"v8::Promise::kPending".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &PromiseState::Pending,
                    &Promise::state(Local::<Promise>::arrow(promise)),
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
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            307,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::boolean_value(
                            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"globalThis.ranThenGetter".as_ptr()
                            )),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            310,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranThenGetter\")->BooleanValue(isolate())".as_ptr(),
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
                EqHelper::compare::<PromiseState, PromiseState>(
                    &raw mut gtest_ar,
                    c"v8::Promise::kFulfilled".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &PromiseState::Fulfilled,
                    &Promise::state(Local::<Promise>::arrow(promise)),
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
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            311,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"delete WebAssembly.Module.prototype.then;".as_ptr(),
            );
        }
    }
}

pub static API_WASM_TEST_WASM_STREAMING_FINISH_DEFERS_JS_CALLBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_finish_defers_js_callbacks_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_FINISH_DEFERS_JS_CALLBACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingFinishDefersJsCallbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingFinishDefersJsCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrApiWasmTestWasmStreamingFinishDefersJsCallbacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest>::new_api_wasm_test_wasm_streaming_finish_defers_js_callbacks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure_2 {
    pub this_: *mut ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest,
}

impl ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, js: *const i8) -> PairPromise {
        rt::scoped!(shared_ptr<WasmStreaming>, captured = <shared_ptr<WasmStreaming>>::new());
        *G_CAPTURED_STREAMING.p() = &raw mut captured;
        let promise = Local::<Promise>::cast(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::run_js(
            (*this).this_
                as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            js,
        ));
        Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            (*this).this_
                as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
        ));
        *G_CAPTURED_STREAMING.p() = std::ptr::null_mut::<shared_ptr<WasmStreaming>>();
        rt::check!(
            !eq_x::<WasmStreaming>(captured, std::ptr::null_mut::<rt::c_void>()),
            v8_fatal,
            c"(captured) != nullptr"
        );
        PairPromise::with_u1_3::<shared_ptr<WasmStreaming>, false, (), (), ()>(promise, &raw mut captured)
    }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure {
    pub accepted_cache: *mut bool,
    pub serialized_module: *mut OwnedBuffer,
}

impl ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut ModuleCachingInterface) {
        *(*this).accepted_cache = CachingInterface::set_cached_compiled_module_bytes(
            caching_interface as *mut CachingInterface,
            OwnedBuffer::as_span((*this).serialized_module),
        );
    }
}

impl ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_FINISH_DEFERS_JS_CALLBACKS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for crbug.com/590127500: v8::WasmStreaming::finish must
        // always defer completion (and any user JS callbacks such as import getters or
        // WebAssembly.Module.prototype.then getters) to a foreground task, even when
        // called with JavaScript execution allowed on the Isolate (e.g. inside Blink's
        // ScriptForbiddenScope).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestVtable {
        destroy: ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingFinishDefersJsCallbacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl builtins_array_gen::Call<*mut ModuleCachingInterface, ()>
    for ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, caching_interface: *mut ModuleCachingInterface) {
        ApiWasmTestWasmStreamingFinishDefersJsCallbacksTestTestBodyClosure::call(this, caching_interface)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileToWasmModuleObjectTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmCompileToWasmModuleObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let maybe_module = WasmModuleObject::compile(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
        );
        check!(!maybe_module.is_empty(), c"!maybe_module.IsEmpty()");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_TO_WASM_MODULE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_to_wasm_module_object_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_TO_WASM_MODULE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmCompileToWasmModuleObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmCompileToWasmModuleObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                316,
            ),
            UniquePtrApiWasmTestWasmCompileToWasmModuleObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmCompileToWasmModuleObjectTest>>(TestFactoryImplVtable::<ApiWasmTestWasmCompileToWasmModuleObjectTest>::new_api_wasm_test_wasm_compile_to_wasm_module_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmCompileToWasmModuleObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_COMPILE_TO_WASM_MODULE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmCompileToWasmModuleObjectTestVtable {
        destroy: ApiWasmTestWasmCompileToWasmModuleObjectTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmCompileToWasmModuleObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmCompileToWasmModuleObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Number of imports reflected by `WebAssembly.Module.imports`. Compile-time
/// imports are bound during compilation and are not reflected here.
pub unsafe fn reflected_import_count(isolate: *mut Isolate, module: Local<WasmModuleObject>) -> i32 {
    let i_isolate = isolate as *mut isolate::Isolate;
    let module_object = cast::<
        DirectHandle<JSReceiver>,
        DirectHandle<wasm_objects::WasmModuleObject>,
        wasm_objects::WasmModuleObject,
        JSReceiver,
    >(Utils::open_direct_handle_object(
        Local::<WasmModuleObject>::deref(&raw const module) as *const Object
    ));
    let imports = get_imports(i_isolate, module_object);
    rt::f64_to_i32(objects::Object::number_value(JSArray::length(imports.arrow().arrow().arrow())))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileWithJsStringBuiltinsTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmCompileWithJsStringBuiltinsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Imports `charCodeAt` from the "wasm:js-string" builtins module with the
        // signature (externref, i32) -> i32, matching the builtin.
        // The same import but declaring an i64 result, which no builtin provides.
        let options = WasmModuleObjectCompileOptions {
            builtins: CompileOptionsBuiltins::JS_STRING as i32,
            imported_string_constants_module: std::ptr::null::<i8>(),
            source_url: basic_string_view::<i8, CharTraitsI8>::new(),
        };
        // Without compile-time imports the "wasm:js-string" import is an ordinary
        // import resolved at instantiation, so it is reflected and both modules
        // compile.
        let plain = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<48>(VALID_MODULE.p()),
        ));
        check_eq!(1, reflected_import_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), plain), c"1 == ReflectedImportCount(isolate(), plain)");
        check!(!WasmModuleObject::compile(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), span::<u8, *const u8>::from_arr::<48>(INVALID_MODULE.p())).is_empty(), c"!WasmModuleObject::Compile(isolate(), invalid_module).IsEmpty()");
        // With the builtins enabled the valid import is bound at compile time, so it
        // is no longer reflected.
        let bound = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile_with_options(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<48>(VALID_MODULE.p()),
            &raw const options,
        ));
        check_eq!(0, reflected_import_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), bound), c"0 == ReflectedImportCount(isolate(), bound)");
        // The invalid signature is rejected at compile time.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            check!(WasmModuleObject::compile_with_options(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), span::<u8, *const u8>::from_arr::<48>(INVALID_MODULE.p()), &raw const options).is_empty(), c"WasmModuleObject::Compile(isolate(), invalid_module, options) .IsEmpty()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
    }
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_JS_STRING_BUILTINS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_with_js_string_builtins_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_WITH_JS_STRING_BUILTINS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmCompileWithJsStringBuiltinsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmCompileWithJsStringBuiltins".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                337,
            ),
            UniquePtrApiWasmTestWasmCompileWithJsStringBuiltinsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmCompileWithJsStringBuiltinsTest>>(TestFactoryImplVtable::<ApiWasmTestWasmCompileWithJsStringBuiltinsTest>::new_api_wasm_test_wasm_compile_with_js_string_builtins_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_COMPILE_WITH_JS_STRING_BUILTINS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmCompileWithJsStringBuiltinsTestVtable {
        destroy: ApiWasmTestWasmCompileWithJsStringBuiltinsTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmCompileWithJsStringBuiltinsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmCompileWithJsStringBuiltinsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileWithImportedStringConstantsTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmCompileWithImportedStringConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Imports an externref global "foo" from the "strings" module, which is
        // turned into a string constant when the constants module is provided.
        // Without a constants module the global is an ordinary reflected import.
        let plain = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<26>(TEST_BODY_MODULE.p()),
        ));
        check_eq!(1, reflected_import_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), plain), c"1 == ReflectedImportCount(isolate(), plain)");
        // Naming "strings" as the constants module binds the import at compile time,
        // so it is no longer reflected.
        let bound = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile_with_options(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<26>(TEST_BODY_MODULE.p()),
            &WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: c"strings".as_ptr(),
                source_url: basic_string_view::<i8, CharTraitsI8>::new(),
            },
        ));
        check_eq!(0, reflected_import_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), bound), c"0 == ReflectedImportCount(isolate(), bound)");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_IMPORTED_STRING_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_with_imported_string_constants_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_WITH_IMPORTED_STRING_CONSTANTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmCompileWithImportedStringConstantsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmCompileWithImportedStringConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                391,
            ),
            UniquePtrApiWasmTestWasmCompileWithImportedStringConstantsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmCompileWithImportedStringConstantsTest>>(TestFactoryImplVtable::<ApiWasmTestWasmCompileWithImportedStringConstantsTest>::new_api_wasm_test_wasm_compile_with_imported_string_constants_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_COMPILE_WITH_IMPORTED_STRING_CONSTANTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmCompileWithImportedStringConstantsTestVtable {
        destroy: ApiWasmTestWasmCompileWithImportedStringConstantsTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmCompileWithImportedStringConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmCompileWithImportedStringConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileWithSourceUrlTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmCompileWithSourceUrlTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let with_url1 = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile_with_options(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
            &WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: std::ptr::null::<i8>(),
                source_url: *TEST_BODY_URL1.p(),
            },
        ));
        let _cmp: bool = {
            rt::temp!(t, CompiledWasmModule);
            cmp_eq_impl_string(
                *TEST_BODY_URL1.p(),
                CompiledWasmModule::source_url({
                    WasmModuleObject::get_compiled_module(
                        t.p(),
                        Local::<WasmModuleObject>::arrow(&raw const with_url1),
                    );
                    t.live()
                }),
            )
        };
        rt::check!(_cmp, v8_fatal, c"kUrl1 == with_url1->GetCompiledModule().source_url()");
        // Compiling the same module bytes with a different source URL creates a
        // separate script with its own URL rather than reusing the previous URL.
        let with_url2 = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile_with_options(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
            &WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: std::ptr::null::<i8>(),
                source_url: *TEST_BODY_URL2.p(),
            },
        ));
        let _cmp: bool = {
            rt::temp!(t, CompiledWasmModule);
            cmp_eq_impl_string(
                *TEST_BODY_URL2.p(),
                CompiledWasmModule::source_url({
                    WasmModuleObject::get_compiled_module(
                        t.p(),
                        Local::<WasmModuleObject>::arrow(&raw const with_url2),
                    );
                    t.live()
                }),
            )
        };
        rt::check!(_cmp, v8_fatal, c"kUrl2 == with_url2->GetCompiledModule().source_url()");
        // Without a source URL, a wasm:// URL is synthesized even when a script with
        // an explicit URL already exists for the same module bytes.
        let plain = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            span::<u8, *const u8>::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
        ));
        let _cmp: bool = {
            rt::temp!(t, CompiledWasmModule);
            WasmModuleObject::get_compiled_module(t.p(), Local::<WasmModuleObject>::arrow(&raw const plain));
            cmp_eq_impl_usize(
                0,
                <basic_string<i8>>::find_str(CompiledWasmModule::source_url(t.live()), c"wasm://wasm/".as_ptr(), 0),
            )
        };
        rt::check!(_cmp, v8_fatal, c"0u == plain->GetCompiledModule().source_url().find(\"wasm://wasm/\")");
    }
}

pub static API_WASM_TEST_WASM_COMPILE_WITH_SOURCE_URL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_with_source_url_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_WITH_SOURCE_URL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmCompileWithSourceUrlTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmCompileWithSourceUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                420,
            ),
            UniquePtrApiWasmTestWasmCompileWithSourceUrlTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmCompileWithSourceUrlTest>>(TestFactoryImplVtable::<ApiWasmTestWasmCompileWithSourceUrlTest>::new_api_wasm_test_wasm_compile_with_source_url_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_URL1: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"file:///test/module1.wasm".as_ptr(),
        __size: 25,
        _of: std::marker::PhantomData,
    });

/// Compiling the same module bytes with a different source URL creates a
/// separate script with its own URL rather than reusing the previous URL.
pub static TEST_BODY_URL2: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"file:///test/module2.wasm".as_ptr(),
        __size: 25,
        _of: std::marker::PhantomData,
    });

impl ApiWasmTestWasmCompileWithSourceUrlTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_COMPILE_WITH_SOURCE_URL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmCompileWithSourceUrlTestVtable {
        destroy: ApiWasmTestWasmCompileWithSourceUrlTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmCompileWithSourceUrlTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmCompileWithSourceUrlTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for https://crbug.com/564190098.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _iscope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Minimal Wasm module exporting `boom()` which traps with `unreachable`.
        let victim_context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let victim_module: Local<WasmModuleObject>;
        {
            rt::object!(victim_scope = ContextScope::construct(victim_context));
            victim_module = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile_with_options(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), span::<u8, *const u8>::from_arr::<35>(TRAPPING_MODULE_BYTES.p()), &WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: std::ptr::null::<i8>(), source_url: *VICTIM_URL.p() }));
            let _cmp: bool = {
                rt::temp!(t, CompiledWasmModule);
                cmp_eq_impl_string(
                    *VICTIM_URL.p(),
                    CompiledWasmModule::source_url({
                        WasmModuleObject::get_compiled_module(
                            t.p(),
                            Local::<WasmModuleObject>::arrow(&raw const victim_module),
                        );
                        t.live()
                    }),
                )
            };
            rt::check!(_cmp, v8_fatal, c"kVictimUrl == victim_module->GetCompiledModule().source_url()");
        }
        let attacker_context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::object!(attacker_scope = ContextScope::construct(attacker_context));
            let attacker_module = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile_with_options(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), span::<u8, *const u8>::from_arr::<35>(TRAPPING_MODULE_BYTES.p()), &WasmModuleObjectCompileOptions { builtins: CompileOptionsBuiltins::NONE as i32, imported_string_constants_module: std::ptr::null::<i8>(), source_url: *ATTACKER_URL.p() }));
            let _cmp: bool = {
                rt::temp!(t, CompiledWasmModule);
                cmp_eq_impl_string(
                    *ATTACKER_URL.p(),
                    CompiledWasmModule::source_url({
                        WasmModuleObject::get_compiled_module(
                            t.p(),
                            Local::<WasmModuleObject>::arrow(&raw const attacker_module),
                        );
                        t.live()
                    }),
                )
            };
            rt::check!(_cmp, v8_fatal, c"kAttackerUrl == attacker_module->GetCompiledModule().source_url()");
            check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const attacker_context))), attacker_context, Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"mod\0"), NewStringType::Normal)), Local::<Value>::from_local_wasm_module_object(attacker_module))), c"attacker_context->Global() ->Set(attacker_context, String::NewFromUtf8Literal(isolate(), \"mod\"), attacker_module) .FromJust()");
            let stack_val = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"try {\n  new WebAssembly.Instance(mod).exports.boom();\n} catch (e) {\n  e.stack;\n}".as_ptr(),
            );
            rt::object!(stack_utf8 = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), stack_val));
            let stack = basic_string_view::<i8, CharTraitsI8>::with_s(
                Utf8Value::deref(stack_utf8),
                Utf8Value::length(stack_utf8),
            );
            let _cmp = cmp_ne_impl_usize(usize::MAX, stack.find(*ATTACKER_URL.p(), 0));
            rt::check!(_cmp, v8_fatal, c"std::string_view::npos != stack.find(kAttackerUrl)");
            let _cmp = cmp_eq_impl_usize_2(usize::MAX, stack.find_str_2(c"VICTIM_SECRET".as_ptr(), 0));
            rt::check!(_cmp, v8_fatal, c"std::string_view::npos == stack.find(\"VICTIM_SECRET\")");
        }
    }
}

pub static API_WASM_TEST_WASM_COMPILE_SOURCE_URL_NOT_LEAKED_ACROSS_TRAP_STACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_compile_source_url_not_leaked_across_trap_stacks_test_test_info() {
    *API_WASM_TEST_WASM_COMPILE_SOURCE_URL_NOT_LEAKED_ACROSS_TRAP_STACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmCompileSourceUrlNotLeakedAcrossTrapStacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                449,
            ),
            UniquePtrApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest>>(TestFactoryImplVtable::<ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest>::new_api_wasm_test_wasm_compile_source_url_not_leaked_across_trap_stacks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Minimal Wasm module exporting `boom()` which traps with `unreachable`.
pub static TRAPPING_MODULE_BYTES: rt::Const<[u8; 35]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 7, 8, 1, 4, 0x62, 0x6f, 0x6f, 0x6d, 0, 0, 0x0a,
    5, 1, 3, 0, 0, 0x0b,
]);

pub static VICTIM_URL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"https://victim.example/module.wasm?secret=VICTIM_SECRET".as_ptr(),
        __size: 55,
        _of: std::marker::PhantomData,
    });

pub static ATTACKER_URL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"https://attacker.example/module.wasm".as_ptr(),
        __size: 36,
        _of: std::marker::PhantomData,
    });

impl ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_COMPILE_SOURCE_URL_NOT_LEAKED_ACROSS_TRAP_STACKS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for https://crbug.com/564190098.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTestVtable {
        destroy: ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmCompileSourceUrlNotLeakedAcrossTrapStacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmStreamingSetCallbackTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmStreamingSetCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        ApiWasmTest::test_wasm_streaming(
            this as *mut ApiWasmTest,
            Some(wasm_streaming_more_functions_can_be_serialized_callback),
            PromiseState::Pending,
        );
    }
}

pub static API_WASM_TEST_WASM_STREAMING_SET_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_streaming_set_callback_test_test_info() {
    *API_WASM_TEST_WASM_STREAMING_SET_CALLBACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmStreamingSetCallbackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStreamingSetCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    501,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                501,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                501,
            ),
            UniquePtrApiWasmTestWasmStreamingSetCallbackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmStreamingSetCallbackTest>>(TestFactoryImplVtable::<ApiWasmTestWasmStreamingSetCallbackTest>::new_api_wasm_test_wasm_streaming_set_callback_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmStreamingSetCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_STREAMING_SET_CALLBACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmStreamingSetCallbackTestVtable {
        destroy: ApiWasmTestWasmStreamingSetCallbackTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmStreamingSetCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmStreamingSetCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmErrorIsSharedCrossOriginTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmErrorIsSharedCrossOriginTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _iscope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        // A fairly minimal Wasm module that produces an error at runtime:
        // it returns {null} from an imported function that's typed to return
        // a non-null reference.
        let expected_message: *const i8 =
            c"Uncaught TypeError: type incompatibility when transforming from/to JS".as_ptr();
        let src: *const i8 = c"let raw = new Uint8Array([  0x00, 0x61, 0x73, 0x6d,  // wasm magic                            \n  0x01, 0x00, 0x00, 0x00,  // wasm version                          \n  0x01, 0x06,              // Type section, length 6                \n  0x01, 0x60,              // 1 type, kind: func                    \n  0x00, 0x01, 0x64, 0x6f,  // 0 params, 1 result: (ref extern)      \n  0x02, 0x07, 0x01,        // Import section, length 7, 1 import    \n  0x01, 0x6d, 0x01, 0x6e,  // 'm' 'n'                               \n  0x00, 0x00,              // kind: function $type0                 \n  0x03, 0x02,              // Function section, length 2            \n  0x01, 0x00,              // 1 function, $type0                    \n  0x07, 0x05, 0x01,        // Export section, length 5, 1 export    \n  0x01, 0x66, 0x00, 0x01,  // 'f': function #1                      \n  0x0a, 0x06, 0x01,        // Code section, length 6, 1 function    \n  0x04, 0x00,              // body size 4, 0 locals                 \n  0x10, 0x00, 0x0b,        // call $m.n; end                        \n]);                                                                 \nlet mod = new WebAssembly.Module(raw.buffer);                       \nlet instance = new WebAssembly.Instance(mod, {m: {n: () => null}}); \ninstance.exports.f();".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            src,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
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
        let message = TryCatch::message(try_catch);
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            Utf8Value::construct(t.p(), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Local::<Value>::from_local(v8_message::Message::get(Local::<v8_message::Message>::arrow(&raw const message))));
            cmp_eq_impl_i32(0, strcmp(Utf8Value::deref(t.live()), expected_message))
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(*String::Utf8Value(isolate(), message->Get()), expected_message)");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ =
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(v8_message::Message::is_shared_cross_origin(
                            Local::<v8_message::Message>::arrow(&raw const message)
                        )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        551,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"message->IsSharedCrossOrigin()".as_ptr(),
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
}

pub static API_WASM_TEST_WASM_ERROR_IS_SHARED_CROSS_ORIGIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_error_is_shared_cross_origin_test_test_info() {
    *API_WASM_TEST_WASM_ERROR_IS_SHARED_CROSS_ORIGIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmErrorIsSharedCrossOriginTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmErrorIsSharedCrossOrigin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    506,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                506,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                506,
            ),
            UniquePtrApiWasmTestWasmErrorIsSharedCrossOriginTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmErrorIsSharedCrossOriginTest>>(TestFactoryImplVtable::<ApiWasmTestWasmErrorIsSharedCrossOriginTest>::new_api_wasm_test_wasm_error_is_shared_cross_origin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmErrorIsSharedCrossOriginTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_ERROR_IS_SHARED_CROSS_ORIGIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmErrorIsSharedCrossOriginTestVtable {
        destroy: ApiWasmTestWasmErrorIsSharedCrossOriginTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmErrorIsSharedCrossOriginTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmErrorIsSharedCrossOriginTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context_local = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context_local));
        let context = Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context_local));
        // Test enabling/disabling via flag.
        {
            rt::object!(
                flag_descriptors = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_custom_descriptors, true)
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            isolate::Isolate::is_wasm_custom_descriptors_enabled(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                context
                            )
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            563,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
            // When flag is on, callback return value has no effect.
            Isolate::set_wasm_custom_descriptors_enabled_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure::to_fn(&ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure { _empty: 0 }));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            isolate::Isolate::is_wasm_custom_descriptors_enabled(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                context
                            )
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            568,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WasmEnabledFeatures::from_isolate(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ))
                            .has_custom_descriptors()
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            570,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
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
            Isolate::set_wasm_custom_descriptors_enabled_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_2::to_fn(&ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_2 { _empty: 0 }));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            isolate::Isolate::is_wasm_custom_descriptors_enabled(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                context
                            )
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            573,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WasmEnabledFeatures::from_isolate(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ))
                            .has_custom_descriptors()
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            575,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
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
        {
            rt::object!(
                flag_descriptors =
                    FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_custom_descriptors, false)
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            isolate::Isolate::is_wasm_custom_descriptors_enabled(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                context
                            )
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            580,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
            // Test enabling/disabling via callback.
            Isolate::set_wasm_custom_descriptors_enabled_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_3::to_fn(&ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_3 { _empty: 0 }));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            isolate::Isolate::is_wasm_custom_descriptors_enabled(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                context
                            )
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            585,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WasmEnabledFeatures::from_isolate(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ))
                            .has_custom_descriptors()
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            587,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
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
                // Test that the kill switch overrides any Origin Trial.
                rt::object!(
                    flag_kill_switch =
                        FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_custom_descriptors_permitted, false)
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                isolate::Isolate::is_wasm_custom_descriptors_enabled(
                                    WithIsolateScopeMixinVtable::<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >::i_isolate(
                                        this as *const WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >
                                    ),
                                    context
                                )
                            ),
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
                                    __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                    __size: 45,
                                    _of: std::marker::PhantomData,
                                },
                                592,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                WasmEnabledFeatures::from_isolate(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ))
                                .has_custom_descriptors()
                            ),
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
                                    __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                    __size: 45,
                                    _of: std::marker::PhantomData,
                                },
                                594,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            Isolate::set_wasm_custom_descriptors_enabled_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_4::to_fn(&ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_4 { _empty: 0 }));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            isolate::Isolate::is_wasm_custom_descriptors_enabled(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                context
                            )
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            598,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(
                            WasmEnabledFeatures::from_isolate(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ))
                            .has_custom_descriptors()
                        ),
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
                                __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size: 45,
                                _of: std::marker::PhantomData,
                            },
                            600,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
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
}

pub static API_WASM_TEST_WASM_ENABLE_DISABLE_CUSTOM_DESCRIPTORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_enable_disable_custom_descriptors_test_test_info() {
    *API_WASM_TEST_WASM_ENABLE_DISABLE_CUSTOM_DESCRIPTORS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmEnableDisableCustomDescriptorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmEnableDisableCustomDescriptors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    554,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                554,
            ),
            UniquePtrApiWasmTestWasmEnableDisableCustomDescriptorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmEnableDisableCustomDescriptorsTest>>(TestFactoryImplVtable::<ApiWasmTestWasmEnableDisableCustomDescriptorsTest>::new_api_wasm_test_wasm_enable_disable_custom_descriptors_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_4 {
    pub _empty: u8,
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>) -> bool { false }
}

impl ApiWasmTestWasmEnableDisableCustomDescriptorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_ENABLE_DISABLE_CUSTOM_DESCRIPTORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmEnableDisableCustomDescriptorsTestVtable {
        destroy: ApiWasmTestWasmEnableDisableCustomDescriptorsTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmEnableDisableCustomDescriptorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmEnableDisableCustomDescriptorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationBasicTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmModuleCompilationBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _iscope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        // Start compilation.
        rt::object!(
            compilation = WasmModuleCompilation::construct(&WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: std::ptr::null::<i8>(),
                source_url: basic_string_view::<i8, CharTraitsI8>::new()
            })
        );
        // Pass minimal bytes.
        WasmModuleCompilation::on_bytes_received(
            compilation,
            MINIMAL_WASM_MODULE_BYTES.p() as *const u8,
            size_of::<[u8; 8]>(),
        );
        // Finish compilation.
        rt::scoped!(
            function<*const __policy_storage, *mut ModuleCachingInterface>,
            no_caching_callback = function::<*const __policy_storage, *mut ModuleCachingInterface>::new()
        );
        let mut module_object = MaybeLocal::<WasmModuleObject>::new();
        {
            rt::temp!(t, function<*const __policy_storage, *mut VariantValue>);
            WasmModuleCompilation::finish(compilation, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const no_caching_callback, {
                function::<*const __policy_storage, *mut VariantValue>::construct::<ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure>(t.p(), ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure { module_object: &raw mut module_object });
                t.live()
            });
        }
        // Execute pending tasks.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        // The callback must have been called without any exception.
        check!(!module_object.is_empty(), c"!module_object.IsEmpty()");
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(
            !Isolate::has_pending_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->HasPendingException()"
        );
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_basic_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_BASIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmModuleCompilationBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmModuleCompilation_Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    604,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                604,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                604,
            ),
            UniquePtrApiWasmTestWasmModuleCompilationBasicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmModuleCompilationBasicTest>>(TestFactoryImplVtable::<ApiWasmTestWasmModuleCompilationBasicTest>::new_api_wasm_test_wasm_module_compilation_basic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure {
    pub module_object: *mut MaybeLocal<WasmModuleObject>,
}

impl ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module_or_error: VariantValue) {
        check!(
            holds_alternative_2::<Local<WasmModuleObject>, Local<Value>, 0>(module_or_error),
            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
        );
        check!((*(*this).module_object).is_empty(), c"module_object.IsEmpty()");
        *(*this).module_object = MaybeLocal::<WasmModuleObject>::from_local(*get_3::<
            Local<WasmModuleObject>,
            Local<Value>,
            Local<WasmModuleObject>,
            0,
        >(&raw mut module_or_error));
    }
}

impl ApiWasmTestWasmModuleCompilationBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_MODULE_COMPILATION_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationBasicTestVtable {
        destroy: ApiWasmTestWasmModuleCompilationBasicTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmModuleCompilationBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmModuleCompilationBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl builtins_array_gen::Call<VariantValue, ()> for ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, module_or_error: VariantValue) {
        ApiWasmTestWasmModuleCompilationBasicTestTestBodyClosure::call(this, module_or_error)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationCompileOptionsTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmModuleCompilationCompileOptionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _iscope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        // Imports `charCodeAt` from the "wasm:js-string" builtins module, matching
        // the builtin signature, so it binds at compile time when enabled.
        rt::object!(
            compilation = WasmModuleCompilation::construct(&WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::JS_STRING as i32,
                imported_string_constants_module: std::ptr::null::<i8>(),
                source_url: *TEST_BODY_URL.p()
            })
        );
        let module = ApiWasmTest::finish_module_compilation(
            this as *mut ApiWasmTest,
            compilation,
            span::<u8, *const u8>::from_arr::<48>(MODULE_BYTES.p()),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check_eq!(0, reflected_import_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), module), c"0 == ReflectedImportCount(isolate(), module)");
        let _cmp: bool = {
            rt::temp!(t, CompiledWasmModule);
            cmp_eq_impl_string(
                *TEST_BODY_URL.p(),
                CompiledWasmModule::source_url({
                    WasmModuleObject::get_compiled_module(t.p(), Local::<WasmModuleObject>::arrow(&raw const module));
                    t.live()
                }),
            )
        };
        rt::check!(_cmp, v8_fatal, c"kUrl == module->GetCompiledModule().source_url()");
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_COMPILE_OPTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_compile_options_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_COMPILE_OPTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmModuleCompilationCompileOptionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmModuleCompilation_CompileOptions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    640,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                640,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                640,
            ),
            UniquePtrApiWasmTestWasmModuleCompilationCompileOptionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmModuleCompilationCompileOptionsTest>>(TestFactoryImplVtable::<ApiWasmTestWasmModuleCompilationCompileOptionsTest>::new_api_wasm_test_wasm_module_compilation_compile_options_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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

pub static TEST_BODY_URL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"file:///test/async-module.wasm".as_ptr(),
        __size: 30,
        _of: std::marker::PhantomData,
    });

impl ApiWasmTestWasmModuleCompilationCompileOptionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_MODULE_COMPILATION_COMPILE_OPTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationCompileOptionsTestVtable {
        destroy: ApiWasmTestWasmModuleCompilationCompileOptionsTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmModuleCompilationCompileOptionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmModuleCompilationCompileOptionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationSourceUrlTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmModuleCompilationSourceUrlTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _iscope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        // set_url cleanly replaces a URL provided via compile options.
        {
            rt::object!(
                compilation = WasmModuleCompilation::construct(&WasmModuleObjectCompileOptions {
                    builtins: CompileOptionsBuiltins::NONE as i32,
                    imported_string_constants_module: std::ptr::null::<i8>(),
                    source_url: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"file:///test/original.wasm".as_ptr(),
                        __size: 26,
                        _of: std::marker::PhantomData
                    }
                })
            );
            WasmModuleCompilation::set_url(compilation, (*SET_URL.p()).data(), 26);
            let module = ApiWasmTest::finish_module_compilation(
                this as *mut ApiWasmTest,
                compilation,
                span::<u8, *const u8>::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
            );
            let _cmp: bool = {
                rt::temp!(t, CompiledWasmModule);
                cmp_eq_impl_string(
                    *SET_URL.p(),
                    CompiledWasmModule::source_url({
                        WasmModuleObject::get_compiled_module(
                            t.p(),
                            Local::<WasmModuleObject>::arrow(&raw const module),
                        );
                        t.live()
                    }),
                )
            };
            rt::check!(_cmp, v8_fatal, c"kSetUrl == module->GetCompiledModule().source_url()");
        }
        // Without a URL, a wasm:// URL is synthesized even for the same module bytes.
        {
            rt::object!(
                compilation = WasmModuleCompilation::construct(&WasmModuleObjectCompileOptions {
                    builtins: CompileOptionsBuiltins::NONE as i32,
                    imported_string_constants_module: std::ptr::null::<i8>(),
                    source_url: basic_string_view::<i8, CharTraitsI8>::new()
                })
            );
            let module = ApiWasmTest::finish_module_compilation(
                this as *mut ApiWasmTest,
                compilation,
                span::<u8, *const u8>::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
            );
            let _cmp: bool = {
                rt::temp!(t, CompiledWasmModule);
                WasmModuleObject::get_compiled_module(t.p(), Local::<WasmModuleObject>::arrow(&raw const module));
                cmp_eq_impl_usize(
                    0,
                    <basic_string<i8>>::find_str(CompiledWasmModule::source_url(t.live()), c"wasm://wasm/".as_ptr(), 0),
                )
            };
            rt::check!(_cmp, v8_fatal, c"0u == module->GetCompiledModule().source_url().find(\"wasm://wasm/\")");
        }
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_SOURCE_URL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_source_url_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_SOURCE_URL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmModuleCompilationSourceUrlTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmModuleCompilation_SourceUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    669,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                669,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                669,
            ),
            UniquePtrApiWasmTestWasmModuleCompilationSourceUrlTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmModuleCompilationSourceUrlTest>>(TestFactoryImplVtable::<ApiWasmTestWasmModuleCompilationSourceUrlTest>::new_api_wasm_test_wasm_module_compilation_source_url_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static SET_URL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"file:///test/replaced.wasm".as_ptr(),
        __size: 26,
        _of: std::marker::PhantomData,
    });

impl ApiWasmTestWasmModuleCompilationSourceUrlTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_MODULE_COMPILATION_SOURCE_URL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationSourceUrlTestVtable {
        destroy: ApiWasmTestWasmModuleCompilationSourceUrlTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmModuleCompilationSourceUrlTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmModuleCompilationSourceUrlTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestGetWasmMemoryReservationSizeInBytesTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestGetWasmMemoryReservationSizeInBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let capacity: usize = 64 * 1024; // 64 KiB
        let reservation = V8::get_wasm_memory_reservation_size_in_bytes(WasmMemoryType::Memory32, capacity);
        let reservation64 = V8::get_wasm_memory_reservation_size_in_bytes(WasmMemoryType::Memory64, capacity);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"reservation".as_ptr(),
                c"kCapacity".as_ptr(),
                &raw const reservation,
                &raw const capacity,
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        705,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"reservation64".as_ptr(),
                c"kCapacity".as_ptr(),
                &raw const reservation64,
                &raw const capacity,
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        706,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static API_WASM_TEST_GET_WASM_MEMORY_RESERVATION_SIZE_IN_BYTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_get_wasm_memory_reservation_size_in_bytes_test_test_info() {
    *API_WASM_TEST_GET_WASM_MEMORY_RESERVATION_SIZE_IN_BYTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestGetWasmMemoryReservationSizeInBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetWasmMemoryReservationSizeInBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    697,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                697,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                697,
            ),
            UniquePtrApiWasmTestGetWasmMemoryReservationSizeInBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestGetWasmMemoryReservationSizeInBytesTest>>(TestFactoryImplVtable::<ApiWasmTestGetWasmMemoryReservationSizeInBytesTest>::new_api_wasm_test_get_wasm_memory_reservation_size_in_bytes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestGetWasmMemoryReservationSizeInBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_GET_WASM_MEMORY_RESERVATION_SIZE_IN_BYTES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestGetWasmMemoryReservationSizeInBytesTestVtable {
        destroy: ApiWasmTestGetWasmMemoryReservationSizeInBytesTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestGetWasmMemoryReservationSizeInBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestGetWasmMemoryReservationSizeInBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The module we are about to compile. It contains two functions, each
        // returning a constant.
        if MODULE_BYTES_GUARD.begin() {
            *TEST_BODY_MODULE_BYTES.start() = [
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
        let mut remaining_bytes = vector_of_array_2::<u8, 33>(TEST_BODY_MODULE_BYTES.p());
        let mut next_split = rt::room!(ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_6);
        next_split.remaining_bytes = &raw mut remaining_bytes;
        RandomNumberGenerator::construct_with_seed(
            &raw mut next_split.rng,
            (*V8_FLAGS.p()).random_seed.to_i32() as isize,
        );
        let mut bytes_0 = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_6::call(&raw mut next_split);
        let mut bytes_1 = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_6::call(&raw mut next_split);
        // We spawn multiple threads to start compilation and deliver the bytes in
        // pieces from multiple threads. Eventually the foreground task will finish
        // compilation.
        let mut next_step = AtomicI32::from_d(0);
        rt::scoped!(UniquePtrWasmModuleCompilation, compilation = UniquePtrWasmModuleCompilation::new());
        let mut threads = rt::room!([thread; 4]);
        {
            let mut t = rt::room!(ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2);
            let mut t_2 = rt::room!(ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3);
            let mut t_3 = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
                compilation: &raw mut compilation,
                next_step: &raw mut next_step,
            };
            thread::construct_from_test_body_closure(&raw mut threads as *mut thread, &raw mut t_3);
            thread::construct_from_test_body_closure_2((&raw mut threads as *mut thread).add(1), {
                t = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
                    next_step: &raw mut next_step,
                    compilation: &raw mut compilation,
                    bytes_0: &raw mut bytes_0,
                };
                &raw mut t
            });
            thread::construct_from_test_body_closure_3((&raw mut threads as *mut thread).add(2), {
                t_2 = ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
                    next_step: &raw mut next_step,
                    compilation: &raw mut compilation,
                    bytes_1: &raw mut bytes_1,
                };
                &raw mut t_2
            });
            thread::construct_from_test_body_closure_4(
                (&raw mut threads as *mut thread).add(3),
                &mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5 {
                    next_step: &raw mut next_step,
                    compilation: &raw mut compilation,
                    remaining_bytes: &raw mut remaining_bytes,
                },
            );
        }
        let _threads = rt::guard(&raw mut threads);
        // Wait for background work to finish.
        while AtomicBaseI32::load(&raw const next_step.base.base, MEMORY_ORDER_ACQUIRE) != 4 {}
        let _iscope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        // Finish compilation from foreground.
        rt::scoped!(
            function<*const __policy_storage, *mut ModuleCachingInterface>,
            no_caching_callback = function::<*const __policy_storage, *mut ModuleCachingInterface>::new()
        );
        let mut module_object = MaybeLocal::<WasmModuleObject>::new();
        {
            rt::temp!(t, function<*const __policy_storage, *mut VariantValue>);
            WasmModuleCompilation::finish(compilation.arrow(), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const no_caching_callback, {
                function::<*const __policy_storage, *mut VariantValue>::construct::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>(t.p(), ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure { module_object: &raw mut module_object });
                t.live()
            });
        }
        // Execute pending tasks.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        // The callback must have been called without any exception.
        check!(!module_object.is_empty(), c"!module_object.IsEmpty()");
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(
            !Isolate::has_pending_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->HasPendingException()"
        );
        // Join all background threads before finishing.
        for t in rt::each_in(&raw mut threads) {
            join(t);
        }
    }
}

pub static API_WASM_TEST_WASM_MODULE_COMPILATION_MULTI_THREADED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_module_compilation_multi_threaded_test_test_info() {
    *API_WASM_TEST_WASM_MODULE_COMPILATION_MULTI_THREADED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmModuleCompilationMultiThreadedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmModuleCompilation_MultiThreaded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    713,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                713,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                713,
            ),
            UniquePtrApiWasmTestWasmModuleCompilationMultiThreadedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmModuleCompilationMultiThreadedTest>>(TestFactoryImplVtable::<ApiWasmTestWasmModuleCompilationMultiThreadedTest>::new_api_wasm_test_wasm_module_compilation_multi_threaded_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// The module we are about to compile. It contains two functions, each
/// returning a constant.
pub static TEST_BODY_MODULE_BYTES: rt::Late<[u8; 33]> = rt::Late::zeroed();

pub static MODULE_BYTES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_6 {
    pub remaining_bytes: *mut ConstVector<u8>,
    pub rng: RandomNumberGenerator,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_6 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> ConstVector<u8> {
        if (*(*this).remaining_bytes).empty() {
            return ConstVector::new();
        }
        let split =
            RandomNumberGenerator::next_int_with_max(&raw mut (*this).rng, (*(*this).remaining_bytes).size() as i32)
                as usize;
        let split_bytes = (*(*this).remaining_bytes).sub_vector(0, split);
        ConstVector::<u8>::add_assign((*this).remaining_bytes, split);
        split_bytes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
    /// Start compilation.
    pub compilation: *mut UniquePtrWasmModuleCompilation,
    pub next_step: *mut AtomicI32,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Start compilation.
        UniquePtrWasmModuleCompilation::assign_move_unique_ptr_move(
            (*this).compilation,
            &mut rt::scoped(make_unique_6::<*const WasmModuleObjectCompileOptions, WasmModuleCompilation>(
                &WasmModuleObjectCompileOptions {
                    builtins: CompileOptionsBuiltins::NONE as i32,
                    imported_string_constants_module: std::ptr::null::<i8>(),
                    source_url: basic_string_view::<i8, CharTraitsI8>::new(),
                },
            ))
            .0,
        );
        AtomicBaseI32::store(&raw mut (*(*this).next_step).base.base, 1, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
    pub next_step: *mut AtomicI32,
    /// Deliver first split of the module bytes.
    pub compilation: *mut UniquePtrWasmModuleCompilation,
    pub bytes_0: *mut ConstVector<u8>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        while AtomicBaseI32::load(&raw const (*(*this).next_step).base.base, MEMORY_ORDER_ACQUIRE) != 1 {}
        // Deliver first split of the module bytes.
        WasmModuleCompilation::on_bytes_received(
            (*(*this).compilation).arrow(),
            (*(*this).bytes_0).data(),
            (*(*this).bytes_0).size(),
        );
        AtomicBaseI32::store(&raw mut (*(*this).next_step).base.base, 2, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
    pub next_step: *mut AtomicI32,
    /// Deliver second split of the module bytes.
    pub compilation: *mut UniquePtrWasmModuleCompilation,
    pub bytes_1: *mut ConstVector<u8>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        while AtomicBaseI32::load(&raw const (*(*this).next_step).base.base, MEMORY_ORDER_ACQUIRE) != 2 {}
        // Deliver second split of the module bytes.
        WasmModuleCompilation::on_bytes_received(
            (*(*this).compilation).arrow(),
            (*(*this).bytes_1).data(),
            (*(*this).bytes_1).size(),
        );
        AtomicBaseI32::store(&raw mut (*(*this).next_step).base.base, 3, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5 {
    pub next_step: *mut AtomicI32,
    /// Deliver remaining module bytes.
    pub compilation: *mut UniquePtrWasmModuleCompilation,
    pub remaining_bytes: *mut ConstVector<u8>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        while AtomicBaseI32::load(&raw const (*(*this).next_step).base.base, MEMORY_ORDER_ACQUIRE) != 3 {}
        // Deliver remaining module bytes.
        WasmModuleCompilation::on_bytes_received(
            (*(*this).compilation).arrow(),
            (*(*this).remaining_bytes).data(),
            (*(*this).remaining_bytes).size(),
        );
        AtomicBaseI32::store(&raw mut (*(*this).next_step).base.base, 4, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure {
    pub module_object: *mut MaybeLocal<WasmModuleObject>,
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module_or_error: VariantValue) {
        check!(
            holds_alternative_2::<Local<WasmModuleObject>, Local<Value>, 0>(module_or_error),
            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
        );
        check!((*(*this).module_object).is_empty(), c"module_object.IsEmpty()");
        *(*this).module_object = MaybeLocal::<WasmModuleObject>::from_local(*get_3::<
            Local<WasmModuleObject>,
            Local<Value>,
            Local<WasmModuleObject>,
            0,
        >(&raw mut module_or_error));
    }
}

impl ApiWasmTestWasmModuleCompilationMultiThreadedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_MODULE_COMPILATION_MULTI_THREADED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmModuleCompilationMultiThreadedTestVtable {
        destroy: ApiWasmTestWasmModuleCompilationMultiThreadedTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmModuleCompilationMultiThreadedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmModuleCompilationMultiThreadedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl roundtrip_command::Call for ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4::call(this) }
}

impl roundtrip_command::Call for ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2::call(this) }
}

impl roundtrip_command::Call for ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3::call(this) }
}

impl roundtrip_command::Call for ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5::call(this) }
}

impl builtins_array_gen::Call<VariantValue, ()> for ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, module_or_error: VariantValue) {
        ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure::call(this, module_or_error)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestWasmMemoryObjectGetBufferTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestWasmMemoryObjectGetBufferTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let unshared_memory =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"new WebAssembly.Memory({initial: 1})".as_ptr(),
            )
            .as_wasm_memory_object();
        let unshared_buffer =
            WasmMemoryObject::get_buffer(Local::<WasmMemoryObject>::arrow(&raw const unshared_memory));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array_buffer_base(
                        Local::<ArrayBufferBase>::arrow(&raw const unshared_buffer) as *const Value
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        813,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsArrayBufferBase()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array_buffer(
                        Local::<ArrayBufferBase>::arrow(&raw const unshared_buffer) as *const Value
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        814,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsArrayBuffer()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_shared_array_buffer(
                        Local::<ArrayBufferBase>::arrow(&raw const unshared_buffer) as *const Value
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        815,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsSharedArrayBuffer()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(ArrayBufferBase::is_shared(
                        Local::<ArrayBufferBase>::arrow(&raw const unshared_buffer)
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        816,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsShared()".as_ptr(),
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
        let shared_memory =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"new WebAssembly.Memory({initial: 1, maximum: 1, shared: true})".as_ptr(),
            )
            .as_wasm_memory_object();
        let shared_buffer = WasmMemoryObject::get_buffer(Local::<WasmMemoryObject>::arrow(&raw const shared_memory));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array_buffer_base(
                        Local::<ArrayBufferBase>::arrow(&raw const shared_buffer) as *const Value
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsArrayBufferBase()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array_buffer(
                        Local::<ArrayBufferBase>::arrow(&raw const shared_buffer) as *const Value
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        823,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsArrayBuffer()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Value::is_shared_array_buffer(
                        Local::<ArrayBufferBase>::arrow(&raw const shared_buffer) as *const Value
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsSharedArrayBuffer()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ArrayBufferBase::is_shared(
                        Local::<ArrayBufferBase>::arrow(&raw const shared_buffer)
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsShared()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array_buffer(Local::<ArrayBuffer>::arrow(
                        &WasmMemoryObject::buffer(Local::<WasmMemoryObject>::arrow(&raw const unshared_memory))
                    )
                        as *const Value)),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_memory->Buffer()->IsArrayBuffer()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_shared_array_buffer(
                        Local::<ArrayBuffer>::arrow(&WasmMemoryObject::buffer(Local::<WasmMemoryObject>::arrow(
                            &raw const shared_memory
                        ))) as *const Value
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        829,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_memory->Buffer()->IsSharedArrayBuffer()".as_ptr(),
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
}

pub static API_WASM_TEST_WASM_MEMORY_OBJECT_GET_BUFFER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_wasm_memory_object_get_buffer_test_test_info() {
    *API_WASM_TEST_WASM_MEMORY_OBJECT_GET_BUFFER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestWasmMemoryObjectGetBufferTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmMemoryObjectGetBuffer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    805,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                805,
            ),
            UniquePtrApiWasmTestWasmMemoryObjectGetBufferTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestWasmMemoryObjectGetBufferTest>>(TestFactoryImplVtable::<ApiWasmTestWasmMemoryObjectGetBufferTest>::new_api_wasm_test_wasm_memory_object_get_buffer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTestWasmMemoryObjectGetBufferTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_WASM_MEMORY_OBJECT_GET_BUFFER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestWasmMemoryObjectGetBufferTestVtable {
        destroy: ApiWasmTestWasmMemoryObjectGetBufferTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestWasmMemoryObjectGetBufferTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestWasmMemoryObjectGetBufferTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest {
    pub base: ApiWasmTest,
}

impl ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(OwnedBuffer, empty_buffer = OwnedBuffer::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OwnedBuffer::empty(&raw const empty_buffer)),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        835,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty_buffer.empty()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OwnedBuffer::as_span(&raw const empty_buffer).empty()),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        836,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty_buffer.as_span().empty()".as_ptr(),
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
            EqHelper::compare_mutrtcvoid_u8_const(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"empty_buffer.as_span().data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                OwnedBuffer::as_span(&raw const empty_buffer).data(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        837,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(UniquePtrU8ArrayU8, backing = make_unique_with_n::<u8>(size_of::<[u8; 4]>()));
        copy_ptr::<*const u8, u8>(
            begin_const::<u8, 4>(TEST_BODY_PAYLOAD.p()),
            end_const::<u8, 4>(TEST_BODY_PAYLOAD.p()),
            backing.get(),
        );
        let raw_ptr = backing.get() as *const u8;
        rt::scoped!(
            OwnedBuffer,
            owned = OwnedBuffer::with_buffer(UniquePtrU8ArrayConst::from_u8(&raw mut backing), size_of::<[u8; 4]>())
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OwnedBuffer::empty(&raw const owned)),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        849,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"owned.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_str_2(
                &raw mut gtest_ar,
                c"raw_ptr".as_ptr(),
                c"owned.as_span().data()".as_ptr(),
                &raw const raw_ptr,
                &OwnedBuffer::as_span(&raw const owned).data(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        850,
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
                c"sizeof(kPayload)".as_ptr(),
                c"owned.as_span().size()".as_ptr(),
                &size_of::<[u8; 4]>(),
                &OwnedBuffer::as_span(&raw const owned).size(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        851,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(EQUAL.call(
                        TEST_BODY_PAYLOAD.p(),
                        OwnedBuffer::as_span(&raw const owned),
                        RangesEqualTo { _empty: 0 },
                        identity { _empty: 0 },
                        identity { _empty: 0 }
                    )),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        852,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::ranges::equal(kPayload, owned.as_span())".as_ptr(),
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
        // Move construction transfers ownership and leaves the source empty.
        rt::scoped!(OwnedBuffer, move_constructed = OwnedBuffer::new_move(&raw mut owned));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OwnedBuffer::empty(&raw const owned)),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        856,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"owned.empty()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OwnedBuffer::as_span(&raw const owned).empty()),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        857,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"owned.as_span().empty()".as_ptr(),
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
            EqHelper::compare_mutrtcvoid_u8_const(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"owned.as_span().data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                OwnedBuffer::as_span(&raw const owned).data(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        858,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_str_2(
                &raw mut gtest_ar,
                c"raw_ptr".as_ptr(),
                c"move_constructed.as_span().data()".as_ptr(),
                &raw const raw_ptr,
                &OwnedBuffer::as_span(&raw const move_constructed).data(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        859,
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
                c"sizeof(kPayload)".as_ptr(),
                c"move_constructed.as_span().size()".as_ptr(),
                &size_of::<[u8; 4]>(),
                &OwnedBuffer::as_span(&raw const move_constructed).size(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        860,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Move assignment also leaves the source empty.
        rt::scoped!(OwnedBuffer, move_assigned = OwnedBuffer::new());
        OwnedBuffer::assign_move(&raw mut move_assigned, &raw mut move_constructed);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OwnedBuffer::empty(&raw const move_constructed)),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        865,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed.empty()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        OwnedBuffer::as_span(&raw const move_constructed).empty()
                    ),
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
                            __data: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        866,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed.as_span().empty()".as_ptr(),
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
            EqHelper::compare_mutrtcvoid_u8_const(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"move_constructed.as_span().data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                OwnedBuffer::as_span(&raw const move_constructed).data(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        867,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_str_2(
                &raw mut gtest_ar,
                c"raw_ptr".as_ptr(),
                c"move_assigned.as_span().data()".as_ptr(),
                &raw const raw_ptr,
                &OwnedBuffer::as_span(&raw const move_assigned).data(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        868,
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
                c"sizeof(kPayload)".as_ptr(),
                c"move_assigned.as_span().size()".as_ptr(),
                &size_of::<[u8; 4]>(),
                &OwnedBuffer::as_span(&raw const move_assigned).size(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        869,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static API_WASM_TEST_OWNED_BUFFER_SPAN_AND_MOVE_SEMANTICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_wasm_test_owned_buffer_span_and_move_semantics_test_test_info() {
    *API_WASM_TEST_OWNED_BUFFER_SPAN_AND_MOVE_SEMANTICS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiWasmTestOwnedBufferSpanAndMoveSemanticsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OwnedBufferSpanAndMoveSemantics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    833,
                );
                t_2.live()
            },
            get_type_id_api_wasm_test(),
            SuiteApiResolver::<ApiWasmTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                833,
            ),
            SuiteApiResolver::<ApiWasmTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                833,
            ),
            UniquePtrApiWasmTestOwnedBufferSpanAndMoveSemanticsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest>>(TestFactoryImplVtable::<ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest>::new_api_wasm_test_owned_buffer_span_and_move_semantics_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_PAYLOAD: rt::Const<[u8; 4]> = rt::Const::new([10, 20, 30, 40]);

impl ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiWasmTest::construct(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const API_WASM_TEST_OWNED_BUFFER_SPAN_AND_MOVE_SEMANTICS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiWasmTest::destroy(this as *mut ApiWasmTest); }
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
    type_info: std::ptr::null(),
    slots: ApiWasmTestOwnedBufferSpanAndMoveSemanticsTestVtable {
        destroy: ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest::destroy,
        delete: |p0| unsafe {
            ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiWasmTestOwnedBufferSpanAndMoveSemanticsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
